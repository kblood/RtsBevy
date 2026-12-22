//! Fusing in the field: the parts walk to each other, melt, and one new unit stands there.

use crate::{find, ground, pairs};
use sg_contract::*;

/// How long the parts melt. Every hit counts twice in this time.
pub const MELT: u32 = secs(1) + HZ / 2;
/// The gap to the leader at which melting begins; more when the crowd lets nobody through.
const TOGETHER: i32 = ONE * 3 / 4;
const CROWDED: i32 = ONE * 2;
/// Whoever cannot get through for so long gives up.
const LOST: u32 = secs(6);
/// How long one waits for partners who were told the same, and one whose partner has fallen or left.
const WAIT: u32 = secs(10);
const WAIT_AGAIN: u32 = HZ / 2;

/// What these units can be fused into now, with how many times: for the buttons of the HUD and for computer players.
pub fn fusions(w: &World, rules: &Rules, units: &[UnitId]) -> Vec<(KindId, u32)> {
    possible(w, rules, units).into_iter().filter(|p| p.2).map(|(k, n, _)| (k, n)).collect()
}

/// The same, and also what the units would give if the building for it stood (`false`): for greyed buttons.
pub fn possible(w: &World, rules: &Rules, units: &[UnitId]) -> Vec<(KindId, u32, bool)> {
    let Some(player) = units.iter().find_map(|id| w.units.get(*id)).map(|u| u.player) else { return Vec::new() };
    let parts = parts(w, rules, player, units);
    if parts.len() < 2 {
        return Vec::new();
    }
    let much = recipes(rules).map(|k| (k, pairs::times(&rules.kind(k).fused_of, &parts))).filter(|(_, n)| *n > 0);
    much.map(|(k, n)| (k, n, unlocked(w, rules, player, k))).collect()
}

/// Does the building stand that opens this fusion? The Crucible for two colours, the Basilica for all three.
pub fn unlocked(w: &World, rules: &Rules, player: PlayerId, kind: KindId) -> bool {
    let k = rules.kind(kind);
    if !k.needs.is_empty() {
        return w.has_all(player, &k.needs);
    }
    find(rules, if k.fused_of.len() > 2 { "basilica" } else { "crucible" }).is_none_or(|b| w.has(player, b))
}

fn recipes(rules: &Rules) -> impl Iterator<Item = KindId> + '_ {
    rules.ids().filter(|k| rules.kind(*k).fused_of.len() > 1)
}

/// Those of `units` that could be used: on the map, real, and not under way to a fusion already.
fn parts(w: &World, rules: &Rules, player: PlayerId, units: &[UnitId]) -> Vec<pairs::Part> {
    let mut ids = units.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let free = |u: &Unit| u.player == player && u.here() && u.image_until.is_none() && u.vit.fusing.is_none();
    let row = |id: UnitId| w.units.get(id).filter(|u| free(u) && rules.kind(u.kind).size.is_none()).map(|u| (id, u.kind, u.at));
    ids.into_iter().filter_map(row).collect()
}

/// `What::Fuse`: as many as the units give.
pub fn command(w: &mut World, rules: &Rules, c: &Command, kind: KindId) -> Result<(), Refusal> {
    let recipe = match rules.kinds.get(usize::from(kind.0)) {
        Some(k) if k.fused_of.len() > 1 => &k.fused_of,
        _ => return Err(Refusal::Target),
    };
    if !unlocked(w, rules, c.by, kind) {
        return Err(Refusal::Needs);
    }
    let groups = pairs::groups(recipe, &parts(w, rules, c.by, &c.units));
    if groups.is_empty() {
        return Err(Refusal::Target);
    }
    for g in &groups {
        for p in g {
            if let Some(u) = w.units.get_mut(p.0) {
                u.orders = vec![Order::Fuse];
                u.go = Go::Stay;
            }
        }
        plan(w, kind, g);
    }
    Ok(())
}

