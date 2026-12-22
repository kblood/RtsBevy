//! Combat: orders that move and fight, looking for enemies, blows, shots, afflictions, death. Answers `Asks::hurt`, `heal` and `ail`.
//!
//! Owner: lane `fight`, see docs/PLAN.md.
//! `aim` who can hit whom and whom to choose; `drive` who may act; `orders` what each order does; `think` keeping and finding
//! targets; `blow` from windup to strike; `land` what a strike touches;
//! `settle` what that does to health; `clips` how it looks.

#![forbid(unsafe_code)]

mod aim;
mod blow;
mod clips;
mod drive;
mod land;
mod orders;
mod settle;
mod think;

pub use aim::{can_hit, in_reach};
use sg_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    // Everything that hits in this tick is settled together at its end, so the order of the table gives no advantage.
    let mut hits = Vec::new();
    land::fly(w, rules, &mut hits, out);
    for id in w.units.ids() {
        blow::go_on(w, rules, id, &mut hits, out);
        if drive::drive(w, rules, id) {
            blow::begin(w, rules, id);
        }
    }
    settle::settle(w, rules, hits, out);
    clips::step(w, rules);
}

#[cfg(test)]
mod tests;
