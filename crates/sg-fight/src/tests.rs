use crate::{can_hit, in_reach, step};
use sg_contract::*;
use std::collections::BTreeSet;

struct Yard {
    w: World,
    r: Rules,
}
impl Yard {
    fn new() -> Yard {
        let side = |team| Player { team, ..Player::default() };
        let mut w = World { map: Map::new(48, 48), players: vec![side(0), side(1)], known: vec![Known::default(); 2], ..World::default() };
        w.sort_grid();
        Yard { w, r: sg_rules::rules() }
    }
    /// In hundredths of a tile.
    fn put(&mut self, key: &str, player: u8, x: i32, y: i32) -> UnitId {
        let n = NewUnit::of(self.r.named(key), PlayerId(player), Pos { x: x * ONE / 100, y: y * ONE / 100 });
        self.w.put(&self.r, n)
    }
    fn order(&mut self, id: UnitId, o: Order) {
        self.w.units.get_mut(id).unwrap().orders.push(o);
    }
    fn u(&self, id: UnitId) -> &Unit {
        self.w.units.get(id).unwrap()
    }
    /// Everybody sees everybody and walks straight through everything.
    fn tick(&mut self) -> Vec<Event> {
        let (w, r) = (&mut self.w, &self.r);
        w.begin();
        w.units.iter_mut().for_each(|(_, u)| u.seen_by = 0xff);
        let mut out = Vec::new();
        step(w, r, &mut out);
        for id in w.units.ids() {
            let u = w.units.get(id).unwrap();
            if u.fight.blow.is_some() || u.inside.is_some() {
                continue;
            }
            let (to, there) = match u.go {
                Go::Stay => (u.at, false),
                Go::To(p, near) => (p, u.at.dist(p) <= near),
                Go::Near(t, near) => w.units.get(t).map_or((u.at, true), |t| (t.at, gap(r, u, t) <= near)),
                Go::Flung(p, _) => (p, u.at == p),
            };
            let at = if there { u.at } else { u.at.toward(to, r.kind(u.kind).speed) };
            let u = w.units.get_mut(id).unwrap();
            u.walk.speed = Pos { x: at.x - u.at.x, y: at.y - u.at.y };
            (u.at, u.walk.there) = (at, there);
        }
        w.end(r);
        out
    }
    fn run(&mut self, ticks: u32) -> Vec<Event> {
        (0..ticks).flat_map(|_| self.tick()).collect()
    }
}
fn hits(out: &[Event]) -> Vec<(UnitId, i32)> {
    let hit = |e: &Event| match e {
        Event::Hit { on: Some(on), damage, .. } => Some((*on, *damage)),
        _ => None,
    };
    out.iter().filter_map(hit).collect()
}

#[test]
fn a_duel_is_fair() {
    for key in ["rivet", "nipper", "flint", "glint", "dozer"] {
        let mut y = Yard::new();
        let (a, b) = (y.put(key, 0, 1000, 1000), y.put(key, 1, 1500, 1000));
        // Told to: idle ones look round at different ticks, and one would notice the other a moment sooner.
        y.order(a, Order::Attack(b));
        y.order(b, Order::Attack(a));
        let mut fell = 0;
        for _ in 0..secs(90) {
            fell += y.tick().iter().filter(|e| matches!(e, Event::Fell { .. })).count();
            let left = |id| y.w.units.get(id).map(|u: &Unit| (u.hp, u.shield));
            assert_eq!(left(a), left(b), "{key}");
            if fell > 0 {
                break;
            }
        }
        assert_eq!((fell, y.w.units.len()), (2, 0), "{key}: both strike in the same tick, so both fall");
    }
}

