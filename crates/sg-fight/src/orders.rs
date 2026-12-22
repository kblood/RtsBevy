//! The orders of this lane, one by one. True: a blow may begin.

use crate::{
    aim::{self, Wish},
    think::{Mind, *},
};
use sg_contract::*;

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

pub fn idle(w: &World, rules: &Rules, id: UnitId, u: &Unit, m: &mut Mind) -> bool {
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

pub fn ordered(w: &World, rules: &Rules, id: UnitId, u: &Unit, order: Order, m: &mut Mind) -> bool {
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
    let give_up = |m: &mut Mind| {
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
    // Bare ground is never done; when something is queued behind it, one blow has to do.
    if !wreck && u.orders.len() > 1 && u.fight.blow.is_none() && u.fight.last_blow + 1 >= w.tick {
        m.next = Next::Done;
        return false;
    }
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
