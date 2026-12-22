//! Every promise of docs/ROSTER.md about the Brine, tried out in a small world run through the whole of `sg_sim::step`.
//! `cargo run -p sg-sim --example prove_brine`. Fails when one of them doesn't hold.

use sg_contract::*;
use sg_sim::duel;

const ME: PlayerId = PlayerId(0);
const FOE: PlayerId = PlayerId(1);

struct Lab {
    w: World,
    r: Rules,
    log: Vec<(u32, Event)>,
}
fn at(x: i32, y: i32) -> Pos {
    Tile::new(x as u8, y as u8).middle()
}
impl Lab {
    /// Flat ground 64 x 44, nobody there, the sea out for good.
    fn new() -> Lab {
        let r = sg_rules::rules();
        let (a, b) = (vec![(1, r.named("nipper"))], vec![(1, r.named("rivet"))]);
        let mut w = duel::field(&r, [&a, &b], 7, 0);
        let all: Vec<UnitId> = w.units.iter().map(|u| u.0).collect();
        w.units.retain(|id, _| !all.contains(&id));
        for p in &mut w.players {
            (p.salt, p.glow) = (5000, 5000);
        }
        // In the arena idle ones march off against each other.
        w.level = "lab".into();
        let mut l = Lab { w, r, log: Vec::new() };
        // Who has no building is out: one for each in a corner.
        l.put("kelpbed", ME, 61, 2);
        l.put("bunkhouse", FOE, 61, 41);
        l
    }
    fn put(&mut self, key: &str, p: PlayerId, x: i32, y: i32) -> UnitId {
        let kind = self.r.named(key);
        let t = Tile::new(x as u8, y as u8);
        let at = self.r.kind(kind).size.map_or(t.middle(), |s| middle_of(t, s));
        self.w.put(&self.r, NewUnit::of(kind, p, at))
    }
    /// One that stands still and does nothing back.
    fn doll(&mut self, key: &str, x: i32, y: i32) -> UnitId {
        let id = self.put(key, FOE, x, y);
        self.still(id);
        id
    }
    fn still(&mut self, id: UnitId) {
        if let Some(u) = self.w.units.get_mut(id) {
            u.ails.push(Ailment { what: Affliction::Stunned, until: u32::MAX, by: FOE });
        }
    }
    fn run(&mut self, ticks: u32) {
        for _ in 0..ticks {
            let out = sg_sim::step(&mut self.w, &self.r);
            let now = self.w.tick;
            self.log.extend(out.into_iter().map(|e| (now, e)));
        }
    }
    /// Until it is so, and after how many ticks.
    fn until(&mut self, most: u32, so: impl Fn(&Lab) -> bool) -> Option<u32> {
        for n in 0..most {
            if so(self) {
                return Some(n);
            }
            self.run(1);
        }
        None
    }
    fn say(&mut self, units: &[UnitId], what: What) {
        self.w.queue.push(Command { tick: self.w.tick + 1, by: ME, units: units.to_vec(), what });
    }
    fn order(&mut self, id: UnitId, order: Order) {
        self.say(&[id], What::Order { order, queue: false });
    }
    fn u(&self, id: UnitId) -> &Unit {
        self.w.units.get(id).expect("gone")
    }
    fn hp(&self, id: UnitId) -> i32 {
        self.w.units.get(id).map_or(0, |u| u.hp + u.shield)
    }
    fn fill(&mut self, id: UnitId) {
        if let Some(u) = self.w.units.get_mut(id) {
            u.energy = 2000;
        }
    }
    fn many(&self, key: &str) -> usize {
        let k = self.r.named(key);
        self.w.units.iter().filter(|(_, u)| u.kind == k && u.finished()).count()
    }
    fn learn(&mut self, key: &str, level: u8) {
        let nr = self.r.upgrade(key).expect(key);
        self.w.players[0].learnt[usize::from(nr.0)] = level;
    }
    fn wet_tiles(&self) -> usize {
        self.w.map.cells.iter().filter(|c| c.wet).count()
    }
    /// How far the wet ground reaches from the middle to the right, in tiles.
    fn wet_reach(&self, x: i32, y: i32) -> i32 {
        (0..40).take_while(|d| self.w.map.at(x + d, y).is_some_and(|t| self.w.map[t].wet)).count() as i32
    }
    fn high(&mut self) {
        (self.w.tide.high, self.w.tide.turns) = (true, u32::MAX);
    }
    fn paint(&mut self, x: std::ops::Range<i32>, so: impl Fn(&mut Cell)) {
        for t in self.w.map.tiles() {
            if x.contains(&i32::from(t.x)) {
                so(&mut self.w.map[t]);
            }
        }
        self.w.map.changes += 1;
    }
}

