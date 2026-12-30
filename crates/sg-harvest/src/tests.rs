use super::*;

const ME: PlayerId = PlayerId(0);

struct Lab {
    w: World,
    rules: Rules,
    out: Vec<Event>,
    /// Who set off when.
    off: Vec<(UnitId, Go, u32)>,
}
/// Turning, starting and giving way take so many ticks of each walk: measured with `sg-walk` on the three maps, 16 Mules at one Yard.
const LOSS: u32 = 9;

impl Lab {
    /// A main building in the middle, eight crystals in a bow to the west of it, a vent in the north, as in `sg-maps`.
    fn new(people: People) -> Lab {
        let mut w = World {
            map: Map::new(48, 48),
            players: vec![Player { people, ..Player::default() }, Player { team: 1, ..Player::default() }],
            ..World::default()
        };
        let rules = sg_rules::rules();
        for (x, y) in [(17, 23), (17, 25), (17, 22), (18, 27), (18, 20), (19, 28), (19, 19), (17, 26)] {
            let f = Field { good: Good::Salt, at: Tile::new(x, y), left: 1500, full: 1500, used_by: None };
            w.block(f.middle(), (1, 1), true);
            w.fields.add(f);
        }
        w.fields.add(Field { good: Good::Glow, at: Tile::new(23, 17), left: 5000, full: 5000, used_by: None });
        let mut lab = Lab { w, rules, out: Vec::new(), off: Vec::new() };
        let main = lab.rules.main_of(people);
        lab.put(main, middle_of(Tile::new(24, 24), (4, 4)));
        lab
    }
    fn put(&mut self, kind: KindId, at: Pos) -> UnitId {
        self.w.put(&self.rules, NewUnit::of(kind, ME, at))
    }
    fn worker(&mut self) -> UnitId {
        let kind = self.rules.worker_of(self.w.player(ME).people);
        self.put(kind, Pos { x: 21 * ONE, y: 24 * ONE })
    }
    fn on_vent(&mut self, key: &str) -> (UnitId, FieldId) {
        let (f, at) = self.w.fields.iter().find(|(_, x)| x.good == Good::Glow).map(|(f, x)| (f, x.middle())).unwrap();
        (self.put(self.rules.named(key), at), f)
    }
    fn order(&mut self, id: UnitId, o: Order) {
        self.w.units.get_mut(id).unwrap().orders = vec![o];
    }
    fn salt(&self, nr: usize) -> FieldId {
        self.w.fields.ids()[nr]
    }
    fn tick(&mut self) {
        self.w.begin();
        step(&mut self.w, &self.rules, &mut self.out);
        for (id, more) in std::mem::take(&mut self.w.asks.heal) {
            self.w.units.get_mut(id).unwrap().hp += more;
        }
        self.walk();
        self.w.end(&self.rules);
    }
    /// A walker without walls: `sg-walk` has its own tests.
    fn walk(&mut self) {
        for id in self.w.units.ids() {
            let u = &self.w.units.get(id).unwrap();
            let (to, near) = match u.go {
                Go::To(to, near) => (to, u.at.dist(to) - near),
                Go::Near(o, g) => {
                    let o = self.w.units.get(o).unwrap();
                    (o.at, gap(&self.rules, u, o) - g)
                }
                _ => continue,
            };
            let (go, now) = (u.go, self.w.tick);
            if !self.off.iter().any(|o| o.0 == id && o.1 == go) {
                self.off.retain(|o| o.0 != id);
                self.off.push((id, go, now));
            }
            let waits = near > 0 && self.off.iter().any(|o| o.0 == id && now < o.2 + LOSS);
            let pace = self.rules.kind(u.kind).speed;
            let u = self.w.units.get_mut(id).unwrap();
            u.walk.there = near <= 0;
            if near > 0 && !waits {
                u.at = u.at.toward(to, pace.min(near));
            }
        }
        self.w.sort_grid();
    }
    fn run(&mut self, seconds: u32) {
        (0..secs(seconds)).for_each(|_| self.tick());
    }
    fn count(&self, key: &str) -> usize {
        let k = self.rules.named(key);
        self.w.units.iter().filter(|(_, u)| u.kind == k).count()
    }
}

