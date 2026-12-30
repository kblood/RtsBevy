//! All that players, computers and replays can say.

use crate::*;
use serde::{Deserialize, Serialize};

/// What a unit has to do. Behind each: the lane that carries it out (sets `go`, calls `Unit::done`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Order {
    /// Doesn't look round. [fight]
    Move(Pos),
    /// Attacks whoever comes in sight on the way. [fight]
    AttackMove(Pos),
    Attack(UnitId),
    /// A wreck, or a place on the ground. [fight]
    AttackGround(Pos),
    /// To and fro between here and there. [fight]
    Patrol(Pos, Pos),
    /// Stays, shoots at what is in reach. [fight]
    Hold,
    Follow(UnitId),
    /// Salt or Glow, for ever. A Siphon plants itself. [harvest]
    Harvest(FieldId),
    /// Takes the salt of a wreck home. [harvest]
    Scrap(WreckId),
    /// Goods home now. [harvest]
    Return,
    /// A worker builds; a packed Rigfolk building unfolds itself there (`kind` is its own). [base]
    Build(KindId, Tile),
    /// Goes on with a building site. [base]
    Help(UnitId),
    /// [rig]
    Mend(UnitId),
    /// Crew starts a wreck. [rig]
    Man(WreckId),
    /// Into a transport. [walk]
    Board(UnitId),
    /// The transport goes there and lets all out. [walk]
    Unload(Pos),
    /// [the lane of the ability]
    Cast(Ability, Target),
    /// Goes to the others and fuses; the first of `World::fusions` with it. [vit]
    Fuse,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Target {
    None,
    Place(Pos),
    Unit(UnitId),
}

/// Where all light of the Vitrine goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Focus {
    /// Everything is made 35 % faster.
    #[default]
    Kiln,
    /// Shields come back three times as fast and at once.
    Ward,
    /// 25 % more damage.
    Edge,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum What {
    /// An order for all `units`; `queue`: after those they have. `sg-sim` puts it into `Unit::orders`, spreading places.
    Order { order: Order, queue: bool },
    /// Forget all orders.
    Stop,
    /// Each of `units` that can; the one with the shortest queue when `one`. [base]
    Make { kind: KindId, one: bool },
    /// Takes one from the queue and gives the price back. [base]
    Unmake { place: u8 },
    /// [base]
    Learn(UpgradeId),
    /// Where new ones go: also a field, or into a transport. [base]
    Rally(Target),
    RallyField(FieldId),
    /// Give up a site (three quarters back) or tear down. [base]
    TearDown,
    /// Make as many of `kind` as the units give, nearest together. [vit]
    Fuse(KindId),
    /// [vit]
    Focus(Focus),
    /// A building of the Rigfolk works twice as fast and loses 1 % health a second; again to stop. [rig]
    Overtime,
    Surrender,
    /// A side goes to the computer (`on`) or back to a person. Only the host sends it in a shared war; the mind of the side starts from
    /// nothing. [mind]
    Computer { on: bool },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub tick: u32,
    pub by: PlayerId,
    pub units: Vec<UnitId>,
    pub what: What,
}