struct Book {
    bad: usize,
}
impl Book {
    fn is(&mut self, what: &str, ok: bool, how: String) {
        self.bad += usize::from(!ok);
        println!("{} {what}: {how}", if ok { "ok  " } else { "BAD " });
    }
}

fn main() -> std::process::ExitCode {
    let mut b = Book { bad: 0 };
    if std::env::args().any(|a| a == "--look") {
        let mut l = Lab::new();
        let v = l.put("siphon", ME, 20, 20);
        let foe = l.doll("bunkhouse", 24, 20);
        l.order(v, Order::Attack(foe));
        for _ in 0..12 {
            l.run(HZ);
            let u = l.u(v);
            println!("{:?} go {:?} orders {:?} target {:?} post {:?} hint {:?}", u.at, u.go, u.orders, u.fight.target, u.fight.post, u.fight.hint);
        }
        return std::process::ExitCode::SUCCESS;
    }
    tide(&mut b);
    wet(&mut b);
    ways(&mut b);
    eggs(&mut b);
    buildings(&mut b);
    growth(&mut b);
    bites(&mut b);
    swarm(&mut b);
    set(&mut b);
    arms(&mut b);
    flyers(&mut b);
    upgrades(&mut b);
    println!("{} promises broken", b.bad);
    std::process::ExitCode::from(u8::from(b.bad > 0))
}

fn tide(b: &mut Book) {
    let mut l = Lab::new();
    l.w.tide = Tide::default();
    l.run(secs(140));
    let turns: Vec<u32> = l.log.iter().filter(|e| matches!(e.1, Event::Tide { .. })).map(|e| e.0 / HZ).collect();
    b.is("tide 45 s low, 20 s high", turns == [45, 65, 110, 130], format!("turns at {turns:?} s"));
    let mut l = Lab::new();
    l.w.tide = Tide::default();
    let altar = l.put("moonaltar", ME, 20, 20);
    l.run(5);
    l.order(altar, Order::Cast(Ability::CallTide, Target::None));
    l.run(5);
    b.is("Moon Altar calls the tide", l.w.tide.high, format!("high {} at tick {}", l.w.tide.high, l.w.tick));
    let ends = l.until(secs(60), |l| !l.w.tide.high);
    b.is("a called tide is a whole one", ends.is_some_and(|t| t > secs(18)), format!("ends after {ends:?} ticks"));
}

fn wet(b: &mut Book) {
    for (key, tiles) in [("wellspring", 7), ("tidespire", 5), ("leviathan", 4)] {
        let mut l = Lab::new();
        l.put(key, ME, 24, 22);
        l.run(40);
        let (low, all) = (l.wet_reach(24, 22), l.wet_tiles());
        l.high();
        l.run(secs(8));
        let (high, all_high) = (l.wet_reach(24, 22), l.wet_tiles());
        l.w.tide.high = false;
        l.run(secs(8));
        let back = l.wet_reach(24, 22);
        let ok = (low - tiles).abs() <= 1 && (high - 2 * tiles).abs() <= 1 && back == low;
        b.is(&format!("{key}: wet ground, twice at high tide"), ok, format!("reach {low} -> {high} -> {back} tiles, {all} -> {all_high} tiles in all"));
    }
    for high in [false, true] {
        let mut l = Lab::new();
        l.put("wellspring", ME, 24, 22);
        let (home, dry) = (l.put("bulwark", ME, 28, 22), l.put("bulwark", ME, 50, 40));
        for id in [home, dry] {
            l.w.units.get_mut(id).unwrap().hp = 100;
        }
        if high {
            l.high();
        }
        l.run(secs(20));
        let (x, y) = (l.hp(home) - 100, l.hp(dry) - 100);
        b.is(&format!("wet ground heals (high {high})"), y == 0 && x >= if high { 110 } else { 50 }, format!("+{x} of 310 in 20 s, dry +{y}"));
    }
}

