use crate::*;
use serde::{Deserialize, Serialize};

/// 0 is the person at the screen. At most 4 in a game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PlayerId(pub u8);
impl PlayerId {
    pub fn bit(self) -> u8 {
        1 << (self.0 & 7)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Skill {
    /// Slow, small attacks.
    Calm,
    #[default]
    Even,
    /// Quick and clean; gets no extra goods, either.
    Sharp,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Player {
    pub people: People,
    /// Same team: allies.
    pub team: u8,
    /// `None`: a person.
    pub computer: Option<Skill>,
    pub salt: i32,
    pub glow: i32,
    /// `base` counts both anew every tick; those in the making count, too. At most 200.
    pub room_used: i32,
    pub room: i32,
    /// Levels learnt, by [`UpgradeId`].
    pub learnt: Vec<u8>,
    /// What works now, and until when it is still changing.
    pub focus: Focus,
    pub focus_next: Option<(Focus, u32)>,
    pub lost: bool,
    pub tally: Tally,
}
impl Player {
    pub fn level(&self, u: UpgradeId) -> u8 {
        self.learnt.get(usize::from(u.0)).copied().unwrap_or(0)
    }
    /// For upgrades with `Gain::Special`.
    pub fn knows(&self, rules: &Rules, key: &str) -> bool {
        rules.upgrade(key).is_some_and(|u| self.level(u) > 0)
    }
    pub fn can_pay(&self, salt: i32, glow: i32) -> bool {
        self.salt >= salt && self.glow >= glow
    }
    /// False, and nothing taken, when it is too dear.
    pub fn pay(&mut self, salt: i32, glow: i32) -> bool {
        let can = self.can_pay(salt, glow);
        if can {
            self.salt -= salt;
            self.glow -= glow;
        }
        can
    }
}
/// For the page after the game. `sg-sim` counts from the events.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tally {
    pub made: u32,
    pub built: u32,
    pub killed: u32,
    pub lost: u32,
    pub razed: u32,
    pub salt: u32,
    pub glow: u32,
    /// Every 10 s: value of the army, income.
    pub army: Vec<u32>,
    pub income: Vec<u32>,
}

/// How a game begins. The menu fills it in, `sg-maps::start` reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setup {
    /// Key from `sg_maps::levels()`.
    pub level: String,
    pub seed: u64,
    pub seats: Vec<Seat>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    pub people: People,
    pub team: u8,
    pub computer: Option<Skill>,
}
