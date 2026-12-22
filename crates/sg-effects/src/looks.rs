//! What the effects must know of each kind: where its shots leave, its colours, how it strikes and of what it is made.

use crate::basics::hex;
use bevy::math::Vec3;
use sg_contract::{KindId, People, Rules, Unit};
use sg_rules::Sheet;
use sg_shape::Ink;

/// Which of its attacks. The names are those of the clips in the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    A,
    B,
    Set,
    Special,
}
const CLIPS: [&str; 4] = ["attack_a", "attack_b", "set_attack", "special"];

/// The way a blow at arm's length is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strike {
    Slash,
    /// Two blades, one after the other, from both sides.
    Twin,
    Jaws,
    Smash,
    Kick,
    Whip,
    /// The ground heaves all around.
    Swell,
    Shove,
    Shout,
    Chime,
}

#[derive(Clone, Debug)]
pub struct Muzzle {
    pub bone: Option<String>,
    /// From its feet when it is at rest: x to its left, y up, z ahead.
    pub from: Vec3,
    /// Seconds after the beginning of the clip; never empty.
    pub times: Vec<f32>,
    pub ink: Ink,
}
#[derive(Clone, Debug)]
pub struct Look {
    pub key: &'static str,
    pub people: People,
    /// Metres.
    pub tall: f32,
    pub wide: f32,
    pub flies: bool,
    pub building: bool,
    pub machine: bool,
    /// Glass has its own colours; others those of their people.
    pub inks: &'static [Ink],
    pub strike: Strike,
    /// How much larger than when it was young; `tall`, `wide` and the muzzles have it in them already.
    pub grown: f32,
    muzzles: [Option<Muzzle>; 4],
}
/// How large the Brine are at each age; `sg-figures` draws them so.
const AGES: [f32; 3] = [1.0, 1.18, 1.4];

/// All kinds, once for each age.
#[derive(Debug, Default)]
pub struct Looks([Vec<Look>; 3]);

impl Looks {
    pub fn new(rules: &Rules, sheets: &[Option<Sheet>]) -> Looks {
        let young: Vec<Look> = rules.kinds.iter().enumerate().map(|(i, k)| look(k, sheets.get(i).and_then(|s| s.as_ref()))).collect();
        Looks(AGES.map(|by| young.iter().map(|l| l.larger(by)).collect()))
    }
    /// As it is when it is new.
    pub fn of(&self, kind: KindId) -> Option<&Look> {
        self.aged(kind, 0)
    }
    pub fn aged(&self, kind: KindId, age: u8) -> Option<&Look> {
        self.0[usize::from(age.min(2))].get(usize::from(kind.0))
    }
    /// As large as this one is now.
    pub fn of_unit(&self, u: &Unit) -> Option<&Look> {
        self.aged(u.kind, u.age)
    }
}
impl Look {
    /// Only the units of the Brine grow.
    fn larger(&self, by: f32) -> Look {
        let mut l = self.clone();
        if l.people == People::Brine && !l.building {
            l.grown = by;
            l.tall *= by;
            l.wide *= by;
            for m in l.muzzles.iter_mut().flatten() {
                m.from *= by;
            }
        }
        l
    }
    /// How large the flash at its barrel is.
    pub fn blast(&self) -> f32 {
        (0.7 + self.tall / self.grown * 0.18).clamp(0.8, 2.0) * self.grown
    }
    /// Falls back to the first attack, so that every shooter has some muzzle.
    pub fn muzzle(&self, act: Act) -> Option<&Muzzle> {
        self.muzzles[act as usize].as_ref().or(self.muzzles[0].as_ref())
    }
    /// The colour its attack has in the sheet.
    pub fn ink(&self) -> Ink {
        self.muzzles[0].as_ref().map_or(self.inks.first().copied().unwrap_or([1.0; 4]), |m| m.ink)
    }
}

