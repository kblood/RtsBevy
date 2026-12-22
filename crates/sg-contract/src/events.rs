//! What happened in a tick, for pictures, sound, messages and the tally. The simulation never reads them.

use crate::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    // fight
    /// Strikes or shoots now: flash at the weapon. `target` may be a place for shots at the ground.
    Shot { unit: UnitId, kind: KindId, player: PlayerId, shot: ShotKind, from: Pos, to: Pos, high: bool, id: Option<ShotId> },
    /// One more line of a chain: lightning, a ray bounced by a Facet.
    Jump { shot: ShotKind, from: Pos, to: Pos },
    Hit { shot: ShotKind, at: Pos, high: bool, splash: i32, on: Option<UnitId>, damage: i32, shield: bool },
    Fell { unit: UnitId, kind: KindId, player: PlayerId, by: PlayerId, at: Pos, face: Pos, age: u8 },
    /// First hit on something of this player for 10 s within 12 tiles.
    Alarm { player: PlayerId, at: Pos, base: bool },
    // base
    Placed { unit: UnitId, kind: KindId, player: PlayerId, at: Pos },
    Built { unit: UnitId, kind: KindId, player: PlayerId, at: Pos },
    Made { unit: UnitId, kind: KindId, player: PlayerId, at: Pos },
    Learnt { player: PlayerId, upgrade: UpgradeId, level: u8 },
    Refused { player: PlayerId, why: Refusal },
    TornDown { kind: KindId, player: PlayerId, at: Pos },
    // harvest
    Brought { player: PlayerId, good: Good, much: i32, at: Pos },
    /// A field is empty.
    Empty { at: Pos, good: Good },
    // rig
    Bailed { at: Pos, player: PlayerId, crew: u8 },
    Wrecked { wreck: WreckId, at: Pos },
    Restarted { at: Pos, player: PlayerId, kind: KindId },
    Packed { unit: UnitId, open: bool },
    // brine
    Tide { high: bool, called_by: Option<PlayerId> },
    Hatched { player: PlayerId, at: Pos, much: u8 },
    Moulted { unit: UnitId, age: u8, at: Pos },
    // vit
    Fused { kind: KindId, player: PlayerId, at: Pos },
    Shattered { kind: KindId, player: PlayerId, at: Pos },
    Focused { player: PlayerId, on: Focus },
    Stepped { from: Pos, to: Pos, player: PlayerId },
    /// Any ability.
    Cast { ability: Ability, unit: UnitId, player: PlayerId, at: Pos, to: Pos },
    Set { unit: UnitId, on: bool },
    Ordered { player: PlayerId, unit: UnitId, order: Order },
    Out { player: PlayerId },
    /// The winning team.
    Over { team: u8 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Salt,
    Glow,
    /// More bunks, food, light.
    Room,
    /// Something must be built first.
    Needs,
    /// Not here.
    Place,
    /// Needs wet ground.
    Wet,
    Vent,
    Energy,
    Queue,
    Reach,
    Target,
}
