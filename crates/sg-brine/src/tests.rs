use crate::{
    life::{AGES, DEEDS},
    step as brine,
};
use sg_contract::*;

const BRINE: PlayerId = PlayerId(0);
const RIG: PlayerId = PlayerId(1);

fn world() -> (World, Rules) {
    let players = vec![Player { people: People::Brine, ..Player::default() }, Player { team: 1, ..Player::default() }];
    (World { map: Map::new(48, 48), players, ..World::default() }, sg_rules::rules())
}
fn put(w: &mut World, r: &Rules, key: &str, by: PlayerId, x: i32, y: i32) -> UnitId {
    let id = w.put(r, NewUnit::of(r.named(key), by, Pos { x: x * ONE, y: y * ONE }));
    if let Some(u) = w.units.get_mut(id) {
        u.seen_by = u8::MAX;
    }
    id
}
/// The ticks of our lane alone; what `fight` and `walk` would do for us is done roughly.
fn run(w: &mut World, r: &Rules, ticks: u32) -> Vec<Event> {
    let mut all = Vec::new();
    for _ in 0..ticks {
        w.begin();
        brine(w, r, &mut all);
        for h in std::mem::take(&mut w.asks.hurt) {
            if let Some(u) = w.units.get_mut(h.who) {
                u.hp -= h.damage;
                if u.hp <= 0 {
                    u.gone = Some(Gone::Killed(h.by));
                }
            }
        }
        for (id, much) in std::mem::take(&mut w.asks.heal) {
            if let Some(u) = w.units.get_mut(id) {
                u.hp = (u.hp + much).min(r.most_hp(u));
            }
        }
        for (id, a) in std::mem::take(&mut w.asks.ail) {
            if let Some(u) = w.units.get_mut(id) {
                u.ails.push(a);
            }
        }
        crate::fallen(w, r, &mut all);
        for (_, u) in w.units.iter_mut() {
            if let Go::Flung(to, pace) = u.go {
                u.at = u.at.toward(to, pace);
            }
        }
        w.end(r);
    }
    all
}
fn wet(w: &World) -> usize {
    w.map.cells.iter().filter(|c| c.wet).count()
}
fn count(w: &World, r: &Rules, key: &str) -> usize {
    w.units.iter().filter(|(_, u)| u.kind == r.named(key)).count()
}

#[test]
fn all_eggs_hatch_together_when_the_sea_comes() {
    let (mut w, r) = world();
    let pools = [put(&mut w, &r, "broodpool", BRINE, 10, 10), put(&mut w, &r, "broodpool", BRINE, 30, 30)];
    for (i, id) in pools.into_iter().enumerate() {
        let u = w.units.get_mut(id).unwrap();
        u.brine.eggs = vec![(r.named("nipper"), secs(5 + i as u32)), (r.named("snapper"), secs(30)), (r.named("snapper"), secs(50))];
        u.base.rally = Some(Target::Place(Pos { x: 20 * ONE, y: 20 * ONE }));
    }
    run(&mut w, &r, LOW_TIDE - 1);
    assert_eq!(count(&w, &r, "nipper") + count(&w, &r, "snapper"), 0, "nobody hatches while the sea is out");
    let high = crate::hatches_at(&w, &r, 0);
    let out = run(&mut w, &r, 2);
    assert!(out.contains(&Event::Tide { high: true, called_by: None }));
    assert!(w.tick.abs_diff(high) <= 1);
    assert_eq!((count(&w, &r, "nipper"), count(&w, &r, "snapper")), (4, 2), "two nippers in each egg");
    // Ripe during the high tide: at once.
    assert_eq!(crate::hatches_at(&w, &r, secs(50)), secs(50));
    run(&mut w, &r, secs(5));
    assert_eq!(count(&w, &r, "snapper"), 4);
    let mut places: Vec<Tile> = w.units.iter().filter(|(_, u)| r.kind(u.kind).size.is_none()).map(|(_, u)| u.at.tile()).collect();
    assert!(places.iter().all(|t| w.map.walkable(*t)));
    places.sort();
    places.dedup();
    assert!(places.len() >= 6, "each beside the others");
    run(&mut w, &r, HIGH_TIDE);
    assert!(!w.tide.high && w.tide.level == 0);
}