/// Four workers at the start, one more every 12 s up to 16, all on salt: what comes in for each salt spent on them.
fn salt_opening(people: People) -> (i32, i32) {
    let mut lab = Lab::new(people);
    let mut made = 0;
    for tick in 0..secs(300) {
        if tick == 0 || (tick % secs(12) == 0 && made < 16) {
            for _ in 0..if tick == 0 { 4 } else { 1 } {
                let (id, f) = (lab.worker(), lab.salt(made % 8));
                lab.order(id, Order::Harvest(f));
                made += 1;
            }
        }
        lab.tick();
    }
    let price = lab.rules.kind(lab.rules.worker_of(people)).salt + lab.reef_price(people);
    (lab.w.player(ME).salt, made as i32 * price)
}
/// The vent with all that belongs to it, for five minutes.
fn glow_opening(people: People) -> (i32, i32) {
    let mut lab = Lab::new(people);
    let worker = lab.rules.kind(lab.rules.worker_of(people)).salt;
    // The Siphon that becomes the Bloom is gone; others only build.
    let (key, hands, price) = match people {
        People::Rig => ("gluepump", 3, 3 * worker),
        People::Brine => ("ventbloom", 0, worker),
        People::Vit => ("still", 1, worker),
    };
    let (_, f) = lab.on_vent(key);
    for _ in 0..hands {
        let id = lab.worker();
        lab.order(id, Order::Harvest(f));
    }
    lab.run(300);
    (lab.w.player(ME).glow, price + lab.rules.kind(lab.rules.named(key)).salt)
}
impl Lab {
    fn reef_price(&self, people: People) -> i32 {
        if people == People::Brine { self.rules.kind(self.rules.named("reef")).salt } else { 0 }
    }
}
#[test]
fn all_three_earn_the_same_for_their_cost() {
    for (what, open) in [("salt", salt_opening as fn(People) -> (i32, i32)), ("glow", glow_opening)] {
        let rates: Vec<i32> = People::ALL
            .into_iter()
            .map(|p| {
                let (got, spent) = open(p);
                let rate = got * 100 / spent;
                println!("{what} {p:?}: {got} for {spent}: {rate} for each 100");
                rate
            })
            .collect();
        let (low, high) = (*rates.iter().min().unwrap(), *rates.iter().max().unwrap());
        // Mules lose ways and lives in whole games, where the Rigfolk earned least while all were equal here (docs/BALANCE.md,
        // "Whole games"). So they may be up to three tenths ahead in this quiet opening; Glow stays equal.
        let tenths = if what == "salt" { 3 } else { 1 };
        assert!((high - low) * 10 <= low * tenths, "{what}: {rates:?}");
    }
}

