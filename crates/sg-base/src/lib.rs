//! Buildings, queues, money. Sites and the three ways to build (`build`), what players ask of buildings (`command`), queues (`make`), where new
//! ones come out and go to (`exit`), what is allowed (`ask`).
//! Owner: lane `base`, see docs/PLAN.md.

#![forbid(unsafe_code)]

mod ask;
mod build;
mod command;
mod exit;
mod make;
#[cfg(test)]
mod tests;

pub use ask::{may_build, may_learn, may_make, price_of, snap};
pub use exit::{marching_orders, way_out};
pub use make::{EGGS, QUEUE, percent_done};

use sg_contract::*;

/// More than this nobody can feed.
const MOST_ROOM: i32 = 200;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    count(w, rules);
    tell_new(w, rules, out);
    mark_vents(w, rules);
    command::step(w, rules, out);
    build::step(w, rules, out);
    make::step(w, rules, out);
}

/// Army supply, anew every tick, so that nobody has to book deaths, fusions and hatchings.
fn count(w: &mut World, rules: &Rules) {
    let mut sums = vec![(0, 0); w.players.len()];
    for (_, u) in w.units.iter() {
        let Some(sum) = sums.get_mut(usize::from(u.player.0)) else { continue };
        if u.gone.is_some() || u.image_until.is_some() {
            continue;
        }
        let k = rules.kind(u.kind);
        sum.0 += k.room;
        if u.finished() {
            sum.1 += k.gives_room;
        }
        for m in &u.base.queue {
            if let Making::Unit(kind) = m {
                sum.0 += room_of(rules, *kind);
            }
        }
        for (kind, _) in &u.brine.eggs {
            sum.0 += room_of(rules, *kind);
        }
    }
    for (p, (used, room)) in w.players.iter_mut().zip(sums) {
        (p.room_used, p.room) = (used, room.min(MOST_ROOM));
    }
}
/// What one order of these takes: a whole brood.
pub(crate) fn room_of(rules: &Rules, kind: KindId) -> i32 {
    let k = rules.kind(kind);
    k.room * i32::from(k.brood.max(1))
}

/// Those that `World::end` put on the map in the last tick have an id only now.
fn tell_new(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = w.tick;
    let mut sent: Vec<(PlayerId, KindId, Pos)> = Vec::new();
    for (_, u) in w.units.iter_mut() {
        if !u.base.sent.is_empty() {
            let player = u.player;
            sent.extend(u.base.sent.drain(..).map(|(kind, at)| (player, kind, at)));
        }
    }
    for (id, u) in w.units.iter() {
        // Born at 0: they were there when the game began.
        if u.born == 0 || u.born + 1 != now || u.image_until.is_some() {
            continue;
        }
        let k = rules.kind(u.kind);
        if u.base.site.is_some() {
            out.push(Event::Placed { unit: id, kind: u.kind, player: u.player, at: u.at });
        } else if k.size.is_none() {
            // Whoever is new among the Brine has hatched; machines and shards also come from wrecks and fusing.
            let made = sent.iter().position(|s| *s == (u.player, u.kind, u.was));
            if let Some(i) = made {
                sent.swap_remove(i);
            }
            if made.is_some() || k.people == People::Brine {
                out.push(Event::Made { unit: id, kind: u.kind, player: u.player, at: u.at });
            }
        }
    }
}

/// A vent belongs to what stands on it, finished or not.
fn mark_vents(w: &mut World, rules: &Rules) {
    let pumps: Vec<(Pos, UnitId)> = w
        .units
        .iter()
        .filter(|(_, u)| {
            u.gone.is_none() && !u.rig.packed && !u.rig.closing && rules.kind(u.kind).on_vent && rules.kind(u.kind).size == Some((2, 2))
        })
        .map(|(id, u)| (u.at, id))
        .collect();
    for (_, f) in w.fields.iter_mut().filter(|(_, f)| f.good == Good::Glow) {
        let at = f.middle();
        f.used_by = pumps.iter().find(|p| p.0 == at).map(|p| p.1);
    }
}

/// Tells the player why not, at most once a second.
fn refuse(w: &mut World, out: &mut Vec<Event>, by: PlayerId, why: Refusal) {
    let now = w.tick;
    if let Some((_, u)) = w.units.iter_mut().find(|(_, u)| u.player == by) {
        if u.base.refused != 0 && now < u.base.refused + HZ {
            return;
        }
        u.base.refused = now;
    }
    out.push(Event::Refused { player: by, why });
}

/// Ticks of work in this tick at so many percent of the usual speed.
fn work(now: u32, percent: u32) -> u32 {
    let upto = |t: u32| u64::from(t) * u64::from(percent) / 100;
    (upto(now) - upto(now.saturating_sub(1))) as u32
}
/// How fast this building works and grows, in percent.
fn pace(w: &World, rules: &Rules, u: &Unit) -> u32 {
    let mut percent = 100;
    if rules.kind(u.kind).people == People::Vit && w.player(u.player).focus == Focus::Kiln {
        percent = 135;
    }
    if u.rig.overtime || u.has(Affliction::Overtime, w.tick) {
        percent *= 2;
    }
    percent
}
