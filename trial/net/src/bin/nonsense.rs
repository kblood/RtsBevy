//! A trial for docs/MULTIPLAYER.md, not a part of the game. Scripted persons play war on three maps while random and extreme
//! commands of every kind are thrown at two worlds side by side: the same start, the same commands in the same ticks.
//! Each panic is listed by its place, with the command that caused it. Every two minutes of war the two worlds must show the
//! same print_of, and a save and load must give back the same world.
//! `cargo run --release --config profile.release.overflow-checks=true --bin nonsense -- [minutes]` (default 10).

use sg_contract::*;
use sg_sim::{player::Person, print_of, step};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    panic::{AssertUnwindSafe, catch_unwind},
    time::Instant,
};

/// Three maps with the seats of `main.rs`: a two-player map, a second one, and four seats in two teams of their own.
const MAPS: [(&str, u64, &str); 3] = [
    ("twinbay", 1, "rig:person brine:person"),
    ("saltflats", 7, "brine:person vit:person"),
    ("fourtides", 4, "rig:person brine:even vit:person rig:sharp"),
];
const ABILITIES: [Ability; 14] = [
    Ability::Set,
    Ability::Hook,
    Ability::Overtime,
    Ability::Flare,
    Ability::Pack,
    Ability::Ink,
    Ability::Grab,
    Ability::Puff,
    Ability::Swallow,
    Ability::CallTide,
    Ability::Blink,
    Ability::MirrorStep,
    Ability::Images,
    Ability::Sweep,
];
const FOCUS: [Focus; 3] = [Focus::Kiln, Focus::Ward, Focus::Edge];
/// Numbers that break things: the ends of i32, zero, one tile, minus one tile.
const EXTREME: [i32; 10] = [i32::MIN, i32::MAX, -1, 0, 1, i32::MIN + 1, i32::MAX - 1, ONE, -ONE, 1 << 30];

thread_local! {
    /// Where the last panic of this thread happened. The hook writes it; `tick` reads it.
    static LAST: RefCell<String> = const { RefCell::new(String::new()) };
}

fn main() {
    std::panic::set_hook(Box::new(|info: &std::panic::PanicHookInfo<'_>| {
        let at = info.location().map_or_else(|| "?".to_string(), |l| format!("{}:{}", short(l.file()), l.line()));
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "(no text)".to_string()
        };
        LAST.with(|p| *p.borrow_mut() = format!("{at}: {msg}"));
    }));
    match std::env::args().nth(1).as_deref() {
        Some("check-harness") => return check_harness(&sg_rules::rules()),
        Some("probe") => return probe(&sg_rules::rules()),
        _ => {}
    }
    let minutes: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(10);
    let rules = sg_rules::rules();
    let rules = &rules;
    let runs: Vec<Summary> = std::thread::scope(|s| {
        let hs: Vec<_> = MAPS.into_iter().map(|m| s.spawn(move || play(m, minutes, rules))).collect();
        hs.into_iter().map(|h| h.join().expect("a map thread")).collect()
    });

    let mut sites: BTreeMap<String, (u32, String)> = BTreeMap::new();
    let mut diverged = 0;
    for run in &runs {
        println!(
            "{}: {} wars, {} ticks of {}, last war over {:?}, {} commands sent, {} ticks with a panic, worlds differ at {} checkpoints, save/load differs {} times, \
             slowest tick {} us (tick {}, {} commands), {} units at the end, stopped: {}",
            run.map,
            run.games,
            run.tick,
            secs(60) * minutes,
            run.over,
            run.sent,
            run.panic_ticks,
            run.diverged,
            run.reload_bad,
            run.slowest.0,
            run.slowest.1,
            run.slowest.2,
            run.units,
            run.stuck.as_deref().unwrap_or("no")
        );
        diverged += run.diverged + run.reload_bad;
        for (site, (n, example)) in &run.sites {
            let e = sites.entry(site.clone()).or_insert((0, example.clone()));
            e.0 += n;
        }
    }
    let mut by_count: Vec<_> = sites.iter().collect();
    by_count.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(b.0)));
    println!("{} distinct panic places:", by_count.len());
    for (site, (n, example)) in &by_count {
        println!("  {n:6}  {site}\n          caused by: {example}");
    }
    std::process::exit(i32::from(!by_count.is_empty() || diverged > 0));
}

/// The path from `crates/` on, with forward slashes.
fn short(file: &str) -> String {
    let f = file.replace('\\', "/");
    f.find("crates/").map_or_else(|| f.clone(), |i| f[i..].to_string())
}

