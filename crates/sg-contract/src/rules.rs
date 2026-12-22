//! The shape of the numbers. `sg-rules` fills them in; nobody else writes down a number of a unit.

use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum People {
    #[default]
    Rig,
    Brine,
    Vit,
}
impl People {
    pub const ALL: [People; 3] = [People::Rig, People::Brine, People::Vit];
}

/// Index into [`Rules::kinds`]: units and buildings. Equal to the row of `docs/ROSTER.md`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct KindId(pub u16);
/// Index into [`Rules::upgrades`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct UpgradeId(pub u16);

/// What a unit can cross. Buildings and salt stop all but flyers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Moves {
    #[default]
    Foot,
    /// Also deep water, and at high tide a fifth faster in basins.
    Swims,
    /// Also up and down cliffs, at half speed.
    Climbs,
    Flies,
}

/// What something is made of. Weapons say what they are good against.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Body {
    /// People, small animals, thin glass.
    #[default]
    Soft,
    /// Shells, thick glass, light machines.
    Hard,
    /// The largest.
    Huge,
    Building,
}

/// English, Danish.
pub type Words = [&'static str; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShotKind {
    /// Hits at once: blades, claws, rams.
    Blow,
    Nail,
    Harpoon,
    Flame,
    /// Heavy, in an arc, bursts.
    Pile,
    Flak,
    Bomb,
    Bubble,
    Spines,
    Lightning,
    Pearl,
    Poison,
    Sting,
    /// Light: at once, drawn as a line.
    Ray,
    Beam,
    Fire,
    Shard,
}

/// When a weapon may be used by those who can `set`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum When {
    #[default]
    Always,
    OnlySet,
    NotSet,
}

