//! The economy. Three ways to gather: Mules carry (`mule`), Siphons become Reefs (`reef`), Gleaners burn with a beam (`beam`).
//! `vents` are the buildings on Glow, `idle` finds work for those who have none, `need` counts for the HUD and the computer player.
//!
//! Who works where is counted anew each tick from the workers' own orders (`board`), so nothing can leak.
//!
//! Owner: lane `harvest`. Rules in docs/PLAN.md.

#![forbid(unsafe_code)]

mod beam;
mod board;
mod idle;
mod mule;
mod need;
mod reef;
#[cfg(test)]
mod tests;
mod vents;

pub use need::{Need, a_minute, need};

use board::Board;
use sg_contract::*;

/// Crystals so near to a main building belong to it.
pub const HOME_LAND: i32 = 10 * ONE;
/// More workers than this at one crystal are in each other's way.
pub const AT_CRYSTAL: i32 = 2;
/// Mules that keep one pump busy.
pub const AT_PUMP: i32 = 3;

/// How far from its last field a worker looks for the next one.
const NEXT: i32 = 8 * ONE;
/// Ticks without getting on after which a worker tries another field, and how long it keeps away from the first.
const GIVE_UP: u32 = secs(4);
const AVOID: u32 = secs(20);
const FAILS: u8 = 3;
/// A beam and a Mule's crane begin a little before the exact distance: `walk` stops where it likes.
const SLACK: i32 = ONE / 4;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    vents::who_stands_on(w, rules);
    idle::wishes(w, rules);
    let mut board = Board::new(w, rules);
    vents::step(w, rules, &board, out);
    for id in w.units.ids() {
        let Some(u) = w.units.get(id) else { continue };
        if Some(u.kind) == board.reef {
            reef::reef(w, rules, &mut board, id, out);
            continue;
        }
        let k = rules.kind(u.kind);
        if !k.worker || u.gone.is_some() || u.image_until.is_some() {
            continue;
        }
        let tick = w.tick;
        if u.inside.is_some() && u.inside != u.harvest.home {
            // In a transport, or in a Leviathan.
            continue;
        }
        if u.has(Affliction::Stunned, tick) {
            if u.harvest.working
                && let Some(u) = w.units.get_mut(id)
            {
                u.harvest.until += 1;
            }
            continue;
        }
        match u.order() {
            Some(Order::Harvest(_) | Order::Scrap(_) | Order::Return) => match k.people {
                People::Rig => mule::step(w, rules, &mut board, id, out),
                People::Brine => reef::siphon(w, rules, &mut board, id, out),
                People::Vit => beam::step(w, rules, &mut board, id, out),
            },
            None => {
                rest(w, id);
                idle::look(w, rules, &mut board, id);
            }
            Some(_) => rest(w, id),
        }
    }
    if w.tick.is_multiple_of(HZ) {
        let tick = w.tick;
        for i in &mut w.income {
            i.recent.retain(|r| r.0 + secs(60) > tick);
        }
    }
}

/// It doesn't get on, or `walk` says that this is as near as it can get.
fn lost(u: &Unit, go: Go) -> bool {
    let far = matches!(go, Go::To(to, near) if u.at.dist(to) > near + ONE);
    u.walk.stuck > GIVE_UP || (far && u.go == go && u.walk.there)
}
/// Puts down the tools; what it carries, it keeps.
fn rest(w: &mut World, id: UnitId) {
    let Some(u) = w.units.get_mut(id) else { return };
    u.harvest.working = false;
    // Only a pump holds it by `home`; transports are the business of `walk`.
    if u.inside.is_some() && u.inside == u.harvest.home {
        leave_pump(u);
    }
}
fn leave_pump(u: &mut Unit) {
    u.inside = None;
    if let Some(at) = u.harvest.spot.take() {
        (u.at, u.was) = (at, at);
    }
}

/// Another field instead of the present one.
fn go_to_field(w: &mut World, board: &mut Board, id: UnitId, f: FieldId) {
    let at = w.fields.get(f).map(Field::middle);
    let Some(u) = w.units.get_mut(id) else { return };
    if let Some(Order::Harvest(old)) = u.order().copied() {
        board.add(old, -1);
    }
    board.add(f, 1);
    if u.orders.is_empty() {
        u.orders.push(Order::Harvest(f));
    } else {
        u.orders[0] = Order::Harvest(f);
    }
    u.go = Go::Stay;
    u.walk.stuck = 0;
    (u.harvest.field, u.harvest.near, u.harvest.spot, u.harvest.working) = (Some(f), at, None, false);
}
/// Tells a person why the order comes to nothing. Computers count for themselves.
fn refuse(w: &World, id: UnitId, why: Refusal, out: &mut Vec<Event>) {
    if let Some(player) = w.units.get(id).map(|u| u.player)
        && w.players.get(usize::from(player.0)).is_some_and(|p| p.computer.is_none())
    {
        out.push(Event::Refused { player, why });
    }
}
/// Nothing left to do here.
fn give_up(w: &mut World, board: &mut Board, id: UnitId) {
    if let Some(u) = w.units.get_mut(id) {
        if let Some(Order::Harvest(old)) = u.order().copied() {
            board.add(old, -1);
        }
        u.harvest.working = false;
        u.harvest.spot = None;
        u.done();
    }
}
/// It can't get to this field: another one, or none.
fn elsewhere(w: &mut World, board: &mut Board, id: UnitId, f: FieldId, most: i32) {
    let tick = w.tick;
    if let Some(u) = w.units.get_mut(id) {
        u.harvest.avoid = Some((f, tick + AVOID));
        u.harvest.fails += 1;
        u.walk.stuck = 0;
        if u.harvest.fails >= FAILS {
            // Walled in, or all the salt is behind walls.
            u.harvest.fails = 0;
            u.harvest.until = tick + AVOID;
            return give_up(w, board, id);
        }
    }
    match board.next(w, id, w.fields.get(f).map(Field::middle), NEXT, most) {
        Some(n) => go_to_field(w, board, id, n),
        None => give_up(w, board, id),
    }
}

/// Takes from a field; an empty crystal is gone at once and leaves its tile free.
fn take(w: &mut World, f: FieldId, much: i32, out: &mut Vec<Event>) -> i32 {
    let Some(field) = w.fields.get_mut(f) else { return 0 };
    let had = field.left;
    let much = much.min(had).max(0);
    field.left -= much;
    let (left, good, size, middle) = (field.left, field.good, field.size(), field.middle());
    if had > 0 && left <= 0 {
        out.push(Event::Empty { at: middle, good });
        if good == Good::Salt {
            w.block(middle, size, false);
            w.fields.retain(|id, _| id != f);
        }
    }
    much
}
/// Into the store of the player.
fn earn(w: &mut World, player: PlayerId, good: Good, much: i32, at: Pos, out: &mut Vec<Event>) {
    if much <= 0 || w.players.get(usize::from(player.0)).is_none() {
        return;
    }
    let p = w.player_mut(player);
    match good {
        Good::Salt => p.salt += much,
        Good::Glow => p.glow += much,
    }
    let nr = usize::from(player.0);
    if w.income.len() <= nr {
        w.income.resize_with(w.players.len(), Income::default);
    }
    w.income[nr].recent.push((w.tick, (good == Good::Glow).into(), much));
    out.push(Event::Brought { player, good, much, at });
}
