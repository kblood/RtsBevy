use crate::*;
use serde::{Deserialize, Serialize};

/// A building that isn't finished.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Site {
    /// Ticks of work done, of `Kind::time`.
    pub done: u32,
    /// Rigfolk: the Mule at work now. `None`: nobody, it waits.
    pub by: Option<UnitId>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Making {
    Unit(KindId),
    Upgrade(UpgradeId),
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BasePart {
    pub site: Option<Site>,
    /// The first is being made; at most 5 (Brine: eggs, all grow at once, see `BrinePart::eggs`).
    pub queue: Vec<Making>,
    /// Ticks done of the first.
    pub done: u32,
    pub rally: Option<Target>,
    pub rally_field: Option<FieldId>,
    /// The queue stands still: no light, or no way out of the door. For the panel.
    #[serde(default)]
    pub stuck: bool,
    /// A worker's building order that has begun.
    #[serde(default)]
    pub trying: Option<Trying>,
    /// Came out of this building in the last tick; they get their ids only now.
    #[serde(default)]
    pub sent: Vec<(KindId, Pos)>,
    /// Kept in the first unit of each player: tick of the last refusal it was told.
    #[serde(default)]
    pub refused: u32,
}
/// Why a worker is not building yet, in ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trying {
    pub kind: KindId,
    pub at: Tile,
    /// Gets no nearer.
    pub stuck: u32,
    /// Waits for salt or Glow.
    pub goods: u32,
    /// Waits for those who stand there to go.
    pub crowd: u32,
}
