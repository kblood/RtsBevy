//! Stepping from Mirror to Mirror: up to eight who stand before one come out of another.

use crate::{cast, ground};
use sg_contract::*;

/// A Mirror rests so long after somebody has gone in; the one they came out of does not, so there is a way back.
const REST: u32 = secs(20);
const AT_ONCE: usize = 8;
/// From the middle of the Mirror.
const BEFORE_IT: i32 = 3 * ONE;
/// The glass brightens first, so that an enemy sees it coming; and it waits a little for those who are still on their way.
const BRIGHTEN: u32 = HZ;
const PATIENCE: u32 = secs(3);
const ON_THE_WAY: i32 = 10 * ONE;

struct Party {
    from: UnitId,
    to: UnitId,
    here: Vec<UnitId>,
    coming: u32,
    /// The Mirror itself was told to; whoever stands there goes.
    called: bool,
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let wants = |u: &Unit| u.here() && matches!(u.order(), Some(Order::Cast(Ability::MirrorStep, _)));
    let ids: Vec<UnitId> = w.units.iter().filter(|(_, u)| wants(u)).map(|r| r.0).collect();
    let bright: Vec<UnitId> = w.units.iter().filter(|(_, u)| u.vit.charging.is_some()).map(|r| r.0).collect();
    if ids.is_empty() && bright.is_empty() {
        return;
    }
    let mirrors: Vec<UnitId> = w.units.iter().filter(|(_, u)| rules.kind(u.kind).relay && u.here() && u.finished()).map(|r| r.0).collect();
    let mut parties: Vec<Party> = Vec::new();
    for id in ids {
        if let Err(why) = join(w, rules, id, &mirrors, &mut parties) {
            cast::refuse(w, id, why, out);
        }
    }
    let now = w.tick;
    for m in bright {
        if !parties.iter().any(|p| p.from == m && !p.here.is_empty())
            && let Some(u) = w.units.get_mut(m)
        {
            u.vit.charging = None;
        }
    }
    let mut moved = false;
    for p in parties {
        let Some(mirror) = w.units.get_mut(p.from) else { continue };
        if mirror.vit.step_ready > now || p.here.is_empty() {
            continue;
        }
        let since = now - *mirror.vit.charging.get_or_insert(now);
        if since < BRIGHTEN || (p.here.len() < AT_ONCE && p.coming > 0 && since < PATIENCE) {
            continue;
        }
        mirror.vit.charging = None;
        mirror.vit.step_ready = now + REST;
        if p.called {
            mirror.done();
        }
        moved = true;
        go_through(w, rules, &p, out);
    }
    if moved {
        w.sort_grid();
    }
}

/// Puts one into the party of the Mirror that is best for it, or sends it there.
fn join(w: &mut World, rules: &Rules, id: UnitId, mirrors: &[UnitId], parties: &mut Vec<Party>) -> Result<(), Refusal> {
    let now = w.tick;
    let Some(u) = w.units.get(id) else { return Ok(()) };
    let Some(Order::Cast(_, Target::Unit(to))) = u.order().copied() else { return Err(Refusal::Target) };
    let (at, player) = (u.at, u.player);
    let ours = |m: &UnitId| w.units.get(*m).is_some_and(|m| !w.enemies(player, m.player));
    if to == id || !mirrors.contains(&to) || !ours(&to) {
        return Err(Refusal::Target);
    }
    if rules.kind(u.kind).relay {
        if u.vit.step_ready > now {
            return Err(Refusal::Energy);
        }
        let here = standing(w, rules, player, at);
        if here.is_empty() {
            return Err(Refusal::Target);
        }
        parties.push(Party { from: id, to, here, coming: 0, called: true });
        return Ok(());
    }
    if !fits(rules, u) {
        return Err(Refusal::Target);
    }
    // One that rests is as good as one that is so much further away.
    let price = |m: &Unit| m.at.dist(at) + (m.vit.step_ready.saturating_sub(now) as i32) * rules.kind(u.kind).speed;
    let from = mirrors.iter().filter(|m| **m != to && ours(m)).filter_map(|m| w.units.get(*m).map(|x| (price(x), *m))).min();
    let Some(from) = from.map(|f| f.1) else { return Err(Refusal::Needs) };
    let far = w.units.get(from).map_or(i32::MAX, |m| m.at.dist(at));
    let ready = far <= BEFORE_IT && !u.set && u.busy_until <= now;
    let party = match parties.iter().position(|p| p.from == from && p.to == to && !p.called) {
        Some(i) => &mut parties[i],
        None => {
            parties.push(Party { from, to, here: Vec::new(), coming: 0, called: false });
            let last = parties.len() - 1;
            &mut parties[last]
        }
    };
    if ready {
        party.here.push(id);
    } else if far < ON_THE_WAY {
        party.coming += 1;
    }
    if let Some(u) = w.units.get_mut(id) {
        // Not quite at the rim, so that there is room for the next.
        u.go = if far <= BEFORE_IT { Go::Stay } else { Go::Near(from, ONE * 3 / 2) };
    }
    Ok(())
}

