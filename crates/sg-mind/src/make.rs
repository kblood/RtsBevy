//! The army that is made: what the plan wants, weighed by what has been seen, and by what can be paid. For the Vitrine a fused one stands for
//! its parts. The Brine lay so that all is ripe when the sea comes.

use crate::{
    build::{Next, next_for, plan_of},
    eyes::Eyes,
    hand::Hand,
    plans::FEW,
};
use sg_contract::*;

/// A unit is of the dearest sort from this much Glow on.
const GREAT: i32 = 200;

/// Does this building make somebody who fights?
pub fn makes_army(e: &Eyes, building: KindId) -> bool {
    e.rules.made_by(building).any(|k| e.fights(k))
}

/// What the plan wants now, with weights: kinds that could be made if there were salt enough, or fused ones.
pub fn mix(e: &Eyes, mind: &Mind) -> Vec<(KindId, i32)> {
    let plan = plan_of(e, mind);
    let list = if mind.step < plan.turn { plan.early } else { plan.late };
    let fits = |key: &str, weight: i32| {
        let k = e.named(key)?;
        let most = FEW.iter().find(|f| f.0 == key).map_or(i32::MAX, |f| f.1);
        (e.all(k) < most).then(|| (k, (weight * e.fit(k, mind)).max(1)))
    };
    list.iter().filter_map(|(key, weight)| fits(key, *weight)).collect()
}
fn score(have: &[i32], (k, weight): (KindId, i32)) -> i32 {
    weight * 100 / (have.get(usize::from(k.0)).copied().unwrap_or(0) + 1)
}

/// What the parts at hand should become: the most wanted first. Takes the parts out of `have` and puts the fused ones in.
pub fn fuse(e: &Eyes, mix: &[(KindId, i32)], have: &mut [i32], may: impl Fn(KindId) -> bool) -> Vec<KindId> {
    let mut all = Vec::new();
    let parts: Vec<KindId> = mix.iter().filter(|m| !e.rules.kind(m.0).fused_of.is_empty() && may(m.0)).map(|m| m.0).collect();
    while all.len() < 40 {
        let can = |k: KindId, have: &[i32]| {
            let of = &e.rules.kind(k).fused_of;
            of.iter().all(|p| have[usize::from(p.0)] >= of.iter().filter(|q| *q == p).count() as i32)
        };
        let best = mix.iter().filter(|m| parts.contains(&m.0) && can(m.0, have)).max_by_key(|m| (score(have, **m), m.0));
        let Some((k, _)) = best else { break };
        for p in &e.rules.kind(*k).fused_of {
            have[usize::from(p.0)] -= 1;
        }
        have[usize::from(k.0)] += 1;
        all.push(*k);
    }
    all
}

