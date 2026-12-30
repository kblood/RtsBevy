//! The mirrored war: the player at the north-west corner against the player at the south-east one, the second's state turned
//! half round, tick by tick. A map that is a half turn of itself and a rule that does not look one way first gives equal
//! states; the first tick that differs is printed in full.
//! `turn <level> [seed] [minutes] [turns|together] [people]`: one war. `together` lets both computers think in the same ticks
//! (the switch is for this trial only; the game thinks in turns). Without a difference the last line says so.
//! `turn grow <level> <seeds> [minutes] [people]`: `together` over many seeds. Every 30 s it prints how far the north-west
//! player is ahead of its turned twin in income, army, buildings and stock: the mean over the seeds and its t value.
//! It also prints the first tick at which the two sides differ, for each seed, with what differs.
use sg_contract::*;
use std::hash::Hasher;

fn hash(lines: &mut [String]) -> u64 {
    lines.sort();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for l in lines.iter() {
        h.write(l.as_bytes());
        h.write_u8(b'\n');
    }
    h.finish()
}

/// The kinds of orders without their numbers: ids of fields and units differ between the two sides by design.
fn names(orders: &[Order]) -> Vec<String> {
    orders.iter().map(|o| format!("{o:?}").split(['(', ' ']).next().unwrap_or_default().to_string()).collect()
}

fn people_of(word: Option<&String>) -> People {
    match word.map(String::as_str) {
        Some("brine") => People::Brine,
        Some("vit") => People::Vit,
        _ => People::Rig,
    }
}

/// Two equal computers of one people; the first is the seat that begins further north-west. `swap`: the north-west start is
/// given to player 1 instead of player 0 (the same map and corners, only the numbers of the players turned).
fn start(level: &str, seed: u64, people: People, rules: &Rules, swap: bool) -> (World, PlayerId, PlayerId) {
    let seats = vec![Seat { people, team: 0, computer: Some(Skill::Even) }, Seat { people, team: 1, computer: Some(Skill::Even) }];
    let w = sg_maps::start(&Setup { level: level.to_string(), seed, seats }, rules);
    let ids: Vec<PlayerId> = w.player_ids().collect();
    let sum = |p: PlayerId| i32::from(w.map.starts[usize::from(p.0)].x) + i32::from(w.map.starts[usize::from(p.0)].y);
    let (mut nw, mut se) = if sum(ids[0]) <= sum(ids[1]) { (ids[0], ids[1]) } else { (ids[1], ids[0]) };
    let mut w = w;
    if swap {
        for (_, u) in w.units.iter_mut() {
            u.player = PlayerId(1 - u.player.0);
        }
        w.players.swap(0, 1);
        (nw, se) = (PlayerId(1 - nw.0), PlayerId(1 - se.0));
    }
    (w, nw, se)
}

/// The state of one player as lines: positions turned when `turn` is set.
fn state(w: &World, p: PlayerId, turn: bool) -> Vec<String> {
    let (wide, high) = (i32::from(w.map.wide) * ONE, i32::from(w.map.high) * ONE);
    let f = |q: Pos| if turn { Pos { x: wide - q.x, y: high - q.y } } else { q };
    let mut out: Vec<String> = w
        .units
        .iter()
        .filter(|(_, u)| u.player == p)
        .map(|(_, u)| {
            let (at, was, face, aim) = (f(u.at), f(u.was), u.face, u.aim);
            let face = if turn { Pos { x: -face.x, y: -face.y } } else { face };
            let aim = if turn { Pos { x: -aim.x, y: -aim.y } } else { aim };
            format!(
                "{:?} at {:?} was {:?} face {:?} aim {:?} hp {} sh {} en {} age {} set {} busy {} clip {:?}@{} ails {:?} orders {:?} cargo {} go {:?} gone {:?} hidden {} walk {:?}",
                u.kind, at, was, face, aim, u.hp, u.shield, u.energy, u.age, u.set, u.busy_until, u.clip, u.clip_from, u.ails, names(&u.orders), u.cargo.len(), std::mem::discriminant(&u.go), u.gone, u.hidden, u.walk.stuck
            )
        })
        .collect();
    let pl = &w.players[usize::from(p.0)];
    out.push(format!(
        "player salt {} glow {} room {} used {} lost {} learnt {:?}",
        pl.salt, pl.glow, pl.room, pl.room_used, pl.lost, pl.learnt
    ));
    out
}

