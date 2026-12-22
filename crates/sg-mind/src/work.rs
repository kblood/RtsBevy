//! Workers: `harvest` finds salt for those who are idle at a base; here is what somebody must decide: glow, moving to another base, sites
//! without hands, running away, scouting ends, and taking up arms when there is nobody else.

use crate::{
    build::pump_of,
    eyes::{Eyes, SCOUT, Seen, near},
    hand::Hand,
    land::NEAR_MAIN,
};
use sg_contract::*;

/// Told something by hand, a worker is left alone for so long.
const REST: u32 = secs(6);

pub fn step(e: &Eyes, _mind: &mut Mind, hand: &mut Hand) {
    defend(e, hand);
    flee(e, hand);
    sites(e, hand);
    glow(e, hand);
    idle(e, hand);
    if e.people != People::Brine {
        move_over(e, hand);
    }
    if e.people == People::Rig {
        scrap(e, hand);
    }
}

pub fn works_at(u: &Unit) -> Option<FieldId> {
    match u.order() {
        Some(Order::Harvest(f)) => Some(*f),
        Some(Order::Return) => u.harvest.field,
        _ => None,
    }
}
/// A Reef has no order: it sits there until the crystal is empty.
pub fn sits_at(e: &Eyes, u: &Unit) -> Option<FieldId> {
    if e.is(u, "reef") { u.harvest.field.or(works_at(u)) } else { None }
}
fn at_field(e: &Eyes, f: FieldId) -> usize {
    e.mine.iter().filter(|(_, u)| works_at(u) == Some(f) || sits_at(e, u) == Some(f)).count()
}
fn on_salt(e: &Eyes, u: &Unit) -> bool {
    works_at(u).and_then(|f| e.w.fields.get(f)).is_some_and(|f| f.good == Good::Salt)
}
/// The salt with the fewest workers near a base.
fn free_salt(e: &Eyes, base: Pos, from: Pos, most: usize) -> Option<FieldId> {
    let salt = e.fields().filter(|(_, f)| f.good == Good::Salt && near(f.middle(), base, NEAR_MAIN));
    let all = salt.map(|(id, f)| (at_field(e, id), f.middle().dist(from), id)).filter(|x| x.0 < most);
    all.min().map(|x| x.2)
}

/// Mules at the pumps; one Gleaner at each still makes it give twice as much.
fn glow(e: &Eyes, hand: &mut Hand) {
    let want = match e.people {
        People::Rig => 3,
        People::Brine => return,
        People::Vit => 1,
    };
    let Some(kind) = pump_of(e) else { return };
    let me = e.w.player(e.me);
    let hands = e.workers().count();
    let full = me.glow > 600 && me.salt < 300;
    let want = if full || hands < 6 { 0 } else { want.min(hands / 5) };
    for (pump, u) in e.buildings().filter(|(_, u)| u.kind == kind && u.finished() && !u.rig.packed) {
        let Some((field, _)) = e.w.fields.iter().find(|(_, f)| f.used_by == Some(pump) && f.left > 0) else { continue };
        let there = at_field(e, field);
        if there < want {
            let may = |s: &Seen| s.1.here() && s.1.mind.group != SCOUT && hand.free(s.0) && (s.1.order().is_none() || on_salt(e, s.1));
            // Empty hands first, or a box of salt walks along.
            let who = e.workers().filter(may).filter(|(_, w)| near(w.at, u.at, 22)).min_by_key(|(_, w)| w.at.dist(u.at) + w.harvest.load * ONE);
            if let Some((id, _)) = who {
                hand.one(id, Order::Harvest(field));
            }
        } else if there > want + 1 || (full && there > 0) {
            let base = e.mains.iter().map(|m| m.1.at).min_by_key(|m| m.dist2(u.at)).unwrap_or(e.home);
            let Some(salt) = free_salt(e, base, u.at, 3) else { continue };
            if let Some((id, _)) = e.workers().find(|(id, w)| works_at(w) == Some(field) && w.here() && w.harvest.load == 0 && hand.free(*id)) {
                hand.one(id, Order::Harvest(salt));
            }
        }
    }
}