fn way_of(l: &mut Lab, id: UnitId, ticks: u32) -> i32 {
    let from = l.u(id).at;
    let to = Pos { x: from.x + 30 * ONE, y: from.y };
    l.order(id, Order::Move(to));
    l.run(ticks);
    l.u(id).at.dist(from)
}
fn ways(b: &mut Book) {
    // Speed on wet ground and in basins.
    let speed = |wets: bool, high: bool, basin: bool, key: &str| {
        let mut l = Lab::new();
        if basin {
            l.paint(0..64, |c| c.ground = Ground::Basin);
        }
        if wets {
            l.put("wellspring", ME, 14, 14);
        }
        if high {
            l.high();
        }
        let id = l.put(key, ME, 10, 18);
        l.run(5);
        way_of(&mut l, id, 40)
    };
    for key in ["nipper", "snapper"] {
        let v = [speed(false, false, false, key), speed(true, false, false, key), speed(false, true, true, key), speed(true, true, false, key)];
        b.is(&format!("{key}: quicker on wet ground and at high tide"), v[1] > v[0] && v[3] > v[0] && (v[2] > v[0]) == (key == "nipper"), format!("dry {}, wet {}, basin at high tide {}, wet at high tide {}", v[0], v[1], v[2], v[3]));
    }
    let rivet = [false, true].map(|high| {
        let mut l = Lab::new();
        l.paint(0..64, |c| c.ground = Ground::Basin);
        if high {
            l.high();
        }
        let id = l.put("rivet", FOE, 10, 18);
        let from = l.u(id).at;
        l.w.units.get_mut(id).unwrap().orders.push(Order::Move(at(40, 18)));
        l.run(40);
        l.u(id).at.dist(from)
    });
    b.is("others wade at 60 %", rivet[1] * 100 / rivet[0].max(1) <= 65, format!("{} -> {}", rivet[0], rivet[1]));
    for (key, over) in [("nipper", true), ("volt", true), ("courser", true), ("nautilus", true), ("leviathan", true), ("snapper", false), ("urchin", false)] {
        let mut l = Lab::new();
        l.paint(20..26, |c| c.ground = Ground::Deep);
        let id = l.put(key, ME, 16, 20);
        l.order(id, Order::Move(at(30, 20)));
        l.run(secs(14));
        let x = l.u(id).at.x / ONE;
        b.is(&format!("{key} swims: {over}"), (x >= 28) == over, format!("is at x {x}, the sea from 20 to 26"));
    }
    let mut l = Lab::new();
    l.paint(20..64, |c| c.level = 1);
    let (ink, nip) = (l.put("inkweaver", ME, 16, 20), l.put("nipper", ME, 16, 24));
    l.order(ink, Order::Move(at(28, 20)));
    l.order(nip, Order::Move(at(28, 24)));
    l.run(secs(14));
    let (x, y) = (l.u(ink).at.x / ONE, l.u(nip).at.x / ONE);
    b.is("Inkweaver climbs cliffs, a Nipper doesn't", x >= 27 && y < 20, format!("at x {x} and {y}, the cliff at 20"));
}

fn eggs(b: &mut Book) {
    let mut l = Lab::new();
    l.w.tide = Tide::default();
    l.put("wellspring", ME, 14, 22);
    l.put("kelpbed", ME, 20, 10);
    l.put("kelpbed", ME, 24, 10);
    l.put("moonaltar", ME, 30, 10);
    let mut halls = Vec::new();
    for (i, k) in ["broodpool", "grotto", "abyss", "driftnest"].into_iter().enumerate() {
        halls.push((k, l.put(k, ME, 24 + 7 * i as i32, 22)));
    }
    for i in 0..6 {
        l.put("kelpbed", ME, 20 + 4 * i, 36);
    }
    l.run(2);
    let spring = l.w.units.iter().find(|u| l.r.kind(u.1.kind).main).unwrap().0;
    let siphon = l.r.named("siphon");
    l.say(&[spring], What::Make { kind: siphon, one: true });
    let mut asked = vec!["siphon"];
    for (k, id) in &halls {
        let k = l.r.named(k);
        let all: Vec<KindId> = l.r.made_by(k).collect();
        for kind in all {
            asked.push(l.r.kind(kind).key);
            l.say(&[*id], What::Make { kind, one: true });
        }
    }
    l.run(secs(15));
    b.is("a Siphon does not wait for the sea", l.many("siphon") == 1, format!("{} after 15 s at low tide", l.many("siphon")));
    l.run(secs(29));
    let early: usize = asked.iter().skip(1).map(|k| l.many(k)).sum();
    b.is("eggs wait for high tide", early == 0, format!("{early} hatched before 44 s"));
    l.run(secs(3));
    let made: Vec<String> = asked.iter().map(|k| format!("{k} {}", l.many(k))).collect();
    let when: Vec<u32> = l.log.iter().filter(|e| matches!(e.1, Event::Hatched { .. })).map(|e| e.0).collect();
    b.is("two Nippers in each egg", l.many("nipper") == 2, made.join(", "));
    b.is("all that are ripe hatch together", when.len() == 5 && when[1..].iter().all(|t| *t == when[1]), format!("hatched at ticks {when:?}"));
    l.run(secs(68));
    let short: Vec<&&str> = asked.iter().filter(|k| l.many(k) == 0).collect();
    b.is("all fourteen can be made", asked.len() == 14 && short.is_empty(), format!("{} asked for, missing after two tides: {short:?}", asked.len()));
}

