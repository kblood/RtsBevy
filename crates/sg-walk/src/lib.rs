//! Movement: carries out `Unit::go` for everybody, and the orders Board and Unload.
//!
//! Owner: lane `walk`. Rules in docs/PLAN.md.
//!
//! `atlas` which tile leads to which, and fields of ways; `ground` bodies against walls; `body` who takes part, and how fast;
//! `plan` where each one goes next; `steer` the steps and the pushing; `ride` transports.

#![forbid(unsafe_code)]

mod atlas;
mod body;
mod ground;
mod plan;
mod ride;
mod steer;

pub use atlas::{reachable, steps};
pub use body::pace_of;
pub use ride::load_of;

use atlas::Atlas;
use sg_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let mut atlas = Atlas::take(&w.map);
    ride::fallen(w, rules, &mut atlas);
    ride::orders(w, rules, &mut atlas, out);
    let mut all = body::bodies(w, rules, &mut atlas);
    plan::plan(w, rules, &mut atlas, &mut all);
    for b in &mut all {
        if let Go::Flung(to, pace) = b.go {
            fling(w, b, to, pace);
        }
    }
    steer::steer(w, &atlas, &mut all);
    steer::settle(&atlas, w.tick, &mut all);
    atlas.give();
    let mut done = all.into_iter().peekable();
    for (id, u) in w.units.iter_mut() {
        let Some(mut b) = done.next_if(|b| b.id == id) else { continue };
        b.walk.speed = Pos { x: b.at.x - b.from.x, y: b.at.y - b.from.y };
        let t = b.at.tile();
        if b.walk.mark.far(t) > 30 {
            b.walk.mark = t;
        }
        (u.at, u.face, u.walk) = (b.at, b.face, b.walk);
    }
    ride::along(w, rules);
    w.sort_grid();
}

/// Hooked, leaping, shoved: straight there, whatever is between.
fn fling(w: &World, b: &mut body::Body, to: Pos, pace: i32) {
    let most = |n: u8| (i32::from(n) * ONE - 1).max(0);
    let to = Pos { x: to.x.clamp(0, most(w.map.wide)), y: to.y.clamp(0, most(w.map.high)) };
    b.at = b.at.toward(to, pace.max(1));
    b.walk.there = b.at == to;
    b.walk.stuck = 0;
}

/// The nearest free place for a new unit of this kind: on the ground it can stand on, on nobody's feet.
pub fn free_place(w: &World, rules: &Rules, kind: KindId, near: Pos) -> Option<Pos> {
    let k = rules.kind(kind);
    let mut atlas = Atlas::take(&w.map);
    let found = ride::place_for(w, &mut atlas, k, k.radius, near, None, &mut Vec::new());
    atlas.give();
    found
}