#[test]
fn splash_halves_spares_friends_and_misses_who_has_left() {
    let mut y = Yard::new();
    let gun = y.put("piledriver", 0, 1000, 1000);
    y.w.units.get_mut(gun).unwrap().set = true;
    let (aimed, near) = (y.put("mule", 1, 1700, 1000), y.put("mule", 1, 1700, 1090));
    let friend = y.put("mule", 0, 1700, 910);
    y.order(gun, Order::Attack(aimed));
    let out = y.run(60);
    let weapon = y.r.kind(y.r.named("piledriver")).weapons[0].clone();
    assert_eq!(hits(&out)[..2], [(aimed, weapon.damage), (near, (weapon.damage + 1) / 2)]);
    assert_eq!(y.u(friend).hp, y.r.kind(y.r.named("mule")).hp);
    // The next pile is in the air: whoever walks away from under it gets off.
    y.w.units.get_mut(aimed).unwrap().hp = 60;
    while y.w.shots.is_empty() {
        y.tick();
    }
    let before = y.u(aimed).hp;
    y.w.units.get_mut(aimed).unwrap().at.x += 4 * ONE;
    y.run(20);
    assert_eq!(y.u(aimed).hp, before);
}

#[test]
fn a_ray_goes_through_everybody_in_its_way() {
    let mut y = Yard::new();
    let lance = y.put("sunlance", 0, 1000, 1000);
    let row = [y.put("rivet", 1, 1300, 1000), y.put("rivet", 1, 1500, 1010), y.put("rivet", 1, 1700, 990)];
    let (beside, above) = (y.put("rivet", 1, 1500, 1200), y.put("gull", 1, 1400, 1000));
    y.order(lance, Order::Attack(row[1]));
    let out = y.run(16);
    let by_lance: BTreeSet<UnitId> =
        out.iter().filter_map(|e| if let Event::Hit { shot: ShotKind::Beam, on, .. } = e { *on } else { None }).collect();
    assert_eq!(by_lance, BTreeSet::from(row));
    assert!(!by_lance.contains(&beside) && !by_lance.contains(&above));
}

#[test]
fn only_some_reach_flyers_and_hatches_help() {
    let mut y = Yard::new();
    let gull = y.put("gull", 1, 1300, 1000);
    let (dozer, rivet, car) = (y.put("dozer", 0, 1000, 1000), y.put("rivet", 0, 1000, 1100), y.put("boxcar", 0, 1000, 900));
    let can = |y: &Yard, a| can_hit(&y.w, &y.r, a, gull);
    assert!(!can(&y, dozer) && can(&y, rivet) && !can(&y, car) && !can(&y, UnitId(99)));
    y.w.units.get_mut(rivet).unwrap().inside = Some(car);
    y.w.units.get_mut(car).unwrap().cargo.push(rivet);
    y.w.sort_grid();
    assert!(can(&y, car) && in_reach(&y.w, &y.r, rivet, gull) && !in_reach(&y.w, &y.r, dozer, gull));
    let out = y.run(40);
    assert!(out.iter().any(|e| matches!(e, Event::Shot { unit, .. } if *unit == rivet)), "shoots out of the hatch");
    assert!(y.u(gull).hp < y.r.kind(y.r.named("gull")).hp);
}

#[test]
fn an_idle_one_comes_back_and_a_marching_one_reacts() {
    let mut y = Yard::new();
    let (guard, bait) = (y.put("flint", 0, 1000, 1000), y.put("skipjack", 1, 1400, 1000));
    let home = y.u(guard).at;
    y.order(bait, Order::Move(Pos { x: 40 * ONE, y: 10 * ONE }));
    y.run(30);
    assert!(y.u(guard).at.x > home.x + ONE, "goes for it");
    y.run(300);
    assert!(y.u(guard).at.dist(home) <= ONE && y.u(guard).fight.target.is_none(), "but not to the end of the world");

    let scout = y.put("rivet", 0, 1000, 3000);
    y.order(scout, Order::AttackMove(Pos { x: 45 * ONE, y: 30 * ONE }));
    y.run(20);
    let at = y.u(scout).at;
    y.put("rivet", 1, at.x * 100 / ONE + 500, 3000);
    y.run(10);
    assert!(y.u(scout).fight.target.is_some());
}

#[test]
fn armour_leaves_one_and_domes_stop_shots_only() {
    let mut y = Yard::new();
    let walls = y.put("landship", 1, 1300, 1000);
    let ship = y.r.named("landship");
    y.r.kinds[usize::from(ship.0)].armour = 90;
    y.r.kinds[usize::from(ship.0)].weapons.clear();
    let rivet = y.put("rivet", 0, 1000, 1000);
    y.order(rivet, Order::Attack(walls));
    assert_eq!(hits(&y.run(20))[0], (walls, 1));
    let dome = |y: &mut Yard| y.w.asks.ail.push((walls, Ailment { what: Affliction::Domed, until: u32::MAX, by: PlayerId(1) }));
    dome(&mut y);
    y.run(20);
    assert!(hits(&y.run(40)).iter().all(|h| h.1 == 0));
    let nipper = y.put("nipper", 0, 1300, 1110);
    y.order(nipper, Order::Attack(walls));
    assert!(hits(&y.run(60)).contains(&(walls, 1)));
}

