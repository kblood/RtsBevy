//! Marks for the player alone: where an order was given, and how far chosen guns reach. They go on while the game stands still.
//! Ghosts of buildings, rally lines and the circles of spells lie in `sg-control`, their models in `sg-figures`.

use crate::{draw::*, pool::*, stage::*};
use bevy::math::Vec3;
use sg_contract::When;
use sg_shape::{Ink, Shape, alpha};
use sg_view::{Chosen, height, pos_at};
use std::f32::consts::TAU;

/// An order was given there.
#[derive(Clone, Copy, Debug)]
pub struct Tap {
    pub at: Vec3,
    pub hostile: bool,
    pub age: f32,
}
pub const TAP: f32 = 0.6;
/// So many circles at once at most.
const CIRCLES: usize = 8;

pub fn taps(taps: &[Tap], brush: &mut Brush) {
    for t in taps {
        let u = (t.age / TAP).clamp(0.0, 1.0);
        let left = 1.0 - u * u;
        let c: Ink = if t.hostile { [1.0, 0.1, 0.05, 0.95 * left] } else { [0.15, 1.0, 0.3, 0.95 * left] };
        let at = t.at + Vec3::Y * 0.08;
        let s = &mut brush.spark;
        ring(s, at, 0.3 + 1.0 * (1.0 - ease(u)), 0.4, 28, c);
        // Four arrowheads run together.
        let out = 0.35 + 1.0 * (1.0 - ease(u));
        for i in 0..4 {
            let way = ahead(TAU * (i as f32 + 0.5) / 4.0);
            let side = way.cross(Vec3::Y);
            let tip = at + way * out;
            let back = tip + way * 0.5;
            tri(s, [tip, back + side * 0.2, back - side * 0.2], [c, thin(c, 0.25 * left), thin(c, 0.25 * left)]);
        }
        glow(s, at + Vec3::Y * 0.02, Vec3::X * 0.7, Vec3::Z * 0.7, 10, thin(c, 0.4 * left));
    }
}

/// Circles of reach of the chosen towers and of guns that are set up.
pub fn reaches(stage: &Stage, chosen: &Chosen, now: f32, s: &mut Shape) {
    let game = stage.game;
    let mut left = CIRCLES;
    for u in chosen.units.iter().filter_map(|id| game.sim.units.get(*id)).filter(|u| game.shows(u)) {
        let kind = game.rules.kind(u.kind);
        if !(kind.size.is_some() || u.set) || !u.finished() {
            continue;
        }
        let used = |when: When| match when {
            When::Always => true,
            When::OnlySet => u.set,
            When::NotSet => !u.set,
        };
        let of = game.sim.player(u.player);
        let Some(w) = kind.weapons.iter().filter(|w| used(w.when)).max_by_key(|w| w.reach) else { continue };
        let far = wide(game.rules.reach_of(u, of, w) + u.radius);
        if far < 3.0 {
            continue;
        }
        if left == 0 {
            break;
        }
        left -= 1;
        let c: Ink = if u.player == game.me { [1.0, 0.6, 0.14, 0.75] } else { [1.0, 0.12, 0.06, 0.75] };
        circle(stage, stage.feet(u), far, c, now, s);
        if w.least > 0 {
            circle(stage, stage.feet(u), wide(w.least + u.radius), [1.0, 0.12, 0.06, 0.6], -now, s);
        }
    }
}
/// Lies on the ground, over ramps and steps too, and turns slowly: dashes with a pale glow inwards.
fn circle(stage: &Stage, at: Vec3, r: f32, c: Ink, now: f32, s: &mut Shape) {
    let sides = ((r * 5.0) as u32).clamp(36, 120) / 4 * 4;
    let turn = now * 0.6 / r;
    let rows = (0..=sides).map(|i| {
        let way = ahead(turn + i as f32 / sides as f32 * TAU);
        let on = |far: f32| {
            let p = at + way * far;
            p.with_y(height(stage.game.map(), pos_at(p)) + 0.09)
        };
        let dash = if i % 4 < 2 { 1.0 } else { 0.35 };
        [
            (on((r - 0.7).max(0.0)), clear(c)),
            (on(r - 0.13), alpha(c, 0.12)),
            (on(r - 0.11), alpha(c, c[3] * dash)),
            (on(r), alpha(c, c[3] * dash)),
        ]
    });
    band(s, rows);
}
