//! Vitrine: shards become what is wanted most against what was seen, the light goes where it is needed, and mirrors are doors.

use super::*;
use crate::{
    army,
    eyes::{HOME, SCOUT},
    make,
};

/// The light is not moved again before so long: changing costs four seconds.
const STAY: u32 = secs(9);
/// Up to eight go through a Mirror at once.
const PARTY: usize = 8;

pub fn step(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    focus(e, mind, hand);
    mirrors(e, hand);
    fuse(e, mind, hand);
    dome(e, hand);
    single(e, mind, hand);
}

fn focus(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    let me = e.w.player(e.me);
    let now = me.focus_next.map_or(me.focus, |f| f.0);
    if mind.focus_since + STAY > e.now && mind.focus_since > 0 {
        return;
    }
    let front = army::front(e).map(|at| army::balance(e, at)).filter(|b| b.1 > 120);
    let home = e.mains.iter().map(|(_, m)| army::balance(e, m.at)).max_by_key(|b| b.1).filter(|b| b.1 > 120);
    let fled = mind.fled > 0 && mind.fled + secs(8) > e.now;
    let want = match front.or(home) {
        _ if fled => Focus::Ward,
        Some((ours, theirs)) if ours * 10 < theirs * 9 => Focus::Ward,
        Some(_) => Focus::Edge,
        // Just before it strikes there is time for it.
        None if mind.charge => Focus::Edge,
        None => Focus::Kiln,
    };
    // A calm one only knows two of them.
    let want = if e.skill == Skill::Calm && want == Focus::Ward { Focus::Edge } else { want };
    if want != now {
        mind.focus_since = e.now;
        hand.say(Vec::new(), What::Focus(want));
    }
}

fn fuse(e: &Eyes, mind: &Mind, hand: &mut Hand) {
    let quiet = |u: &Unit| !e.foes.iter().any(|f| e.power(f.1) > 0 && near(f.1.at, u.at, 11));
    let mut parts: Vec<Seen> = e
        .fighters()
        .filter(|(id, u)| e.kind(u).fused_of.is_empty() && u.mind.group <= HOME && at_ease(u) && hand.free(*id) && quiet(u))
        .collect();
    if parts.len() < 2 {
        return;
    }
    // Only what stands here counts as a part; what is fused already counts in full.
    let mut have: Vec<i32> = e.rules.ids().map(|k| if e.rules.kind(k).fused_of.is_empty() { 0 } else { e.done(k) }).collect();
    for (_, u) in &parts {
        have[usize::from(u.kind.0)] += 1;
    }
    let mut mix = make::mix(e, mind);
    // Shards the plan has no use for become something all the same: alone they are weak.
    let others: Vec<KindId> = e.rules.ids().filter(|k| !e.rules.kind(*k).fused_of.is_empty() && !mix.iter().any(|m| m.0 == *k)).collect();
    mix.extend(others.into_iter().map(|k| (k, 20)));
    let list = make::fuse(e, &mix, &mut have, |k| sg_vit::unlocked(e.w, e.rules, e.me, k));
    for kind in list.into_iter().take(6) {
        let mut group: Vec<Seen> = Vec::new();
        for p in &e.rules.kind(kind).fused_of {
            let from = group.first().map(|g| g.1.at);
            let of = parts.iter().filter(|s| s.1.kind == *p && !group.iter().any(|g| g.0 == s.0));
            // The nearest together, and not across the whole map.
            let next = match from {
                Some(at) => of.filter(|s| near(s.1.at, at, 16)).min_by_key(|s| s.1.at.dist2(at)),
                None => of.min_by_key(|s| s.0),
            };
            group.extend(next.copied());
        }
        if group.len() < e.rules.kind(kind).fused_of.len() {
            continue;
        }
        parts.retain(|s| !group.iter().any(|g| g.0 == s.0));
        // Nobody else may tell them anything in this thought.
        let ids: Vec<UnitId> = group.iter().map(|g| g.0).collect();
        hand.keep(&ids);
        hand.say(ids, What::Fuse(kind));
    }
}