fn buildings(b: &mut Book) {
    let mut l = Lab::new();
    l.put("wellspring", ME, 20, 22);
    l.put("tidespire", ME, 30, 22);
    let vent = l.w.fields.add(Field { good: Good::Glow, at: Tile::new(50, 30), left: 5000, full: 5000, used_by: None });
    let salt = l.w.fields.add(Field { good: Good::Salt, at: Tile::new(12, 30), left: 200, full: 200, used_by: None });
    l.w.map[Tile::new(12, 30)].blocked = true;
    // Room for everything.
    l.high();
    l.run(secs(5));
    let list = [("kelpbed", 24, 18), ("broodpool", 30, 26), ("grotto", 30, 18), ("abyss", 26, 26), ("driftnest", 34, 22), ("moonaltar", 22, 28), ("tidespire", 16, 20), ("stinger", 16, 24), ("ventbloom", 50, 30), ("wellspring", 44, 12)];
    for (key, x, y) in list {
        let s = l.put("siphon", ME, 26, 22);
        let kind = l.r.named(key);
        l.order(s, Order::Build(kind, Tile::new(x, y)));
        let before = l.many(key);
        let sites = l.w.units.iter().filter(|u| u.1.kind == kind).count();
        let sat = l.until(secs(25), |l| l.w.units.iter().filter(|u| u.1.kind == kind).count() > sites);
        let gone = l.w.units.get(s).is_none();
        l.run(l.r.kind(kind).time + 20);
        let no: Vec<&Event> = l.log.iter().map(|e| &e.1).filter(|e| matches!(e, Event::Refused { .. })).collect();
        b.is(&format!("a Siphon becomes a {key}"), l.many(key) == before + 1 && gone, format!("placed after {sat:?}, siphon used up {gone}, refused {no:?}"));
        l.log.clear();
    }
    let s = l.put("siphon", ME, 40, 38);
    l.order(s, Order::Build(l.r.named("broodpool"), Tile::new(50, 38)));
    l.run(secs(12));
    b.is("buildings need wet ground", l.many("broodpool") == 1 && l.w.units.get(s).is_some(), format!("{:?}", l.log.iter().find(|e| matches!(e.1, Event::Refused { .. }))));
    let glow = l.w.players[0].glow;
    l.run(secs(30));
    b.is("Vent Bloom pumps by itself", l.w.players[0].glow > glow, format!("+{} Glow in 30 s, vent used by {:?}", l.w.players[0].glow - glow, l.w.fields.get(vent).and_then(|f| f.used_by)));
    let s = l.put("siphon", ME, 14, 32);
    l.order(s, Order::Harvest(salt));
    l.run(secs(14));
    let (reefs, had) = (l.many("reef"), l.w.players[0].salt);
    l.run(secs(30));
    let got = l.w.players[0].salt - had;
    b.is("a Siphon becomes a Reef that pays", reefs == 1 && got > 0, format!("{reefs} reef, +{got} Salt in 30 s"));
    let siphons = l.many("siphon");
    l.run(secs(130));
    b.is("an empty crystal gives the Siphon back", l.many("reef") == 0 && l.many("siphon") > siphons, format!("{} reefs, siphons {siphons} -> {}", l.many("reef"), l.many("siphon")));
    let room = l.w.players[0].room;
    l.run(1);
    b.is("Kelp and springs give food", room == 44, format!("room {room} of two springs and two beds"));
}

