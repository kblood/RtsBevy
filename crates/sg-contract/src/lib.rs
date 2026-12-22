//! What all parts of the simulation agree on: places, rules, the world, orders, events. No engine, no floats, no HashMap, no clock.
//! The coordinator owns this crate, except `part/<lane>.rs`: each lane may add fields (with a default) to its own.

#![forbid(unsafe_code)]

mod asks;
mod base;
mod events;
mod map;
mod orders;
mod part;
mod player;
mod rules;
mod unit;
mod world;

pub use asks::*;
pub use base::*;
pub use events::*;
pub use map::*;
pub use orders::*;
pub use part::*;
pub use player::*;
pub use rules::*;
pub use unit::*;
pub use world::*;
