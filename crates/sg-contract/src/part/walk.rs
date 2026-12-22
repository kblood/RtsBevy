use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WalkPart {
    /// Of the last tick.
    pub speed: Pos,
    /// Ticks it wanted to go on and could not. Those who give the order may give up.
    pub stuck: u32,
    /// `Go` is fulfilled. Always false while `Go::Stay`. Whoever changes `go` and asks in the same tick: use [`Unit::arrived`].
    pub there: bool,

    // The rest is only for `walk` itself.
    /// The `go` for which all this holds.
    pub of: Go,
    /// Where the ways of the field lead: a tile, or (size not 0) the rim of a building.
    pub tile: Tile,
    pub size: (u8, u8),
    /// Which tile was asked for, and at which `map.changes + 1` it was looked up.
    pub asked: Tile,
    pub looked: u32,
    /// `map.changes + 1` at which the field of these ways was allowed; so a loaded game goes on like the saved one.
    pub ready: u32,
    /// `tile` is only near the goal, shared with others who go there.
    pub shared: bool,
    /// The goal can't be reached: `tile` is the nearest place to it.
    pub short: bool,
    /// Sees its goal: straight on.
    pub direct: bool,
    /// Next corner, and the length of the way from there.
    pub way: Pos,
    pub rest: i32,
    /// The least that was still to go.
    pub best: i32,
    /// On which side it goes round others.
    pub side: i8,
    /// Until then it slips through friends, because it was stuck.
    pub slips: u32,
    /// Until then even through those who hold a place.
    pub through: u32,
    /// The goal it reached last, and where it stood then: others with the same goal line up beside it.
    pub place: Option<Pos>,
    pub stood: Pos,
    /// Where pursuers aim: follows the unit in jumps of 3 tiles, so that few fields are needed.
    pub mark: Tile,
    /// The next passenger gets out at this tick.
    pub next_out: u32,
}
impl Unit {
    /// Has it reached exactly this goal?
    pub fn arrived(&self, go: Go) -> bool {
        self.walk.there && self.walk.of == go
    }
}
