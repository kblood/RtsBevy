//! What the orders of this lane do: where to go, whom to fight. `drive` says whether a blow may begin now.

use crate::aim::{self, Arm, Wish};
use sg_contract::*;

/// Everybody looks round so often, spread by id.
pub const LOOK: u32 = 6;
/// So near counts as arrived.
const ARRIVE: i32 = ONE / 3;
/// An idle one goes for those who come so near, and follows them so far from its place.
const GUARD: i32 = 6 * ONE;
const LEASH: i32 = 8 * ONE;
/// How far an idle one goes to see who has hit it.
const CURIOUS: i32 = 5 * ONE;
/// Those without weapons wait on an attack while somebody dangerous is so near.
const SHY: i32 = 7 * ONE;
/// A set-up one packs up again after so long without a target.
const PACK_AFTER: u32 = secs(2);
/// Behind a crowd: somebody else will do. Can't get there at all: leaves them alone for a while.
const CROWDED: u32 = 12;
const HOPELESS: u32 = 60;
const LEAVE_ALONE: u32 = secs(6);

const UP_OR_DOWN: Order = Order::Cast(Ability::Set, Target::None);

enum Next {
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
struct Mind {
    target: Option<UnitId>,
    post: Option<Pos>,
    hint: Option<(Pos, u32)>,
    seen_at: Option<(UnitId, Pos)>,
    skip: Option<(UnitId, u32)>,
    busy: u32,
    on_wreck: bool,
    go: Go,
    next: Next,
}
struct Kit<'r> {
    now: Vec<Arm<'r>>,
    /// Also what it could use after setting itself up.
    all: Vec<Arm<'r>>,
}
impl<'r> Kit<'r> {
    fn of(w: &World, rules: &'r Rules, u: &Unit) -> Kit<'r> {
        let now = aim::arms(w, rules, u, false);
        let all = if can_set(rules, u) && !u.set { aim::arms(w, rules, u, true) } else { now.clone() };
        Kit { now, all }
    }
    fn longest(&self) -> i32 {
        self.all.iter().map(|a| a.reach).max().unwrap_or(0)
    }
    fn reaches(&self, high: bool, far: i32) -> bool {
        self.now.iter().any(|a| a.fits(high) && a.spans(far))
    }
}
fn can_set(rules: &Rules, u: &Unit) -> bool {
    rules.kind(u.kind).abilities.contains(&Ability::Set)
}
/// Can only shoot when it is set up.
fn digs(rules: &Rules, u: &Unit) -> bool {
    can_set(rules, u) && rules.kind(u.kind).weapons.iter().all(|x| x.when == When::OnlySet)
}
fn mobile(rules: &Rules, u: &Unit) -> bool {
    let k = rules.kind(u.kind);
    !u.set && if k.size.is_some() { u.rig.packed } else { k.speed > 0 }
}

pub fn cancel(u: &mut Unit, tick: u32) {
    if let Some((nr, _, _)) = u.fight.blow.take()
        && let Some(ready) = u.fight.ready.get_mut(usize::from(nr))
    {
        *ready = tick;
    }
    u.fight.blow_at = None;
}
/// Another lane has it.
fn leave(u: &mut Unit, tick: u32) {
    cancel(u, tick);
    let f = &mut u.fight;
    (f.target, f.post, f.hint, f.on_wreck) = (None, None, None, false);
}

pub fn drive(w: &mut World, rules: &Rules, id: UnitId) -> bool {
    let tick = w.tick;
    let Some(u) = w.units.get_mut(id) else { return false };
    if u.gone.is_some() {
        return false;
    }
    if u.inside.is_some() {
        return ride(w, rules, id);
    }
    if flung(u, tick) {
        return false;
    }
    let ours = match u.order() {
        None => true,
        Some(o) => matches!(
            o,
            Order::Move(_)
                | Order::AttackMove(_)
                | Order::Attack(_)
                | Order::AttackGround(_)
                | Order::Patrol(..)
                | Order::Hold
                | Order::Follow(_)
        ),
    };
    if !ours || !u.finished() || u.rig.folding.is_some() || u.vit.fusing.is_some() {
        leave(u, tick);
        return false;
    }
    if u.busy_until > tick {
        cancel(u, tick);
        u.go = Go::Stay;
        return false;
    }
    // One order may end and the next begin in the same tick: a way over several points has no halts.
    for _ in 0..4 {
        let Some(u) = w.units.get(id) else { return false };
        let mut m = Mind {
            target: u.fight.target,
            post: u.fight.post,
            hint: u.fight.hint,
            seen_at: u.fight.seen_at,
            skip: u.fight.skip,
            busy: u.fight.busy,
            on_wreck: u.fight.on_wreck,
            go: Go::Stay,
            next: Next::Same,
        };
        let fights = match u.order().copied() {
            None => idle(w, rules, id, u, &mut m),
            Some(order) => {
                (m.post, m.hint) = (None, None);
                ordered(w, rules, id, u, order, &mut m)
            }
        };
        let Some(u) = w.units.get_mut(id) else { return false };
        let f = &mut u.fight;
        (f.target, f.post, f.hint, f.seen_at, f.skip, f.busy, f.on_wreck) =
            (m.target, m.post, m.hint, m.seen_at, m.skip, m.busy, m.on_wreck);
        if !fights {
            cancel(u, tick);
        }
        match m.next {
            Next::Same => {
                u.go = if u.fight.blow.is_some() { Go::Stay } else { m.go };
                return fights;
            }
            Next::Done => {
                u.done();
                (u.fight.on_wreck, u.fight.seen_at) = (false, None);
            }
            Next::Turn(order) => {
                if let Some(first) = u.orders.first_mut() {
                    *first = order;
                }
                u.go = Go::Stay;
            }
            Next::First(order) => {
                u.orders.insert(0, order);
                u.go = Go::Stay;
                return false;
            }
            Next::Siege(t) => {
                u.orders.insert(0, Order::Attack(t));
                u.orders.insert(0, UP_OR_DOWN);
                u.go = Go::Stay;
                return false;
            }
        }
    }
    false
}

/// Hooked, shoved or leaping: hands off until it is there, or has not got there in three seconds.
fn flung(u: &mut Unit, tick: u32) -> bool {
    let Go::Flung(to, _) = u.go else {
        u.fight.flung = None;
        return false;
    };
    let since = match u.fight.flung {
        Some((p, since)) if p == to => since,
        _ => tick,
    };
    u.fight.flung = Some((to, since));
    cancel(u, tick);
    let flies = u.at.dist(to) > ONE / 8 && tick - since < secs(3);
    if !flies {
        u.go = Go::Stay;
        u.fight.flung = None;
    }
    flies
}

/// Out of the hatches of a transport: shoots at what it reaches, wherever that drives.
fn ride(w: &mut World, rules: &Rules, id: UnitId) -> bool {
    let Some(u) = w.units.get(id) else { return false };
    let mut target = None;
    if aim::stand(w, rules, u).is_some() {
        let kit = Kit::of(w, rules, u);
        let mut m = Mind {
            target: u.fight.target,
            post: None,
            hint: None,
            seen_at: None,
            skip: None,
            busy: 0,
            on_wreck: false,
            go: Go::Stay,
            next: Next::Same,
        };
        think(w, rules, id, u, &kit, &mut m, Wish { range: kit.longest(), reached: true, leash: None, not: None });
        target = m.target;
    }
    let tick = w.tick;
    let Some(u) = w.units.get_mut(id) else { return false };
    if target.is_none() {
        leave(u, tick);
    }
    u.fight.target = target;
    target.is_some()
}

/// Keeps, drops or finds a target.
fn think(w: &World, rules: &Rules, id: UnitId, u: &Unit, kit: &Kit, m: &mut Mind, wish: Wish) {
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
fn close_in(w: &World, rules: &Rules, u: &Unit, kit: &Kit, m: &mut Mind, chase: bool) -> bool {
    let Some((t, b)) = m.target.and_then(|t| w.units.get(t).map(|b| (t, b))) else { return false };
    m.busy = w.tick;
    let (high, far) = (aim::high(rules, b), gap(rules, u, b));
    if let Some(place) = place_for(rules, u, kit, m, high, far, chase) {
        m.go = Go::Near(t, place);
    }
    true
}
/// How near it still has to come. `None`: stays (or `next` says that it sets itself up first).
fn place_for(rules: &Rules, u: &Unit, kit: &Kit, m: &mut Mind, high: bool, far: i32, chase: bool) -> Option<i32> {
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
    (far > place).then(|| (place - place / 16 - 8).max(0))
}

fn idle(w: &World, rules: &Rules, id: UnitId, u: &Unit, m: &mut Mind) -> bool {
    let k = rules.kind(u.kind);
    if k.worker || (k.weapons.is_empty() && !k.open_hatches) {
        (m.target, m.post, m.hint) = (None, None, None);
        return false;
    }
    let kit = Kit::of(w, rules, u);
    let free = mobile(rules, u) && !k.weapons.is_empty();
    let post = m.post.unwrap_or(u.at);
    let wish = Wish {
        range: if free { GUARD.min(k.sight * ONE).max(kit.longest()) } else { kit.longest() },
        reached: !free,
        leash: free.then_some((post, LEASH + kit.longest())),
        not: None,
    };
    think(w, rules, id, u, &kit, m, wish);
    if m.target.is_some() {
        m.hint = None;
        if free {
            m.post = Some(post);
        }
        return close_in(w, rules, u, &kit, m, free);
    }
    if !free {
        (m.post, m.hint) = (None, None);
        return false;
    }
    if let Some((at, until)) = m.hint {
        m.post = Some(post);
        let to = post.toward(at, CURIOUS);
        if until > w.tick && !arrived(u, to, ONE) {
            m.go = Go::To(to, ONE);
            return false;
        }
        m.hint = None;
    }
    if let Some(p) = m.post {
        if arrived(u, p, ONE / 2) {
            m.post = None;
        } else {
            m.go = Go::To(p, ONE / 2);
        }
    }
    false
}

/// There, or as near as it will get.
fn arrived(u: &Unit, p: Pos, near: i32) -> bool {
    let far = u.at.dist(p);
    let stuck = u.walk.stuck;
    far <= near || (u.go == Go::To(p, near) && (u.walk.there || stuck > 160 || (stuck > 30 && far < 4 * ONE)))
}
/// Those that are set up pack up before they go.
fn go_to(rules: &Rules, u: &Unit, m: &mut Mind, go: Go) {
    if u.set && can_set(rules, u) {
        m.next = Next::First(UP_OR_DOWN);
    } else {
        m.go = go;
    }
}

fn ordered(w: &World, rules: &Rules, id: UnitId, u: &Unit, order: Order, m: &mut Mind) -> bool {
    match order {
        Order::Move(p) => {
            m.target = None;
            if arrived(u, p, ARRIVE) || (!u.set && !mobile(rules, u)) {
                m.next = Next::Done;
            } else {
                go_to(rules, u, m, Go::To(p, ARRIVE));
            }
            false
        }
        Order::AttackMove(p) => sweep(w, rules, id, u, p, Next::Done, m),
        Order::Patrol(from, to) => sweep(w, rules, id, u, to, Next::Turn(Order::Patrol(to, from)), m),
        Order::Attack(t) => attack(w, rules, u, t, m),
        Order::AttackGround(p) => ground(w, rules, u, p, m),
        Order::Hold => {
            let kit = Kit::of(w, rules, u);
            think(w, rules, id, u, &kit, m, Wish { range: kit.longest(), reached: true, leash: None, not: None });
            close_in(w, rules, u, &kit, m, false)
        }
        Order::Follow(t) => {
            let Some(b) = w.units.get(t).filter(|b| t != id && b.here() && w.sees(u.player, b)) else {
                (m.next, m.target) = (Next::Done, None);
                return false;
            };
            // An escort: shoots at what it reaches, as long as the other one is near.
            if gap(rules, u, b) < 5 * ONE {
                let kit = Kit::of(w, rules, u);
                think(w, rules, id, u, &kit, m, Wish { range: kit.longest(), reached: true, leash: None, not: None });
                if m.target.is_some() {
                    return close_in(w, rules, u, &kit, m, false);
                }
            }
            m.target = None;
            go_to(rules, u, m, Go::Near(t, ONE));
            false
        }
        _ => false,
    }
}

/// Goes there and fights whoever comes in sight.
fn sweep(w: &World, rules: &Rules, id: UnitId, u: &Unit, to: Pos, there: Next, m: &mut Mind) -> bool {
    let kit = Kit::of(w, rules, u);
    if kit.all.is_empty() {
        // Without weapons it stays behind those who have some.
        if (w.tick + id.0).is_multiple_of(LOOK) && threat(w, rules, u) {
            m.busy = w.tick + LOOK + 1;
        }
        if m.busy > w.tick {
            return false;
        }
    } else {
        let own = kit.all.iter().any(|a| a.own);
        let sight = rules.kind(u.kind).sight * ONE;
        let still = u.set || !own;
        let range = if still { kit.longest() } else { sight.max(kit.longest()) };
        think(w, rules, id, u, &kit, m, Wish { range, reached: still, leash: None, not: None });
        if let Some(t) = m.target {
            let fights = close_in(w, rules, u, &kit, m, !still);
            if digs(rules, u) && u.set {
                m.next = Next::First(Order::Attack(t));
            } else if matches!(m.next, Next::First(_)) {
                m.next = Next::Siege(t);
            }
            return fights;
        }
        if u.set && w.tick.saturating_sub(m.busy) < PACK_AFTER {
            return false;
        }
    }
    if arrived(u, to, ARRIVE) || (!u.set && !mobile(rules, u)) {
        m.next = there;
    } else {
        go_to(rules, u, m, Go::To(to, ARRIVE));
    }
    false
}
fn threat(w: &World, rules: &Rules, u: &Unit) -> bool {
    let high = aim::high(rules, u);
    w.around(u.at, SHY)
        .into_iter()
        .filter_map(|b| w.units.get(b))
        .any(|b| w.enemies(u.player, b.player) && w.sees(u.player, b) && b.finished() && aim::armed(w, rules, b, high))
}

fn attack(w: &World, rules: &Rules, u: &Unit, t: UnitId, m: &mut Mind) -> bool {
    let kit = Kit::of(w, rules, u);
    let mut give_up = |m: &mut Mind| {
        (m.next, m.target) = (Next::Done, None);
        false
    };
    let Some(b) = w.units.get(t) else { return give_up(m) };
    let high = aim::high(rules, b);
    if !b.here() || !w.enemies(u.player, b.player) || !kit.all.iter().any(|a| a.fits(high)) {
        return give_up(m);
    }
    // It has only stopped for this one on a march: others are nearer now.
    let marches = matches!(u.orders.get(1), Some(Order::AttackMove(_) | Order::Patrol(..)));
    if marches && u.set && digs(rules, u) && !(w.sees(u.player, b) && kit.reaches(high, gap(rules, u, b))) {
        return give_up(m);
    }
    if !w.sees(u.player, b) {
        // Out of sight: to where it was last seen, and no farther.
        m.target = None;
        let known = || w.known.get(usize::from(u.player.0))?.remembered.iter().find(|r| r.unit == t).map(|r| r.at);
        let Some(at) = m.seen_at.filter(|s| s.0 == t).map(|s| s.1).or_else(known) else { return give_up(m) };
        if arrived(u, at, 2 * ONE) || (!u.set && !mobile(rules, u)) {
            return give_up(m);
        }
        go_to(rules, u, m, Go::To(at, 2 * ONE));
        return false;
    }
    m.seen_at = Some((t, b.at));
    m.target = Some(t);
    if u.set && can_set(rules, u) && !kit.reaches(high, gap(rules, u, b)) && aim::arms(w, rules, u, true).iter().any(|a| a.fits(high)) {
        // Too far for one that is dug in.
        if u.fight.blow.is_none() {
            m.next = Next::First(UP_OR_DOWN);
        }
        return false;
    }
    if !mobile(rules, u) && !u.set && !kit.reaches(high, gap(rules, u, b)) {
        return give_up(m);
    }
    close_in(w, rules, u, &kit, m, true)
}

fn ground(w: &World, rules: &Rules, u: &Unit, p: Pos, m: &mut Mind) -> bool {
    m.target = None;
    let kit = Kit::of(w, rules, u);
    let wreck = w.wrecks.iter().any(|(_, x)| x.hp > 0 && x.at.dist(p) < ONE);
    if (m.on_wreck && !wreck) || !kit.all.iter().any(|a| a.own && a.fits(false)) {
        m.next = Next::Done;
        return false;
    }
    m.on_wreck |= wreck;
    let far = (u.at.dist(p) - u.radius).max(0);
    if kit.reaches(false, far) {
        return true;
    }
    if let Some(place) = place_for(rules, u, &kit, m, false, far, true) {
        m.go = Go::To(p, place + u.radius);
    } else if matches!(m.next, Next::Same) && u.set && kit.now.iter().all(|a| far > a.reach) {
        go_to(rules, u, m, Go::Stay);
    } else if matches!(m.next, Next::Same) && !u.set && !mobile(rules, u) {
        m.next = Next::Done;
    }
    false
}