fn growth(b: &mut Book) {
    let mut l = Lab::new();
    let s = l.put("snapper", ME, 20, 20);
    let (hp, dmg) = (l.r.most_hp(l.u(s)), l.r.damage_of(l.u(s), l.w.player(ME), &l.r.kind(l.u(s).kind).weapons[0]));
    let at = l.until(secs(200), |l| l.u(s).age == 1);
    l.run(20);
    let (hp1, dmg1) = (l.r.most_hp(l.u(s)), l.r.damage_of(l.u(s), l.w.player(ME), &l.r.kind(l.u(s).kind).weapons[0]));
    b.is("who lives long is Grown", at.is_some() && hp1 > hp && dmg1 > dmg, format!("after {:?} s, health {hp} -> {hp1} (has {}), damage {dmg} -> {dmg1}", at.map(|t| t / HZ), l.hp(s)));
    l.run(secs(400));
    let home = l.u(s).age;
    for i in 0..3 {
        let d = l.doll("rivet", 24, 18 + i);
        l.w.units.get_mut(d).unwrap().hp = 10;
    }
    l.run(secs(25));
    let u = l.u(s);
    b.is("nobody becomes an Elder without a fight, but with one", home == 1 && u.age == 2, format!("age {home} after 10 min in peace, {} after {} kills", u.age, u.fight.kills));
}

/// Damage a second of one against a doll at distance `gap`, and whether it hit at all.
fn blow(key: &str, on: &str, seconds: u32) -> i32 {
    let mut l = Lab::new();
    let me = l.put(key, ME, 20, 20);
    let foe = l.doll(on, 24, 20);
    let most = l.hp(foe);
    // Workers only go for what is seen.
    l.run(2);
    if l.r.kind(l.u(me).kind).size.is_none() {
        l.order(me, Order::Attack(foe));
    }
    l.run(secs(seconds));
    most - l.hp(foe)
}
fn bites(b: &mut Book) {
    for key in ["siphon", "nipper", "snapper", "urchin", "volt", "courser", "bulwark", "angler", "inkweaver", "nautilus", "puffer", "manta", "leviathan", "stinger"] {
        let got = blow(key, "landship", 10);
        b.is(&format!("{key} hurts a unit on the ground"), got > 0, format!("{got} in 10 s"));
        let got = blow(key, "bunkhouse", 10);
        b.is(&format!("{key} hurts a building"), got > 0, format!("{got} in 10 s"));
    }
    for (key, can) in [("snapper", true), ("volt", true), ("manta", true), ("stinger", true), ("nipper", false), ("nautilus", false), ("puffer", false)] {
        let got = blow(key, "dredger", 8);
        b.is(&format!("{key} shoots at flyers: {can}"), (got > 0) == can, format!("{got} in 8 s"));
    }
}

fn swarm(b: &mut Book) {
    // Urchin.
    let mut l = Lab::new();
    let u = l.put("urchin", ME, 20, 20);
    let foes: Vec<UnitId> = [(25, 20), (25, 21), (26, 20)].map(|(x, y)| l.doll("dozer", x, y)).to_vec();
    let most: i32 = foes.iter().map(|f| l.hp(*f)).sum();
    l.order(u, Order::AttackMove(at(30, 20)));
    l.run(secs(5));
    let hit = foes.iter().filter(|f| l.hp(**f) < l.r.most_hp(l.u(**f))).count();
    b.is("Urchin rolls in and bursts among several", l.w.units.get(u).is_none() && hit >= 2, format!("{hit} hit, {} in all", most - foes.iter().map(|f| l.hp(*f)).sum::<i32>()));
    // Volteel.
    for wets in [false, true] {
        let mut l = Lab::new();
        if wets {
            l.put("wellspring", ME, 24, 26);
            l.high();
        }
        let v = l.put("volt", ME, 18, 20);
        let step = if wets { 3 } else { 1 };
        let foes: Vec<UnitId> = (0..4).map(|i| l.doll("landship", 22 + i * (step + 1), 20)).collect();
        let full: Vec<i32> = foes.iter().map(|f| l.hp(*f)).collect();
        l.order(v, Order::Attack(foes[0]));
        l.run(secs(3));
        let lost: Vec<i32> = foes.iter().zip(full).map(|(f, h)| h - l.hp(*f)).collect();
        let hit = lost.iter().filter(|x| **x > 0).count();
        b.is(&format!("Volteel jumps to the next two, {}", if wets { "further on wet ground" } else { "near ones" }), hit == 3, format!("lost {lost:?}, {} tiles apart", step + 1));
    }
    // Courser.
    let mut l = Lab::new();
    let c = l.put("courser", ME, 18, 20);
    for y in 18..23 {
        l.doll("dozer", 22, y);
    }
    let rear = l.doll("lookout", 24, 20);
    l.order(c, Order::AttackMove(at(30, 20)));
    let hit = l.until(secs(4), |l| l.u(c).at.x > 23 * ONE);
    l.run(20);
    b.is("Courser leaps over the front into the rear", hit.is_some() && l.hp(rear) < l.r.kind(l.r.named("lookout")).hp, format!("behind it after {hit:?} ticks, the Lookout has {}", l.hp(rear)));
}

