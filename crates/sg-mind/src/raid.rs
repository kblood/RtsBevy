//! Small parties: one who looks round, and a few quick ones who hunt workers where the enemy's army isn't.

use crate::{
    eyes::{ATTACK, Eyes, HARASS, HOME, SCOUT, Seen, at_ease, bound_for, near},
    hand::Hand,
    land::dark,
    plans::RAIDERS,
};
use sg_contract::*;

pub fn step(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    scout(e, mind, hand);
    if e.skill != Skill::Calm {
        harass(e, mind, hand);
    }
}

fn scout(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    let out: Vec<Seen> = e.mine.iter().filter(|(_, u)| u.mind.group == SCOUT && u.here() && u.finished()).copied().collect();
    if out.is_empty() {
        if e.now < mind.scout_next || e.foe_power(e.home, 14) > 0 {
            return;
        }
        // The quickest that is cheap; at first that is a worker.
        let light = |s: &Seen| e.worth(s.1.kind) <= 130 && s.1.mind.group <= HOME && at_ease(s.1) && e.kind(s.1).weapons.iter().all(|w| w.reach < 6 * ONE);
        let quick = e.fighters().filter(light).max_by_key(|(_, u)| e.kind(u).speed + if e.kind(u).sees_hidden { ONE } else { 0 });
        let hand_free = |(id, u): &Seen| u.here() && u.harvest.load == 0 && matches!(u.order(), None | Some(Order::Harvest(_))) && hand.free(*id);
        let worker = || if e.workers().count() >= 7 { e.workers().find(hand_free) } else { None };
        if let Some((id, _)) = quick.or_else(worker) {
            hand.group(id, SCOUT);
            // Lost ones are not replaced at once.
            mind.scout_next = e.now + secs(if e.skill == Skill::Sharp { 80 } else { 140 });
        }
        return;
    }
    for (id, u) in out {
        let worker = e.kind(u).worker;
        // A worker has seen enough when it knows where the enemy lives; a soldier after a while.
        let enough = u.mind.since + secs(if worker { 110 } else { 200 }) < e.now;
        let found = worker && e.foe_buildings().iter().any(|b| e.rules.kind(b.1).main) && u.mind.since + secs(25) < e.now;
        if enough || found {
            hand.group(id, if worker { 0 } else { HOME });
            hand.one(id, Order::Move(e.home));
            mind.scout_next = mind.scout_next.max(e.now + secs(60));
            continue;
        }
        let chased = u.fight.last_hurt > 0 && u.fight.last_hurt + HZ > e.now;
        let going = matches!(u.order(), Some(Order::Move(_))) && u.walk.stuck < HZ * 2;
        if going && !(chased && u.mind.cast + secs(5) < e.now) {
            continue;
        }
        if let Some(Order::Move(p)) = u.order() {
            // No way, or too hot there.
            mind.avoid.push((p.tile(), e.now + secs(120)));
        }
        hand.note(id);
        match dark(e, mind, u.at, e.kind(u).flies) {
            Some(to) => {
                mind.avoid.push((to.tile(), e.now + secs(90)));
                hand.one(id, Order::Move(to));
            }
            // Everything has been seen once: have a look at what he makes.
            None => {
                let to = e.foe_home();
                if near(u.at, to, 9) {
                    hand.group(id, if worker { 0 } else { HOME });
                    hand.one(id, Order::Move(e.home));
                } else {
                    hand.one(id, Order::Move(to));
                }
            }
        }
    }
}