#[derive(Default)]
struct Summary {
    map: &'static str,
    tick: u32,
    games: u32,
    over: Option<u8>,
    units: usize,
    sent: u64,
    panic_ticks: u32,
    /// Place of the panic and message, with the first command that did it: (times, example).
    sites: BTreeMap<String, (u32, String)>,
    diverged: u32,
    reload_bad: u32,
    /// Microseconds, tick, commands of the slowest tick of the first world.
    slowest: (u128, u32, usize),
    stuck: Option<String>,
}

fn setup(level: &str, seed: u64, seats: &str) -> Setup {
    let seat = |(i, s): (usize, &str)| {
        let (people, who) = s.split_once(':').expect("people:who");
        let people = match people {
            "rig" => People::Rig,
            "brine" => People::Brine,
            _ => People::Vit,
        };
        let computer = match who {
            "calm" => Some(Skill::Calm),
            "even" => Some(Skill::Even),
            "sharp" => Some(Skill::Sharp),
            _ => None,
        };
        Seat { people, team: i as u8, computer }
    };
    Setup { level: level.into(), seed, seats: seats.split(' ').enumerate().map(seat).collect() }
}

/// Plays one map for ten minutes of war in all: when a war ends (a surrender by nonsense does it) the next one starts on the same map.
fn play((name, seed, seats): (&'static str, u64, &'static str), minutes: u32, rules: &Rules) -> Summary {
    let mut out = Summary { map: name, ..Summary::default() };
    let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xC0FF_EE);
    let mut cx = Ctx::default();
    let end = secs(60) * minutes;
    let mut played = 0;
    while played < end && out.stuck.is_none() {
        let mut a = sg_maps::start(&setup(name, seed + u64::from(out.games), seats), rules);
        let mut b = a.clone();
        let mut people: Vec<Person> = a.player_ids().filter(|p| a.player(*p).computer.is_none()).map(Person::new).collect();
        war(&mut out, &mut a, &mut b, &mut people, &mut r, &mut cx, rules, end - played);
        played += a.tick;
        out.games += 1;
        out.tick = played;
        out.over = a.over;
        out.units = a.units.len();
        checkpoint(&a, &mut b, &mut out);
    }
    out
}

/// One war, with the two worlds, until it is over or `limit` ticks have passed.
#[allow(clippy::too_many_arguments)]
fn war(out: &mut Summary, a: &mut World, b: &mut World, people: &mut [Person], r: &mut Rng, cx: &mut Ctx, rules: &Rules, limit: u32) {
    while a.over.is_none() && a.tick < limit {
        cx.refresh(a, rules);
        let now = a.tick;
        let mut batch: Vec<Command> = Vec::new();
        for p in people.iter_mut() {
            batch.extend(p.think(a, rules));
        }
        let burst = match r.below(100) {
            0..=69 => r.below(4),
            70..=94 => 4 + r.below(10),
            _ => 50 + r.below(200),
        };
        for _ in 0..burst {
            batch.push(command(r, cx, now));
        }
        out.sent += batch.len() as u64;

        let pre = a.clone();
        let started = Instant::now();
        let first = tick(a, rules, &batch);
        let took = started.elapsed().as_micros();
        if took > out.slowest.0 {
            out.slowest = (took, now, batch.len());
        }
        let applied = match first {
            Ok(()) => Some(batch),
            Err(site) => {
                out.panic_ticks += 1;
                rescue(&pre, a, rules, &batch, &site, out)
            }
        };
        let Some(applied) = applied else {
            out.stuck = Some(format!("tick {now}: even the commands that did not panic alone do"));
            return;
        };
        // The second world gets exactly what the first one ran with.
        if let Err(site) = tick(b, rules, &applied) {
            record(out, &format!("WORLD B: {site}"), &format!("{} commands together", applied.len()));
            out.stuck = Some(format!("tick {now}: the second world panics where the first does not"));
            return;
        }
        if a.tick % secs(120) == 0 {
            checkpoint(a, b, out);
        }
    }
}

/// Two worlds must show the same print. A save and load must give the same world back; the second world goes on from it.
fn checkpoint(a: &World, b: &mut World, out: &mut Summary) {
    let (pa, pb) = (print_of(a), print_of(b));
    if pa != pb {
        out.diverged += 1;
        println!("{} tick {}: the two worlds differ ({pa:016x} / {pb:016x})", out.map, a.tick);
    }
    match sg_maps::load(&sg_maps::save(b)) {
        Ok(back) if print_of(&back) == pb => *b = back,
        _ => out.reload_bad += 1,
    }
    println!(
        "{} tick {:6}: units {:4}, print {pa:016x}, salt {} glow {}, queued {}",
        out.map,
        a.tick,
        a.units.len(),
        a.player(PlayerId(0)).salt,
        a.player(PlayerId(0)).glow,
        a.queue.len()
    );
}

