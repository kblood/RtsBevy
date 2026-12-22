use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RigPart {
    /// A building that is folded up and can drive.
    pub packed: bool,
    /// Folding or unfolding until then; pictures show the clip `build` by it.
    pub folding: Option<u32>,
    /// Which of the two: folding up (clip `build` backwards).
    pub closing: bool,
    /// `What::Overtime` on a building.
    pub overtime: bool,
    /// Tick from which it may use its ability again.
    pub rest_until: u32,
    /// Putting its legs down or taking them up until then; `Unit::set` turns over at the end.
    pub setting: Option<u32>,
    /// The hook of a Hoist is out: at whom, until when. Pictures draw the rope.
    pub hook: Option<(UnitId, u32)>,
    /// On the hook of somebody.
    pub drag: Option<Drag>,
    /// An idle Torcher or Hoist mends this one by itself, and goes back to `post` afterwards.
    pub tending: Option<UnitId>,
    pub post: Option<Pos>,
    /// Couldn't get to this one; not again before then.
    pub skip: Option<(UnitId, u32)>,
    /// A wreck on the rope of a Hoist, and where that was last sent.
    pub tows: Option<WreckId>,
    pub sent: Option<Pos>,
    /// Towing: the place at home, and the one to come back to.
    pub tour: Option<(Pos, Pos)>,
    /// Mending costs less than a salt at a time: hundredths not yet paid.
    pub debt: i32,
    /// Health before `fight`, for the additional damage to packed buildings.
    pub hp_was: i32,
}
/// Pulled in a straight line, whether the Hoist still stands or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drag {
    pub to: Pos,
    /// The hook flies until then.
    pub from: u32,
    /// At the latest.
    pub until: u32,
}
