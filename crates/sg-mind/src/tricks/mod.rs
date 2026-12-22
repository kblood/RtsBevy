//! What makes each people special, and the abilities of single units. A calm player does it, too, only late.

mod brine;
mod rig;
mod vit;

use crate::{
    eyes::{Eyes, Seen, at_ease, near},
    hand::Hand,
};
use sg_contract::*;

pub fn step(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    match e.people {
        People::Rig => rig::step(e, mind, hand),
        People::Brine => brine::step(e, mind, hand),
        People::Vit => vit::step(e, mind, hand),
    }
}

/// Can it use this now, as far as its player can tell?
fn ready(e: &Eyes, hand: &Hand, (id, u): Seen, a: Ability) -> bool {
    let k = e.kind(u);
    let (energy, rest) = e.rules.ability(a).map_or((0, 0), |r| (r.energy, r.rest));
    let rested = u.rig.rest_until <= e.now && u.brine.rests(a, e.now) == 0 && (k.people != People::Vit || u.vit.step_ready <= e.now);
    k.abilities.contains(&a)
        && u.here()
        && u.finished()
        && u.image_until.is_none()
        && u.energy >= energy * 10
        && rested
        && u.busy_until <= e.now
        && u.mind.cast + rest.max(secs(2)) <= e.now
        && !matches!(u.order(), Some(Order::Cast(..) | Order::Board(_) | Order::Fuse))
        && hand.free(id)
}
/// Those who may be told to use it, now.
fn who<'a>(e: &Eyes<'a>, hand: &Hand, a: Ability) -> Vec<Seen<'a>> {
    e.mine.iter().copied().filter(|s| ready(e, hand, *s, a)).collect()
}
/// Digs in or gets up, and then goes on with what it did.
fn set(hand: &mut Hand, (id, u): Seen) {
    let after = u.orders.first().copied().filter(|o| matches!(o, Order::AttackMove(_) | Order::Move(_)));
    hand.cast(id, Ability::Set, Target::None);
    if let (Some(o), true) = (after, u.set) {
        hand.then(vec![id], o);
    }
}
/// The dearest enemy in reach for whom `good` holds.
fn dearest<'a>(e: &Eyes<'a>, u: &Unit, reach: i32, least: i32, good: impl Fn(&Unit, &Kind) -> bool) -> Option<Seen<'a>> {
    let fine = |f: &&Seen| e.w.gap(e.rules, u, f.1) <= reach && good(f.1, e.kind(f.1)) && e.worth(f.1.kind) >= least;
    e.foes.iter().filter(fine).max_by_key(|f| (e.power(f.1), f.0)).copied()
}
/// The enemy within `reach` who has most others round him, and how many that are.
fn crowd(e: &Eyes, from: Pos, reach: i32, tiles: i32, good: impl Fn(&Unit, &Kind) -> bool) -> Option<(Pos, usize)> {
    let all: Vec<Pos> = e.foes.iter().filter(|f| e.kind(f.1).size.is_none() && good(f.1, e.kind(f.1))).map(|f| f.1.at).collect();
    let round = |p: Pos| all.iter().filter(|q| near(p, **q, tiles)).count();
    all.iter().filter(|p| p.dist(from) <= reach).map(|p| (*p, round(*p))).max_by_key(|x| (x.1, x.0.x, x.0.y))
}
fn hurt_lately(e: &Eyes, u: &Unit, ticks: u32) -> bool {
    u.fight.last_hurt > 0 && u.fight.last_hurt + ticks > e.now
}
/// Its own who are at ease and near there.
fn friends<'a>(e: &Eyes<'a>, at: Pos, tiles: i32) -> Vec<Seen<'a>> {
    e.fighters().filter(|(_, u)| near(u.at, at, tiles)).collect()
}
fn resting(u: &Unit, hand: &Hand, id: UnitId) -> bool {
    at_ease(u) && u.fight.target.is_none() && hand.free(id)
}