/// After a panic on `batch` from `pre`: the commands that panic alone are left out; `a` is ticked with the rest. Returns what was applied.
fn rescue(pre: &World, a: &mut World, rules: &Rules, batch: &[Command], site: &str, out: &mut Summary) -> Option<Vec<Command>> {
    let mut keep = Vec::new();
    let mut found = false;
    for c in batch {
        match tick(&mut pre.clone(), rules, std::slice::from_ref(c)) {
            Err(s) => {
                found = true;
                record(out, &s, &cut(&format!("{c:?}")));
            }
            Ok(()) => keep.push(c.clone()),
        }
    }
    if !found {
        record(out, site, "no single command does it: the state itself");
    }
    *a = pre.clone();
    match tick(a, rules, &keep) {
        Ok(()) => return Some(keep),
        Err(s) => record(out, &s, "the commands that do not panic alone, together"),
    }
    *a = pre.clone();
    tick(a, rules, &[]).ok().map(|()| Vec::new())
}

fn record(out: &mut Summary, site: &str, example: &str) {
    let e = out.sites.entry(site.to_string()).or_insert((0, String::new()));
    e.0 += 1;
    if e.1.is_empty() {
        e.1 = example.to_string();
    }
}
fn cut(s: &str) -> String {
    s.chars().take(400).collect()
}

/// One tick with these commands added. A panic comes back as its place and message.
fn tick(w: &mut World, rules: &Rules, cmds: &[Command]) -> Result<(), String> {
    LAST.with(|p| p.borrow_mut().clear());
    let done = catch_unwind(AssertUnwindSafe(|| {
        w.queue.extend(cmds.iter().cloned());
        step(w, rules);
    }));
    done.map_err(|_| LAST.with(|p| p.borrow().clone()))
}

// ---- the nonsense

struct Rng(u64);
impl Rng {
    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.roll() % n }
    }
    fn chance(&mut self, per_mille: u64) -> bool {
        self.below(1000) < per_mille
    }
}
fn pick<T: Copy>(r: &mut Rng, v: &[T]) -> Option<T> {
    if v.is_empty() { None } else { Some(v[r.below(v.len() as u64) as usize]) }
}

/// What the world looks like now, for choosing ids and places that are real, dead, strange or extreme.
#[derive(Default)]
struct Ctx {
    alive: Vec<UnitId>,
    fields: Vec<FieldId>,
    wrecks: Vec<WreckId>,
    /// The newest unit id ever: ids are never used again, so anything above is not born yet.
    top: u32,
    players: u64,
    span: i32,
    kinds: u16,
    ups: u16,
}
impl Ctx {
    fn refresh(&mut self, w: &World, rules: &Rules) {
        self.alive = w.units.ids();
        self.top = self.top.max(self.alive.last().map_or(0, |u| u.0));
        self.fields = w.fields.ids();
        self.wrecks = w.wrecks.ids();
        self.players = w.players.len().max(1) as u64;
        self.span = i32::from(w.map.wide) * ONE;
        self.kinds = rules.kinds.len() as u16;
        self.ups = rules.upgrades.len() as u16;
    }
}

