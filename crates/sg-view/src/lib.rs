//! What all picture and sound crates share: the running game, places in the world, who has the mouse, the paints, the order of a frame.
//! Nobody draws anything here. The coordinator owns this crate; a lane that needs something says so in its report.

#![forbid(unsafe_code)]

mod game;
mod shared;
mod space;

pub use game::*;
pub use shared::*;
pub use space::*;

/// The contract under a short name. Its `World` is not Bevy's.
pub use sg_contract as c;
