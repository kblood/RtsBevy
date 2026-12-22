//! Everything alive or built.

use crate::*;
use serde::{Deserialize, Serialize};

/// For pictures: which clip. Same names as in the model files (`attack_a` ...).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Clip {
    #[default]
    Idle,
    Walk,
    AttackA,
    AttackB,
    Special,
    Death,
    Work,
    SetIdle,
    SetAttack,
    Spawn,
    Build,
}

/// Where a unit wants to go this tick. The lane that owns its current order writes it, `walk` carries it out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Go {
    #[default]
    Stay,
    /// Until it is this near, in parts (from its middle).
    To(Pos, i32),
    /// From edge to edge; follows. Works for buildings, too.
    Near(UnitId, i32),
    /// Straight, through everybody, at so many parts a tick: hooked, leaping, shoved.
    Flung(Pos, i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ailment {
    pub what: Affliction,
    pub until: u32,
    pub by: PlayerId,
}

/// One row for units and buildings. New ones: `World::ask_unit`, never `units.add` (except when a map is set up).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Unit {
    pub kind: KindId,
    pub player: PlayerId,
    pub at: Pos,
    /// At the last tick, for smooth pictures.
    pub was: Pos,
    /// Direction it looks in, any length but 0.
    pub face: Pos,
    /// Direction of a turret, or the same as `face`.
    pub aim: Pos,
    pub born: u32,
    pub hp: i32,
    pub shield: i32,
    /// In tenths.
    pub energy: i32,
    /// 0 young, 1 grown, 2 elder; only the Brine.
    pub age: u8,
    /// Set up, hunkered, buried, dome open.
    pub set: bool,
    /// Until then it is busy setting itself up (`special`).
    pub busy_until: u32,
    /// Inside a transport, a Leviathan, or a worker in a pump: not on the map, can't be hit.
    pub inside: Option<UnitId>,
    pub cargo: Vec<UnitId>,
    /// The first is being carried out. Empty: idle, looks round for enemies.
    pub orders: Vec<Order>,
    pub go: Go,
    pub clip: Clip,
    /// Tick at which this clip began.
    pub clip_from: u32,
    pub ails: Vec<Ailment>,
    /// Players who see it now, one bit each. `sight` writes it.
    pub seen_by: u8,
    /// Hidden from those without a detector. `sight` writes it.
    pub hidden: bool,
    /// A false image: does no damage, gone at this tick.
    pub image_until: Option<u32>,
    /// Killed or used up in this tick; the people's lanes see it once, then `World::end` removes it.
    pub gone: Option<Gone>,
    /// Copy of `Kind::radius`.
    pub radius: i32,
    pub walk: WalkPart,
    pub fight: FightPart,
    pub base: BasePart,
    pub harvest: HarvestPart,
    pub rig: RigPart,
    pub brine: BrinePart,
    pub vit: VitPart,
    pub mind: MindPart,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gone {
    /// By whom.
    Killed(PlayerId),
    /// Fused, became a reef, an image that ran out, cancelled: no wreck, no shards.
    Used,
}
impl Unit {
    pub fn play(&mut self, clip: Clip, now: u32) {
        if self.clip != clip {
            (self.clip, self.clip_from) = (clip, now);
        }
    }
    /// The same, and starts anew when it is already playing: for every blow.
    pub fn play_again(&mut self, clip: Clip, now: u32) {
        (self.clip, self.clip_from) = (clip, now);
    }
    pub fn has(&self, a: Affliction, now: u32) -> bool {
        self.ails.iter().any(|x| x.what == a && x.until > now)
    }
    pub fn order(&self) -> Option<&Order> {
        self.orders.first()
    }
    /// The current order is done; the next one begins.
    pub fn done(&mut self) {
        if !self.orders.is_empty() {
            self.orders.remove(0);
        }
        self.go = Go::Stay;
    }
    /// On the map: neither inside something nor gone.
    pub fn here(&self) -> bool {
        self.inside.is_none() && self.gone.is_none()
    }
    /// A finished building or a unit.
    pub fn finished(&self) -> bool {
        self.base.site.is_none()
    }
}

/// What a fallen machine leaves. Anybody's workers and Torchers may take its salt; crew of the Rigfolk may start it again.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Wreck {
    pub kind: KindId,
    pub player: PlayerId,
    pub at: Pos,
    pub face: Pos,
    /// Shots at the ground break it; 0 is gone.
    pub hp: i32,
    pub salt: i32,
    pub since: u32,
    /// Ticks somebody has worked on it, and who.
    pub started: u32,
    pub by: Option<UnitId>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shot {
    pub shot: ShotKind,
    pub player: PlayerId,
    pub from_unit: UnitId,
    /// For the picture: whose weapon.
    pub kind: KindId,
    pub from: Pos,
    pub at: Pos,
    pub was: Pos,
    pub to: Pos,
    /// Follows its target; `None` flies to the place.
    pub target: Option<UnitId>,
    /// Is the target, or the place, in the air?
    pub high: bool,
    pub speed: i32,
    pub damage: i32,
    pub bonus: Option<(Body, i32)>,
    pub splash: i32,
    pub jumps: u8,
    pub afflicts: Option<(Affliction, u32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneKind {
    Ink,
    Poison,
    Fire,
    /// Shown by the Bosun's flare: seen by its player.
    Flare,
    /// Light of a Viridian: friends mended, enemies slowed. Follows it.
    Light,
    /// Open Bastion. Follows it.
    Dome,
}
/// An area that does something to whoever is in it. The lane that makes it also works it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Zone {
    pub kind: ZoneKind,
    pub player: PlayerId,
    pub at: Pos,
    pub radius: i32,
    pub from: u32,
    pub until: u32,
    pub of: Option<UnitId>,
}