fn coord(r: &mut Rng, cx: &Ctx) -> i32 {
    let span = i64::from(cx.span.max(ONE));
    match r.below(12) {
        0..=3 => EXTREME[r.below(EXTREME.len() as u64) as usize],
        4 | 5 => r.roll() as i32,
        6..=8 => r.below(span as u64 + 1) as i32,
        9 => (r.below(4_000_000) as i32) - 2_000_000,
        _ => (r.below(3 * span as u64 + 1) as i64 - span) as i32,
    }
}
fn pos(r: &mut Rng, cx: &Ctx) -> Pos {
    Pos { x: coord(r, cx), y: coord(r, cx) }
}
fn tile(r: &mut Rng) -> Tile {
    let mut byte = || if r.chance(200) { 255 } else { r.roll() as u8 };
    Tile::new(byte(), byte())
}
fn one_id(r: &mut Rng, cx: &Ctx) -> UnitId {
    match r.below(10) {
        0..=3 => pick(r, &cx.alive).unwrap_or(UnitId(0)),
        4 => UnitId(r.below(u64::from(cx.top) + 50) as u32),
        5 => UnitId(r.roll() as u32),
        6 => UnitId(u32::MAX),
        7 => UnitId(0),
        _ => UnitId(r.below(u64::from(cx.top) + 3) as u32),
    }
}
/// Lists from none to thousands of ids: real, dead, strangers', the same one again and again.
fn units(r: &mut Rng, cx: &Ctx) -> Vec<UnitId> {
    let n = match r.below(12) {
        0 => 0,
        1..=5 => 1 + r.below(4),
        6..=8 => 1 + r.below(40),
        9 => 1 + r.below(400),
        10 => 1000 + r.below(3000),
        _ => 3 * cx.alive.len() as u64,
    };
    let n = n as usize;
    let mut v: Vec<UnitId> = Vec::with_capacity(n);
    for _ in 0..n {
        let id = match v.last() {
            Some(last) if r.chance(100) => *last,
            _ => one_id(r, cx),
        };
        v.push(id);
    }
    v
}
/// The tick of a command: the usual lead, the past, 0, far ahead, the end of u32.
fn when(r: &mut Rng, now: u32) -> u32 {
    match r.below(10) {
        0..=3 => now.saturating_add(1 + r.below(8) as u32),
        4 => now.saturating_sub(r.below(500) as u32),
        5 => 0,
        6 => now.saturating_add(r.below(100_000) as u32),
        7 => u32::MAX,
        8 => u32::MAX - 1,
        _ => now.saturating_add(r.below(2) as u32),
    }
}
fn kind(r: &mut Rng, cx: &Ctx) -> KindId {
    match r.below(10) {
        0 => KindId(u16::MAX),
        1 => KindId(cx.kinds),
        2 => KindId(cx.kinds.wrapping_add(r.below(9) as u16)),
        _ => KindId(r.below(u64::from(cx.kinds.max(1))) as u16),
    }
}
fn upgrade(r: &mut Rng, cx: &Ctx) -> UpgradeId {
    if r.chance(200) { UpgradeId(u16::MAX) } else { UpgradeId(r.below(u64::from(cx.ups) + 2) as u16) }
}
fn field(r: &mut Rng, cx: &Ctx) -> FieldId {
    match pick(r, &cx.fields) {
        Some(f) if r.chance(500) => f,
        _ => FieldId(if r.chance(500) { u32::MAX } else { r.roll() as u32 % 5000 }),
    }
}
fn wreck(r: &mut Rng, cx: &Ctx) -> WreckId {
    match pick(r, &cx.wrecks) {
        Some(w) if r.chance(500) => w,
        _ => WreckId(if r.chance(500) { u32::MAX } else { r.roll() as u32 % 5000 }),
    }
}
fn target(r: &mut Rng, cx: &Ctx) -> Target {
    match r.below(4) {
        0 => Target::None,
        1 | 2 => Target::Place(pos(r, cx)),
        _ => Target::Unit(one_id(r, cx)),
    }
}
fn order(r: &mut Rng, cx: &Ctx) -> Order {
    match r.below(18) {
        0 => Order::Move(pos(r, cx)),
        1 => Order::AttackMove(pos(r, cx)),
        2 => Order::Attack(one_id(r, cx)),
        3 => Order::AttackGround(pos(r, cx)),
        4 => Order::Patrol(pos(r, cx), pos(r, cx)),
        5 => Order::Hold,
        6 => Order::Follow(one_id(r, cx)),
        7 => Order::Harvest(field(r, cx)),
        8 => Order::Scrap(wreck(r, cx)),
        9 => Order::Return,
        10 => Order::Build(kind(r, cx), tile(r)),
        11 => Order::Help(one_id(r, cx)),
        12 => Order::Mend(one_id(r, cx)),
        13 => Order::Man(wreck(r, cx)),
        14 => Order::Board(one_id(r, cx)),
        15 => Order::Unload(pos(r, cx)),
        16 => Order::Cast(ABILITIES[r.below(ABILITIES.len() as u64) as usize], target(r, cx)),
        _ => Order::Fuse,
    }
}
fn what(r: &mut Rng, cx: &Ctx) -> What {
    match r.below(12) {
        0..=3 => What::Order { order: order(r, cx), queue: r.chance(300) },
        4 => What::Stop,
        5 => What::Make { kind: kind(r, cx), one: r.chance(500) },
        6 => What::Unmake { place: if r.chance(600) { r.below(4) as u8 } else { r.roll() as u8 } },
        7 => What::Learn(upgrade(r, cx)),
        8 => What::Rally(target(r, cx)),
        9 => What::RallyField(field(r, cx)),
        10 => match r.below(6) {
            0 => {
                if r.chance(20) {
                    What::TearDown
                } else {
                    What::Stop
                }
            }
            1 => What::Overtime,
            2 => What::Focus(FOCUS[r.below(FOCUS.len() as u64) as usize]),
            3 => {
                if r.chance(2) {
                    What::Surrender
                } else {
                    What::Overtime
                }
            }
            4 => What::Fuse(kind(r, cx)),
            _ => {
                if r.chance(20) {
                    What::TearDown
                } else {
                    What::Overtime
                }
            }
        },
        _ => What::Fuse(kind(r, cx)),
    }
}
fn command(r: &mut Rng, cx: &Ctx, now: u32) -> Command {
    // Mostly a player of the match; otherwise any byte at all.
    let by = if r.chance(400) { PlayerId(r.below(cx.players) as u8) } else { PlayerId(r.roll() as u8) };
    Command { tick: when(r, now), by, units: units(r, cx), what: what(r, cx) }
}