fn fields(w: &World, turn: bool) -> Vec<String> {
    let (wide, high) = (i32::from(w.map.wide) * ONE, i32::from(w.map.high) * ONE);
    let mut out: Vec<String> = w
        .fields
        .iter()
        .map(|(_, fl)| {
            let m = fl.middle();
            let m = if turn { Pos { x: wide - m.x, y: high - m.y } } else { m };
            format!("field {:?} {:?} left {}", fl.good, m, fl.left)
        })
        .collect();
    out.sort();
    out
}

/// Cells that a player changes: buildings and wet ground.
fn cells(w: &World, turn: bool) -> Vec<String> {
    let mut out = Vec::new();
    for t in w.map.tiles() {
        let o = if turn { Tile::new(w.map.wide - 1 - t.x, w.map.high - 1 - t.y) } else { t };
        let c = w.map[o];
        if c.blocked || c.wet {
            out.push(format!("{},{} {} {}", t.x, t.y, c.blocked, c.wet));
        }
    }
    out.sort();
    out
}

/// The first difference between the two sides at this tick, with what differs; `None` when the mirror holds.
fn differs(w: &World, nw: PlayerId, se: PlayerId) -> Option<String> {
    let (mut p, mut q) = (state(w, nw, false), state(w, se, true));
    let units_same = hash(&mut p.clone()) == hash(&mut q.clone());
    let fields_same = fields(w, false) == fields(w, true);
    let cells_same = cells(w, false) == cells(w, true);
    if units_same && fields_same && cells_same {
        return None;
    }
    let mut what = format!("units {units_same} fields {fields_same} cells {cells_same}");
    p.sort();
    q.sort();
    let only_p: Vec<&String> = p.iter().filter(|l| !q.contains(l)).collect();
    let only_q: Vec<&String> = q.iter().filter(|l| !p.contains(l)).collect();
    what += &format!("\nonly north-west ({}):", only_p.len());
    for l in only_p.iter().take(8) {
        what += &format!("\n  {l}");
    }
    what += &format!("\nonly south-east, turned ({}):", only_q.len());
    for l in only_q.iter().take(8) {
        what += &format!("\n  {l}");
    }
    Some(what)
}

/// Income, army, buildings and stock of a player, as numbers.
fn numbers(w: &World, rules: &Rules, p: PlayerId) -> [i64; 4] {
    let pl = &w.players[usize::from(p.0)];
    let mut army = 0i64;
    let mut houses = 0i64;
    for (_, u) in w.units.iter().filter(|(_, u)| u.player == p) {
        if rules.kind(u.kind).size.is_some() {
            houses += 1;
        } else {
            army += 1;
        }
    }
    [i64::from(pl.tally.salt) + i64::from(pl.tally.glow), army, houses, i64::from(pl.salt) + i64::from(pl.glow)]
}

const EVERY: u32 = secs(30);
/// The numbers of both sides at every 30 s, and the first difference of the mirror, if there is one.
type Grown = (Vec<([i64; 4], [i64; 4])>, Option<(u32, String)>);

/// One seed of `grow`: the numbers of both sides every 30 s, and the first difference of the mirror.
fn grow_one(level: &str, seed: u64, people: People, minutes: u32, rules: &Rules, swap: bool) -> Grown {
    let (mut w, nw, se) = start(level, seed, people, rules, swap);
    let mut rows = Vec::new();
    let mut first = None;
    let end = secs(60) * minutes;
    while w.over.is_none() && w.tick < end {
        sg_sim::step_together(&mut w, rules);
        if first.is_none()
            && let Some(what) = differs(&w, nw, se)
        {
            first = Some((w.tick, what));
        }
        if w.tick % EVERY == 0 {
            rows.push((numbers(&w, rules, nw), numbers(&w, rules, se)));
        }
    }
    (rows, first)
}