#[test]
fn wet_ground_follows_tide_and_springs_but_climbs_no_cliff() {
    let (mut w, r) = world();
    // A plateau in the east, with a ramp far up in the north only.
    for t in w.map.tiles().collect::<Vec<_>>() {
        w.map[t].level = u8::from(t.x >= 28);
    }
    let spring = put(&mut w, &r, "wellspring", BRINE, 24, 24);
    run(&mut w, &r, 2);
    let low = wet(&w);
    assert!(low > 60, "the game begins on wet ground: {low}");
    assert!(w.map.tiles().all(|t| !w.map[t].wet || t.x < 28));
    let quiet = w.tide.wet_changes;
    run(&mut w, &r, secs(20));
    assert_eq!(w.tide.wet_changes, quiet, "nothing to do while nothing changes");
    let left = LOW_TIDE - w.tick;
    run(&mut w, &r, left + 10);
    let creeping = wet(&w);
    assert!(creeping > low);
    run(&mut w, &r, secs(4));
    let high = wet(&w);
    assert!(high > creeping && high >= 2 * low, "{low} {creeping} {high}");
    assert!(w.map.tiles().all(|t| !w.map[t].wet || t.x < 28));
    run(&mut w, &r, HIGH_TIDE + secs(4));
    assert_eq!(wet(&w), low, "and back again");
    w.units.get_mut(spring).unwrap().gone = Some(Gone::Killed(RIG));
    run(&mut w, &r, secs(8));
    assert_eq!(wet(&w), 0);
}

#[test]
fn who_lives_and_fights_grows_up() {
    let (mut w, r) = world();
    put(&mut w, &r, "wellspring", BRINE, 24, 24);
    let [home, hero] = [20, 28].map(|x| put(&mut w, &r, "snapper", BRINE, x, 24));
    w.units.get_mut(hero).unwrap().hp = 10;
    run(&mut w, &r, secs(10));
    let healed = w.units.get(hero).unwrap().hp;
    assert!((17..=20).contains(&healed), "1 % a second: {healed}");
    let out = run(&mut w, &r, AGES[0] / 2);
    assert!(out.iter().any(|e| matches!(e, Event::Moulted { unit, age: 1, .. } if *unit == hero)));
    let u = w.units.get(hero).unwrap();
    assert_eq!((u.age, u.hp), (1, r.most_hp(u)), "whole again in its new shell");
    w.units.get_mut(hero).unwrap().fight.kills = DEEDS / crate::life::KILL;
    run(&mut w, &r, AGES[1] / 2);
    let age = |id| w.units.get(id).unwrap().age;
    assert_eq!((age(home), age(hero)), (1, 2), "nobody becomes an Elder at home");
}

#[test]
fn swallowed_and_out_again() {
    let (mut w, r) = world();
    let whale = put(&mut w, &r, "leviathan", BRINE, 20, 20);
    let [first, second] = [22, 23].map(|x| put(&mut w, &r, "rivet", RIG, x, 20));
    let bite = |w: &mut World, id| {
        let u = w.units.get_mut(whale).unwrap();
        (u.energy, u.brine.resting) = (2000, Vec::new());
        u.orders = vec![Order::Cast(Ability::Swallow, Target::Unit(id))];
    };
    bite(&mut w, first);
    run(&mut w, &r, 5);
    assert_eq!(w.units.get(first).unwrap().inside, Some(whale));
    let out = run(&mut w, &r, secs(15));
    assert!(w.units.get(first).is_none() && out.iter().any(|e| matches!(e, Event::Fell { unit, by: BRINE, .. } if *unit == first)));
    w.units.get_mut(second).unwrap().at.x = 22 * ONE;
    bite(&mut w, second);
    run(&mut w, &r, secs(3));
    assert!(w.units.get(second).unwrap().inside.is_some());
    w.units.get_mut(whale).unwrap().hp = 0;
    w.units.get_mut(whale).unwrap().gone = Some(Gone::Killed(RIG));
    run(&mut w, &r, 1);
    let v = w.units.get(second).unwrap();
    assert!(v.here() && v.at.tile() == Tile::new(20, 20), "alive, where the whale fell");
}