/// Lets every hall with a free place make what is wanted most. The hall there should be more of, when all are busy.
pub fn army(e: &Eyes, mind: &Mind, hand: &mut Hand) -> Option<KindId> {
    let mix = mix(e, mind);
    let mut have = e.counts();
    fuse(e, &mix, &mut have, |_| true);
    let rich = hand.purse.salt > 350;
    let most = match (e.people, e.skill) {
        (People::Brine, Skill::Calm) => 2,
        (People::Brine, Skill::Even) => 5,
        (People::Brine, Skill::Sharp) => 8,
        (_, Skill::Calm) => 1,
        (_, s) => 1 + usize::from(rich) + usize::from(rich && s == Skill::Sharp),
    };
    let great = laid_by(e, hand, &mix, &have);
    let mut busy = true;
    for (id, u) in e.buildings().filter(|(_, u)| u.finished() && !u.rig.packed && u.rig.folding.is_none() && makes_army(e, u.kind)) {
        for _ in u.base.queue.len() + u.brine.eggs.len()..most {
            // A free place for something that can't be paid (no Glow, mostly) is no reason to sit on a heap of salt.
            let Some(kind) = choose(e, hand, &mix, &have, u.kind, great) else { break };
            busy = false;
            pay(e, hand, kind);
            hand.say(vec![id], What::Make { kind, one: true });
            have[usize::from(kind.0)] += i32::from(e.rules.kind(kind).brood.max(1));
            fuse(e, &mix, &mut have, |_| true);
        }
    }
    let root = |k: KindId| e.rules.kind(k).fused_of.first().copied().unwrap_or(k);
    let best = |payable: bool| {
        let fine = mix.iter().filter(|m| !payable || e.rules.kind(root(m.0)).glow <= hand.purse.glow);
        fine.max_by_key(|m| (score(&have, **m), m.0)).map(|m| root(m.0))
    };
    let root = best(busy && rich).or_else(|| best(false))?;
    let hall = e.rules.kind(root).made_by?;
    // A hall for something new, or one more of a kind that has its hands full.
    if e.all(hall) == 0 || (busy && rich) { Some(hall) } else { None }
}
fn pay(e: &Eyes, hand: &mut Hand, kind: KindId) {
    let k = e.rules.kind(kind);
    hand.purse.take(k.salt, k.glow);
    hand.purse.room -= k.room * i32::from(k.brood.max(1));
}
/// The first of the dearest sort (Old Bertha, a Leviathan): with salt in plenty the Glow is laid by for it, or small things drink it up for ever.
fn laid_by(e: &Eyes, hand: &Hand, mix: &[(KindId, i32)], have: &[i32]) -> Option<KindId> {
    if e.skill == Skill::Calm || hand.purse.salt < 400 {
        return None;
    }
    let dear =
        |k: KindId| e.rules.kind(k).glow >= GREAT && have.get(usize::from(k.0)) == Some(&0) && matches!(next_for(e, k, 2), Next::Make(_));
    mix.iter().filter(|m| dear(m.0)).max_by_key(|m| (m.1, m.0)).map(|m| m.0)
}
/// The most wanted that this building makes and that can be paid.
fn choose(e: &Eyes, hand: &mut Hand, mix: &[(KindId, i32)], have: &[i32], at: KindId, great: Option<KindId>) -> Option<KindId> {
    let mut list: Vec<(i32, KindId)> = Vec::new();
    for m in mix {
        let k = e.rules.kind(m.0);
        // Of a fused one, the part that is missing.
        let what = if k.fused_of.is_empty() { Some(m.0) } else { missing(k, have) };
        if let Some(what) = what
            && e.rules.kind(what).made_by == Some(at)
            && matches!(next_for(e, what, 2), Next::Make(_))
        {
            list.push((score(have, *m), what));
        }
    }
    list.sort_by_key(|l| (std::cmp::Reverse(l.0), l.1));
    for (_, what) in list {
        let k = e.rules.kind(what);
        if hand.purse.room < k.room * i32::from(k.brood.max(1)) || !in_time(e, hand, k) {
            continue;
        }
        if k.glow > 0 && great.is_some_and(|g| g != what) {
            continue;
        }
        if hand.purse.can(k.salt, k.glow) {
            return Some(what);
        }
        if hand.purse.glow >= k.glow {
            // Only salt is short, and salt comes quickly: wait for the right one.
            return None;
        }
    }
    plain(e, hand, at)
}
/// Without Glow a heap of salt still makes plain people; an army of those is better than none.
fn plain(e: &Eyes, hand: &Hand, at: KindId) -> Option<KindId> {
    let good = |k: &KindId| {
        let kind = e.rules.kind(*k);
        let fits = hand.purse.room >= kind.room * i32::from(kind.brood.max(1)) && in_time(e, hand, kind);
        kind.glow == 0 && fits && e.fights(*k) && hand.purse.can(kind.salt + 350, 0) && matches!(next_for(e, *k, 2), Next::Make(_))
    };
    e.rules.made_by(at).filter(good).max_by_key(|k| (e.rules.kind(*k).salt, *k))
}
fn missing(k: &Kind, have: &[i32]) -> Option<KindId> {
    let short = |p: &KindId| have[usize::from(p.0)] - k.fused_of.iter().filter(|q| *q == p).count() as i32;
    k.fused_of.iter().copied().min_by_key(short)
}
/// Eggs that would miss the next flood lie there for a whole tide: then salt is better spent on something else.
fn in_time(e: &Eyes, hand: &Hand, k: &Kind) -> bool {
    if e.people != People::Brine || hand.purse.salt > 450 {
        return true;
    }
    let ripe = e.now + k.time;
    let tide = &e.w.tide;
    let ends = if tide.high { tide.turns } else { tide.turns + HIGH_TIDE };
    ripe + HZ < ends || (tide.high && ripe < tide.turns + LOW_TIDE + HIGH_TIDE - HZ)
}