/// Somebody attacks a base with a Mirror while the army stands at another one.
fn mirrors(e: &Eyes, hand: &mut Hand) {
    if e.skill == Skill::Calm {
        return;
    }
    let all: Vec<Seen> = e.buildings().filter(|(_, u)| e.kind(u).relay && u.finished()).collect();
    if all.len() < 2 {
        return;
    }
    let raid = e.foes.iter().filter(|(_, u)| e.power(u) > 0 && all.iter().any(|m| near(m.1.at, u.at, 12))).max_by_key(|(id, u)| (e.foe_power(u.at, 8), *id));
    let Some((_, foe)) = raid else { return };
    let Some((door, out)) = all.iter().min_by_key(|m| m.1.at.dist2(foe.at)).copied() else { return };
    for (from, m) in all.iter().filter(|m| m.0 != door && m.1.vit.step_ready <= e.now) {
        // Only when the way through the glass is much the shorter one.
        if m.at.dist(foe.at) < out.at.dist(foe.at) + 16 * ONE {
            continue;
        }
        let may = |(id, u): &Seen| {
            u.mind.group <= HOME && !e.kind(u).flies && at_ease(u) && hand.free(*id) && near(u.at, m.at, 10) && u.fight.target.is_none()
        };
        let who: Vec<UnitId> = e.fighters().filter(may).map(|s| s.0).take(PARTY).collect();
        if who.is_empty() {
            continue;
        }
        debug_assert!(*from != door);
        hand.order(who.clone(), Order::Cast(Ability::MirrorStep, Target::Unit(door)));
        hand.then(who, Order::AttackMove(foe.at));
    }
}

/// Bastions.
fn dome(e: &Eyes, hand: &mut Hand) {
    for s in who(e, hand, Ability::Set) {
        let (_, u) = s;
        let foes = e.foe_power(u.at, 9);
        let inside = friends(e, u.at, 3).len();
        if u.set {
            if (foes == 0 || inside < 2) && u.mind.cast + secs(4) < e.now {
                set(hand, s);
            }
        } else if foes > 120 && inside >= 4 && !matches!(u.order(), Some(Order::Move(_))) {
            // One dome is enough for those.
            let other = e.fighters().any(|(id, b)| id != s.0 && b.kind == u.kind && b.set && near(b.at, u.at, 3));
            if !other {
                set(hand, s);
            }
        }
    }
}

fn single(e: &Eyes, mind: &Mind, hand: &mut Hand) {
    let reach = |a: Ability, usual: i32| e.rules.ability(a).map_or(usual * ONE, |r| r.reach);
    for (id, u) in who(e, hand, Ability::Sweep) {
        if let Some((at, n)) = crowd(e, u.at, reach(Ability::Sweep, 7), 3, |_, _| true)
            && n >= 4
        {
            hand.cast(id, Ability::Sweep, Target::Place(at));
        }
    }
    for (id, u) in who(e, hand, Ability::Images) {
        if e.foe_power(u.at, 10) < 150 {
            continue;
        }
        let best = friends(e, u.at, 6).into_iter().filter(|f| f.0 != id).max_by_key(|f| (e.power(f.1), f.0));
        if let Some((f, _)) = best {
            hand.cast(id, Ability::Images, Target::Unit(f));
        }
    }
    for (id, u) in who(e, hand, Ability::Blink) {
        if u.mind.group == SCOUT || e.foes.is_empty() {
            continue;
        }
        let weak = u.hp * 100 < e.rules.most_hp(u) * 35 && hurt_lately(e, u, HZ);
        if weak && e.foe_power(u.at, 5) > 0 {
            let back = u.at.toward(mind.post.unwrap_or(e.home), reach(Ability::Blink, 6));
            hand.cast(id, Ability::Blink, Target::Place(back));
            hand.then(vec![id], Order::Move(mind.post.unwrap_or(e.home)));
            continue;
        }
        // Past the front, to those who shoot from behind it, or to workers.
        let good = |f: &Unit, k: &Kind| {
            let far = f.at.dist(u.at) > 5 * ONE / 2;
            far && k.size.is_none() && !k.flies && k.body == Body::Soft && k.weapons.iter().any(|w| w.reach > 2 * ONE)
        };
        if !matches!(u.order(), Some(Order::Move(_)))
            && let Some((f, foe)) = dearest(e, u, reach(Ability::Blink, 6), 40, good)
            && e.own_power(u.at, 8) * 10 > e.foe_power(foe.at, 6) * 8
        {
            hand.cast(id, Ability::Blink, Target::Place(foe.at));
            hand.then(vec![id], Order::Attack(f));
        }
    }
}
