//! Marks for the player alone: where an order was given, how far chosen guns reach, and where a chapter wants somebody.
//! They go on while the game stands still.
//! Ghosts of buildings, rally lines and the circles of spells lie in `sg-control`, their models in `sg-figures`.

use crate::{draw::*, pool::*, stage::*};
use bevy::math::Vec3;
use sg_contract::{Pos, When};
use sg_shape::{Ink, Shape, alpha};
use sg_view::{Chosen, Game, height, place, pos_at};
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

/// The place of a goal that is still open. It is no secret: it shows through the fog, as on the small map.
#[derive(Clone, Copy, Debug)]
pub struct Beacon {
    pub at: Pos,
    /// How far round it counts, in parts.
    pub near: i32,
    /// How much of the goal is reached.
    pub share: f32,
    /// From 0 to 1 while it comes, and back again when the goal is reached.
    pub shown: f32,
    pub open: bool,
}
/// The gold of the ring on the small map.
const CALM: Ink = [1.0, 0.72, 0.2, 1.0];
/// Metres.
const BEAM: f32 = 11.0;

pub fn watch(beacons: &mut Vec<Beacon>, game: &Game, dt: f32) {
    for b in beacons.iter_mut() {
        b.open = false;
    }
    if let Some(tale) = game.tale.as_ref().filter(|t| !t.won() && !t.lost()) {
        for g in tale.goals().iter().filter(|g| !g.done) {
            let Some((at, near)) = g.place else { continue };
            let share = (g.have as f32 / g.need.max(1) as f32).clamp(0.0, 1.0);
            match beacons.iter_mut().find(|b| b.at == at && b.near == near) {
                // Two goals at one place have one mark.
                Some(b) if b.open => b.share = b.share.min(share),
                Some(b) => (b.open, b.share) = (true, share),
                None => beacons.push(Beacon { at, near, share, shown: 0.0, open: true }),
            }
        }
    }
    for b in beacons.iter_mut() {
        b.shown = (b.shown + if b.open { dt } else { -dt }).clamp(0.0, 1.0);
    }
    beacons.retain(|b| b.open || b.shown > 0.0);
}
/// A ring on the ground, a faint beam over its middle, and a ring that stands upright in it and turns slowly.
pub fn beacons(stage: &Stage, beacons: &[Beacon], now: f32, brush: &mut Brush) {
    let eye = brush.eye;
    for b in beacons {
        let (middle, r) = (place(b.at), wide(b.near).max(1.0));
        // The nearest part of it decides whether it is on the screen.
        if !stage.near(middle + (stage.focus - middle).with_y(0.0).clamp_length_max(r)) {
            continue;
        }
        let shown = ease(b.shown);
        let breath = 0.85 + 0.15 * (now * 1.2).sin();
        let sides = ((r * 5.0) as u32).clamp(36, 96);
        let rows = (0..=sides).map(|i| {
            let part = i as f32 / sides as f32;
            let way = ahead(part * TAU);
            let on = |far: f32| {
                let p = middle + way * far;
                p.with_y(stage.ground(p) + 0.1)
            };
            // What is done of the goal shines stronger.
            let c = thin(CALM, if part < b.share { 0.95 } else { 0.5 * breath } * shown);
            [(on((r - 0.9).max(0.0)), clear(c)), (on(r - 0.16), thin(c, c[3] * 0.25)), (on(r - 0.13), c), (on(r), c)]
        });
        band(&mut brush.ghost, rows);

        let foot = middle.with_y(stage.ground(middle) + 0.1);
        let points = [0.0, 0.25, 0.5, 0.75, 1.0].map(|t: f32| foot + Vec3::Y * BEAM * t);
        let fades = |most: f32| move |t: f32| thin(CALM, most * shown * breath * (1.0 - t));
        ribbon(&mut brush.ghost, &points, eye, |_| 0.09, fades(0.7));
        ribbon(&mut brush.spark, &points, eye, |t| 0.45 + 0.35 * t, fades(0.3));

        let heart = foot + Vec3::Y * (2.6 + 0.15 * (now * 0.9).sin());
        let (flat, across) = (ahead(now * 0.5), ahead(now * 0.5 + TAU / 4.0));
        let c = thin(CALM, 0.9 * shown);
        // Once in its own plane and once across it, so that it never vanishes when seen from the side.
        for side in [false, true] {
            let rows = (0..=32).map(|i| {
                let (sin, cos) = (i as f32 / 32.0 * TAU).sin_cos();
                let out = flat * cos + Vec3::Y * sin;
                let p = heart + out * 1.1;
                let d = if side { across } else { out } * 0.13;
                [(p - d, clear(c)), (p, c), (p + d, clear(c))]
            });
            band(&mut brush.ghost, rows);
        }
        glow(&mut brush.spark, foot, Vec3::X * 1.6, Vec3::Z * 1.6, 14, thin(CALM, 0.25 * shown * breath));
    }
}
