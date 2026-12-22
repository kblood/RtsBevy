use crate::*;
use serde::{Deserialize, Serialize};

/// The computer player's note on a unit.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MindPart {
    /// 0 none, 1 home, 2 attack, 3 scout, 4 harass.
    pub group: u8,
    pub since: u32,
    /// Last time it was told to use an ability, or to step back.
    pub cast: u32,
}
/// A unit of an enemy, as it was when last seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sighting {
    pub unit: UnitId,
    pub kind: KindId,
    pub player: PlayerId,
    pub at: Pos,
    pub tick: u32,
}
/// What a computer player remembers between two thoughts.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Mind {
    pub plan: u8,
    /// How many goals of the plan have been reached.
    pub step: u32,
    /// No new attack before this tick.
    pub next: u32,
    pub attacking: Option<Pos>,
    pub waves: u32,
    /// Free numbers and places for the lane.
    pub notes: Vec<i32>,
    pub begun: bool,
    /// Where the army waits, and for how many bases it was worked out.
    pub post: Option<Pos>,
    pub post_for: u32,
    /// Where an attack gathers once more before it strikes.
    pub camp: Option<Pos>,
    pub charge: bool,
    /// At the camp it waits for the slow ones until then; 0: nobody is there yet.
    pub gather_until: u32,
    /// When the attack began, and how strong it was.
    pub since: u32,
    pub force: i32,
    pub harass: Option<Pos>,
    pub harass_next: u32,
    pub scout_next: u32,
    pub focus_since: u32,
    /// The last tick at which the army was pulled back.
    pub fled: u32,
    pub seen: Vec<Sighting>,
    /// Places not to try again before this tick.
    pub avoid: Vec<(Tile, u32)>,
}
