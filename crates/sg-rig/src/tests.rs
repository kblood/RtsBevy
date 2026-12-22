use super::*;

/// Our lane between a tiny `fight` and a tiny `walk`, so that a neighbour's error is not ours.
struct Yard {
    w: World,
    r: Rules,
    log: Vec<Event>,
}
impl Yard {
    fn new() -> Yard {
        let mut r = sg_rules::rules();
        for k in r.kinds.iter_mut().filter(|k| k.people == People::Rig) {
            k.machine = !matches!(k.key, "rivet" | "torcher" | "lookout" | "bosun");
            k.crew = !k.machine;
            k.hp = k.hp.max(50);
            match k.key {
                "dozer" => (k.salt, k.hp, k.crewed_by) = (150, 260, 1),
                "landship" => k.crewed_by = 4,
                "hoist" => (k.abilities, k.energy, k.speed) = (vec![Ability::Hook], 100, speed(260)),
                "bosun" => (k.abilities, k.energy) = (vec![Ability::Overtime, Ability::Flare], 100),
                "piledriver" => k.abilities = vec![Ability::Set],
                "yard" => (k.speed, k.crewed_by, k.hp) = (speed(100), 0, 1500),
                _ => {}
            }
        }
        r.abilities.clear();
        let seat = |team| Player { salt: 500, room: 100, team, ..Player::default() };
        let mut w = World { map: Map::new(48, 48), players: vec![seat(0), seat(1)], ..World::default() };
        w.known = vec![Known::default(); 2];
        w.sort_grid();
        Yard { w, r, log: Vec::new() }
    }
    fn put(&mut self, key: &str, player: u8, x: i32, y: i32) -> UnitId {
        let new = NewUnit::of(self.r.named(key), PlayerId(player), Pos { x: x * ONE, y: y * ONE });
        let id = self.w.put(&self.r, new);
        let u = self.w.units.get_mut(id).unwrap();
        u.energy = self.r.kind(u.kind).energy * 10;
        u.seen_by = 3;
        id
    }
    fn u(&self, id: UnitId) -> &Unit {
        self.w.units.get(id).unwrap()
    }
    fn order(&mut self, id: UnitId, o: Order) {
        self.w.units.get_mut(id).unwrap().orders = vec![o];
    }
    fn find(&self, key: &str) -> Vec<UnitId> {
        let kind = self.r.named(key);
        self.w.units.iter().filter(|(_, u)| u.kind == kind).map(|r| r.0).collect()
    }
    fn run(&mut self, ticks: u32) {
        for _ in 0..ticks {
            let (w, r) = (&mut self.w, &self.r);
            w.begin();
            step(w, r, &mut self.log);
            let asks = std::mem::take(&mut w.asks);
            w.asks.units = asks.units;
            for h in asks.hurt {
                let u = w.units.get_mut(h.who).unwrap();
                u.hp -= h.damage;
                if u.hp <= 0 {
                    u.gone = Some(Gone::Killed(h.by));
                }
            }
            for (id, a) in asks.ail {
                w.units.get_mut(id).unwrap().ails.push(a);
            }
            for (id, much) in asks.heal {
                let most = r.most_hp(w.units.get(id).unwrap());
                let u = w.units.get_mut(id).unwrap();
                u.hp = (u.hp + much).min(most);
            }
            for (_, u) in w.units.iter_mut() {
                if let Some(Order::Move(p)) = u.order().copied() {
                    if u.at == p { u.done() } else { u.go = Go::To(p, 0) }
                }
            }
            fallen(w, r, &mut self.log);
            for id in w.units.ids() {
                let u = w.units.get(id).unwrap();
                let pace = r.kind(u.kind).speed;
                let at = match u.go {
                    Go::Stay => u.at,
                    Go::To(p, near) if u.at.dist(p) <= near => u.at,
                    Go::To(p, _) => u.at.toward(p, pace),
                    Go::Near(t, near) => match w.units.get(t) {
                        Some(t) if w.gap(r, u, t) > near => u.at.toward(t.at, pace),
                        _ => u.at,
                    },
                    Go::Flung(p, pace) => u.at.toward(p, pace),
                };
                w.units.get_mut(id).unwrap().at = at;
            }
            w.end(r);
        }
    }
    fn hurt(&mut self, who: UnitId, damage: i32) {
        self.w.asks.hurt.push(Hurt { who, by: PlayerId(1), by_unit: None, damage, pure: false });
    }
}