fn harass(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    let out: Vec<Seen> = e.group(HARASS).collect();
    if out.is_empty() {
        mind.harass = None;
        if e.now >= mind.harass_next && !e.foes.iter().any(|(_, u)| e.power(u) > 0 && near(u.at, e.home, 14)) {
            send_out(e, mind, hand);
        }
        return;
    }
    let Some(goal) = mind.harass else { return go_home(e, mind, hand, &out) };
    let Some(at) = crate::eyes::centre(out.iter().map(|s| s.1)) else { return };
    let ours: i32 = out.iter().map(|(_, u)| e.power(u)).sum();
    let hurt = out.iter().filter(|(_, u)| u.hp * 3 < e.rules.most_hp(u)).count() * 2 >= out.len();
    // Workers don't count: they are what it came for.
    if hurt || e.foe_power(at, 8) * 10 > ours * 11 {
        return go_home(e, mind, hand, &out);
    }
    let prey: Vec<Seen> = e.foes.iter().filter(|(_, u)| e.kind(u).worker && near(u.at, at, 10)).copied().collect();
    let mut idle = Vec::new();
    for (id, u) in &out {
        if !at_ease(u) || !hand.free(*id) {
            continue;
        }
        let best = prey.iter().filter(|(_, p)| e.hits(u.kind, p)).min_by_key(|(_, p)| p.at.dist(u.at) / 2 + p.hp * 8);
        match best {
            Some((p, _)) => {
                let good = matches!(u.order(), Some(Order::Attack(x)) if prey.iter().any(|q| q.0 == *x));
                if !good {
                    hand.one(*id, Order::Attack(*p));
                }
            }
            None if !bound_for(u, goal, 5) => idle.push(*id),
            None => {}
        }
    }
    // By way of the side, not through the army that stands before his door.
    let far = !near(at, goal, 14);
    hand.order(idle, if far { Order::Move(goal) } else { Order::AttackMove(goal) });
    let nothing = near(at, goal, 4) && prey.is_empty() && e.foes.iter().all(|(_, u)| !near(u.at, at, 9));
    if nothing || out.iter().all(|(_, u)| u.mind.since + secs(75) < e.now) {
        go_home(e, mind, hand, &out);
    }
}
fn go_home(e: &Eyes, mind: &mut Mind, hand: &mut Hand, out: &[Seen]) {
    for (id, _) in out {
        hand.group(*id, HOME);
    }
    let free = out.iter().filter(|(_, u)| at_ease(u)).map(|s| s.0).collect();
    hand.order(free, Order::Move(mind.post.unwrap_or(e.home)));
    mind.harass = None;
    mind.harass_next = e.now + secs(if e.skill == Skill::Sharp { 60 } else { 130 });
}

fn send_out(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    // Where his workers are: behind his main buildings. The one farthest from his army.
    let guards = |at: Pos| mind.seen.iter().filter(|s| e.fights(s.kind) && near(s.at, at, 10)).map(|s| e.worth(s.kind)).sum::<i32>();
    let mains = e.foe_buildings().into_iter().filter(|b| e.rules.kind(b.1).main).map(|b| b.0);
    let Some(main) = mains.min_by_key(|m| (guards(*m) + 2 * e.guard_power(*m, 9), m.x, m.y)) else { return };
    let quick = |s: &Seen| s.1.mind.group <= HOME && at_ease(s.1) && RAIDERS.contains(&e.kind(s.1).key) && s.1.hp * 4 > e.rules.most_hp(s.1) * 3 && hand.free(s.0);
    let all: Vec<Seen> = e.fighters().filter(quick).collect();
    let army: i32 = e.fighters().filter(|(_, u)| matches!(u.mind.group, HOME | ATTACK)).map(|(_, u)| e.power(u)).sum();
    // Of one kind, so that they arrive together.
    let kinds = RAIDERS.iter().filter_map(|r| e.named(r));
    let much = |k: KindId| all.iter().filter(|(_, u)| u.kind == k).count();
    let Some(kind) = kinds.max_by_key(|k| (much(*k).min(4) as i32 * e.kind_speed(*k), k.0)) else { return };
    let most = if e.worth(kind) < 40 { 6 } else { 4 };
    let party: Vec<Seen> = all.into_iter().filter(|(_, u)| u.kind == kind).take(most).collect();
    if party.len() < most / 2 || party.iter().map(|(_, u)| e.power(u)).sum::<i32>() * 5 > army * 2 {
        return;
    }
    // The salt lies on the side away from the middle of the map, mostly; known fields say it better.
    let salt = e.fields().filter(|(_, f)| f.good == Good::Salt && near(f.middle(), main, 10)).map(|(_, f)| f.middle()).min_by_key(|p| p.dist2(main));
    let goal = salt.unwrap_or(main);
    mind.harass = Some(goal);
    for (id, _) in &party {
        hand.group(*id, HARASS);
    }
    hand.order(party.into_iter().map(|s| s.0).collect(), Order::Move(goal));
}