/// One of these, for a goal of the plan; or its price is laid by.
pub fn one(e: &Eyes, hand: &mut Hand, kind: KindId) {
    let k = e.rules.kind(kind);
    let Some(hall) = k.made_by else { return };
    let free = |u: &Unit| u.finished() && !u.rig.packed && u.base.queue.len() < 2 && u.brine.eggs.len() < 6;
    let line = |u: &Unit| u.base.queue.len() + u.brine.eggs.len();
    let Some((id, _)) = e.buildings().filter(|(_, u)| u.kind == hall && free(u)).min_by_key(|(_, u)| line(u)) else { return };
    if hand.purse.room < k.room * i32::from(k.brood.max(1)) || !in_time(e, hand, k) {
        return;
    }
    if hand.purse.can(k.salt, k.glow) {
        hand.say(vec![id], What::Make { kind, one: true });
    }
    pay(e, hand, kind);
}

/// Levels learnt and being learnt.
pub fn learnt(e: &Eyes) -> i32 {
    let done: i32 = e.w.player(e.me).learnt.iter().map(|n| i32::from(*n)).sum();
    let queued = e.buildings().flat_map(|(_, u)| &u.base.queue).filter(|m| matches!(m, Making::Upgrade(_))).count();
    done + queued as i32
}
/// Is there anything left to learn, and somewhere to do it?
pub fn can_study(e: &Eyes) -> bool {
    let me = e.w.player(e.me);
    let left = |(i, u): (usize, &Upgrade)| u.people == e.people && me.level(UpgradeId(i as u16)) < u.levels.max(1) && e.all(u.at) > 0;
    e.rules.upgrades.iter().enumerate().any(left)
}
/// The most useful upgrade that can be begun now.
pub fn study(e: &Eyes, mind: &Mind, hand: &mut Hand) {
    let me = e.w.player(e.me);
    let many = |air: bool| e.fighters().filter(|(_, u)| e.kind(u).flies == air).count() as i32;
    let (ground, air) = (many(false), many(true));
    let mix = mix(e, mind);
    let mut list: Vec<(i32, UpgradeId)> = Vec::new();
    for (i, up) in e.rules.upgrades.iter().enumerate().filter(|(_, up)| up.people == e.people) {
        let id = UpgradeId(i as u16);
        let idle = |u: &Unit| u.kind == up.at && u.finished() && !u.rig.packed && u.base.queue.is_empty();
        if !e.buildings().any(|(_, u)| idle(u))
            || matches!(sg_base::may_learn(e.w, e.rules, e.me, id), Err(Refusal::Needs | Refusal::Queue | Refusal::Target))
        {
            continue;
        }
        let of = |k: KindId| if mix.iter().any(|m| m.0 == k) { 6 + 3 * e.done(k) } else { 3 * e.done(k) };
        let good = match up.gain {
            Gain::Damage { air: a, .. } => 4 + 2 * if a { air } else { ground },
            Gain::Armour { air: a, .. } => 3 + 2 * if a { air } else { ground },
            Gain::Reach { kind, .. } => 2 * of(kind),
            Gain::Speed { kind, .. } => of(kind),
            Gain::Special => 14,
        };
        list.push((good * 10 / (1 + i32::from(me.level(id))), id));
    }
    let Some((_, id)) = list.into_iter().max() else { return };
    let (salt, glow) = sg_base::price_of(e.w, e.rules, e.me, &Making::Upgrade(id));
    if hand.purse.can(salt, glow) {
        hand.purse.take(salt, glow);
        let at = e.rules.upgrades.get(usize::from(id.0)).map(|u| u.at);
        let house = e.buildings().find(|(_, u)| Some(u.kind) == at && u.finished() && !u.rig.packed && u.base.queue.is_empty());
        if let Some((h, _)) = house {
            hand.say(vec![h], What::Learn(id));
        }
    }
}