fn grow(level: &str, seeds: u64, minutes: u32, people: People, swap: bool) {
    let rules = sg_rules::rules();
    let (next, done) = (std::sync::atomic::AtomicU64::new(1), std::sync::Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if seed > seeds {
                        return;
                    }
                    let r = grow_one(level, seed, people, minutes, &rules, swap);
                    done.lock().unwrap().push((seed, r));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    let n = done.len() as f64;
    let names = ["income", "army", "buildings", "stock"];
    let checks = done.iter().map(|d| d.1.0.len()).max().unwrap_or(0);
    println!("{level} {people:?}, {n} seeds, {minutes} min, shared thinking: north-west minus turned twin, mean (t)");
    println!("  time   {}", names.map(|s| format!("{s:>16}")).join(" "));
    let mut first_t = [None::<u32>; 4];
    for k in 0..checks {
        let mut cells = Vec::new();
        for (q, name) in names.iter().enumerate() {
            let xs: Vec<f64> = done
                .iter()
                .map(|d| {
                    let row = d.1.0.get(k).or(d.1.0.last());
                    row.map_or(0.0, |(a, b)| (a[q] - b[q]) as f64)
                })
                .collect();
            let mean = xs.iter().sum::<f64>() / n;
            let var = xs.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0).max(1.0);
            let t = if var > 0.0 { mean / (var / n).sqrt() } else { 0.0 };
            if first_t[q].is_none() && t.abs() >= 2.0 {
                first_t[q] = Some((k as u32 + 1) * EVERY / 20);
            }
            let _ = name;
            cells.push(format!("{:>+9.1} ({:>+5.1})", mean, t));
        }
        println!("  {:>4} s  {}", (k as u32 + 1) * EVERY / 20, cells.join(" "));
    }
    for (q, name) in names.iter().enumerate() {
        match first_t[q] {
            Some(s) => println!("first |t| >= 2 for {name}: at {s} s"),
            None => println!("no |t| >= 2 for {name} at any 30 s point"),
        }
    }
    let mut diffs: Vec<(u64, u32)> = done.iter().filter_map(|d| d.1.1.as_ref().map(|f| (d.0, f.0))).collect();
    println!("seeds with a mirror difference: {} of {}", diffs.len(), done.len());
    diffs.sort_by_key(|d| d.1);
    if let Some(first) = diffs.first() {
        let what = done.iter().find(|d| d.0 == first.0).and_then(|d| d.1.1.as_ref()).map(|f| f.1.clone()).unwrap_or_default();
        println!("earliest: seed {} at tick {} ({} s):\n{what}", first.0, first.1, first.1 / 20);
    }
    let times: Vec<u32> = diffs.iter().map(|d| d.1 / 20).collect();
    println!("first differences in seconds, sorted: {times:?}");
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("grow") {
        let level = a.get(2).cloned().unwrap_or_else(|| "saltflats".into());
        let seeds: u64 = a.get(3).and_then(|t| t.parse().ok()).unwrap_or(100);
        let minutes: u32 = a.get(4).and_then(|t| t.parse().ok()).unwrap_or(30);
        grow(&level, seeds, minutes, people_of(a.get(5)), a.get(6).map(String::as_str) == Some("swap"));
        return;
    }
    let level = a.get(1).cloned().unwrap_or_else(|| "twinbay".into());
    let seed: u64 = a.get(2).and_then(|t| t.parse().ok()).unwrap_or(1);
    let minutes: u32 = a.get(3).and_then(|t| t.parse().ok()).unwrap_or(30);
    let together = a.get(4).map(String::as_str) == Some("together");
    let rules = sg_rules::rules();
    let (mut w, nw, se) = start(&level, seed, people_of(a.get(5)), &rules, false);
    println!(
        "{level} seed {seed}: north-west is player {} at {:?}, south-east is player {} at {:?}; thinking {}",
        nw.0,
        w.map.starts[usize::from(nw.0)],
        se.0,
        w.map.starts[usize::from(se.0)],
        if together { "together" } else { "in turns" }
    );
    while w.over.is_none() && w.tick < secs(60) * minutes {
        if together {
            sg_sim::step_together(&mut w, &rules);
        } else {
            sg_sim::step(&mut w, &rules);
        }
        if let Some(what) = differs(&w, nw, se) {
            println!("tick {} differs: {what}", w.tick);
            break;
        }
    }
    let winner = w.over.map_or("nobody".to_string(), |t| format!("team {t}"));
    println!("ended at tick {} with {winner}; north-west player is {:?}", w.tick, nw.0);
}
