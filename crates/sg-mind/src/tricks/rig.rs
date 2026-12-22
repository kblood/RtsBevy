//! Rigfolk: wrecks are started again, Piledrivers put their legs down in reach of something, halls do Overtime, towers drive along with the
//! attack, a Yard without salt drives to new salt.

use super::*;
use crate::{
    army,
    eyes::{ATTACK, HOME, SCOUT},
    land,
    make::makes_army,
};

/// Crew goes so far for a wreck, in tiles.
const WRECK: i32 = 13;
/// A hall works longer only above this health, and stops below that one, in percent.
const FRESH: i32 = 75;
const TIRED: i32 = 45;
/// Less salt than this round a Yard isn't worth staying for.
const POOR: i32 = 60;

pub fn step(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    man(e, hand);
    legs(e, hand);
    hook(e, hand);
    bosun(e, mind, hand);
    halls(e, hand);
    unfold(e, hand);
    if e.skill != Skill::Calm {
        ride(e, mind, hand);
        drive(e, mind, hand);
    }
}

/// Nothing is thrown away.
fn man(e: &Eyes, hand: &mut Hand) {
    let mut wrecks: Vec<(i32, WreckId, Pos)> = Vec::new();
    for (id, x) in e.w.wrecks.iter() {
        let going = e.mine.iter().any(|(_, u)| matches!(u.order(), Some(Order::Man(w)) if *w == id));
        if x.by.is_none() && !going && e.sees(x.at.tile()) && e.worth(x.kind) >= 75 {
            wrecks.push((e.worth(x.kind), id, x.at));
        }
    }
    // The best first.
    wrecks.sort_by_key(|x| (std::cmp::Reverse(x.0), x.1));
    for (_, id, at) in wrecks.into_iter().take(6) {
        let (ours, theirs) = army::balance(e, at);
        if theirs * 2 > ours {
            continue;
        }
        let can = |(c, u): &Seen| {
            e.kind(u).crew && at_ease(u) && hand.free(*c) && u.mind.group != SCOUT && near(u.at, at, WRECK) && sg_rig::may_man(e.w, e.rules, *c, id).is_ok()
        };
        // The cheapest gets out of the fight.
        let one = e.fighters().filter(can).min_by_key(|(_, u)| (e.worth(u.kind), u.at.dist2(at)));
        if let Some((c, _)) = one {
            hand.one(c, Order::Man(id));
        }
    }
}

/// Piledrivers.
fn legs(e: &Eyes, hand: &mut Hand) {
    for s in who(e, hand, Ability::Set) {
        let (_, u) = s;
        let reach = e.reach(u, |w| w == When::OnlySet);
        let least = e.kind(u).weapons.iter().map(|w| w.least).max().unwrap_or(0);
        let far = |at: Pos, half: i32| at.dist(u.at) - half;
        let target = |slack: i32| {
            let seen = e.foes.iter().any(|(_, f)| {
                let d = far(f.at, f.radius);
                !e.kind(f).flies && !e.kind(f).worker && d > least && d < reach + slack
            });
            // A house it remembers doesn't walk away; somebody will soon see it again.
            seen || e.old_buildings().any(|r| far(r.at, ONE) < reach + slack - ONE)
        };
        let close = e.foes.iter().any(|(_, f)| e.power(f) > 0 && !e.kind(f).flies && far(f.at, f.radius) < least);
        if u.set {
            if (!target(2 * ONE) || (close && !target(0))) && u.mind.cast + secs(4) < e.now {
                set(hand, s);
            }
        } else if at_ease(u) && target(-ONE / 2) && !close && !matches!(u.order(), Some(Order::Move(_))) {
            set(hand, s);
        }
    }
}

