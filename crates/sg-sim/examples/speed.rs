//! What a tick costs, and whether crowds behave: worlds made for it. Owner: lane `speed`.
//!
//! `cargo run --release -p sg-sim --example speed -- [cost] [crowd] [twin] [game]`; without a word: all of them. Fails when something is wrong.

use sg_contract::*;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    collections::BTreeMap,
    process::ExitCode,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
    time::Instant,
};

/// Counts what is taken from the heap.
struct Counts;
static TAKEN: AtomicU64 = AtomicU64::new(0);
unsafe impl GlobalAlloc for Counts {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        TAKEN.fetch_add(1, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static HEAP: Counts = Counts;

/// Milliseconds this thread has worked. The clock on the wall also counts what other programs do meanwhile.
#[cfg(target_os = "windows")]
fn worked() -> f64 {
    use std::sync::OnceLock;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn QueryThreadCycleTime(thread: isize, cycles: *mut u64) -> i32;
    }
    fn cycles() -> u64 {
        let mut c = 0;
        unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut c) };
        c
    }
    // The quickest of some short races against the clock was not disturbed.
    static EACH: OnceLock<f64> = OnceLock::new();
    let each = *EACH.get_or_init(|| {
        let race = |_| {
            let (c, t) = (cycles(), Instant::now());
            while t.elapsed().as_micros() < 2000 {}
            (cycles() - c) as f64 / (t.elapsed().as_secs_f64() * 1000.0)
        };
        (0..20).map(race).fold(1.0, f64::max)
    });
    cycles() as f64 / each
}
#[cfg(not(target_os = "windows"))]
fn worked() -> f64 {
    static FROM: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    FROM.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

/// Land with a rim of rock, everything seen by everybody. A house of the enemy in the corner, or the game would be over at once.
fn land(rules: &Rules, side: u8) -> World {
    let mut w = World { seed: 5, level: "yard".into(), map: Map::new(side, side), ..World::default() };
    w.tide = Tide { high: false, turns: u32::MAX, ..Tide::default() };
    w.map.changes = 1;
    for t in w.map.tiles().collect::<Vec<_>>() {
        if t.x < 2 || t.y < 2 || t.x >= side - 2 || t.y >= side - 2 {
            w.map[t].ground = Ground::Rock;
        }
    }
    w.map.starts = vec![Tile::new(8, side / 2), Tile::new(side - 8, side / 2)];
    for team in 0..2 {
        w.players.push(Player { team, people: People::Rig, salt: 1000, glow: 1000, ..Player::default() });
        w.known.push(Known { tiles: vec![2; w.map.cells.len()], ..Known::default() });
        w.income.push(Income::default());
        w.minds.push(Mind::default());
    }
    for (by, y) in [(0, 4), (1, side - 5)] {
        w.put(rules, NewUnit::of(rules.named("bunkhouse"), PlayerId(by), middle_of(Tile::new(4, y), (2, 2))));
    }
    w
}
/// Walls from north to south at these places, each with gaps: (middle, width).
fn walls(w: &mut World, at: &[u8], gaps: &[(u8, u8)]) {
    for t in w.map.tiles().collect::<Vec<_>>() {
        let open = gaps.iter().any(|(y, wide)| t.y >= *y && t.y < y + wide);
        if at.iter().any(|x| (*x..x + 4).contains(&t.x)) && !open {
            w.map[t].ground = Ground::Rock;
        }
    }
}
const MIXED: [&str; 14] = [
    "rivet", "nipper", "flint", "glint", "snapper", "rivet", "nipper", "skipjack", "volt", "gloss", "dozer", "torcher", "bulwark", "manta",
];
/// `n` of these in rows of `row`, from this corner on.
fn troop(w: &mut World, rules: &Rules, by: u8, kinds: &[&str], n: usize, corner: (i32, i32), row: i32) -> Vec<UnitId> {
    let gap = 5 * ONE / 4;
    (0..n)
        .map(|i| {
            let at = Pos { x: corner.0 * ONE + i as i32 % row * gap, y: corner.1 * ONE + i as i32 / row * gap };
            w.put(rules, NewUnit::of(rules.named(kinds[i % kinds.len()]), PlayerId(by), at))
        })
        .collect()
}
fn tell(w: &mut World, by: u8, units: &[UnitId], order: Order) {
    w.queue.push(Command { tick: w.tick + 1, by: PlayerId(by), units: units.to_vec(), what: What::Order { order, queue: false } });
}
fn middle(x: u8, y: u8) -> Pos {
    Tile::new(x, y).middle()
}

#[derive(Default)]
struct Cost {
    whole: Vec<f64>,
    parts: Vec<(&'static str, f64, f64)>,
    heap: u64,
}
impl Cost {
    fn step(&mut self, w: &mut World, rules: &Rules) {
        let (heap, began, mut nr) = (TAKEN.load(Relaxed), worked(), 0);
        let mut last = began;
        sg_sim::step_with(w, rules, |name| {
            let now = worked();
            if self.parts.len() <= nr {
                self.parts.push((name, 0.0, 0.0));
            }
            let ms = now - last;
            let p = &mut self.parts[nr];
            (p.1, p.2) = (p.1 + ms, p.2.max(ms));
            (last, nr) = (now, nr + 1);
        });
        self.whole.push(worked() - began);
        self.heap += TAKEN.load(Relaxed) - heap;
    }
    fn tell(&mut self, name: &str) {
        let n = self.whole.len().max(1) as f64;
        self.whole.sort_by(f64::total_cmp);
        let mean = self.whole.iter().sum::<f64>() / n;
        let at = |p: usize| self.whole.get(self.whole.len() * p / 1000).copied().unwrap_or(0.0);
        let most = self.whole.last().copied().unwrap_or(0.0);
        print!("{name}: {mean:.2} ms, p99 {:.2}, most {most:.2}, heap {:.0} |", at(990), self.heap as f64 / n);
        for (name, sum, most) in self.parts.iter().filter(|p| p.1 / n > 0.02 || p.2 > 1.0) {
            print!(" {name} {:.2}/{most:.1}", sum / n);
        }
        println!();
    }
}

fn cost(rules: &Rules) {
    for n in [200, 400, 800] {
        // Two armies; the hurt are made whole again, so that the fight goes on.
        let mut w = land(rules, 128);
        let a = troop(&mut w, rules, 0, &MIXED, n / 2, (30, 44), 16);
        let b = troop(&mut w, rules, 1, &MIXED, n / 2, (74, 44), 16);
        tell(&mut w, 0, &a, Order::AttackMove(middle(84, 60)));
        tell(&mut w, 1, &b, Order::AttackMove(middle(44, 60)));
        let mut c = Cost::default();
        for t in 0..900 {
            c.step(&mut w, rules);
            for id in w.units.ids() {
                let Some(u) = w.units.get_mut(id) else { continue };
                let most = rules.kind(u.kind).hp;
                if t < 900 && u.hp < most {
                    u.hp = most;
                }
            }
        }
        c.tell(&format!("fight {n} ({} left)", w.units.len()));
        // A march through three walls and back again.
        let mut w = land(rules, 128);
        walls(&mut w, &[40, 62, 84], &[(40, 3), (80, 2)]);
        let a = troop(&mut w, rules, 0, &MIXED, n / 2, (6, 30), 20);
        let b = troop(&mut w, rules, 0, &MIXED, n / 2, (96, 70), 20);
        let mut c = Cost::default();
        for t in 0..1800 {
            if t % 900 == 0 {
                let (east, west) = if t == 0 { (&a, &b) } else { (&b, &a) };
                tell(&mut w, 0, east, Order::Move(middle(108, 60)));
                tell(&mut w, 0, west, Order::Move(middle(18, 64)));
            }
            c.step(&mut w, rules);
        }
        c.tell(&format!("march {n}"));
        // The same while somebody builds all the time: every way must be found anew.
        let mut c = Cost::default();
        for t in 0..600 {
            if t % 20 == 0 {
                w.block(middle_of(Tile::new(120, 100), (2, 2)), (2, 2), t % 40 == 0);
            }
            if t == 0 {
                tell(&mut w, 0, &a, Order::Move(middle(108, 60)));
                tell(&mut w, 0, &b, Order::Move(middle(18, 64)));
            }
            c.step(&mut w, rules);
        }
        c.tell(&format!("march {n} beside a building site"));
    }
}

/// Looks at every tick for what must never be.
#[derive(Default)]
struct Eyes {
    was: BTreeMap<UnitId, Pos>,
    walls: u32,
    jumps: u32,
}
impl Eyes {
    fn look(&mut self, w: &World, rules: &Rules) {
        for (id, u) in w.units.iter() {
            let k = rules.kind(u.kind);
            if !u.here() || k.size.is_some() || k.flies || matches!(u.go, Go::Flung(..)) {
                self.was.remove(&id);
                continue;
            }
            let t = u.at.tile();
            if !w.map.open_to(t, k.moves) {
                self.walls += 1;
                self.say(w, rules, id, "in a wall");
            }
            if let Some(old) = self.was.insert(id, u.at) {
                let o = old.tile();
                let near = o.x.abs_diff(t.x) <= 1 && o.y.abs_diff(t.y) <= 1;
                // Steps from mirror to mirror are no walking; and whoever was built over has to get out somehow.
                let blinks = k.people == People::Vit && !near;
                if !blinks && w.map.open_to(o, k.moves) && (!near || (o != t && !w.map.joined_for(o, t, k.moves))) {
                    self.jumps += 1;
                    self.say(w, rules, id, &format!("came through a wall from {},{}", o.x, o.y));
                }
            }
        }
    }
    fn say(&self, w: &World, rules: &Rules, id: UnitId, what: &str) {
        if self.walls + self.jumps < 12
            && let Some(u) = w.units.get(id)
        {
            let t = u.at.tile();
            println!(
                "    {} {} {} {what}, now at {},{} {:?} {:?} {:?}",
                w.tick,
                rules.kind(u.kind).key,
                id.0,
                t.x,
                t.y,
                u.order(),
                u.go,
                u.clip
            );
        }
    }
}
struct Seen {
    /// Tick at which half, nine tenths and all were there.
    half: u32,
    most: u32,
    all: Option<u32>,
    /// Those not there at the end.
    late: usize,
    /// In the ten seconds after the end: how many moved more than a twentieth of a tile, or began and stopped to walk.
    moves: usize,
    flips: u32,
    walls: u32,
    /// Largest overlap at the end, in percent.
    over: i32,
}
/// Runs until everybody of `who` has done its order (or `most` ticks), then ten seconds more.
fn run(w: &mut World, rules: &Rules, who: &[UnitId], most: u32) -> Seen {
    let mut eyes = Eyes::default();
    let began = w.tick;
    let mut s = Seen { half: 0, most: 0, all: None, late: 0, moves: 0, flips: 0, walls: 0, over: 0 };
    while w.tick - began < most && w.over.is_none() && s.all.is_none() {
        sg_sim::step(w, rules);
        eyes.look(w, rules);
        let waits = who.iter().filter(|id| w.units.get(**id).is_some_and(|u| !u.orders.is_empty())).count();
        let t = w.tick - began;
        if t < 3 {
            continue;
        }
        if s.half == 0 && waits * 2 <= who.len() {
            s.half = t;
        }
        if s.most == 0 && waits * 10 <= who.len() {
            s.most = t;
        }
        if waits == 0 {
            s.all = Some(t);
        }
        s.late = waits;
    }
    if s.late > 0 {
        for (id, u) in who.iter().filter_map(|id| w.units.get(*id).map(|u| (id, u))).filter(|(_, u)| !u.orders.is_empty()).take(3) {
            let t = u.at.tile();
            println!("    late: {} {} at {},{} go {:?} stuck {}", rules.kind(u.kind).key, id.0, t.x, t.y, u.go, u.walk.stuck);
        }
    }
    for _ in 0..secs(3) {
        sg_sim::step(w, rules);
        eyes.look(w, rules);
    }
    let was: Vec<_> = who.iter().filter_map(|id| w.units.get(*id)).map(|u| (u.at, u.clip)).collect();
    let mut clips: Vec<_> = was.iter().map(|x| x.1).collect();
    let mut far = vec![0; was.len()];
    for _ in 0..secs(10) {
        sg_sim::step(w, rules);
        for (i, u) in who.iter().filter_map(|id| w.units.get(*id)).enumerate().take(was.len()) {
            s.flips += u32::from(u.clip != clips[i]);
            clips[i] = u.clip;
            far[i] = far[i].max(u.at.dist(was[i].0));
        }
    }
    s.moves = far.iter().filter(|d| **d > ONE / 20).count();
    s.walls = eyes.walls + eyes.jumps;
    let all: Vec<&Unit> = w.units.iter().map(|r| r.1).filter(|u| u.here() && rules.kind(u.kind).size.is_none()).collect();
    for (i, a) in all.iter().enumerate() {
        for b in all[i + 1..].iter().filter(|b| rules.kind(a.kind).flies == rules.kind(b.kind).flies) {
            s.over = s.over.max((a.radius + b.radius - a.at.dist(b.at)) * 100 / (a.radius + b.radius));
        }
    }
    s
}
/// True when it is as it should be.
fn told(name: &str, s: &Seen, within: u32) -> bool {
    let good = s.all.is_some_and(|t| t <= within) && s.moves == 0 && s.flips == 0 && s.walls == 0 && s.over <= 25;
    println!(
        "{} {name}: half {} most {} all {:?} (at most {within}), late {}, restless {}, flips {}, in walls {}, overlap {} %",
        if good { "good " } else { "WRONG" },
        s.half,
        s.most,
        s.all,
        s.late,
        s.moves,
        s.flips,
        s.walls,
        s.over
    );
    good
}

fn crowd(rules: &Rules) -> bool {
    let mut good = true;
    for (wide, n, within) in [(1, 40, 1100), (2, 80, 1000), (3, 120, 1000)] {
        let mut w = land(rules, 80);
        walls(&mut w, &[38], &[(40, wide)]);
        let a = troop(&mut w, rules, 0, &MIXED[..5], n, (8, 30), 12);
        tell(&mut w, 0, &a, Order::Move(middle(60, 40)));
        let s = run(&mut w, rules, &a, 2400);
        good &= told(&format!("{n} through {wide}"), &s, within);
        // One half goes home, the other comes.
        let mut w = land(rules, 80);
        walls(&mut w, &[38], &[(40, wide)]);
        let a = troop(&mut w, rules, 0, &MIXED[..5], n / 2, (12, 34), 10);
        let b = troop(&mut w, rules, 0, &MIXED[..5], n / 2, (52, 34), 10);
        tell(&mut w, 0, &a, Order::Move(middle(62, 44)));
        tell(&mut w, 0, &b, Order::Move(middle(16, 44)));
        let s = run(&mut w, rules, &[a, b].concat(), 2400);
        good &= told(&format!("{n} both ways through {wide}"), &s, within + 300);
    }
    // Large machines and small ones together.
    let mut w = land(rules, 80);
    walls(&mut w, &[38], &[(40, 3)]);
    let a = troop(&mut w, rules, 0, &["rivet", "dozer", "nipper", "bulwark", "landship", "leviathan"], 36, (6, 26), 9);
    tell(&mut w, 0, &a, Order::Move(middle(60, 40)));
    let s = run(&mut w, rules, &a, 2400);
    good &= told("36 large and small through 3", &s, 1100);
    // Through friends who stand, or hold their place.
    for (name, order) in [("idle", None), ("holding", Some(Order::Hold))] {
        let mut w = land(rules, 60);
        let still = troop(&mut w, rules, 0, &["rivet", "flint", "dozer"], 150, (24, 20), 10);
        if let Some(o) = order {
            tell(&mut w, 0, &still, o);
        }
        let a = troop(&mut w, rules, 0, &["rivet", "dozer", "gloss"], 9, (8, 26), 3);
        tell(&mut w, 0, &a, Order::Move(middle(48, 28)));
        let s = run(&mut w, rules, &a, 1600);
        good &= told(&format!("9 through 150 {name}"), &s, 700);
    }
    // All to one tile, one after the other.
    let mut w = land(rules, 60);
    let a = troop(&mut w, rules, 0, &MIXED[..12], 60, (8, 20), 8);
    for id in &a {
        tell(&mut w, 0, &[*id], Order::Move(middle(44, 30)));
    }
    let s = run(&mut w, rules, &a, 1600);
    good &= told("60 to one tile", &s, 900);
    // Out of a yard with one gate, past a gun that stands before it.
    let mut w = land(rules, 60);
    for t in w.map.tiles().collect::<Vec<_>>() {
        let (x, y) = (t.x.abs_diff(20), t.y.abs_diff(30));
        if x.max(y) == 8 && !(t.x == 28 && (30..32).contains(&t.y)) {
            w.map[t].ground = Ground::Rock;
        }
    }
    let gun = w.put(rules, NewUnit::of(rules.named("piledriver"), PlayerId(0), Pos { x: 30 * ONE, y: 31 * ONE }));
    tell(&mut w, 0, &[gun], Order::Cast(Ability::Set, Target::None));
    let a = troop(&mut w, rules, 0, &["rivet", "dozer", "mule"], 24, (15, 26), 6);
    tell(&mut w, 0, &a, Order::Move(middle(48, 20)));
    let s = run(&mut w, rules, &a, 1600);
    good & told("24 out of a yard past a gun", &s, 900)
}

/// Other maps push the known ways off the shelf, as if the program had begun anew.
fn forget() {
    for wide in 20..30 {
        sg_walk::reachable(&World { map: Map::new(wide, 20), ..World::default() }, Tile::new(1, 1), Tile::new(5, 5), Moves::Foot);
    }
}
fn seats(people: &[People], skill: Skill) -> Vec<Seat> {
    people.iter().enumerate().map(|(i, p)| Seat { people: *p, team: i as u8, computer: Some(skill) }).collect()
}
fn twin(rules: &Rules) -> bool {
    use People::{Brine, Rig, Vit};
    let mut good = true;
    let level = |level: &str, people: &[People]| {
        sg_maps::start(&Setup { level: level.into(), seed: 11, seats: seats(people, Skill::Sharp) }, rules)
    };
    let mut pass = land(rules, 80);
    walls(&mut pass, &[38], &[(40, 2)]);
    let a = troop(&mut pass, rules, 0, &MIXED, 80, (8, 30), 12);
    let b = troop(&mut pass, rules, 1, &MIXED, 80, (52, 30), 12);
    tell(&mut pass, 0, &a, Order::AttackMove(middle(60, 40)));
    tell(&mut pass, 1, &b, Order::AttackMove(middle(16, 40)));
    let worlds = [
        ("arena", level("arena", &[Rig, Brine, Vit]), vec![45, 133, 400, 801]),
        ("pass", pass, vec![33, 154, 301, 603]),
        ("twinbay", level("twinbay", &[Vit, Brine]), vec![1501, 5003, 8002, 11_007]),
        ("fourtides", level("fourtides", &[Rig, Brine, Vit, Rig]), vec![1003, 4500, 8001, 11_006]),
    ];
    for (name, mut w, cuts) in worlds {
        let mut same = true;
        for cut in cuts {
            while w.tick < cut && w.over.is_none() {
                sg_sim::step(&mut w, rules);
            }
            let saved = sg_maps::save(&w);
            let (mut a, mut b) = (w.clone(), w.clone());
            forget();
            let Ok(mut c) = sg_maps::load(&saved) else {
                println!("WRONG {name}: the save of tick {cut} can't be loaded");
                same = false;
                continue;
            };
            for _ in 0..8 {
                for x in [&mut a, &mut b] {
                    for _ in 0..100 {
                        sg_sim::step(x, rules);
                    }
                }
                forget();
                for _ in 0..100 {
                    sg_sim::step(&mut c, rules);
                }
                let [p, q, r] = [&a, &b, &c].map(sg_sim::print_of);
                if p != q || p != r {
                    println!("WRONG {name}: cut at {cut}, at {} {p:x}, again {q:x}, loaded {r:x}", a.tick);
                    same = false;
                    break;
                }
            }
        }
        println!(
            "{} {name}: twice and loaded the same way, {} units at tick {}",
            if same { "good " } else { "WRONG" },
            w.units.len(),
            w.tick
        );
        good &= same;
    }
    good
}

const GAMES: [(&str, &[People]); 3] = [
    ("twinbay", &[People::Rig, People::Brine]),
    ("saltflats", &[People::Vit, People::Rig]),
    ("fourtides", &[People::Brine, People::Vit, People::Rig, People::Vit]),
];
/// `follow saltflats 242 8200 8600`: what one unit of these games does, in every tenth tick.
fn follow(rules: &Rules, words: &[String]) {
    let number = |i: usize| words.get(i).and_then(|w| w.parse().ok()).unwrap_or(0);
    let Some((level, people)) = GAMES.iter().find(|g| Some(g.0) == words.get(1).map(String::as_str)) else { return };
    let mut w = sg_maps::start(&Setup { level: (*level).into(), seed: 3, seats: seats(people, Skill::Sharp) }, rules);
    while w.tick < number(4) && w.over.is_none() {
        sg_sim::step(&mut w, rules);
        if w.tick >= number(3)
            && w.tick.is_multiple_of(10)
            && let Some(u) = w.units.get(UnitId(number(2)))
        {
            let p = &u.walk;
            println!(
                "{} {:?} speed {:?} {:?} {:?} way {:?} rest {} best {} stuck {} slips {} through {} direct {}",
                w.tick,
                u.at,
                p.speed,
                u.order(),
                u.go,
                p.way,
                p.rest,
                p.best,
                p.stuck,
                p.slips,
                p.through,
                p.direct
            );
            for (oid, o) in w.units.iter().filter(|(_, o)| o.at != u.at && o.here() && o.at.dist(u.at) < 5 * ONE / 2) {
                println!("        {} {} {:?} {:?} {:?} {:?}", rules.kind(o.kind).key, oid.0, o.at, o.order(), o.go, o.clip);
            }
        }
    }
}

/// Whole games: who stands for long although it wants to go on, and what a tick costs.
fn game(rules: &Rules) -> bool {
    let mut good = true;
    for (level, people) in GAMES {
        let mut w = sg_maps::start(&Setup { level: level.into(), seed: 3, seats: seats(people, Skill::Sharp) }, rules);
        let (mut c, mut eyes) = (Cost::default(), Eyes::default());
        let mut spots: BTreeMap<UnitId, (Pos, u32)> = BTreeMap::new();
        let mut stands: BTreeMap<String, u32> = BTreeMap::new();
        let mut most = 0;
        while w.tick < secs(720) && w.over.is_none() {
            c.step(&mut w, rules);
            eyes.look(&w, rules);
            most = most.max(w.units.len());
            for (id, u) in w.units.iter() {
                let row = spots.entry(id).or_insert((u.at, w.tick));
                let wants =
                    matches!(u.go, Go::To(..) | Go::Near(..)) && !u.walk.there && u.here() && u.ails.is_empty() && u.busy_until <= w.tick;
                if !wants || row.0.dist(u.at) > ONE / 2 || rules.kind(u.kind).size.is_some() {
                    *row = (u.at, w.tick);
                } else if w.tick - row.1 == secs(12) {
                    let (key, t) = (rules.kind(u.kind).key, u.at.tile());
                    let n = stands.entry(format!("{key} {:?}", u.order().map(std::mem::discriminant).is_some())).or_default();
                    *n += 1;
                    if *n <= 2 {
                        println!(
                            "    {} stands: {key} {} at {},{} {:?} {:?} short {} target {:?}",
                            w.tick,
                            id.0,
                            t.x,
                            t.y,
                            u.order(),
                            u.go,
                            u.walk.short,
                            u.fight.target
                        );
                    }
                }
            }
        }
        c.tell(&format!("{level}, at most {most} rows"));
        let n: u32 = stands.values().sum();
        good &= eyes.walls + eyes.jumps == 0 && n < 10;
        println!("    stood 12 s with somewhere to go: {n} {stands:?}; in walls {}, through walls {}", eyes.walls, eyes.jumps);
    }
    good
}

fn main() -> ExitCode {
    let rules = sg_rules::rules();
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words.first().is_some_and(|w| w == "follow") {
        follow(&rules, &words);
        return ExitCode::SUCCESS;
    }
    let on = |word: &str| words.is_empty() || words.iter().any(|w| w == word);
    let mut good = true;
    if on("cost") {
        cost(&rules);
    }
    if on("crowd") {
        good &= crowd(&rules);
    }
    if on("twin") {
        good &= twin(&rules);
    }
    if on("game") {
        good &= game(&rules);
    }
    if good { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