#[test]
fn a_dozer_falls_is_started_again_and_falls_again() {
    let mut y = Yard::new();
    let dozer = y.put("dozer", 0, 20, 20);
    y.hurt(dozer, 9999);
    y.run(1);
    let crew = y.find("rivet");
    assert_eq!(crew.len(), 1);
    assert_eq!(y.u(crew[0]).hp, y.r.kind(y.u(crew[0]).kind).hp / 2);
    let (wreck, row) = y.w.wrecks.iter().next().unwrap();
    assert_eq!((row.salt, row.hp), (60, 86));
    assert_eq!(wreck_near(&y.w, crew[0], 5 * ONE), Some(wreck));
    y.order(crew[0], Order::Man(wreck));
    y.run(100);
    assert!(y.find("dozer").is_empty(), "not before 6 s");
    y.run(60);
    let again = y.find("dozer");
    assert_eq!(again.len(), 1);
    assert_eq!(y.u(again[0]).hp, 104);
    assert!(y.find("rivet").is_empty() && y.w.wrecks.is_empty());
    y.hurt(again[0], 9999);
    y.run(1);
    assert_eq!((y.find("rivet").len(), y.w.wrecks.len()), (1, 1));
    // Left alone, the crew climbs in again by itself.
    y.run(secs(11));
    let again = y.find("dozer");
    assert_eq!((again.len(), y.find("rivet").len(), y.w.wrecks.len()), (1, 0, 0));
    y.hurt(again[0], 9999);
    y.run(1);
    y.hurt(y.find("rivet")[0], 9999);
    y.run(secs(60) - 2);
    assert_eq!(y.w.wrecks.len(), 1);
    y.run(3);
    assert!(y.w.wrecks.is_empty(), "rusted away");
}

#[test]
fn an_enemy_crew_takes_the_wreck_and_goes_on_with_its_orders() {
    let mut y = Yard::new();
    let bertha = y.put("landship", 0, 20, 20);
    y.hurt(bertha, 99999);
    y.run(1);
    assert_eq!(y.find("rivet").len(), 4);
    let thief = y.put("torcher", 1, 25, 20);
    let wreck = y.w.wrecks.ids()[0];
    let away = Pos { x: 40 * ONE, y: 20 * ONE };
    y.w.units.get_mut(thief).unwrap().orders = vec![Order::Man(wreck), Order::Move(away)];
    y.run(200);
    let bertha = y.find("landship");
    assert_eq!(y.u(bertha[0]).player, PlayerId(1));
    assert_eq!(y.u(bertha[0]).orders, vec![Order::Move(away)]);
}

#[test]
fn the_hook_drags_and_ends_beside_the_hoist() {
    let mut y = Yard::new();
    let hoist = y.put("hoist", 0, 10, 10);
    let prey = y.put("snapper", 1, 20, 10);
    y.order(hoist, Order::Cast(Ability::Hook, Target::Unit(prey)));
    y.run(60);
    assert!(y.u(hoist).orders.is_empty() && y.u(hoist).energy < 1000);
    assert!(y.w.gap(&y.r, y.u(hoist), y.u(prey)) <= ONE / 3);
    y.run(60);
    assert!(y.u(prey).rig.drag.is_none() && y.u(hoist).rig.hook.is_none());
    let yard = y.put("yard", 1, 16, 10);
    y.order(hoist, Order::Cast(Ability::Hook, Target::Unit(yard)));
    y.run(1);
    assert!(y.log.contains(&Event::Refused { player: PlayerId(0), why: Refusal::Target }));
}

#[test]
fn a_yard_drives_and_stands_again() {
    let mut y = Yard::new();
    let kind = y.r.named("yard");
    let id = y.put("yard", 0, 10, 10);
    assert!(y.w.map[Tile::new(10, 10)].blocked);
    y.order(id, Order::Build(kind, Tile::new(16, 10)));
    y.run(79);
    assert!(!y.u(id).rig.packed && y.u(id).at.x == 10 * ONE);
    y.run(3);
    assert!(y.u(id).rig.packed && !y.w.map[Tile::new(10, 10)].blocked);
    let hp = y.u(id).hp;
    y.hurt(id, 90);
    y.run(1);
    assert_eq!(y.u(id).hp, hp - 120);
    y.run(300);
    let u = y.u(id);
    assert!(!u.rig.packed && u.rig.folding.is_none() && u.orders.is_empty());
    assert_eq!(u.at, middle_of(Tile::new(16, 10), (4, 4)));
    assert!(y.w.map[Tile::new(16, 10)].blocked);
    // Sent away by a plain Move it packs up by itself, and stays packed.
    y.order(id, Order::Move(Pos { x: 20 * ONE, y: 20 * ONE }));
    y.run(500);
    assert!(y.u(id).rig.packed && y.u(id).orders.is_empty());
    assert!(y.w.map.cells.iter().all(|c| !c.blocked));
    y.order(id, Order::Cast(Ability::Pack, Target::None));
    y.run(82);
    assert!(!y.u(id).rig.packed && y.u(id).orders.is_empty());
}

