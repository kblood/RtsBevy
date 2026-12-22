//! The clock of the sea. One for everybody.

use sg_contract::*;

/// From all the way out to all the way in within 4 s.
const RISE: i32 = 1000 / (4 * HZ as i32) + 1;
/// Calling a high tide that has more left than this would be wasted.
const STILL_LONG: u32 = secs(10);

pub fn step(w: &mut World, out: &mut Vec<Event>) {
    let now = w.tick;
    let t = &mut w.tide;
    if t.turns == 0 {
        t.turns = now + LOW_TIDE;
    }
    if now >= t.turns {
        t.high = !t.high;
        t.turns = now + if t.high { HIGH_TIDE } else { LOW_TIDE };
        out.push(Event::Tide { high: t.high, called_by: None });
    }
    t.level = (t.level + if t.high { RISE } else { -RISE }).clamp(0, 1000);
}

/// High tide now, or a full one once more when it is about to end. False when it would change little.
pub fn call(w: &mut World, by: PlayerId, out: &mut Vec<Event>) -> bool {
    let now = w.tick;
    if w.tide.high && w.tide.turns > now + STILL_LONG {
        return false;
    }
    w.tide.high = true;
    w.tide.turns = now + HIGH_TIDE;
    out.push(Event::Tide { high: true, called_by: Some(by) });
    true
}