/// Those who stand about: `harvest` leaves everybody alone who was sent somewhere by hand.
fn idle(e: &Eyes, hand: &mut Hand) {
    let mut free: Vec<Seen> = e
        .workers()
        .filter(|(id, u)| u.here() && u.order().is_none() && u.mind.group != SCOUT && hand.free(*id) && u.born + HZ < e.now)
        .collect();
    if e.people == People::Brine {
        // Somebody must be left to build; more of them when there is much to build.
        let keep = if e.w.player(e.me).salt > 350 { 2 } else { 1 };
        free.truncate(free.len().saturating_sub(keep));
    }
    let most = if e.people == People::Rig { 3 } else { 2 };
    for (id, u) in free.into_iter().take(6) {
        let mut mains: Vec<Pos> = e.mains.iter().map(|m| m.1.at).collect();
        mains.sort_by_key(|m| m.dist2(u.at));
        if let Some(f) = mains.into_iter().find_map(|m| free_salt(e, m, u.at, most)) {
            hand.one(id, Order::Harvest(f));
        }
    }
}

/// From a full base to one with free salt, two at a time.
fn move_over(e: &Eyes, hand: &mut Hand) {
    let need = sg_harvest::need(e.w, e.rules, e.me);
    let Some(full) = need.iter().min_by_key(|n| n.more()) else { return };
    let Some(open) = need.iter().max_by_key(|n| n.more()) else { return };
    if full.more() >= 0 || open.more() < 2 || e.foe_power(open.at, 12) > 0 {
        return;
    }
    let from: Vec<UnitId> = e
        .workers()
        .filter(|(id, u)| u.here() && u.harvest.load == 0 && on_salt(e, u) && near(u.at, full.at, NEAR_MAIN + 2) && hand.free(*id))
        .map(|s| s.0)
        .take(2)
        .collect();
    if let Some(f) = free_salt(e, open.at, open.at, 2) {
        hand.order(from, Order::Harvest(f));
    }
}

/// Rigfolk: a site grows only while a Mule is at it.
fn sites(e: &Eyes, hand: &mut Hand) {
    if e.people != People::Rig {
        return;
    }
    for (site, s) in e.buildings().filter(|(_, u)| !u.finished()) {
        let size = e.kind(s).size.unwrap_or((1, 1));
        let here = tile_of_middle(s.at, size);
        let at_it = |u: &Unit| matches!(u.order(), Some(Order::Help(x)) if *x == site) || matches!(u.order(), Some(Order::Build(_, t)) if *t == here);
        let hands = e.workers().filter(|(_, u)| at_it(u)).count();
        // Two at the large ones, when the salt can do without.
        let want = if size.0 >= 3 && e.skill == Skill::Sharp && e.workers().count() > 14 { 2 } else { 1 };
        if hands >= want || (hands == 0 && e.foe_power(s.at, 7) > 0) {
            continue;
        }
        let free = e.workers().filter(|(id, u)| u.here() && hand.free(*id) && u.mind.group != SCOUT && (u.order().is_none() || on_salt(e, u)));
        if let Some((id, _)) = free.min_by_key(|(_, u)| u.at.dist2(s.at)) {
            hand.one(id, Order::Help(site));
        }
    }
}

