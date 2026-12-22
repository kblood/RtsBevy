//! The words the tables are written in. Lengths and speeds in hundredths of a tile, times in hundredths of a second or whole seconds.

use sg_contract::*;

/// Too large for any transport.
const TOO_BIG: u8 = 99;

/// A kind whose neighbours are still named by key; `lib.rs` turns the keys into numbers when all rows are there.
#[derive(Default)]
pub struct Row {
    pub kind: Kind,
    pub by: &'static str,
    pub needs: &'static [&'static str],
    pub of: &'static [&'static str],
}
/// Hundredths of a tile as parts.
pub const fn len(hundredths: i32) -> i32 {
    hundredths * ONE / 100
}
fn ticks(hundredths: u32) -> u32 {
    hundredths * HZ / 100
}

pub fn unit(people: People, key: &'static str, hotkey: char, name: Words, about: Words) -> Row {
    let kind = Kind { key, people, name, about, hotkey, brood: 1, bulk: 1, ..Kind::default() };
    Row { kind, ..Row::default() }
}
pub fn building(people: People, key: &'static str, hotkey: char, wide: u8, deep: u8, name: Words, about: Words) -> Row {
    let mut r = unit(people, key, hotkey, name, about);
    r.kind.body = Body::Building;
    r.kind.size = Some((wide, deep));
    r.kind.radius = i32::from(wide.min(deep)) * ONE / 2;
    r.kind.sight = 9;
    r.kind.bulk = TOO_BIG;
    r
}
impl Row {
    /// Health, shield, armour.
    pub fn body(mut self, body: Body, hp: i32, shield: i32, armour: i32) -> Row {
        (self.kind.body, self.kind.hp, self.kind.shield, self.kind.armour) = (body, hp, shield, armour);
        self
    }
    /// The same for a building.
    pub fn walls(self, hp: i32, shield: i32, armour: i32) -> Row {
        self.body(Body::Building, hp, shield, armour)
    }
    /// Salt, Glow, army supply, seconds.
    pub fn cost(mut self, salt: i32, glow: i32, room: i32, seconds: u32) -> Row {
        (self.kind.salt, self.kind.glow, self.kind.room, self.kind.time) = (salt, glow, room, secs(seconds));
        self
    }
    /// Speed, half its width in centimetres, sight in tiles.
    pub fn pace(mut self, pace: i32, half: i32, sight: i32) -> Row {
        (self.kind.speed, self.kind.radius, self.kind.sight) = (speed(pace), half * ONE / 200, sight);
        self
    }
    /// Who makes it, and what must stand before.
    pub fn from(mut self, by: &'static str, needs: &'static [&'static str]) -> Row {
        (self.by, self.needs) = (by, needs);
        self
    }
    /// Fused of these; what must stand before.
    pub fn fused(mut self, of: &'static [&'static str], needs: &'static [&'static str]) -> Row {
        (self.of, self.needs) = (of, needs);
        self
    }
    pub fn arms<const N: usize>(mut self, weapons: [Weapon; N]) -> Row {
        self.kind.weapons = weapons.to_vec();
        self
    }
    pub fn can<const N: usize>(mut self, energy: i32, abilities: [Ability; N]) -> Row {
        self.kind.energy = energy;
        self.kind.abilities.extend(abilities);
        self
    }
    pub fn moves(mut self, moves: Moves) -> Row {
        (self.kind.moves, self.kind.flies) = (moves, moves == Moves::Flies);
        if self.kind.flies {
            self.kind.bulk = TOO_BIG;
        }
        self
    }
    pub fn bulk(mut self, places: u8) -> Row {
        self.kind.bulk = places;
        self
    }
    pub fn too_big(self) -> Row {
        self.bulk(TOO_BIG)
    }
    pub fn holds(mut self, places: u8, open_hatches: bool) -> Row {
        (self.kind.holds, self.kind.open_hatches) = (places, open_hatches);
        self
    }
    /// A machine out of which so many climb when it falls.
    pub fn machine(mut self, crewed_by: u8) -> Row {
        (self.kind.machine, self.kind.crewed_by) = (true, crewed_by);
        self
    }
    /// For all other marks.
    pub fn with(mut self, set: impl FnOnce(&mut Kind)) -> Row {
        set(&mut self.kind);
        self
    }
}

/// Damage, reach, pause, windup (the moment of the blow in the clip of the model).
pub fn w(shot: ShotKind, damage: i32, reach: i32, pause: u32, windup: u32) -> Weapon {
    Weapon { shot, damage, reach: len(reach), pause: ticks(pause), windup: ticks(windup), ..Weapon::default() }
}
/// Small additions to a [`Weapon`], so that a table row reads like a sentence.
pub trait More: Sized {
    fn plus(self, body: Body, damage: i32) -> Self;
    /// Against flyers, too.
    fn air(self) -> Self;
    fn only_air(self) -> Self;
    /// Hundredths of a tile a second. Without it, it strikes at once.
    fn fly(self, pace: i32) -> Self;
    fn splash(self, wide: i32) -> Self;
    fn line(self) -> Self;
    fn jumps(self, much: u8) -> Self;
    fn least(self, reach: i32) -> Self;
    /// Tenths of a second.
    fn gives(self, what: Affliction, tenths: u32) -> Self;
    fn when(self, when: When) -> Self;
}
impl More for Weapon {
    fn plus(mut self, body: Body, damage: i32) -> Self {
        self.bonus = Some((body, damage));
        self
    }
    fn air(mut self) -> Self {
        self.air = true;
        self
    }
    fn only_air(mut self) -> Self {
        (self.air, self.ground) = (true, false);
        self
    }
    fn fly(mut self, pace: i32) -> Self {
        self.speed = speed(pace);
        self
    }
    fn splash(mut self, wide: i32) -> Self {
        self.splash = len(wide);
        self
    }
    fn line(mut self) -> Self {
        self.line = true;
        self
    }
    fn jumps(mut self, much: u8) -> Self {
        self.jumps = much;
        self
    }
    fn least(mut self, reach: i32) -> Self {
        self.least = len(reach);
        self
    }
    fn gives(mut self, what: Affliction, tenths: u32) -> Self {
        self.afflicts = Some((what, tenths * HZ / 10));
        self
    }
    fn when(mut self, when: When) -> Self {
        self.when = when;
        if when == When::OnlySet {
            self.clip = Clip::SetAttack;
        }
        self
    }
}