fn set(b: &mut Book) {
    let hurt = |set: bool| {
        let mut l = Lab::new();
        let u = l.put("bulwark", ME, 20, 20);
        if set {
            l.order(u, Order::Cast(Ability::Set, Target::None));
            l.run(30);
        } else {
            l.still(u);
        }
        let was = l.hp(u);
        for i in 0..4 {
            l.put("skipjack", FOE, 23, 18 + i);
        }
        l.run(secs(4));
        (was - l.hp(u), l.u(u).set)
    };
    let (open, shut) = (hurt(false), hurt(true));
    b.is("a shut Bulwark takes a third", shut.1 && open.0 > 0 && shut.0 * 100 / open.0 <= 45, format!("{} open, {} shut in 4 s", open.0, shut.0));
    let mut l = Lab::new();
    let a = l.put("angler", ME, 20, 20);
    l.order(a, Order::Cast(Ability::Set, Target::None));
    l.run(secs(5));
    let (set, hidden) = (l.u(a).set, l.u(a).hidden);
    let foe = l.put("dozer", FOE, 26, 20);
    let full = l.hp(foe);
    l.w.units.get_mut(foe).unwrap().orders.push(Order::AttackMove(at(14, 20)));
    l.run(10);
    let seen = l.u(a).seen_by & FOE.bit() != 0;
    let bit = l.until(secs(6), |l| l.log.iter().any(|e| matches!(&e.1, Event::Hit { on: Some(x), damage, .. } if *x == foe && *damage >= 100)));
    b.is("Angler buries itself and is hidden", set && hidden && !seen, format!("set {set}, hidden {hidden}, seen by the enemy {seen}"));
    b.is("... and rises for one enormous bite", bit.is_some(), format!("after {bit:?} ticks, Dozer {full} -> {}", l.hp(foe)));
    for who in ["bosun", "signal", "facet", "oculus"] {
        let mut l = Lab::new();
        let a = l.put("angler", ME, 20, 20);
        l.order(a, Order::Cast(Ability::Set, Target::None));
        l.run(secs(4));
        let s = l.put(who, FOE, 24, 20);
        l.run(10);
        let seen = l.u(a).seen_by & FOE.bit() != 0;
        b.is(&format!("{who} beside a buried Angler"), seen == (who != "bosun"), format!("seen {seen}, {}", l.hp(s)));
    }
}