fn hook(e: &Eyes, hand: &mut Hand) {
    let reach = e.rules.ability(Ability::Hook).map_or(7 * ONE, |r| r.reach);
    let mut caught: Vec<UnitId> = Vec::new();
    for (id, u) in who(e, hand, Ability::Hook) {
        // Alone it would only fetch itself a beating.
        if u.mind.group == SCOUT || friends(e, u.at, 6).len() < 3 {
            continue;
        }
        let good = |f: &Unit, k: &Kind| k.size.is_none() && k.body != Body::Huge && !f.set && f.rig.drag.is_none() && f.at.dist(u.at) > 2 * ONE;
        if let Some((f, _)) = dearest(e, u, reach, 90, good)
            && !caught.contains(&f)
        {
            caught.push(f);
            hand.cast(id, Ability::Hook, Target::Unit(f));
        }
    }
}

fn bosun(e: &Eyes, mind: &Mind, hand: &mut Hand) {
    for (id, u) in who(e, hand, Ability::Overtime) {
        if e.foe_power(u.at, 8) < 180 {
            continue;
        }
        let tired = |s: &Seen| !s.1.has(Affliction::Overtime, e.now) && e.worth(s.1.kind) >= 40;
        if friends(e, u.at, 3).iter().filter(|s| tired(s)).count() >= 4 {
            hand.cast(id, Ability::Overtime, Target::None);
        }
    }
    let reach = e.rules.ability(Ability::Flare).map_or(16 * ONE, |r| r.reach);
    for (id, u) in who(e, hand, Ability::Flare) {
        // Somebody shoots whom nobody sees.
        let struck = friends(e, u.at, 9).into_iter().find(|(_, f)| hurt_lately(e, f, HZ) && !e.foes.iter().any(|x| e.power(x.1) > 0 && near(x.1.at, f.at, 9)));
        let goal = mind.attacking.filter(|g| mind.charge && g.dist(u.at) < reach + 3 * ONE && !e.sees(g.tile()) && u.energy >= 900);
        if let Some(at) = struck.map(|s| s.1.at).or(goal) {
            hand.cast(id, Ability::Flare, Target::Place(at));
        }
    }
}

/// Overtime in the halls, and mending afterwards.
fn halls(e: &Eyes, hand: &mut Hand) {
    let me = e.w.player(e.me);
    let pressed = e.foe_power(e.home, 16) > 150;
    let busy = me.salt > 250 || pressed;
    for (id, u) in e.buildings().filter(|(_, u)| u.finished() && !u.rig.packed && u.rig.folding.is_none()) {
        let health = u.hp * 100 / e.rules.most_hp(u).max(1);
        let work = !u.base.queue.is_empty() && (makes_army(e, u.kind) || u.base.queue.iter().any(|m| matches!(m, Making::Upgrade(_))));
        let want = if u.rig.overtime { work && health > TIRED } else { work && busy && health > FRESH && e.skill != Skill::Calm };
        if want != u.rig.overtime {
            hand.say(vec![id], What::Overtime);
        }
        let mending = e.mine.iter().any(|(_, m)| matches!(m.order(), Some(Order::Mend(x)) if *x == id) || m.rig.tending == Some(id));
        if health < 60 && !u.rig.overtime && !mending && me.salt > 60 && e.foe_power(u.at, 9) == 0 {
            let free = |(m, w): &Seen| w.here() && w.harvest.load == 0 && hand.free(*m) && matches!(w.order(), None | Some(Order::Harvest(_))) && near(w.at, u.at, 16);
            let torch = e.fighters().filter(|(m, w)| e.is(w, "torcher") && resting(w, hand, *m) && near(w.at, u.at, 20)).min_by_key(|s| s.1.at.dist2(u.at));
            if let Some((m, _)) = torch.or_else(|| e.workers().filter(free).min_by_key(|s| s.1.at.dist2(u.at))) {
                hand.one(m, Order::Mend(id));
            }
        }
    }
}

/// A wagon that has lost its way opens where it is.
fn unfold(e: &Eyes, hand: &mut Hand) {
    for (id, u) in e.buildings().filter(|(_, u)| u.rig.packed && u.rig.folding.is_none() && u.here() && u.orders.is_empty()) {
        if hand.free(id) && u.mind.cast + secs(3) < e.now {
            hand.cast(id, Ability::Pack, Target::None);
        }
    }
}