#[derive(Clone, Debug)]
pub struct Weapon {
    pub shot: ShotKind,
    pub damage: i32,
    /// More against one sort of body.
    pub bonus: Option<(Body, i32)>,
    /// From edge to edge, in parts ([`ONE`] is a tile of 2 m).
    pub reach: i32,
    pub least: i32,
    /// Ticks from one attack to the next, and from its start until it strikes or leaves the barrel.
    pub pause: u32,
    pub windup: u32,
    /// Parts a tick; 0 hits at once.
    pub speed: i32,
    /// Everybody within this distance of where it lands takes half; 0 is only the target.
    pub splash: i32,
    /// Goes through everybody in a line of `reach`.
    pub line: bool,
    /// Leaps on to so many more.
    pub jumps: u8,
    pub ground: bool,
    pub air: bool,
    pub when: When,
    pub afflicts: Option<(Affliction, u32)>,
    /// `attack_a` or `attack_b`.
    pub clip: Clip,
}
impl Default for Weapon {
    fn default() -> Self {
        Weapon {
            shot: ShotKind::Blow,
            damage: 1,
            bonus: None,
            reach: ONE / 8,
            least: 0,
            pause: HZ,
            windup: 5,
            speed: 0,
            splash: 0,
            line: false,
            jumps: 0,
            ground: true,
            air: false,
            when: When::Always,
            afflicts: None,
            clip: Clip::AttackA,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Affliction {
    /// Half speed.
    Slowed,
    /// Can't walk.
    Held,
    /// Can't walk, turn or shoot.
    Stunned,
    Burning,
    Poisoned,
    /// Sees and shoots only 2 tiles far.
    Blinded,
    /// Twice as fast in everything, and loses 2 health a second.
    Overtime,
    /// Takes no damage from shots while inside a dome.
    Domed,
    /// Seen by everybody, hidden or not.
    Revealed,
    /// Mended; 5 health a second.
    Mending,
}

/// What a unit can do besides walking and shooting. The lane that carries it out is in brackets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Ability {
    /// Sets itself up or packs itself up: Piledriver, Bulwark, Angler, Bastion. No target. [the people's own lane]
    Set,
    // rig
    /// Hoist: drags one enemy to itself. Unit.
    Hook,
    /// Bosun: Overtime for all friends within 3 tiles, 10 s. No target.
    Overtime,
    /// Bosun: shows an area for 12 s, hidden ones too. Place.
    Flare,
    /// Buildings of the Rigfolk: folds up so that it can drive; and unfolds at the place it is given. No target; `Order::Build` on itself unfolds.
    Pack,
    // brine
    /// Inkweaver: cloud of 3 tiles for 10 s in which enemies are blinded. Place.
    Ink,
    /// Inkweaver: holds one enemy for 5 s. Unit.
    Grab,
    /// Puffer: leaves a poison cloud where it is. No target.
    Puff,
    /// Leviathan: swallows one that is not huge; it is digested in 15 s, or comes out alive if the Leviathan falls. Unit.
    Swallow,
    /// Moon Altar: high tide now. No target.
    CallTide,
    // vit
    /// Amaranth: steps up to 6 tiles through space. Place.
    Blink,
    /// Any Vitrine at a Mirror: comes out of another Mirror. `Order::Cast` with the unit id of the other Mirror.
    MirrorStep,
    /// Kaleido: two false images of one unit, 20 s, take double and do no damage. Unit.
    Images,
    /// Aurora: a beam that sweeps an arc of 90 degrees. Place.
    Sweep,
}

/// What an ability costs and how it aims; one row for each [`Ability`].
#[derive(Clone, Debug)]
pub struct AbilityRule {
    pub ability: Ability,
    pub name: Words,
    pub about: Words,
    pub hotkey: char,
    pub energy: i32,
    /// Ticks before it can be used again.
    pub rest: u32,
    pub reach: i32,
    pub aim: Aim,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    None,
    Place,
    Unit,
}

#[derive(Clone, Debug, Default)]
pub struct Kind {
    /// Name of the files and key everywhere: "mule".
    pub key: &'static str,
    pub people: People,
    pub name: Words,
    /// One or two short sentences for the tooltip.
    pub about: Words,
    pub hotkey: char,
    pub body: Body,
    pub hp: i32,
    /// Of the Vitrine: comes back by itself.
    pub shield: i32,
    pub armour: i32,
    pub salt: i32,
    pub glow: i32,
    /// How much of the army supply it takes, and gives.
    pub room: i32,
    pub gives_room: i32,
    /// Ticks to make it.
    pub time: u32,
    /// How many come for one price (Nipper: 2).
    pub brood: u8,
    /// In parts. Buildings: half their shorter side.
    pub radius: i32,
    /// Tiles, for buildings only.
    pub size: Option<(u8, u8)>,
    /// Parts a tick; see [`speed`].
    pub speed: i32,
    /// In tiles.
    pub sight: i32,
    /// How it gets about. `flies` says the same as `Moves::Flies`.
    pub moves: Moves,
    pub flies: bool,
    pub worker: bool,
    /// Can start wrecks.
    pub crew: bool,
    /// So many `rivet`s climb out when it falls.
    pub crewed_by: u8,
    /// A machine: leaves a wreck, torchers can mend it.
    pub machine: bool,
    pub sees_hidden: bool,
    /// Can be hidden: Amaranth always until 2 s after a blow; Lookout when it has stood still for 3 s; Angler when `set`.
    pub hides: bool,
    /// Places it takes in a transport, and has for others.
    pub bulk: u8,
    pub holds: u8,
    /// Those inside may shoot out.
    pub open_hatches: bool,
    pub weapons: Vec<Weapon>,
    pub abilities: Vec<Ability>,
    /// Energy for abilities at most; comes back at 0.7 a second.
    pub energy: i32,
    /// Building that makes it, or [`KindId`] of the worker that builds it.
    pub made_by: Option<KindId>,
    /// Must stand finished somewhere.
    pub needs: Vec<KindId>,
    /// Fused from these (Vitrine). Those with a recipe aren't made in buildings.
    pub fused_of: Vec<KindId>,
    /// Goes on a vent (pump, bloom, still) or beside salt (reef).
    pub on_vent: bool,
    /// A main building: goods are brought here.
    pub main: bool,
    /// Goods may also be sent home here (Mirror).
    pub relay: bool,
    /// Tiles of wet ground round it at low tide; twice as much at high tide.
    pub wets: i32,
    /// Must stand on wet ground.
    pub needs_wet: bool,
}

/// What an upgrade changes. Applied by [`Rules::damage_of`] and its neighbours, or asked for by its lane with `Player::knows`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gain {
    /// Per level: damage in percent, armour points, for one people's units on the ground / in the air.
    Damage { air: bool, percent: i32 },
    Armour { air: bool, points: i32 },
    Reach { kind: KindId, parts: i32 },
    Speed { kind: KindId, percent: i32 },
    /// Something the lane knows by key.
    Special,
}
#[derive(Clone, Debug)]
pub struct Upgrade {
    pub key: &'static str,
    pub people: People,
    pub name: Words,
    pub about: Words,
    pub hotkey: char,
    /// Building that studies it.
    pub at: KindId,
    pub needs: Vec<KindId>,
    /// For the first level; each further level costs half as much again.
    pub salt: i32,
    pub glow: i32,
    pub time: u32,
    pub levels: u8,
    pub gain: Gain,
}

#[derive(Clone, Debug, Default)]
pub struct Rules {
    pub kinds: Vec<Kind>,
    pub upgrades: Vec<Upgrade>,
    pub abilities: Vec<AbilityRule>,
}
impl Rules {
    pub fn kind(&self, id: KindId) -> &Kind {
        &self.kinds[usize::from(id.0)]
    }
    /// Only for keys that are in the roster; panics on others, so a typing error is found in the first test.
    pub fn named(&self, key: &str) -> KindId {
        match self.kinds.iter().position(|k| k.key == key) {
            Some(i) => KindId(i as u16),
            None => panic!("no kind {key}"),
        }
    }
    pub fn upgrade(&self, key: &str) -> Option<UpgradeId> {
        self.upgrades.iter().position(|u| u.key == key).map(|i| UpgradeId(i as u16))
    }
    pub fn ability(&self, a: Ability) -> Option<&AbilityRule> {
        self.abilities.iter().find(|r| r.ability == a)
    }
    pub fn ids(&self) -> impl Iterator<Item = KindId> + use<> {
        (0..self.kinds.len() as u16).map(KindId)
    }
    /// What this building can make, in the order of the roster.
    pub fn made_by(&self, building: KindId) -> impl Iterator<Item = KindId> + '_ {
        self.ids().filter(move |k| self.kind(*k).made_by == Some(building))
    }
    pub fn main_of(&self, p: People) -> KindId {
        self.ids().find(|k| self.kind(*k).people == p && self.kind(*k).main).unwrap_or_default()
    }
    pub fn worker_of(&self, p: People) -> KindId {
        self.ids().find(|k| self.kind(*k).people == p && self.kind(*k).worker).unwrap_or_default()
    }
    /// Health at this age: Young 0, Grown 1 (+35 %), Elder 2 (+80 %).
    pub fn most_hp(&self, u: &Unit) -> i32 {
        let hp = self.kind(u.kind).hp;
        hp + hp * [0, 35, 80][usize::from(u.age.min(2))] / 100
    }
    /// Damage of one hit before armour, with age and upgrades. Vitrine with focus on the Edge: a quarter more.
    pub fn damage_of(&self, u: &Unit, by: &Player, weapon: &Weapon) -> i32 {
        let k = self.kind(u.kind);
        let mut percent = 100 + [0, 20, 45][usize::from(u.age.min(2))];
        for (i, up) in self.upgrades.iter().enumerate() {
            if let Gain::Damage { air, percent: more } = up.gain
                && up.people == k.people
                && air == k.flies
            {
                percent += more * i32::from(by.level(UpgradeId(i as u16)));
            }
        }
        if k.people == People::Vit && by.focus == Focus::Edge {
            percent += 25;
        }
        weapon.damage * percent / 100
    }
    pub fn armour_of(&self, u: &Unit, of: &Player) -> i32 {
        let k = self.kind(u.kind);
        let more = self.upgrades.iter().enumerate().map(|(i, up)| match up.gain {
            Gain::Armour { air, points } if up.people == k.people && air == k.flies && k.size.is_none() => {
                points * i32::from(of.level(UpgradeId(i as u16)))
            }
            _ => 0,
        });
        k.armour + more.sum::<i32>()
    }
    pub fn reach_of(&self, u: &Unit, by: &Player, weapon: &Weapon) -> i32 {
        let more = self.upgrades.iter().enumerate().map(|(i, up)| match up.gain {
            Gain::Reach { kind, parts } if kind == u.kind => parts * i32::from(by.level(UpgradeId(i as u16))),
            _ => 0,
        });
        weapon.reach + more.sum::<i32>()
    }
}