/// The parts know of each other and of the place where they meet. Their order must be `Fuse` already.
fn plan(w: &mut World, kind: KindId, group: &[pairs::Part]) {
    let ids: Vec<UnitId> = group.iter().map(|p| p.0).collect();
    let places: Vec<Pos> = group.iter().map(|p| p.2).collect();
    let middle = middle(&places);
    // A wall in between: then they come to the first, who stands where one can stand.
    let good = places.iter().any(|p| ground::clear(&w.map, *p, middle, Moves::Foot));
    let meet = if good { middle } else { places[0] };
    for id in &ids {
        if let Some(u) = w.units.get_mut(*id) {
            u.vit.fusing = Some((kind, ids.clone()));
            (u.vit.meet, u.vit.melt, u.vit.wish) = (meet, None, None);
            u.walk.stuck = 0;
        }
    }
}
fn middle(of: &[Pos]) -> Pos {
    let n = of.len().max(1) as i32;
    Pos { x: of.iter().map(|p| p.x).sum::<i32>() / n, y: of.iter().map(|p| p.y).sum::<i32>() / n }
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let of = |u: &Unit| u.gone.is_none() && (u.vit.fusing.is_some() || u.order() == Some(&Order::Fuse));
    let ids: Vec<UnitId> = w.units.iter().filter(|(_, u)| of(u)).map(|r| r.0).collect();
    if ids.is_empty() {
        return;
    }
    // Whoever was told something else is out of it.
    for id in &ids {
        if let Some(u) = w.units.get_mut(*id)
            && u.order() != Some(&Order::Fuse)
        {
            (u.vit.fusing, u.vit.melt) = (None, None);
        }
    }
    let mut lonely = Vec::new();
    for id in ids {
        let Some(u) = w.units.get(id) else { continue };
        match u.vit.fusing.clone() {
            Some((kind, parts)) if whole(w, kind, &parts) => {
                if parts.first() == Some(&id) {
                    lead(w, rules, kind, &parts, out);
                }
            }
            Some((kind, _)) => {
                let until = w.tick + WAIT_AGAIN;
                if let Some(u) = w.units.get_mut(id) {
                    part(u, kind, until);
                    lonely.push(id);
                }
            }
            // The leader may have used it up a moment ago.
            None if u.gone.is_none() && u.order() == Some(&Order::Fuse) => lonely.push(id),
            None => {}
        }
    }
    if !lonely.is_empty() {
        look_for_partners(w, rules, &lonely, out);
    }
}

/// After the fight: nobody goes on fusing with the dead.
pub fn fallen(w: &mut World) {
    let of = |u: &Unit| u.gone.is_none() && u.vit.fusing.is_some();
    let ids: Vec<UnitId> = w.units.iter().filter(|(_, u)| of(u)).map(|r| r.0).collect();
    for id in ids {
        let Some((kind, parts)) = w.units.get(id).and_then(|u| u.vit.fusing.clone()) else { continue };
        if !whole(w, kind, &parts) {
            let until = w.tick + WAIT_AGAIN;
            if let Some(u) = w.units.get_mut(id) {
                part(u, kind, until);
            }
        }
    }
}
/// A partner fell or was called away; perhaps another pair has the same grief.
fn part(u: &mut Unit, kind: KindId, until: u32) {
    (u.vit.fusing, u.vit.melt, u.vit.wish, u.vit.wait) = (None, None, Some(kind), until);
    u.go = Go::Stay;
}

/// Are all still there and of one mind?
fn whole(w: &World, kind: KindId, parts: &[UnitId]) -> bool {
    parts
        .iter()
        .all(|p| w.units.get(*p).is_some_and(|u| u.here() && u.vit.fusing.as_ref().is_some_and(|(k, with)| *k == kind && with == parts)))
}

