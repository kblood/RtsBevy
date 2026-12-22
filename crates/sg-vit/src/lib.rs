//! What only the Vitrine can do: fusing and shattering, Focus, stepping through Mirrors, the abilities of their units, and light that
//! mends, slows, shields and bounces. Also energy, for all three peoples.
//!
//! Owner: lane `vit`. Rules in docs/PLAN.md and docs/ROSTER.md.

#![forbid(unsafe_code)]

mod cast;
mod fuse;
mod ground;
mod light;
mod mirror;
mod pairs;
mod shatter;
#[cfg(test)]
mod tests;

pub use fuse::{fusions, possible, unlocked};
use sg_contract::*;

/// Changing the Focus, and with the upgrade `quick_shutters`.
const CHANGE: u32 = secs(4);
const CHANGE_QUICK: u32 = secs(1);
/// Energy comes back in tenths: so many in a second.
const ENERGY: u32 = 7;

/// Ours by number, looked up once in a tick.
struct Keys {
    facet: Option<KindId>,
    viridian: Option<KindId>,
    amaranth: Option<KindId>,
    flare: Option<KindId>,
    gloss: Option<KindId>,
}
fn find(rules: &Rules, key: &str) -> Option<KindId> {
    rules.kinds.iter().position(|k| k.key == key).map(|i| KindId(i as u16))
}
impl Keys {
    fn of(rules: &Rules) -> Keys {
        Keys {
            facet: find(rules, "facet"),
            viridian: find(rules, "viridian"),
            amaranth: find(rules, "amaranth"),
            flare: find(rules, "flare"),
            gloss: find(rules, "gloss"),
        }
    }
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let keys = Keys::of(rules);
    energy(w, rules);
    images_end(w);
    fresh_glass(w, rules);
    commands(w, rules, out);
    focus(w, out);
    fuse::step(w, rules, out);
    mirror::step(w, rules, out);
    cast::step(w, rules, out);
    light::step(w, rules, &keys, out);
    shatter::weigh(w);
}

/// Right after `fight`: those with `Unit::gone` are still there. Shards of the fallen, and what light does after a shot.
pub fn fallen(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let keys = Keys::of(rules);
    fuse::fallen(w);
    shatter::fallen(w, rules, out);
    shatter::twice(w);
    light::after(w, rules, &keys, out);
}

fn energy(w: &mut World, rules: &Rules) {
    // Seven tenths a second, spread over its ticks.
    let more = ((w.tick % HZ + 1) * ENERGY / HZ - (w.tick % HZ) * ENERGY / HZ) as i32;
    if more == 0 {
        return;
    }
    for (_, u) in w.units.iter_mut() {
        let most = rules.kind(u.kind).energy * 10;
        if u.energy < most && u.base.site.is_none() {
            u.energy = (u.energy + more).min(most);
        }
    }
}

/// False images of anybody run out here.
fn images_end(w: &mut World) {
    let now = w.tick;
    for (_, u) in w.units.iter_mut() {
        if u.gone.is_none() && u.image_until.is_some_and(|t| t <= now) {
            u.gone = Some(Gone::Used);
        }
    }
}

/// What was fused or broken off in the last tick begins without a shield; `World::put` gives everybody a full one.
fn fresh_glass(w: &mut World, rules: &Rules) {
    let last = w.tick.saturating_sub(1);
    // Those of tick 0 were set up with the map.
    if last == 0 {
        return;
    }
    for (_, u) in w.units.iter_mut().filter(|(_, u)| u.born == last && u.image_until.is_none()) {
        let k = rules.kind(u.kind);
        if k.people == People::Vit && k.size.is_none() && (!k.fused_of.is_empty() || u.hp < k.hp) {
            u.shield = 0;
        }
    }
}

fn commands(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    if w.now.is_empty() {
        return;
    }
    let now = std::mem::take(&mut w.now);
    for c in &now {
        if usize::from(c.by.0) >= w.players.len() {
            continue;
        }
        match c.what {
            What::Focus(on) => turn(w, rules, c.by, on),
            What::Fuse(kind) => {
                if let Err(why) = fuse::command(w, rules, c, kind) {
                    out.push(Event::Refused { player: c.by, why });
                }
            }
            _ => {}
        }
    }
    w.now = now;
}

/// How many ticks a change of the Focus takes this player.
pub fn change_time(rules: &Rules, p: &Player) -> u32 {
    if p.knows(rules, "quick_shutters") { CHANGE_QUICK } else { CHANGE }
}
/// The old Focus works until the new one does. Asking for what one has breaks off a change.
fn turn(w: &mut World, rules: &Rules, by: PlayerId, on: Focus) {
    let until = w.tick + change_time(rules, w.player(by));
    let p = w.player_mut(by);
    if p.people != People::Vit || p.lost {
        return;
    }
    if p.focus == on {
        p.focus_next = None;
    } else if p.focus_next.is_none_or(|(next, _)| next != on) {
        p.focus_next = Some((on, until));
    }
}
fn focus(w: &mut World, out: &mut Vec<Event>) {
    let now = w.tick;
    for (i, p) in w.players.iter_mut().enumerate() {
        if let Some((on, at)) = p.focus_next
            && at <= now
        {
            (p.focus, p.focus_next) = (on, None);
            out.push(Event::Focused { player: PlayerId(i as u8), on });
        }
    }
}
