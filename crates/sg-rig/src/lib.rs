//! The Rigfolk's own rules: nothing is thrown away. Wrecks and their crews, mending, buildings that drive, Hook, Overtime, Flare, Set.
//! Owner: lane `rig`, see docs/PLAN.md.

#![forbid(unsafe_code)]

mod crew;
mod ground;
mod mend;
mod tow;
mod wagon;
mod wreck;

#[cfg(test)]
mod tests;

pub use crew::{SET, reach_of};
pub use mend::can_mend;
pub use wagon::{fold_time, overtime_can, packs};
pub use wreck::{LIES, START, may_man, wreck_near};

use sg_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    wreck::step(w, rules, out);
    wagon::step(w, rules, out);
    crew::step(w, rules, out);
    // Before `mend`: whoever has just arrived at a wreck is not idle.
    tow::step(w, rules);
    mend::step(w, rules, out);
}

/// Right after `fight`: those with `Unit::gone` are still there. Wrecks and crew; and those who must not walk now are stopped.
pub fn fallen(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    wagon::after_fight(w, rules, out);
    crew::after_fight(w, rules);
    wreck::fallen(w, rules, out);
}
