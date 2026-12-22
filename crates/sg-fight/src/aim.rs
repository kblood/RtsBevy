//! Who can hit whom, with what, from where; and whom to choose.

use sg_contract::*;

/// Blinded ones shoot only so far.
const BLIND: i32 = 2 * ONE;
/// What is less than this from its edge can't be used out of a hatch: no blades.
const HATCH: i32 = ONE;
/// So much farther away somebody seems who is less urgent.
const UNARMED: i32 = 4 * ONE;
const BUILDING: i32 = 14 * ONE;
const USELESS: i32 = 10 * ONE;
const TOO_NEAR: i32 = 6 * ONE;
/// Somebody one has begun with is let go only for somebody clearly better.
const LOYAL: i32 = 3 * ONE / 2;
/// The right weapon for this body.
const SUITS: i32 = 3 * ONE / 2;

/// One weapon that can be used, with the reach it has now.
#[derive(Clone, Copy)]
pub struct Arm<'r> {
    pub nr: usize,
    pub weapon: &'r Weapon,
    pub reach: i32,
    /// False: of somebody inside.
    pub own: bool,
}
impl Arm<'_> {
    pub fn fits(&self, high: bool) -> bool {
        fits(self.weapon, high)
    }
    pub fn spans(&self, gap: i32) -> bool {
        gap <= self.reach && gap >= self.weapon.least
    }
}

pub fn fits(weapon: &Weapon, high: bool) -> bool {
    if high { weapon.air } else { weapon.ground }
}
pub fn high(rules: &Rules, u: &Unit) -> bool {
    rules.kind(u.kind).flies
}
/// Awake, whole and with nothing else to do.
pub fn able(w: &World, u: &Unit) -> bool {
    u.gone.is_none()
        && u.finished()
        && !u.rig.packed
        && u.rig.folding.is_none()
        && u.busy_until <= w.tick
        && u.vit.fusing.is_none()
        && !u.has(Affliction::Stunned, w.tick)
}
/// Itself, or the transport out of whose hatches it shoots. `None`: it can't shoot from in there.
pub fn stand<'w>(w: &'w World, rules: &Rules, u: &'w Unit) -> Option<&'w Unit> {
    match u.inside {
        None => Some(u),
        Some(c) => w
            .units
            .get(c)
            .filter(|c| c.here() && c.player == u.player && rules.kind(c.kind).open_hatches && !c.has(Affliction::Stunned, w.tick)),
    }
}

/// `any`: also what it could only use after setting itself up or packing up.
pub fn arms<'r>(w: &World, rules: &'r Rules, u: &Unit, any: bool) -> Vec<Arm<'r>> {
    let mut all = Vec::new();
    own_arms(w, rules, u, any, true, &mut all);
    if rules.kind(u.kind).open_hatches {
        for id in &u.cargo {
            if let Some(p) = w.units.get(*id)
                && p.gone.is_none()
            {
                own_arms(w, rules, p, any, false, &mut all);
            }
        }
    }
    all
}
fn own_arms<'r>(w: &World, rules: &'r Rules, u: &Unit, any: bool, own: bool, to: &mut Vec<Arm<'r>>) {
    let blind = u.has(Affliction::Blinded, w.tick);
    for (nr, weapon) in rules.kind(u.kind).weapons.iter().enumerate() {
        let now = match weapon.when {
            When::Always => true,
            When::OnlySet => u.set,
            When::NotSet => !u.set,
        };
        let mut reach = rules.reach_of(u, w.player(u.player), weapon);
        if (now || any) && weapon.damage > 0 && !(u.inside.is_some() && reach <= HATCH) {
            if blind {
                reach = reach.min(BLIND);
            }
            to.push(Arm { nr, weapon, reach, own });
        }
    }
}

/// Has `a`, or somebody at its hatches, any weapon against this height, set up or not? No list, as this is asked very often.
pub fn armed(w: &World, rules: &Rules, a: &Unit, high: bool) -> bool {
    let k = rules.kind(a.kind);
    let has = |k: &Kind| k.weapons.iter().any(|x| x.damage > 0 && fits(x, high));
    has(k) || (k.open_hatches && a.cargo.iter().any(|p| w.units.get(*p).is_some_and(|p| has(rules.kind(p.kind)))))
}

