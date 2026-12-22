//! What one lane asks of another. Never change what another lane owns; ask.

use crate::*;
use serde::{Deserialize, Serialize};

/// `fight` settles these at its end, in this order; all from before `fight` in the same tick, the rest in the next.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Hurt {
    pub who: UnitId,
    pub by: PlayerId,
    pub by_unit: Option<UnitId>,
    pub damage: i32,
    /// Poison, fire: goes past armour.
    pub pure: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NewUnit {
    pub kind: KindId,
    pub player: PlayerId,
    pub at: Pos,
    pub face: Pos,
    /// Percent of full health.
    pub hp: i32,
    pub orders: Vec<Order>,
    /// A building that must first be built.
    pub site: bool,
    pub image_until: Option<u32>,
    pub age: u8,
}
impl NewUnit {
    pub fn of(kind: KindId, player: PlayerId, at: Pos) -> NewUnit {
        NewUnit { kind, player, at, face: Pos { x: 0, y: ONE }, hp: 100, orders: Vec::new(), site: false, image_until: None, age: 0 }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Asks {
    pub hurt: Vec<Hurt>,
    /// Never more than the full health.
    pub heal: Vec<(UnitId, i32)>,
    pub ail: Vec<(UnitId, Ailment)>,
    /// `World::end` puts them on the map; `walk` pushes them out of each other in the next tick.
    pub units: Vec<NewUnit>,
}