fn look(k: &sg_contract::Kind, sheet: Option<&Sheet>) -> Look {
    let wide = sg_view::metres(k.radius).max(0.3);
    let tall = sheet.map_or(if k.size.is_some() { wide * 2.0 } else { 0.8 + wide }, |s| s.height);
    let muzzles = CLIPS.map(|clip| {
        let a = sheet?.attacks.get(clip)?;
        let ink = u32::from_str_radix(a.color.trim_start_matches('#'), 16).map_or([1.0, 0.8, 0.5, 1.0], hex);
        // Blender's axes: x to its left, -y ahead, z up.
        let from = if a.bone.is_some() { Vec3::new(a.at[0], a.at[2], -a.at[1]) } else { Vec3::new(0.0, tall * 0.55, wide * 0.8) };
        let times = if a.hit_at.is_empty() { vec![0.4] } else { a.hit_at.clone() };
        Some(Muzzle { bone: a.bone.clone(), from, times, ink })
    });
    Look {
        key: k.key,
        people: k.people,
        tall,
        wide,
        flies: k.flies,
        building: k.size.is_some(),
        machine: k.machine,
        inks: inks(k.key, k.people),
        strike: strike(k.key),
        grown: 1.0,
        muzzles,
    }
}

fn strike(key: &str) -> Strike {
    match key {
        "nipper" | "angler" => Strike::Jaws,
        "dozer" | "bulwark" | "mule" => Strike::Smash,
        "courser" | "kettle" => Strike::Kick,
        "inkweaver" => Strike::Whip,
        "leviathan" => Strike::Swell,
        "gloss" => Strike::Shove,
        "bosun" => Strike::Shout,
        "bastion" => Strike::Chime,
        "flint" | "amaranth" => Strike::Twin,
        _ => Strike::Slash,
    }
}

pub const RED: Ink = [1.0, 0.058, 0.04, 1.0];
pub const YELLOW: Ink = [1.0, 0.64, 0.048, 1.0];
pub const BLUE: Ink = [0.05, 0.26, 1.0, 1.0];
pub const ORANGE: Ink = [1.0, 0.25, 0.023, 1.0];
pub const GREEN: Ink = [0.05, 0.75, 0.2, 1.0];
pub const VIOLET: Ink = [0.43, 0.107, 1.0, 1.0];
pub const PORCELAIN: Ink = [0.9, 0.88, 0.82, 1.0];
pub const GILT: Ink = [0.8, 0.47, 0.07, 1.0];
pub const SIX: [Ink; 6] = [RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET];

/// What flies about when it breaks.
fn inks(key: &str, people: People) -> &'static [Ink] {
    const RIG: [Ink; 4] = [[0.87, 0.2, 0.023, 1.0], [0.9, 0.77, 0.52, 1.0], [0.1, 0.13, 0.18, 1.0], [0.32, 0.38, 0.47, 1.0]];
    const BRINE: [Ink; 4] = [[1.0, 0.2, 0.147, 1.0], [0.014, 0.34, 0.32, 1.0], [0.07, 0.028, 0.194, 1.0], [0.87, 0.69, 0.42, 1.0]];
    match (people, key) {
        (People::Rig, _) => &RIG,
        (People::Brine, _) => &BRINE,
        (_, "flint" | "pyre") => &[RED, RED, PORCELAIN],
        (_, "glint" | "sunlance" | "gleaner") => &[YELLOW, YELLOW, PORCELAIN],
        (_, "gloss" | "bastion") => &[BLUE, BLUE, PORCELAIN],
        (_, "flare") => &[ORANGE, RED, YELLOW],
        (_, "viridian") => &[GREEN, YELLOW, BLUE],
        (_, "amaranth") => &[VIOLET, RED, BLUE],
        (_, "facet" | "mirror") => &[PORCELAIN, [0.6, 0.85, 1.0, 1.0]],
        _ => &SIX,
    }
}