#[test]
fn those_who_can_not_fight_run_and_come_back() {
    let mut y = Yard::new();
    let mule = y.put("mule", 0, 1000, 1000);
    let home = y.u(mule).at;
    let foe = y.put("facet", 1, 1300, 1000);
    y.order(foe, Order::Attack(mule));
    let out = y.run(24);
    assert_eq!(out.iter().filter(|e| matches!(e, Event::Alarm { player: PlayerId(0), .. })).count(), 1);
    assert!(y.u(mule).at.x < home.x);
    y.w.units.get_mut(foe).unwrap().gone = Some(Gone::Used);
    y.run(100);
    assert!(y.u(mule).at.dist(home) < ONE / 2 && y.u(mule).orders.is_empty());
}

fn battle() -> (Yard, usize) {
    let mut y = Yard::new();
    let kinds: [&[&str]; 2] = [
        &["rivet", "dozer", "rivet", "torcher", "skipjack", "lookout", "kettle", "gull", "landship", "rivet"],
        &["nipper", "snapper", "volt", "flint", "glint", "manta", "sunlance", "aurora", "rosewindow", "nipper"],
    ];
    for i in 0..400 {
        let side = i % 2;
        let nr = i / 2;
        let x = if side == 0 { 1500 - (nr / 25) * 110 } else { 2700 + (nr / 25) * 110 };
        let id = y.put(kinds[side as usize][(nr * 7 % 10) as usize], side as u8, x, 400 + (nr % 25) * 160);
        y.order(id, Order::AttackMove(Pos { x: if side == 0 { 40 } else { 8 } * ONE, y: 24 * ONE }));
    }
    let mut most = 0;
    for t in 0..secs(20) {
        y.tick();
        if t == 60 {
            let targets: BTreeSet<_> = y.w.units.iter().filter_map(|(_, u)| u.fight.target).collect();
            most = targets.len();
        }
    }
    (y, most)
}
#[test]
fn a_battle_spreads_and_is_the_same_twice() {
    let start = std::time::Instant::now();
    let (a, targets) = battle();
    println!("{} of 400 left, {targets} targets, {:?} a tick", a.w.units.len(), start.elapsed() / secs(20));
    assert!(targets > 40, "{targets}");
    assert!(a.w.units.len() < 300);
    let (b, _) = battle();
    assert_eq!(format!("{:?}", a.w.units), format!("{:?}", b.w.units));
}

#[test]
fn a_piledriver_on_the_march_digs_in_and_goes_on() {
    let mut y = Yard::new();
    let gun = y.put("piledriver", 0, 600, 1000);
    let foes = [y.put("bunkhouse", 1, 2000, 1000), y.put("bunkhouse", 1, 2000, 1300)];
    y.order(gun, Order::AttackMove(Pos { x: 30 * ONE, y: 11 * ONE }));
    let mut turns = 0;
    for _ in 0..secs(120) {
        y.tick();
        // The part of lane `rig`: legs up and down in two seconds, up as soon as it is sent somewhere.
        let now = y.w.tick;
        let u = y.w.units.get_mut(gun).unwrap();
        match u.order() {
            _ if u.busy_until > now => {}
            Some(Order::Cast(Ability::Set, _)) => {
                (u.set, u.busy_until) = (!u.set, now + 40);
                u.done();
                turns += 1;
            }
            Some(Order::AttackMove(_)) if u.set => {
                (u.set, u.busy_until) = (false, now + 40);
                turns += 1;
            }
            _ => {}
        }
        if y.u(gun).orders.is_empty() {
            break;
        }
    }
    assert!(foes.iter().all(|f| y.w.units.get(*f).is_none()), "both houses fall");
    assert!(y.u(gun).orders.is_empty() && !y.u(gun).set && turns <= 4, "{turns}");
}