/// Away from raiders, to another base or behind the main building. A calm one doesn't notice.
fn flee(e: &Eyes, hand: &mut Hand) {
    if e.skill == Skill::Calm || e.foes.is_empty() {
        return;
    }
    for (id, u) in e.workers() {
        let hurt = u.fight.last_hurt > 0 && u.fight.last_hurt + HZ * 3 / 2 > e.now;
        if !hurt || !u.here() || u.mind.cast + REST > e.now || !hand.free(id) || u.mind.group == SCOUT {
            continue;
        }
        if e.foe_power(u.at, 7) <= e.own_power(u.at, 7) {
            continue;
        }
        let Some((_, foe)) = e.foes.iter().filter(|f| e.power(f.1) > 0).min_by_key(|f| f.1.at.dist2(u.at)) else { continue };
        let safe = e.mains.iter().map(|m| m.1.at).filter(|m| !near(*m, foe.at, 14)).min_by_key(|m| m.dist2(u.at));
        // Nowhere to go: to the side away from them.
        let away = Pos { x: u.at.x * 2 - foe.at.x, y: u.at.y * 2 - foe.at.y };
        hand.note(id);
        hand.one(id, Order::Move(safe.unwrap_or_else(|| u.at.toward(away, 6 * ONE))));
    }
}

/// Workers take up arms against a small raid when no army is there, and lay them down again.
fn defend(e: &Eyes, hand: &mut Hand) {
    let armed = !e.rules.kind(e.worker()).weapons.is_empty();
    if !armed {
        return;
    }
    let raid: Vec<Seen> = e
        .foes
        .iter()
        .filter(|(_, u)| e.kind(u).size.is_none() && !e.kind(u).flies && e.mains.iter().any(|m| near(m.1.at, u.at, 9)))
        .copied()
        .collect();
    let power: i32 = raid.iter().map(|(_, u)| e.power(u).max(25)).sum();
    let fights = |u: &Unit| matches!(u.order(), Some(Order::Attack(_) | Order::AttackMove(_)));
    let called: Vec<Seen> = e.workers().filter(|(_, u)| fights(u) && u.mind.group != SCOUT).collect();
    let Some((_, first)) = raid.first() else {
        for (id, u) in called {
            if let Some(f) = e.mains.first().and_then(|m| free_salt(e, m.1.at, u.at, 3)) {
                hand.one(id, Order::Harvest(f));
            }
        }
        return;
    };
    let help = e.own_power(first.at, 10);
    if power > 320 || help > power || e.skill == Skill::Calm {
        return;
    }
    // Two workers for the price of each foot soldier, but never all.
    let want = ((power - help) / 25 + 2).min(e.workers().count() as i32 / 2) as usize;
    let mut near_by: Vec<Seen> = e.workers().filter(|(id, u)| u.here() && on_salt(e, u) && hand.free(*id) && near(u.at, first.at, 10)).collect();
    near_by.sort_by_key(|(_, u)| u.at.dist2(first.at));
    let go: Vec<UnitId> = near_by.into_iter().take(want.saturating_sub(called.len())).map(|s| s.0).collect();
    hand.order(go, Order::AttackMove(first.at));
}

/// Salt from wrecks near a base: two Mules for each, when nobody shoots there.
fn scrap(e: &Eyes, hand: &mut Hand) {
    let near_base = |at: Pos| e.mains.iter().any(|m| near(m.1.at, at, 15));
    let mut sent = 0;
    for (id, x) in e.w.wrecks.iter().filter(|(_, x)| x.salt >= 10 && e.sees(x.at.tile()) && near_base(x.at)) {
        let going = |o: Option<&Order>| matches!(o, Some(Order::Scrap(w) | Order::Man(w)) if *w == id);
        // Fresh ones may be started again: the crew has first choice.
        if sent >= 4 || x.by.is_some() || x.since + secs(8) > e.now || e.foe_power(x.at, 9) > 0 {
            continue;
        }
        let there = e.mine.iter().filter(|(_, u)| going(u.order())).count();
        let free = |s: &Seen| s.1.here() && on_salt(e, s.1) && s.1.harvest.load == 0 && hand.free(s.0) && near(s.1.at, x.at, 18);
        let mut who: Vec<Seen> = e.workers().filter(free).collect();
        who.sort_by_key(|(_, u)| u.at.dist2(x.at));
        let who: Vec<UnitId> = who.into_iter().take(2usize.saturating_sub(there)).map(|s| s.0).collect();
        sent += who.len();
        hand.order(who, Order::Scrap(id));
    }
}