#[test]
fn a_pump_goes_to_another_vent_and_its_mules_go_along() {
    let mut y = Yard::new();
    let vent = |x| Field { good: Good::Glow, at: Tile::new(x, 10), left: 500, full: 500, used_by: None };
    let (old, new) = (y.w.fields.add(vent(10)), y.w.fields.add(vent(16)));
    let (pump, kind) = (y.put("gluepump", 0, 10, 10), y.r.named("gluepump"));
    y.r.kinds[usize::from(kind.0)].speed = speed(150);
    y.w.fields.get_mut(old).unwrap().used_by = Some(pump);
    let mule = y.put("mule", 0, 12, 12);
    let u = y.w.units.get_mut(mule).unwrap();
    (u.inside, u.orders) = (Some(pump), vec![Order::Harvest(old)]);
    y.order(pump, Order::Build(kind, Tile::new(16, 10)));
    y.run(2);
    assert!(y.u(mule).inside.is_none() && y.u(mule).orders == [Order::Follow(pump)]);
    y.run(300);
    assert_eq!(y.w.fields.get(old).unwrap().used_by, None);
    assert_eq!(y.w.fields.get(new).unwrap().used_by, Some(pump));
    assert_eq!(y.u(mule).orders, [Order::Harvest(new)]);
}

#[test]
fn an_idle_torcher_mends_and_walks_back() {
    let mut y = Yard::new();
    let torcher = y.put("torcher", 0, 10, 10);
    let dozer = y.put("dozer", 0, 14, 10);
    y.w.units.get_mut(dozer).unwrap().hp = 200;
    y.run(400);
    assert_eq!(y.u(dozer).hp, 260);
    assert!((480..500).contains(&y.w.players[0].salt), "{}", y.w.players[0].salt);
    assert_eq!(y.u(torcher).at, Pos { x: 10 * ONE, y: 10 * ONE });
}

#[test]
fn overtime_wears_a_building_down_to_a_quarter_and_legs_take_two_seconds() {
    let mut y = Yard::new();
    let id = y.put("yard", 0, 10, 10);
    y.w.queue.push(Command { tick: 1, by: PlayerId(0), units: vec![id], what: What::Overtime });
    y.run(secs(10));
    assert_eq!(y.u(id).hp, 1350);
    y.run(secs(80));
    assert_eq!((y.u(id).hp, y.u(id).rig.overtime), (375, false));
    let p = y.put("piledriver", 0, 30, 30);
    y.order(p, Order::Cast(Ability::Set, Target::None));
    y.run(39);
    assert!(!y.u(p).set);
    y.run(3);
    assert!(y.u(p).set && y.u(p).orders.is_empty());
    y.order(p, Order::Move(Pos { x: 32 * ONE, y: 30 * ONE }));
    y.run(100);
    assert!(!y.u(p).set && y.u(p).at.x == 32 * ONE);
}

#[test]
fn a_hoist_tows_a_wreck_home_and_comes_back() {
    let mut y = Yard::new();
    y.put("yard", 0, 10, 20);
    let hoist = y.put("hoist", 0, 30, 20);
    let dozer = y.put("dozer", 1, 34, 20);
    y.hurt(dozer, 9999);
    y.run(1);
    y.order(hoist, Order::Move(Pos { x: 34 * ONE, y: 20 * ONE }));
    y.run(50);
    assert!(y.u(hoist).rig.tows.is_some());
    y.run(180);
    let at = y.w.wrecks.iter().next().map(|x| x.1.at.x / ONE);
    assert!(at.is_some_and(|x| x < 18), "{at:?}");
    y.run(200);
    assert!(y.u(hoist).at.x == 34 * ONE && y.u(hoist).rig.tows.is_none());
}

#[test]
fn a_mule_gets_out_of_a_pump_that_falls() {
    let mut y = Yard::new();
    let pump = y.put("gluepump", 0, 20, 20);
    let mule = y.put("mule", 0, 20, 20);
    y.w.units.get_mut(mule).unwrap().inside = Some(pump);
    y.hurt(pump, 9999);
    y.run(1);
    let m = y.u(mule);
    assert!(m.inside.is_none() && m.gone.is_none());
    assert!(m.at.dist(Pos { x: 20 * ONE, y: 20 * ONE }) >= ONE);
}