fn fits(rules: &Rules, u: &Unit) -> bool {
    let k = rules.kind(u.kind);
    k.people == People::Vit && k.size.is_none() && k.radius < ONE
}
/// Whoever a Mirror takes along when nobody was named: fighters first, workers only when they do nothing; the nearest eight.
fn standing(w: &World, rules: &Rules, player: PlayerId, at: Pos) -> Vec<UnitId> {
    let mut all: Vec<(bool, i64, UnitId)> = Vec::new();
    for id in w.around(at, BEFORE_IT) {
        let Some(u) = w.units.get(id) else { continue };
        let worker = rules.kind(u.kind).worker;
        if u.player == player && u.here() && fits(rules, u) && !u.set && u.vit.fusing.is_none() && !(worker && !u.orders.is_empty()) {
            all.push((worker, u.at.dist2(at), id));
        }
    }
    all.sort_unstable();
    all.into_iter().take(AT_ONCE).map(|a| a.2).collect()
}

fn go_through(w: &mut World, rules: &Rules, p: &Party, out: &mut Vec<Event>) {
    let now = w.tick;
    let Some(door) = w.units.get(p.to).map(|m| m.at) else { return };
    let height = ground::level(&w.map, door);
    let still = |id: &UnitId| w.units.get(*id).map(|u| (u.at, u.radius));
    let mut taken: Vec<(Pos, i32)> = w.around(door, 4 * ONE).iter().filter_map(still).collect();
    for id in p.here.iter().take(AT_ONCE) {
        let Some(u) = w.units.get(*id) else { continue };
        let (from, radius, moves) = (u.at, u.radius, rules.kind(u.kind).moves);
        let place = ground::landing(&w.map, door, moves, radius, ONE, 5 * ONE, &taken)
            .filter(|t| ground::level(&w.map, *t) == height || moves == Moves::Flies)
            .or_else(|| ground::landing(&w.map, door, moves, radius, ONE, 5 * ONE, &[]));
        // Built in on all sides: it stays, and may try again.
        let Some(to) = place else { continue };
        taken.push((to, radius));
        let Some(u) = w.units.get_mut(*id) else { continue };
        (u.at, u.was) = (to, to);
        u.face = Pos { x: to.x - door.x, y: to.y - door.y };
        u.aim = u.face;
        if p.called {
            u.orders.clear();
            u.go = Go::Stay;
        } else {
            u.done();
            // Nobody walks all the way back to the salt it has just left.
            u.orders.retain(|o| !matches!(o, Order::Harvest(_) | Order::Return));
        }
        u.play_again(Clip::Special, now);
        out.push(Event::Stepped { from, to, player: u.player });
    }
}
