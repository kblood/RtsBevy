//! The rules of the Brine: tide, wet ground, hatching together, growth, and what each of their animals does besides biting.
//! Owner: lane `brine`, see docs/PLAN.md.

#![forbid(unsafe_code)]

mod beasts;
mod cast;
mod clouds;
mod eggs;
mod hunt;
mod life;
mod set;
#[cfg(test)]
mod tests;
mod tide;
mod wet;

use beasts::Beasts;
pub use cast::may_cast;
pub use life::AGES;
use sg_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let b = Beasts::of(rules);
    tide::step(w, out);
    // Before the wet ground is made: the altar may turn the tide in this tick.
    cast::step(w, rules, out);
    wet::step(w, rules);
    eggs::step(w, rules, out);
    life::step(w, rules, out);
    set::step(w, rules, &b, out);
    hunt::step(w, rules, &b, out);
    clouds::step(w, &b);
}

/// Right after `fight`: those with `Unit::gone` are still there. Before `walk`: here those are held who must not move.
pub fn fallen(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let b = Beasts::of(rules);
    hunt::fallen(w, rules, &b, out);
    cast::fallen(w);
    clouds::fallen(w, &b);
    set::hold_still(w, rules);
}