fn lead(w: &mut World, rules: &Rules, kind: KindId, parts: &[UnitId], out: &mut Vec<Event>) {
    let now = w.tick;
    let Some(first) = w.units.get(parts[0]) else { return };
    let (at, radius, meet, melt, player) = (first.at, first.radius, first.vit.meet, first.vit.melt, first.player);
    let all: Vec<&Unit> = parts.iter().filter_map(|p| w.units.get(*p)).collect();
    let places: Vec<Pos> = all.iter().map(|u| u.at).collect();
    if let Some(until) = melt {
        if now >= until {
            join(w, rules, kind, parts, out);
            return;
        }
        for p in parts {
            if let Some(u) = w.units.get_mut(*p) {
                u.go = Go::Flung(meet, ONE / 24);
                u.busy_until = now + 1;
                u.play(Clip::Special, now);
            }
        }
        return;
    }
    let stuck = all.iter().map(|u| u.walk.stuck).max().unwrap_or(0);
    // `walk` calls it arrived when a crowd stands in the way.
    let halted = all.iter().all(|u| u.walk.there && u.go == Go::To(meet, ONE / 2));
    let gap = all.iter().map(|u| u.at.dist(at) - u.radius - radius).max().unwrap_or(0);
    let middle = middle(&places);
    if gap <= if stuck > HZ || halted { CROWDED } else { TOGETHER } {
        for p in parts {
            if let Some(u) = w.units.get_mut(*p) {
                (u.vit.meet, u.vit.melt) = (middle, Some(now + MELT));
                u.go = Go::Stay;
            }
        }
    } else if stuck > LOST || (halted && now >= first.vit.wait) {
        for p in parts {
            if let Some(u) = w.units.get_mut(*p) {
                u.vit.fusing = None;
                u.done();
            }
        }
        out.push(Event::Refused { player, why: Refusal::Place });
    } else {
        for p in parts {
            if let Some(u) = w.units.get_mut(*p) {
                u.go = Go::To(meet, ONE / 2);
                if !halted {
                    u.vit.wait = now + LOST;
                }
            }
        }
    }
}

/// The parts are used up; the new one has their average health and what they were told to do afterwards.
fn join(w: &mut World, rules: &Rules, kind: KindId, parts: &[UnitId], out: &mut Vec<Event>) {
    let all: Vec<&Unit> = parts.iter().filter_map(|p| w.units.get(*p)).collect();
    let Some(first) = all.first() else { return };
    let (player, face, stands) = (first.player, first.face, first.at);
    let health = all.iter().map(|u| u.hp * 100 / rules.most_hp(u).max(1)).sum::<i32>() / all.len() as i32;
    let orders = all.iter().map(|u| &u.orders[1.min(u.orders.len())..]).find(|o| !o.is_empty()).map(<[Order]>::to_vec);
    let middle = middle(&all.iter().map(|u| u.at).collect::<Vec<_>>());
    let at = if ground::open(&w.map, middle, rules.kind(kind).moves) { middle } else { stands };
    for p in parts {
        if let Some(u) = w.units.get_mut(*p) {
            u.gone = Some(Gone::Used);
            u.orders.clear();
            u.go = Go::Stay;
        }
    }
    w.ask_unit(NewUnit { face, hp: health.clamp(1, 100), orders: orders.unwrap_or_default(), ..NewUnit::of(kind, player, at) });
    out.push(Event::Fused { kind, player, at });
}

/// Those with the order but without a plan: queued behind a march, or left alone by their partner.
fn look_for_partners(w: &mut World, rules: &Rules, lonely: &[UnitId], out: &mut Vec<Event>) {
    let now = w.tick;
    let mut sorts: Vec<(PlayerId, Option<KindId>)> = Vec::new();
    for id in lonely {
        let Some(u) = w.units.get_mut(*id) else { continue };
        let useful = u.image_until.is_none() && recipes(rules).any(|k| rules.kind(k).fused_of.contains(&u.kind));
        if !useful || u.vit.wait == now {
            u.done();
            u.vit.wish = None;
            if !useful {
                out.push(Event::Refused { player: u.player, why: Refusal::Target });
            }
            continue;
        }
        if u.vit.wait < now {
            (u.vit.wait, u.vit.wish) = (now + WAIT, None);
        }
        u.go = Go::Stay;
        if !sorts.contains(&(u.player, u.vit.wish)) {
            sorts.push((u.player, u.vit.wish));
        }
    }
    for (player, wish) in sorts {
        let kinds: Vec<KindId> = recipes(rules).filter(|k| wish.is_none_or(|x| x == *k) && unlocked(w, rules, player, *k)).collect();
        for kind in kinds {
            let same = |id: &UnitId| w.units.get(*id).is_some_and(|u| u.vit.wish == wish && u.order() == Some(&Order::Fuse));
            let ids: Vec<UnitId> = lonely.iter().copied().filter(same).collect();
            if ids.len() < 2 {
                break;
            }
            for g in pairs::groups(&rules.kind(kind).fused_of, &parts(w, rules, player, &ids)) {
                plan(w, kind, &g);
            }
        }
    }
}
