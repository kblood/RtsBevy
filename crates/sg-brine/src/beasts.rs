//! Which kind is which, and small questions that all files here ask.

use sg_contract::*;

pub struct Beasts {
    pub urchin: KindId,
    pub courser: KindId,
    pub bulwark: KindId,
    pub angler: KindId,
    pub puffer: KindId,
    pub lantern: KindId,
}
impl Beasts {
    pub fn of(rules: &Rules) -> Beasts {
        // Not `named`: tests of others may play with fewer kinds. A kind that isn't there is nobody's.
        let id = |key: &str| rules.kinds.iter().position(|k| k.key == key).map_or(KindId(u16::MAX), |i| KindId(i as u16));
        Beasts {
            urchin: id("urchin"),
            courser: id("courser"),
            bulwark: id("bulwark"),
            angler: id("angler"),
            puffer: id("puffer"),
            lantern: id("lantern"),
        }
    }
}

/// All living ones of a kind on the map.
pub fn all_of(w: &World, kind: KindId) -> Vec<UnitId> {
    w.units.iter().filter(|(_, u)| u.kind == kind && u.here()).map(|r| r.0).collect()
}
/// Can it do anything of its own will?
pub fn free(u: &Unit, now: u32) -> bool {
    u.here() && u.busy_until <= now && !u.has(Affliction::Stunned, now)
}
/// Enemies on the map within `radius` of `at`, edges counted; without buildings and flyers.
pub fn prey(w: &World, rules: &Rules, by: PlayerId, at: Pos, radius: i32) -> Vec<UnitId> {
    let mut found = w.around(at, radius);
    found.retain(|id| {
        w.units.get(*id).is_some_and(|u| {
            let k = rules.kind(u.kind);
            u.here() && w.enemies(by, u.player) && k.size.is_none() && !k.flies
        })
    });
    found
}
/// The direction from one place to another; never 0.
pub fn way(from: Pos, to: Pos) -> Pos {
    if from == to { Pos { x: 0, y: ONE } } else { Pos { x: to.x - from.x, y: to.y - from.y } }
}
/// `far` parts beyond `through`, seen from `from`.
pub fn beyond(from: Pos, through: Pos, far: i32) -> Pos {
    let d = way(from, through);
    let long = i64::from(Pos::default().dist(d)).max(1);
    let part = |v: i32| (i64::from(v) * i64::from(far) / long) as i32;
    Pos { x: through.x + part(d.x), y: through.y + part(d.y) }
}
/// Before armour, with age, upgrades and what the weapon is good against.
pub fn bite(w: &World, rules: &Rules, by: &Unit, weapon: &Weapon, on: &Unit) -> i32 {
    let k = rules.kind(on.kind);
    let damage = rules.damage_of(by, w.player(by.player), weapon) + weapon.bonus.filter(|b| b.0 == k.body).map_or(0, |b| b.1);
    // `fight` softens only its own blows; a closed shell is closed for ours, too.
    if on.set && k.key == "bulwark" { damage / 3 } else { damage }
}
