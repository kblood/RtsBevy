//! One tick of everything, in a fixed order. The game and the match program both call this and nothing else.
//! Owner: lane `match`; the order of the systems is the coordinator's.

#![forbid(unsafe_code)]

pub mod check;
pub mod duel;
mod obey;
pub mod player;
mod rows;
mod sense;
pub mod tally;
#[cfg(test)]
mod tests;
mod tricks;

use sg_contract::*;

pub fn step(w: &mut World, rules: &Rules) -> Vec<Event> {
    step_with(w, rules, |_| {})
}
/// The same, and tells after each system that it is done: the match program holds a watch to it.
pub fn step_with(w: &mut World, rules: &Rules, after: impl FnMut(&'static str)) -> Vec<Event> {
    run(w, rules, true, after)
}
/// Trial only (`trial/net` `turn`): the same tick, but the computers think in the same ticks, not in turns.
pub fn step_together(w: &mut World, rules: &Rules) -> Vec<Event> {
    run(w, rules, false, |_| {})
}
fn run(w: &mut World, rules: &Rules, turns: bool, mut after: impl FnMut(&'static str)) -> Vec<Event> {
    let mut out = Vec::new();
    if w.over.is_some() {
        return out;
    }
    let o = &mut out;
    w.begin();
    intake(w);
    after("begin");
    // The computer players send commands for the next tick.
    sg_mind::step_turns(w, rules, o, turns);
    after("mind");
    obey::step(w, rules, o);
    after("obey");
    sg_base::step(w, rules, o);
    after("base");
    sg_harvest::step(w, rules, o);
    after("harvest");
    sg_rig::step(w, rules, o);
    after("rig");
    sg_brine::step(w, rules, o);
    after("brine");
    sg_vit::step(w, rules, o);
    after("vit");
    sg_fight::step(w, rules, o);
    after("fight");
    sg_rig::fallen(w, rules, o);
    sg_brine::fallen(w, rules, o);
    sg_vit::fallen(w, rules, o);
    after("fallen");
    sg_walk::step(w, rules, o);
    after("walk");
    sg_sight::step(w, rules, o);
    after("sight");
    sg_maps::step(w, rules, o);
    tally::step(w, rules, o);
    w.end(rules);
    after("end");
    out
}
/// Most units one order names; the rest is cut. Four hundred is what a player can see at once in a war.
pub const MOST_UNITS: usize = 400;
/// Orders for later than this are dropped when they come up, so that they cannot pile up for ever.
pub const MOST_AHEAD: u32 = secs(60);

/// The one place all orders of a tick go through before any lane reads them. Who is out gives no orders at all, whatever the lane.
/// An order names each unit once, at most `MOST_UNITS` of them, and the queue keeps only what is due within `MOST_AHEAD`.
fn intake(w: &mut World) {
    let players = &w.players;
    w.now.retain(|c| players.get(usize::from(c.by.0)).is_some_and(|p| !p.lost));
    for c in &mut w.now {
        let mut seen = std::collections::BTreeSet::new();
        c.units.retain(|id| seen.insert(*id));
        c.units.truncate(MOST_UNITS);
    }
    let most = w.tick.saturating_add(MOST_AHEAD);
    w.queue.retain(|c| c.tick <= most);
}
/// A number that differs as soon as anything in the world differs. FNV-1a over the save.
pub fn print_of(w: &World) -> u64 {
    sg_maps::save(w).iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}