fn arms(b: &mut Book) {
    let mut l = Lab::new();
    let i = l.put("inkweaver", ME, 20, 20);
    let foe = l.put("lookout", FOE, 28, 20);
    l.run(2);
    l.order(i, Order::Cast(Ability::Ink, Target::Place(at(28, 20))));
    let blind = l.until(secs(8), |l| l.u(foe).has(Affliction::Blinded, l.w.tick));
    l.run(5);
    let hp = l.hp(i);
    // Three tiles away: out of sight.
    l.w.units.get_mut(i).unwrap().at = at(23, 20);
    l.order(i, Order::Hold);
    l.run(secs(5));
    b.is("ink blinds, for ten seconds", blind.is_some() && l.hp(i) >= hp, format!("after {blind:?} ticks, a Lookout inside took {} off the Inkweaver five tiles away", hp - l.hp(i)));
    let mut l = Lab::new();
    let i = l.put("inkweaver", ME, 20, 20);
    let foe = l.put("dozer", FOE, 24, 20);
    l.fill(i);
    l.run(2);
    l.order(i, Order::Cast(Ability::Grab, Target::Unit(foe)));
    let grip = l.until(secs(5), |l| l.u(foe).has(Affliction::Held, l.w.tick));
    let from = l.u(foe).at;
    let loose = l.until(secs(9), |l| !l.u(foe).has(Affliction::Held, l.w.tick));
    b.is("arms hold one enemy for 5 s", grip.is_some() && loose.is_some_and(|t| (90..=112).contains(&t)) && l.u(foe).at.dist(from) < ONE / 2, format!("grip after {grip:?}, open after {loose:?} ticks"));
    // Nautilus.
    let mut l = Lab::new();
    let n = l.put("nautilus", ME, 20, 20);
    // It throws further than it sees.
    l.put("lantern", ME, 29, 20);
    let foes = [(33, 20), (33, 21)].map(|(x, y)| l.doll("rivet", x, y));
    let full = l.hp(foes[0]);
    l.run(2);
    l.order(n, Order::Attack(foes[0]));
    l.run(secs(10));
    let far = l.u(n).at.dist(at(33, 20)) / ONE;
    b.is("Nautilus throws bursting pearls very far", foes.iter().all(|f| l.hp(*f) < full) && far >= 9, format!("from {far} tiles, both hit: {:?} of {full}", foes.map(|f| l.hp(f))));
    // Leviathan.
    let mut l = Lab::new();
    let v = l.put("leviathan", ME, 20, 20);
    let foe = l.put("dozer", FOE, 24, 20);
    l.w.units.get_mut(v).unwrap().hp = 300;
    l.fill(v);
    l.run(2);
    l.order(v, Order::Cast(Ability::Swallow, Target::Unit(foe)));
    let inn = l.until(secs(6), |l| l.w.units.get(foe).is_some_and(|f| f.inside == Some(v)));
    let hp = l.hp(v);
    let ate = l.until(secs(20), |l| l.w.units.get(foe).is_none());
    l.run(2);
    b.is("Leviathan swallows one whole", inn.is_some() && ate.is_some(), format!("in after {inn:?}, digested after {ate:?} ticks, wreck {}, health {hp} -> {}", l.w.wrecks.iter().count(), l.hp(v)));
    let mut l = Lab::new();
    let v = l.put("leviathan", ME, 20, 20);
    let foe = l.put("dozer", FOE, 23, 20);
    l.fill(v);
    l.run(2);
    l.order(v, Order::Cast(Ability::Swallow, Target::Unit(foe)));
    l.run(secs(4));
    let inn = l.u(foe).inside.is_some();
    l.w.asks.hurt.push(Hurt { who: v, by: FOE, by_unit: None, damage: 5000, pure: true });
    l.run(3);
    b.is("... who comes out alive when it falls", inn && l.w.units.get(foe).is_some_and(|f| f.here()) && l.w.units.get(v).is_none(), format!("in {inn}, out {}", l.w.units.get(foe).is_some_and(|f| f.here())));
}

fn flyers(b: &mut Book) {
    let mut l = Lab::new();
    let p = l.put("puffer", ME, 20, 20);
    let foes = [l.doll("dozer", 20, 21), l.doll("dredger", 21, 20)];
    let full = foes.map(|f| l.hp(f));
    l.run(2);
    l.fill(p);
    l.order(p, Order::Cast(Ability::Puff, Target::None));
    l.run(3);
    let zone = l.w.zones.iter().any(|z| z.1.kind == ZoneKind::Poison);
    l.order(p, Order::Move(at(50, 40)));
    l.run(secs(8));
    let lost = [0, 1].map(|i| full[i] - l.hp(foes[i]));
    b.is("Puffer leaves poison, for flyers too", zone && lost.iter().all(|x| *x > 0), format!("Dozer -{}, Dredger -{} in 8 s", lost[0], lost[1]));
    let mut l = Lab::new();
    let n = l.put("lantern", ME, 20, 20);
    let s = l.put("snapper", ME, 21, 20);
    l.w.units.get_mut(s).unwrap().hp = 20;
    let hid = l.doll("lookout", 24, 20);
    l.run(secs(4));
    let look = l.u(hid);
    b.is("Lantern heals", l.hp(s) > 30, format!("Snapper 20 -> {} in 4 s", l.hp(s)));
    b.is("Lantern sees hidden ones", look.hidden && look.seen_by & 1 != 0, format!("Lookout hidden {}, seen {}", look.hidden, look.seen_by & 1 != 0));
    let four: Vec<UnitId> = (0..5).map(|i| l.put("nipper", ME, 18 + i, 23)).collect();
    for id in &four {
        l.order(*id, Order::Board(n));
    }
    l.run(secs(6));
    let on = l.u(n).cargo.len();
    l.order(n, Order::Unload(at(40, 30)));
    l.run(secs(14));
    let out = four.iter().filter(|x| l.w.units.get(**x).is_some_and(|u| u.here() && u.at.dist(at(40, 30)) < 5 * ONE)).count();
    b.is("Lantern carries four", on == 4 && out == 4, format!("{on} aboard, {out} let out over there"));
    let mut l = Lab::new();
    let m = l.put("manta", ME, 16, 20);
    let foe = l.doll("rivet", 22, 20);
    l.order(m, Order::Attack(foe));
    l.run(secs(6));
    b.is("Manta whips", l.w.units.get(foe).is_none_or(|u| u.hp < l.r.kind(u.kind).hp), format!("Rivet {}", l.hp(foe)));
    let mut l = Lab::new();
    l.put("stinger", ME, 20, 20);
    let hid = l.doll("lookout", 24, 20);
    let far = l.doll("rivet", 20, 25);
    l.run(secs(9));
    let _ = far;
    b.is("Stinger finds hidden ones and poisons", l.log.iter().any(|e| matches!(e.1, Event::Shot { shot: ShotKind::Sting, .. })) && l.hp(hid) < 40, format!("Lookout {}, Rivet {}", l.hp(hid), l.hp(far)));
}