#[test]
fn a_mule_carries_and_goes_on_when_its_crystal_is_empty() {
    let mut lab = Lab::new(People::Rig);
    let (id, f) = (lab.worker(), lab.salt(2));
    lab.w.fields.get_mut(f).unwrap().left = 12;
    let tile = lab.w.fields.get(f).unwrap().at;
    lab.order(id, Order::Harvest(f));
    lab.run(30);
    assert!(lab.w.fields.get(f).is_none() && !lab.w.map[tile].blocked);
    assert!(lab.out.iter().any(|e| matches!(e, Event::Empty { .. })));
    assert!(lab.w.player(ME).salt >= 28, "{}", lab.w.player(ME).salt);
    assert_eq!(a_minute(&lab.w, ME).0, lab.w.player(ME).salt);
    // Without a Yard it keeps its box and waits.
    let yard = lab.w.units.ids()[0];
    lab.w.units.get_mut(yard).unwrap().rig.packed = true;
    let had = lab.w.player(ME).salt;
    lab.run(20);
    assert_eq!((lab.w.player(ME).salt, lab.w.units.get(id).unwrap().harvest.load), (had, 8));
}
#[test]
fn workers_spread_over_the_crystals() {
    for people in People::ALL {
        let mut lab = Lab::new(people);
        let f = lab.salt(3);
        for _ in 0..6 {
            let id = lab.worker();
            lab.order(id, Order::Harvest(f));
        }
        lab.run(20);
        for f in lab.w.fields.ids() {
            let reef = board::reef_kind(&lab.rules);
            assert!(lab.w.units.iter().filter(|(_, u)| board::field_of(reef, u) == Some(f)).count() <= 2, "{people:?}");
        }
        assert_eq!(need(&lab.w, &lab.rules, ME)[0], Need { salt: 6, salt_most: 16, ..need(&lab.w, &lab.rules, ME)[0] }, "{people:?}");
        assert!(lab.w.player(ME).salt > 0);
    }
}
#[test]
fn a_third_worker_brings_a_little_and_queued_orders_get_their_turn() {
    for people in [People::Rig, People::Vit] {
        let got: Vec<i32> = [2, 3]
            .into_iter()
            .map(|n| {
                let mut lab = Lab::new(people);
                let only = lab.salt(0);
                for f in lab.w.fields.ids().into_iter().filter(|f| *f != only) {
                    lab.w.fields.get_mut(f).unwrap().left = 0;
                }
                let ids: Vec<UnitId> = (0..n).map(|_| lab.worker()).collect();
                ids.iter().for_each(|id| lab.order(*id, Order::Harvest(only)));
                lab.run(60);
                let had = lab.w.player(ME).salt;
                lab.w.units.get_mut(ids[0]).unwrap().orders.push(Order::Hold);
                lab.run(10);
                assert_eq!(lab.w.units.get(ids[0]).unwrap().orders, [Order::Hold], "{people:?}");
                had
            })
            .collect();
        println!("{people:?}: two at a crystal {}, three {}", got[0], got[1]);
        assert!(got[1] > got[0] && got[1] * 2 < got[0] * 3, "{people:?} {got:?}");
    }
}
#[test]
fn mules_follow_their_yard() {
    let mut lab = Lab::new(People::Rig);
    let (id, f) = (lab.worker(), lab.salt(0));
    let new = lab.w.fields.add(Field { good: Good::Salt, at: Tile::new(44, 40), left: 500, full: 500, used_by: None });
    lab.order(id, Order::Harvest(f));
    lab.run(12);
    let yard = lab.w.units.ids()[0];
    let u = lab.w.units.get_mut(yard).unwrap();
    u.at = middle_of(Tile::new(38, 40), (4, 4));
    u.was = u.at;
    lab.run(30);
    assert_eq!(lab.w.units.get(id).unwrap().order(), Some(&Order::Harvest(new)));
}
#[test]
fn a_mule_in_a_pump_can_be_called_out_and_survives_its_end() {
    for order in [Some(Order::Hold), None, Some(Order::Harvest(FieldId(1)))] {
        let mut lab = Lab::new(People::Rig);
        let (pump, vent) = lab.on_vent("gluepump");
        let id = lab.worker();
        lab.order(id, Order::Harvest(vent));
        while lab.w.units.get(id).unwrap().inside.is_none() {
            lab.tick();
        }
        assert_eq!(lab.w.units.get(id).unwrap().inside, Some(pump));
        if let Some(o) = order {
            lab.order(id, o);
        } else {
            lab.w.units.get_mut(pump).unwrap().gone = Some(Gone::Killed(PlayerId(1)));
        }
        lab.run(1);
        let u = lab.w.units.get(id).unwrap();
        assert!(u.inside.is_none() && lab.w.map.walkable(u.at.tile()));
        // Without a pump it takes salt.
        lab.run(15);
        assert_eq!(lab.w.player(ME).salt > 0, order != Some(Order::Hold));
    }
}
#[test]
fn a_reef_becomes_a_siphon_again() {
    let mut lab = Lab::new(People::Brine);
    let ids = [lab.worker(), lab.worker()];
    let f = lab.salt(0);
    for id in ids {
        lab.order(id, Order::Harvest(f));
    }
    lab.run(20);
    assert_eq!((lab.count("reef"), lab.count("siphon")), (2, 0));
    // Torn down by its player: `base` says no more than this.
    let reef = lab.w.units.iter().find(|(_, u)| u.kind == lab.rules.named("reef")).unwrap().0;
    lab.w.units.get_mut(reef).unwrap().gone = Some(Gone::Used);
    lab.run(2);
    assert_eq!((lab.count("reef"), lab.count("siphon")), (1, 1));
    lab.w.fields.get_mut(f).unwrap().left = 8;
    lab.run(6);
    // Two Siphons now; one goes on to the next crystal, one stays to build.
    assert!(lab.w.fields.get(f).is_none());
    lab.run(10);
    assert_eq!((lab.count("reef"), lab.count("siphon")), (1, 1));
}
#[test]
fn a_gleaner_needs_a_mirror() {
    let mut lab = Lab::new(People::Vit);
    let far = Tile::new(4, 24);
    let f = lab.w.fields.add(Field { good: Good::Salt, at: far, left: 500, full: 500, used_by: None });
    let id = lab.worker();
    lab.order(id, Order::Harvest(f));
    lab.run(15);
    assert_eq!(lab.w.player(ME).salt, 0);
    let mirror = lab.rules.named("mirror");
    lab.put(mirror, Tile::new(10, 30).middle());
    lab.run(15);
    assert!(lab.w.player(ME).salt > 0);
    assert_eq!(lab.w.units.get(id).unwrap().order(), Some(&Order::Harvest(f)));
}
#[test]
fn only_the_rigfolk_take_scrap() {
    let wreck = |lab: &mut Lab| {
        let at = Pos { x: 24 * ONE, y: 31 * ONE };
        lab.w.wrecks.add(Wreck { kind: KindId(5), player: PlayerId(1), at, face: at, hp: 50, salt: 20, since: 0, started: 0, by: None })
    };
    for people in People::ALL {
        let mut lab = Lab::new(people);
        let (id, r) = (lab.worker(), wreck(&mut lab));
        lab.w.units.get_mut(id).unwrap().harvest.stays = true;
        lab.w.fields = Table::default();
        lab.order(id, Order::Scrap(r));
        lab.run(40);
        let left = lab.w.wrecks.get(r).map_or(0, |w| w.salt);
        assert_eq!((left, lab.w.player(ME).salt), if people == People::Rig { (0, 20) } else { (20, 0) });
    }
}
#[test]
fn new_ones_begin_by_themselves_and_those_told_to_stand_do_not() {
    for people in People::ALL {
        let mut lab = Lab::new(people);
        let ids = [lab.worker(), lab.worker(), lab.worker()];
        lab.w.now.clear();
        lab.w.queue.push(Command { tick: 1, by: ME, units: vec![ids[0]], what: What::Stop });
        lab.run(25);
        let stood = lab.w.units.get(ids[0]).unwrap();
        assert!(stood.orders.is_empty(), "{people:?}");
        assert!(lab.w.player(ME).salt > 0, "{people:?}");
    }
}
#[test]
fn a_mule_cut_off_from_its_yard_puts_nothing_down_and_stands_instead_of_trying_forever() {
    let mut lab = Lab::new(People::Rig);
    let yard = lab.w.units.ids()[0];
    // A moat of deep water between the Yard and the Mule: no way on foot.
    for y in 0..48 {
        for x in 30..32 {
            let nr = lab.w.map.nr(Tile::new(x, y));
            lab.w.map.cells[nr].ground = Ground::Deep;
        }
    }
    lab.w.map.changes += 1;
    let id = lab.worker();
    {
        let u = lab.w.units.get_mut(id).unwrap();
        u.at = Pos { x: 36 * ONE, y: 24 * ONE };
        (u.harvest.load, u.harvest.good, u.harvest.home) = (8, Some(Good::Salt), Some(yard));
        // Stuck for longer than it gives up.
        u.walk.stuck = GIVE_UP;
    }
    lab.order(id, Order::Harvest(lab.salt(2)));
    lab.tick();
    let u = lab.w.units.get(id).unwrap();
    assert!(u.go == Go::Stay && u.order().is_none(), "the Mule still goes to its Yard: {:?}", u.go);
    assert_eq!(u.harvest.load, 8, "the box is kept");
}
#[test]
fn a_mule_sent_home_over_a_moat_drops_the_order_at_once_and_does_not_set_off_again() {
    let mut lab = Lab::new(People::Rig);
    let yard = lab.w.units.ids()[0];
    for y in 0..48 {
        for x in 30..32 {
            let nr = lab.w.map.nr(Tile::new(x, y));
            lab.w.map.cells[nr].ground = Ground::Deep;
        }
    }
    lab.w.map.changes += 1;
    let id = lab.worker();
    {
        let u = lab.w.units.get_mut(id).unwrap();
        u.at = Pos { x: 36 * ONE, y: 24 * ONE };
        (u.harvest.load, u.harvest.good, u.harvest.home) = (8, Some(Good::Salt), Some(yard));
    }
    // Told to return, with no walk stuck yet: the way is asked for at once, not after the walk has given up.
    lab.order(id, Order::Return);
    lab.tick();
    let u = lab.w.units.get(id).unwrap();
    assert!(u.go == Go::Stay && u.order().is_none(), "the Mule sets off for a Yard it cannot reach: {:?} {:?}", u.go, u.orders);
    for _ in 0..secs(20) {
        lab.tick();
    }
    let u = lab.w.units.get(id).unwrap();
    assert!(u.go == Go::Stay && u.order().is_none(), "later: {:?} {:?}", u.go, u.orders);
    assert_eq!(u.harvest.load, 8, "the box is kept");
}