/// Foot soldiers ride to the war in Boxcars and shoot out of the hatches.
fn ride(e: &Eyes, mind: &Mind, hand: &mut Hand) {
    for (id, u) in e.fighters().filter(|(_, u)| e.kind(u).open_hatches && u.mind.group != SCOUT) {
        let k = e.kind(u);
        let broken = u.hp * 100 < e.rules.most_hp(u) * 35;
        if !u.cargo.is_empty() && (broken || (u.mind.group == HOME && mind.attacking.is_none() && u.order().is_none())) {
            hand.one(id, Order::Unload(u.at));
            continue;
        }
        if broken || u.mind.group != ATTACK || mind.charge || e.foe_power(u.at, 10) > 0 {
            continue;
        }
        let coming = e.mine.iter().filter(|(_, m)| matches!(m.order(), Some(Order::Board(x)) if *x == id)).count();
        let places = usize::from(k.holds).saturating_sub(u.cargo.len() + coming);
        let may = |(m, f): &Seen| f.mind.group == ATTACK && e.kind(f).crew && !e.is(f, "bosun") && at_ease(f) && hand.free(*m) && near(f.at, u.at, 7);
        let who: Vec<UnitId> = e.fighters().filter(may).map(|s| s.0).take(places).collect();
        if !who.is_empty() {
            // It waits for them.
            hand.order(who, Order::Board(id));
            hand.one(id, Order::Hold);
        } else if coming == 0
            && u.order() == Some(&Order::Hold)
            && let Some(to) = mind.camp.or(mind.attacking)
        {
            hand.one(id, Order::Move(to));
        }
    }
}

fn drive(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    // A Yard whose salt is gone costs nothing but the way.
    for (id, u) in &e.mains {
        let left: i32 = e.fields().filter(|(_, f)| f.good == Good::Salt && near(f.middle(), u.at, land::NEAR_MAIN)).map(|(_, f)| f.left).sum();
        if left > POOR || !u.base.queue.is_empty() || !u.orders.is_empty() || u.mind.cast + secs(20) > e.now || e.foe_power(u.at, 14) > 0 {
            continue;
        }
        hand.note(*id);
        if let Some(at) = land::new_home(e, mind, u.kind) {
            mind.avoid.push((at, e.now + secs(60)));
            hand.one(*id, Order::Build(u.kind, at));
        }
        return;
    }
    // From the second wave on two towers come along and stand at the camp.
    let (Some(camp), true) = (mind.camp, mind.attacking.is_some() && mind.waves > 0) else { return };
    let ours: i32 = e.group(ATTACK).filter(|(_, u)| near(u.at, camp, 9)).map(|(_, u)| e.power(u)).sum();
    if ours < 300 || e.foe_power(camp, 9) > 0 {
        return;
    }
    let guns: Vec<Seen> = e.buildings().filter(|(_, u)| !e.kind(u).weapons.is_empty() && u.finished()).collect();
    let forward = guns.iter().filter(|(_, u)| u.mind.group == ATTACK).count();
    if forward >= 2 || guns.len() < 3 {
        return;
    }
    let calm = |s: &&Seen| s.1.orders.is_empty() && !s.1.rig.packed && s.1.mind.cast + secs(90) < e.now && e.foe_power(s.1.at, 12) == 0;
    let Some((id, u)) = guns.iter().filter(calm).filter(|s| s.1.mind.group != ATTACK).min_by_key(|s| s.1.at.dist2(camp)) else { return };
    if let Some(at) = land::place(e, mind, u.kind, camp, land::Purpose::Tower) {
        mind.avoid.push((at, e.now + secs(60)));
        hand.group(*id, ATTACK);
        hand.note(*id);
        hand.one(*id, Order::Build(u.kind, at));
    }
}