fn upgrades(b: &mut Book) {
    // Bought, not given: all seven at a real altar.
    let mut l = Lab::new();
    l.put("wellspring", ME, 10, 22);
    let altar = l.put("moonaltar", ME, 20, 22);
    l.put("grotto", ME, 26, 22);
    l.put("driftnest", ME, 32, 22);
    l.run(2);
    let mut late = Vec::new();
    for (nr, up) in l.r.upgrades.clone().iter().enumerate().filter(|u| u.1.people == People::Brine) {
        l.say(&[altar], What::Learn(UpgradeId(nr as u16)));
        let t = l.until(up.time + 40, |l| l.w.players[0].learnt[nr] > 0);
        late.push(format!("{} {:?}", up.key, t.map(|t| t / HZ)));
    }
    b.is("the altar teaches all seven", late.iter().all(|x| !x.contains("None")), late.join(", "));
    let reach = |knows: bool| {
        let mut l = Lab::new();
        if knows {
            l.learn("deep_springs", 1);
        }
        l.put("wellspring", ME, 24, 22);
        l.run(secs(6));
        l.wet_reach(24, 22)
    };
    b.is("Deeper Springs: two tiles further", reach(true) == reach(false) + 2, format!("{} -> {}", reach(false), reach(true)));
    let mut l = Lab::new();
    l.w.tide = Tide::default();
    l.learn("deep_tide", 1);
    l.run(secs(80));
    let turns: Vec<u32> = l.log.iter().filter(|e| matches!(e.1, Event::Tide { .. })).map(|e| e.0 / HZ).collect();
    b.is("Deeper Tides: ten seconds longer", turns == [45, 75], format!("{turns:?}"));
    let way = |knows: bool| {
        let mut l = Lab::new();
        if knows {
            l.learn("quick_claws", 1);
        }
        let id = l.put("nipper", ME, 10, 20);
        l.run(2);
        way_of(&mut l, id, 60)
    };
    let (slow, quick) = (way(false), way(true));
    b.is("quick_claws: Nippers 15 % faster", (110..=120).contains(&(quick * 100 / slow.max(1))), format!("{slow} -> {quick}"));
    for (up, key, foe) in [("sharp_claws", "snapper", "dozer"), ("long_barbs", "manta", "dozer")] {
        let hit = |level: u8| {
            let mut l = Lab::new();
            l.learn(up, level);
            let m = l.put(key, ME, 20, 20);
            let f = l.doll(foe, 23, 20);
            let full = l.hp(f);
            l.order(m, Order::Attack(f));
            l.run(secs(6));
            full - l.hp(f)
        };
        let v = [hit(0), hit(1), hit(3)];
        b.is(&format!("{up} hits harder"), v[1] > v[0] && v[2] > v[1], format!("{v:?} at levels 0, 1, 3"));
    }
    for (up, key) in [("thick_shells", "bulwark"), ("slick_skin", "manta")] {
        let loss = |level: u8| {
            let mut l = Lab::new();
            l.learn(up, level);
            let m = l.put(key, ME, 20, 20);
            l.still(m);
            let full = l.hp(m);
            l.put("skipjack", FOE, 22, 20);
            l.put("rivet", FOE, 22, 21);
            l.run(secs(4));
            full - l.hp(m)
        };
        let v = [loss(0), loss(1), loss(3)];
        b.is(&format!("{up} takes less"), v[1] < v[0] && v[2] < v[1], format!("{v:?} at levels 0, 1, 3"));
    }
}
