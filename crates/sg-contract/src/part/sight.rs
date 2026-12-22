use crate::*;
use serde::{Deserialize, Serialize};

/// What one player knows of the map. Allies know the same.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Known {
    /// By tile: 0 never seen, 1 seen once, 2 seen now.
    pub tiles: Vec<u8>,
    /// Buildings of enemies as they were when last seen, by unit id; those in sight now are in it, too. Kept until the place is seen empty.
    pub remembered: Vec<Remembered>,
    /// Shot at this side from the dark: seen by it until that tick. By unit id.
    #[serde(default)]
    pub struck: Vec<(UnitId, u32)>,
    /// This player's own who hide by standing still, and since when. By unit id.
    #[serde(default)]
    pub still: Vec<(UnitId, u32)>,
}
impl Known {
    pub fn sees(&self, map: &Map, t: Tile) -> bool {
        map.holds(t) && self.tiles.get(map.nr(t)) == Some(&2)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Remembered {
    pub unit: UnitId,
    pub kind: KindId,
    pub player: PlayerId,
    pub at: Pos,
}