/// Has `a` a weapon (now, or once it has set itself up) against `b`, and are they enemies? Says nothing about distance or fog.
/// For orders: does "attack this one" make sense.
pub fn can_hit(w: &World, rules: &Rules, a: UnitId, b: UnitId) -> bool {
    match (w.units.get(a), w.units.get(b)) {
        (Some(a), Some(b)) => b.here() && w.enemies(a.player, b.player) && armed(w, rules, a, high(rules, b)),
        _ => false,
    }
}
/// Could `a` strike `b` from where it stands, as it is now (set up or not, blinded, inside a transport)?
pub fn in_reach(w: &World, rules: &Rules, a: UnitId, b: UnitId) -> bool {
    let (Some(a), Some(b)) = (w.units.get(a), w.units.get(b)) else { return false };
    let Some(from) = stand(w, rules, a) else { return false };
    let gap = gap(rules, from, b);
    b.here() && arms(w, rules, a, false).iter().any(|x| x.fits(high(rules, b)) && x.spans(gap))
}

/// Whom to look for.
#[derive(Clone, Copy)]
pub struct Wish {
    /// From edge to edge.
    pub range: i32,
    /// Only those a weapon reaches from here.
    pub reached: bool,
    /// Not farther than this from there.
    pub leash: Option<(Pos, i32)>,
    pub not: Option<UnitId>,
}

/// The one whom `u` should fight: those who can hurt it before others, then the nearest; the ids shift that a little,
/// so that a crowd spreads over a crowd.
pub fn find(w: &World, rules: &Rules, id: UnitId, u: &Unit, arms: &[Arm], wish: Wish) -> Option<UnitId> {
    let from = stand(w, rules, u)?;
    let mine_high = high(rules, from);
    let (mut best, mut least) = (None, i32::MAX);
    let range = if u.has(Affliction::Blinded, w.tick) { wish.range.min(BLIND) } else { wish.range };
    if arms.is_empty() {
        return None;
    }
    let skip = u.fight.skip.filter(|s| s.1 > w.tick).map(|s| s.0);
    let melee = arms.iter().all(|a| a.reach < ONE);
    for bid in w.around(from.at, from.radius + range) {
        let Some(b) = w.units.get(bid) else { continue };
        if b.player == u.player || !b.here() || !w.enemies(u.player, b.player) || !w.sees(u.player, b) {
            continue;
        }
        if Some(bid) == wish.not || Some(bid) == skip || wish.leash.is_some_and(|(p, far)| b.at.dist(p) > far + b.radius) {
            continue;
        }
        let b_high = high(rules, b);
        if !arms.iter().any(|a| a.fits(b_high)) {
            continue;
        }
        let far = gap(rules, from, b);
        let reached = arms.iter().any(|a| a.fits(b_high) && a.spans(far));
        if far > range || (wish.reached && !reached) {
            continue;
        }
        let k = rules.kind(b.kind);
        let mut score = far;
        if k.worker || !armed(w, rules, b, mine_high) || !b.finished() || b.rig.packed {
            score += if k.size.is_some() { BUILDING } else { UNARMED };
        }
        if !reached {
            score += if arms.iter().any(|a| a.fits(b_high) && far <= a.reach) { TOO_NEAR } else { ONE };
        }
        if b.has(Affliction::Domed, w.tick) && arms.iter().all(|a| a.weapon.shot != ShotKind::Blow) {
            score += USELESS;
        }
        if arms.iter().any(|a| a.fits(b_high) && a.weapon.bonus.is_some_and(|x| x.0 == k.body)) {
            score -= SUITS;
        }
        // The wounded first, by up to half a tile.
        score -= ONE / 2 - ONE / 2 * b.hp.max(0) / rules.most_hp(b).max(1);
        if u.fight.target == Some(bid) {
            score -= LOYAL;
        }
        let shift = ((id.0.wrapping_mul(0x9E37_79B1) ^ bid.0.wrapping_mul(0x85EB_CA6B)).wrapping_mul(0xC2B2_AE35) >> 22) as i32;
        score += if melee { shift / 2 } else { shift * 3 / 2 };
        if score < least {
            (best, least) = (Some(bid), score);
        }
    }
    best
}
