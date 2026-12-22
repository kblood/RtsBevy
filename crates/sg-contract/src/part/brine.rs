use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BrinePart {
    /// Ticks lived in the sense of growing: wet ground and kills count more.
    pub grown: u32,
    /// How much of `grown` was earned in fights. Nobody becomes an Elder at home.
    pub deeds: u32,
    /// What growing has already counted.
    pub kills_seen: u32,
    pub hp_seen: i32,
    /// In its moult until then.
    pub moult: Option<u32>,
    /// Eggs of a pool: kind and tick at which they are ripe. They hatch at the next high tide after that.
    pub eggs: Vec<(KindId, u32)>,
    /// Whom, and when it is digested.
    pub swallowed: Option<(UnitId, u32)>,
    /// Digs itself in again when all is quiet: an Angler that rose by itself.
    pub lurks: bool,
    /// `Ability::Set` under way: what `Unit::set` will be at `busy_until`.
    pub setting: Option<bool>,
    /// The bite out of the ground: at whom, and when it closes.
    pub bite: Option<(UnitId, u32)>,
    /// Courser: at whom, and until when it is in the air; where it lands; when it may leap again.
    pub leaping: Option<(UnitId, u32)>,
    pub leap_to: Option<Pos>,
    pub leap_ready: u32,
    /// Inkweaver: whom it holds, and until when.
    pub grab: Option<(UnitId, u32)>,
    /// Its health when the grip began: enough pain opens it.
    pub grab_hp: i32,
    /// Abilities that rest, and until when. For the panel, too.
    pub resting: Vec<(Ability, u32)>,
}
impl BrinePart {
    /// Ticks until it can be used again.
    pub fn rests(&self, a: Ability, now: u32) -> u32 {
        self.resting.iter().find(|r| r.0 == a).map_or(0, |r| r.1.saturating_sub(now))
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tide {
    pub high: bool,
    /// Tick at which it turns.
    pub turns: u32,
    /// 0 out to 1000 in, moving within 4 s; pictures raise the water by it.
    pub level: i32,
    /// Grows whenever a `Cell::wet` changes: pictures paint the ground anew.
    #[serde(default)]
    pub wet_changes: u32,
    /// Springs and tide the wet ground was last made for; next step of its spreading, 0 when it has come to rest.
    #[serde(default)]
    pub wet_for: u64,
    #[serde(default)]
    pub wet_next: u32,
}
pub const LOW_TIDE: u32 = secs(45);
pub const HIGH_TIDE: u32 = secs(20);
/// Set, a Bulwark takes so many percent of each hit. `fight` asks [`Unit::takes`].
pub const SHELL_TAKES: i32 = 33;
/// How far lightning leaps, on dry ground and between two who stand on wet ground.
pub const JUMP: i32 = 2 * ONE;
pub const JUMP_WET: i32 = 7 * ONE / 2;

impl Unit {
    /// Percent of a hit that gets through the way it stands now.
    pub fn takes(&self, rules: &Rules) -> i32 {
        if self.set && rules.kind(self.kind).key == "bulwark" { SHELL_TAKES } else { 100 }
    }
}
impl World {
    /// Wet ground, or low ground and sea at high tide: where the Brine are at home.
    pub fn is_wet(&self, at: Pos) -> bool {
        self.map.get(at.tile()).is_some_and(|c| c.wet || (self.tide.high && matches!(c.ground, Ground::Basin | Ground::Deep)))
    }
    /// How far lightning leaps on from someone who stands here.
    pub fn jump_from(&self, at: Pos) -> i32 {
        if self.is_wet(at) { JUMP_WET } else { JUMP }
    }
}
