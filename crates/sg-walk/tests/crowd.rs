//! Many who want past each other.

mod common;

use common::*;
use sg_contract::*;

fn there(w: &World, ids: &[UnitId]) -> usize {
    ids.iter().filter(|id| w.units.get(**id).is_some_and(|u| u.walk.there)).count()
}
/// Runs until all of them are there; how many ticks, or the most.
fn until(w: &mut World, rules: &Rules, ids: &[UnitId], most: u32) -> u32 {
    let mut ticks = 0;
    while there(w, ids) < ids.len() && ticks < most {
        run(w, rules, 5);
        ticks += 5;
    }
    ticks
}
/// Rock with a passage of `wide` tiles from east to west, 6 long.
fn pass(wide: u8) -> (World, Rules) {
    let (mut w, rules) = field();
    for t in w.map.tiles().collect::<Vec<_>>() {
        if (21..27).contains(&t.x) && !(22..22 + wide).contains(&t.y) {
            w.map[t].ground = Ground::Rock;
        }
    }
    (w, rules)
}

#[test]
fn two_dozen_get_round_a_building() {
    let (mut w, rules) = field();
    let house = w.put(&rules, NewUnit::of(rules.named("garage"), PlayerId(1), at(255, 255)));
    let ids: Vec<UnitId> = (0..24).map(|i| put(&mut w, &rules, "flint", at(60 + 9 * (i % 6), 200 + 9 * (i / 6)))).collect();
    for id in &ids {
        send(&mut w, *id, Go::Near(house, ONE / 4));
    }
    let ticks = until(&mut w, &rules, &ids, 600);
    println!("round a building: {} of 24 in {ticks} ticks", there(&w, &ids));
    assert!(there(&w, &ids) >= 24);
}

#[test]
fn two_columns_pass_each_other() {
    for wide in [1, 2] {
        let (mut w, rules) = pass(wide);
        let mut ids = Vec::new();
        for i in 0..12 {
            for (from, to) in [(100, 400), (380, 80)] {
                let id = put(&mut w, &rules, "rivet", at(from + 8 * (i % 4), 200 + 8 * (i / 4)));
                send(&mut w, id, Go::To(at(to + 8 * (i % 4), 250 + 8 * (i / 4)), ONE / 8));
                ids.push(id);
            }
        }
        let ticks = until(&mut w, &rules, &ids, 1200);
        println!("two columns through {wide}: {} of 24 in {ticks} ticks", there(&w, &ids));
        assert_eq!(there(&w, &ids), 24);
    }
}

#[test]
fn friends_make_way_and_guns_lock_nobody_in() {
    // Somebody idle in the passage, somebody who holds it, somebody set up.
    for (what, most) in [(0, 400), (1, 700), (2, 700)] {
        let (mut w, rules) = pass(1);
        let plug = put(&mut w, &rules, "rivet", at(240, 225));
        if let Some(u) = w.units.get_mut(plug) {
            match what {
                1 => u.orders = vec![Order::Hold],
                2 => u.set = true,
                _ => {}
            }
        }
        let ids: Vec<UnitId> = (0..6).map(|i| put(&mut w, &rules, "dozer", at(100, 180 + 12 * i))).collect();
        for (i, id) in ids.iter().enumerate() {
            send(&mut w, *id, Go::To(at(400, 180 + 12 * i as i32), ONE / 8));
        }
        let ticks = until(&mut w, &rules, &ids, most);
        println!("plug {what}: {} of 6 in {ticks} ticks", there(&w, &ids));
        assert_eq!(there(&w, &ids), 6, "plug {what}");
    }
}

#[test]
fn a_hunt_round_a_wall_and_a_saved_game() {
    let (mut w, rules) = pass(2);
    let prey = put(&mut w, &rules, "rivet", at(400, 50));
    let ids: Vec<UnitId> = (0..8).map(|i| put(&mut w, &rules, "nipper", at(60, 60 + 8 * i))).collect();
    for id in &ids {
        send(&mut w, *id, Go::Near(prey, ONE / 8));
    }
    send(&mut w, prey, Go::To(at(400, 450), 0));
    run(&mut w, &rules, 90);
    let mut again = w.clone();
    let ticks = until(&mut w, &rules, &ids, 500) + 100;
    println!("hunt: {} of 8 in {ticks} ticks", there(&w, &ids));
    assert_eq!(there(&w, &ids), 8);
    run(&mut w, &rules, 20);
    // Other maps push this one off the shelf; the copy must go on in the same way.
    for wide in 10..20 {
        assert!(sg_walk::reachable(&World { map: Map::new(wide, 10), ..World::default() }, Tile::new(1, 1), Tile::new(5, 5), Moves::Foot));
    }
    let left = w.tick - again.tick;
    run(&mut again, &rules, left);
    let end = |w: &World| w.units.iter().map(|(_, u)| (u.at, u.walk.way)).collect::<Vec<_>>();
    assert_eq!(end(&w), end(&again));
}

#[test]
fn an_attack_arrives_together() {
    let (mut w, rules) = pass(3);
    let goal = at(420, 400);
    let ids: Vec<UnitId> =
        (0..16).map(|i| put(&mut w, &rules, ["rivet", "skipjack"][i as usize % 2], at(40 + 9 * (i % 4), 60 + 9 * (i / 4)))).collect();
    let far = |w: &World| ids.iter().filter_map(|id| w.units.get(*id)).map(|u| u.at.dist(goal)).collect::<Vec<_>>();
    for id in &ids {
        if let Some(u) = w.units.get_mut(*id) {
            u.orders = vec![Order::AttackMove(goal)];
            u.go = Go::To(goal, ONE);
        }
    }
    let mut ticks = 0;
    while far(&w).into_iter().min().unwrap_or(0) > 8 * ONE && ticks < 900 {
        run(&mut w, &rules, 1);
        ticks += 1;
    }
    let last = far(&w).into_iter().max().unwrap_or(0) * 10 / ONE;
    println!("the first is there after {ticks} ticks, the last is {last} tenths away");
    assert!(last < 170 && ticks < 900);
}