/// `nonsense probe`: what a duplicate id, a stranger's player number and a far tick do to the books, on the first map.
fn probe(rules: &Rules) {
    let fresh = || sg_maps::start(&setup("twinbay", 1, "rig:person brine:person"), rules);
    let w0 = fresh();
    let main = w0
        .units
        .iter()
        .find(|(_, u)| u.player == PlayerId(0) && rules.kind(u.kind).main && u.finished())
        .map(|r| r.0)
        .expect("a finished main building");
    let worker = rules.worker_of(People::Rig);
    let order =
        |by: u8, tick: u32, units: Vec<UnitId>| Command { tick, by: PlayerId(by), units, what: What::Make { kind: worker, one: false } };
    let cases = [
        ("one id", order(0, 0, vec![main])),
        ("the same id twice in one list", order(0, 0, vec![main, main])),
        ("player 200 (no such player)", order(200, 0, vec![main])),
        ("player 1 (the other one), main building of player 0", order(1, 0, vec![main])),
        ("a tick far ahead (never runs)", order(0, u32::MAX, vec![main])),
    ];
    for (label, cmd) in cases {
        let mut t = fresh();
        let before = t.player(PlayerId(0)).salt;
        let before_other = t.player(PlayerId(1)).salt;
        t.queue.push(cmd);
        let panicked = tick(&mut t, rules, &[]).err();
        let queue = t.units.get(main).map_or(0, |u| u.base.queue.len());
        println!(
            "{label}: queued at the main building {queue}, player 0 paid {}, player 1 paid {}, commands still waiting {}, panic {:?}",
            before - t.player(PlayerId(0)).salt,
            before_other - t.player(PlayerId(1)).salt,
            t.queue.len(),
            panicked
        );
    }
    // A construction site of a house, torn down: once, and with its id twice in one list.
    let house = rules
        .ids()
        .find(|k| rules.kind(*k).size.is_some() && !rules.kind(*k).main && rules.kind(*k).people == People::Rig)
        .expect("a house");
    let with_site = |t: &mut World| {
        let at = t.map.starts.first().copied().expect("a start");
        let mut n = NewUnit::of(house, PlayerId(0), Tile::new(at.x + 6, at.y).middle());
        n.site = true;
        t.put(rules, n)
    };
    for (label, units) in [("site, once", vec![0]), ("site, the same id twice in one list", vec![0, 0])] {
        let mut t = fresh();
        let site = with_site(&mut t);
        let units: Vec<UnitId> = units.iter().map(|_| site).collect();
        let before = t.player(PlayerId(0)).salt;
        t.queue.push(Command { tick: 0, by: PlayerId(0), units, what: What::TearDown });
        let panicked = tick(&mut t, rules, &[]).err();
        println!(
            "tear down {label}: player 0 salt back {}, site still standing {}, panic {:?}",
            t.player(PlayerId(0)).salt - before,
            t.units.get(site).is_some_and(|u| u.gone.is_none()),
            panicked
        );
    }
}

/// `nonsense check-harness`: a world broken on purpose, to see that `tick` reports the place of a panic.
pub fn check_harness(rules: &Rules) {
    let mut w = sg_maps::start(&setup("twinbay", 1, "rig:person brine:person"), rules);
    w.players.truncate(1);
    println!("broken world: {:?}", tick(&mut w, rules, &[]));
}