#[test]
fn an_angler_waits_and_bites_three_times_as_hard() {
    let (mut w, r) = world();
    let angler = put(&mut w, &r, "angler", BRINE, 20, 20);
    w.units.get_mut(angler).unwrap().orders = vec![Order::Cast(Ability::Set, Target::None)];
    run(&mut w, &r, secs(6));
    assert!(w.units.get(angler).unwrap().set && w.units.get(angler).unwrap().orders.is_empty());
    let dozer = put(&mut w, &r, "dozer", RIG, 22, 20);
    let full = w.units.get(dozer).unwrap().hp;
    run(&mut w, &r, 20);
    let bite = r.kind(r.named("angler")).weapons.iter().find(|x| x.when == When::OnlySet).unwrap();
    assert_eq!(full - w.units.get(dozer).unwrap().hp, 3 * bite.damage);
    assert!(!w.units.get(angler).unwrap().set, "it has come out");
    w.units.get_mut(dozer).unwrap().gone = Some(Gone::Used);
    run(&mut w, &r, secs(8));
    assert!(w.units.get(angler).unwrap().set, "and digs itself in again when all is quiet");
}

#[test]
fn urchins_burst_and_coursers_leap_into_the_rear() {
    let (mut w, r) = world();
    let urchin = put(&mut w, &r, "urchin", BRINE, 10, 10);
    let foe = put(&mut w, &r, "rivet", RIG, 10, 10);
    let full = w.units.get(foe).unwrap().hp;
    w.units.get_mut(urchin).unwrap().orders = vec![Order::Move(Pos { x: 0, y: 0 })];
    run(&mut w, &r, 3);
    assert!(w.units.get(urchin).is_some(), "on the way it bursts at nobody");
    w.units.get_mut(urchin).unwrap().orders.clear();
    run(&mut w, &r, 1);
    assert!(w.units.get(urchin).is_none());
    assert!(w.units.get(foe).is_none_or(|f| f.hp < full));

    let courser = put(&mut w, &r, "courser", BRINE, 30, 30);
    let front = put(&mut w, &r, "dozer", RIG, 32, 30);
    let archer = put(&mut w, &r, "lookout", RIG, 34, 30);
    w.units.get_mut(courser).unwrap().fight.target = Some(front);
    run(&mut w, &r, 20);
    let u = w.units.get(courser).unwrap();
    assert_eq!(u.fight.target, Some(archer));
    assert!(u.at.x > 34 * ONE, "behind it");
}

#[test]
fn ink_grab_and_the_altar() {
    let (mut w, r) = world();
    let weaver = put(&mut w, &r, "inkweaver", BRINE, 20, 20);
    let foe = put(&mut w, &r, "rivet", RIG, 21, 20);
    let order = |w: &mut World, id, a, t| {
        let u = w.units.get_mut(id).unwrap();
        (u.energy, u.orders) = (2000, vec![Order::Cast(a, t)]);
    };
    order(&mut w, weaver, Ability::Ink, Target::Place(Pos { x: 21 * ONE, y: 20 * ONE }));
    run(&mut w, &r, 20);
    assert!(w.units.get(foe).unwrap().has(Affliction::Blinded, w.tick));
    run(&mut w, &r, secs(11));
    assert!(w.zones.is_empty() && !w.units.get(foe).unwrap().has(Affliction::Blinded, w.tick));
    order(&mut w, weaver, Ability::Grab, Target::Unit(foe));
    run(&mut w, &r, 40);
    assert!(w.units.get(foe).unwrap().has(Affliction::Held, w.tick));
    w.units.get_mut(weaver).unwrap().hp -= 50;
    run(&mut w, &r, 10);
    assert!(!w.units.get(foe).unwrap().has(Affliction::Held, w.tick), "pain opens the grip");
    assert!(w.units.get(weaver).unwrap().orders.is_empty());
    let altar = put(&mut w, &r, "moonaltar", BRINE, 40, 40);
    order(&mut w, altar, Ability::CallTide, Target::None);
    let out = run(&mut w, &r, 1);
    assert!(w.tide.high && out.contains(&Event::Tide { high: true, called_by: Some(BRINE) }));
    order(&mut w, altar, Ability::CallTide, Target::None);
    assert!(matches!(run(&mut w, &r, 1)[..], [Event::Refused { .. }]));
}
