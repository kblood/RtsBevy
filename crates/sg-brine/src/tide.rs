//! The clock of the sea. One for everybody.

use sg_contract::*;

/// From all the way out to all the way in within 4 s.
const RISE: i32 = 1000 / (4 * HZ as i32) + 1;
/// Calling a high tide that has more left than this would be wasted.
const STILL_LONG: u32 = secs(10);

/// The upgrade `deep_tide`: while anybody on the map knows it, the sea stays longer, for everybody.
const DEEPER: u32 = secs(10);

/// How long a high tide lasts now.
pub fn stays(w: &World, rules: &Rules) -> u32 {
    HIGH_TIDE + if w.players.iter().any(|p| !p.lost && p.knows(rules, "deep_tide")) { DEEPER } else { 0 }
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = w.tick;
    let stays = stays(w, rules);
    let t = &mut w.tide;
    if t.turns == 0 {
        t.turns = now + LOW_TIDE;
    }
    if now >= t.turns {
        t.high = !t.high;
        t.turns = now + if t.high { stays } else { LOW_TIDE };
        out.push(Event::Tide { high: t.high, called_by: None });
    }
    t.level = (t.level + if t.high { RISE } else { -RISE }).clamp(0, 1000);
}

/// High tide now, or a full one once more when it is about to end. False when it would change little.
pub fn call(w: &mut World, rules: &Rules, by: PlayerId, out: &mut Vec<Event>) -> bool {
    let now = w.tick;
    if w.tide.high && w.tide.turns > now + STILL_LONG {
        return false;
    }
    w.tide.high = true;
    w.tide.turns = now + stays(w, rules);
    out.push(Event::Tide { high: true, called_by: Some(by) });
    true
}

/// When an egg that is ripe at this tick will hatch, if nobody calls the sea. For the panel and the computer player.
pub fn hatches_at(w: &World, rules: &Rules, ripe: u32) -> u32 {
    let ripe = ripe.max(w.tick);
    let stays = stays(w, rules);
    let turns = w.tide.turns.max(w.tick);
    // Where the high tide begins that is on now or comes next.
    let mut from = if w.tide.high { turns.saturating_sub(stays) } else { turns };
    while from + stays <= ripe {
        from += stays + LOW_TIDE;
    }
    ripe.max(from)
}
