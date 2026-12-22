//! What one of them thinks in a tick: whom to keep or drop, and how near it still has to come.

use crate::aim::{self, Arm, Wish};
use sg_contract::*;

/// Everybody looks round so often, spread by id.
pub const LOOK: u32 = 6;
/// Behind a crowd: somebody else will do. Can't get there at all: leaves them alone for a while.
const CROWDED: u32 = 12;
const HOPELESS: u32 = 60;
const LEAVE_ALONE: u32 = secs(6);
pub const UP_OR_DOWN: Order = Order::Cast(Ability::Set, Target::None);

pub enum Next {
    Same,
    Done,
    /// The current order becomes this one.
    Turn(Order),
    /// This first, then the current one again.
    First(Order),
    /// On the march: down with the legs, then this one, then on.
    Siege(UnitId),
}
/// What one tick of thinking changes.
pub struct Mind {
    pub target: Option<UnitId>,
    pub post: Option<Pos>,
    pub hint: Option<(Pos, u32)>,
    pub seen_at: Option<(UnitId, Pos)>,
    pub skip: Option<(UnitId, u32)>,
    pub busy: u32,
    pub on_wreck: bool,
    pub go: Go,
    pub next: Next,
}
pub struct Kit<'r> {
    pub now: Vec<Arm<'r>>,
    /// Also what it could use after setting itself up.
    pub all: Vec<Arm<'r>>,
}
impl<'r> Kit<'r> {
    pub fn of(w: &World, rules: &'r Rules, u: &Unit) -> Kit<'r> {
        let now = aim::arms(w, rules, u, false);
        let all = if can_set(rules, u) && !u.set { aim::arms(w, rules, u, true) } else { now.clone() };
        Kit { now, all }
    }
    pub fn longest(&self) -> i32 {
        self.all.iter().map(|a| a.reach).max().unwrap_or(0)
    }
    pub fn reaches(&self, high: bool, far: i32) -> bool {
        self.now.iter().any(|a| a.fits(high) && a.spans(far))
    }
}
pub fn can_set(rules: &Rules, u: &Unit) -> bool {
    rules.kind(u.kind).abilities.contains(&Ability::Set)
}
/// Can only shoot when it is set up.
pub fn digs(rules: &Rules, u: &Unit) -> bool {
    can_set(rules, u) && rules.kind(u.kind).weapons.iter().all(|x| x.when == When::OnlySet)
}
pub fn mobile(rules: &Rules, u: &Unit) -> bool {
    let k = rules.kind(u.kind);
    !u.set && if k.size.is_some() { u.rig.packed } else { k.speed > 0 }
}

/// Keeps, drops or finds a target.
pub fn think(w: &World, rules: &Rules, id: UnitId, u: &Unit, kit: &Kit, m: &mut Mind, wish: Wish) {
    let Some(from) = aim::stand(w, rules, u) else { return };
    let good = |t: UnitId| {
        w.units.get(t).is_some_and(|b| {
            let high = aim::high(rules, b);
            b.here()
                && w.enemies(u.player, b.player)
                && w.sees(u.player, b)
                && kit.all.iter().any(|a| a.fits(high))
                && !u.fight.skip.is_some_and(|s| s.0 == t && s.1 > w.tick)
                && (!wish.reached || kit.reaches(high, gap(rules, from, b)))
                // A little slack, or it would let go and turn back at every step.
                && wish.leash.is_none_or(|(p, far)| b.at.dist(p) <= far + b.radius + 2 * ONE)
        })
    };
    let had = m.target.is_some();
    m.target = m.target.filter(|t| good(*t));
    // One that stands dug in on a march must know at once whether there is anybody left, or its lane packs it up.
    let marches = matches!(u.order(), Some(Order::AttackMove(_) | Order::Patrol(..)));
    let due = (w.tick + id.0).is_multiple_of(LOOK) || (marches && u.set && digs(rules, u));
    if !due && !(had && m.target.is_none()) {
        return;
    }
    let mut wish = wish;
    if let Some((t, b)) = m.target.and_then(|t| w.units.get(t).map(|b| (t, b))) {
        let far = gap(rules, from, b);
        if kit.reaches(aim::high(rules, b), far) {
            if aim::armed(w, rules, b, aim::high(rules, from)) && !b.has(Affliction::Domed, w.tick) {
                return;
            }
        } else if u.walk.stuck > HOPELESS && far > 4 * ONE {
            m.skip = Some((t, w.tick + LEAVE_ALONE));
            m.target = None;
            wish.not = Some(t);
        } else if u.walk.stuck > CROWDED {
            wish.not = Some(t);
        }
    }
    m.target = aim::find(w, rules, id, u, &kit.all, wish).or(m.target);
}

/// Goes near enough to the target, or sets itself up. True when there is one.
pub fn close_in(w: &World, rules: &Rules, u: &Unit, kit: &Kit, m: &mut Mind, chase: bool) -> bool {
    let Some((t, b)) = m.target.and_then(|t| w.units.get(t).map(|b| (t, b))) else { return false };
    m.busy = w.tick;
    let (high, far) = (aim::high(rules, b), gap(rules, u, b));
    if let Some(place) = place_for(rules, u, kit, m, high, far, chase) {
        m.go = Go::Near(t, place);
    }
    true
}
/// How near it still has to come. `None`: stays (or `next` says that it sets itself up first).
pub fn place_for(rules: &Rules, u: &Unit, kit: &Kit, m: &mut Mind, high: bool, far: i32, chase: bool) -> Option<i32> {
    let siege = !kit.now.iter().any(|a| a.fits(high));
    // On the way to somebody it goes a little nearer than need be, or one step of theirs makes all the digging useless.
    let spare = if chase && far > 4 * ONE { ONE / 2 } else { 0 };
    if siege && can_set(rules, u) && !u.set && kit.all.iter().any(|a| a.own && a.fits(high) && a.spans(far + spare)) {
        m.next = Next::First(UP_OR_DOWN);
        return None;
    }
    if !chase || !mobile(rules, u) {
        return None;
    }
    let of = if siege { &kit.all } else { &kit.now };
    // With several weapons it goes on until enough of them reach; the longer ones strike on the way.
    let mut fit: Vec<(i32, i32)> =
        of.iter().filter(|a| a.fits(high)).map(|a| (a.reach, a.weapon.damage * 100 / a.weapon.pause.max(1) as i32)).collect();
    fit.sort_unstable_by(|a, b| b.cmp(a));
    let mut place = fit.first()?.0;
    let (mut good, mut all) = (0, 0);
    for (reach, strength) in fit {
        all += strength;
        if reach == place || 2 * all >= 3 * good {
            (place, good) = (reach, all);
        }
    }
    if siege {
        place -= spare;
    }
    (far > place).then(|| (place - place / 16 - 8).max(0))
}
