//! Trial for docs/MULTIPLAYER.md: one person's seat is handed to the computer for a while and given back.
//! Not part of the game. From this folder: `cargo run --release -j 4 --bin takeover`.
//! The hand-over is one direct write to `Player::computer` between two ticks, in one process. A real game would need the same tick
//! on every machine, which no `Command` does today.

use sg_contract::*;
use sg_sim::{player::Person, print_of, step};
use std::panic::{self, AssertUnwindSafe};

/// Game minutes per war, at most.
const CAP_MINUTES: u32 = 20;

struct Plan {
    name: &'static str,
    take: Option<u32>,
    back: Option<u32>,
}
const PLANS: [Plan; 5] = [
    Plan { name: "nobody", take: None, back: None },
    Plan { name: "take3", take: Some(3), back: None },
    Plan { name: "take6", take: Some(6), back: None },
    Plan { name: "take10", take: Some(10), back: None },
    Plan { name: "take3back5", take: Some(3), back: Some(5) },
];

/// Same seats as `src/bin/..` main.rs: the first person seat is the one handed over.
const WARS: [(&str, u64, &str); 3] = [
    ("twinbay", 1, "rig:person brine:person"),
    ("fourtides", 4, "rig:person brine:even vit:person rig:sharp"),
    ("neighbours", 6, "vit:person brine:even rig:person vit:sharp"),
];

fn setup((level, seed, seats): (&str, u64, &str)) -> Setup {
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
        let team = if level == "neighbours" { i % 2 } else { i } as u8;
        Seat { people, team, computer }
    };
    Setup { level: level.into(), seed, seats: seats.split(' ').enumerate().map(seat).collect() }
}

#[derive(Clone, Copy, Debug, Default)]
struct Stats {
    computer: bool,
    out: bool,
    units: usize,
    buildings: usize,
    workers: usize,
    army: usize,
    salt: i32,
    glow: i32,
    made: u32,
    built: u32,
    killed: u32,
    lost: u32,
    /// The last value of the army in the tally (every 10 s).
    army_value: u32,
    /// The computer's mind: started, and the waves it has sent.
    mind_begun: bool,
    waves: u32,
}

fn stats(w: &World, rules: &Rules, p: PlayerId) -> Stats {
    let mut s = Stats::default();
    for (_, u) in w.units.iter().filter(|(_, u)| u.player == p && u.gone.is_none()) {
        let k = rules.kind(u.kind);
        s.units += 1;
        if k.size.is_some() {
            s.buildings += 1;
        } else if k.worker {
            s.workers += 1;
        } else {
            s.army += 1;
        }
    }
    let pl = w.player(p);
    s.computer = pl.computer.is_some();
    s.out = pl.lost;
    s.salt = pl.salt;
    s.glow = pl.glow;
    s.made = pl.tally.made;
    s.built = pl.tally.built;
    s.killed = pl.tally.killed;
    s.lost = pl.tally.lost;
    s.army_value = pl.tally.army.last().copied().unwrap_or(0);
    if let Some(m) = w.minds.get(usize::from(p.0)) {
        s.mind_begun = m.begun;
        s.waves = m.waves;
    }
    s
}

#[derive(Default)]
struct Run {
    /// Tick, sum of the whole world, and the stats of the seat handed over; once a game minute.
    minutes: Vec<(u32, u64, Stats)>,
    events: Vec<String>,
    over: Option<u8>,
    tick: u32,
}

fn play(war: (&str, u64, &str), plan: &Plan, rules: &Rules) -> Run {
    let mut w = sg_maps::start(&setup(war), rules);
    let seat = w.player_ids().find(|p| w.player(*p).computer.is_none()).expect("a person seat");
    let mut people: Vec<Person> = w.player_ids().filter(|p| w.player(*p).computer.is_none()).map(Person::new).collect();
    let mut run = Run::default();
    while w.over.is_none() && w.tick < secs(60) * CAP_MINUTES {
        // Between two ticks: the same tick for every run of this plan.
        if plan.take.is_some_and(|m| w.tick == secs(60) * m) {
            w.player_mut(seat).computer = Some(Skill::Even);
        }
        if plan.back.is_some_and(|m| w.tick == secs(60) * m) {
            w.player_mut(seat).computer = None;
        }
        for p in &mut people {
            // A seat that is the computer's own says nothing more; its Person keeps its state for the return.
            if w.player(p.id).computer.is_none() {
                let said = p.think(&w, rules);
                w.queue.extend(said);
            }
        }
        for e in step(&mut w, rules) {
            match e {
                Event::Out { player } => run.events.push(format!("tick {} out {}", w.tick, player.0)),
                Event::Over { team } => run.events.push(format!("tick {} over team {}", w.tick, team)),
                _ => {}
            }
        }
        if w.tick.is_multiple_of(secs(60)) {
            run.minutes.push((w.tick, print_of(&w), stats(&w, rules, seat)));
        }
    }
    run.over = w.over;
    run.tick = w.tick;
    run
}

fn line(s: &Stats) -> String {
    format!(
        "{} out{} units {} bld {} work {} army {} salt {} glow {} made {} built {} killed {} lost {} armyval {} mind {} waves {}",
        if s.computer { "COMP" } else { "PERS" },
        u8::from(s.out),
        s.units,
        s.buildings,
        s.workers,
        s.army,
        s.salt,
        s.glow,
        s.made,
        s.built,
        s.killed,
        s.lost,
        s.army_value,
        u8::from(s.mind_begun),
        s.waves
    )
}

fn main() {
    let rules = sg_rules::rules();
    for war in WARS {
        let mut nobody: Option<Run> = None;
        for plan in &PLANS {
            let result = panic::catch_unwind(AssertUnwindSafe(|| play(war, plan, &rules)));
            let run = match result {
                Ok(run) => run,
                Err(_) => {
                    println!("{} {} PANIC", war.0, plan.name);
                    continue;
                }
            };
            for (tick, sum, s) in &run.minutes {
                println!("{} {} min {:>2} {} sum {:016x}", war.0, plan.name, tick / secs(60), line(s), sum);
            }
            println!("{} {} end tick {} ({} s) over {:?} events {:?}", war.0, plan.name, run.tick, run.tick / HZ, run.over, run.events);
            if plan.name == "take3" {
                let again = panic::catch_unwind(AssertUnwindSafe(|| play(war, plan, &rules)));
                let same = match &again {
                    Ok(b) => b.minutes.len() == run.minutes.len() && b.minutes.iter().zip(&run.minutes).all(|(a, c)| a.1 == c.1),
                    Err(_) => false,
                };
                println!("{} take3 second run in one process: same sums every minute {}", war.0, same);
            }
            if plan.name == "nobody" {
                nobody = Some(run);
            } else if let Some(base) = &nobody {
                let first = run.minutes.iter().zip(&base.minutes).find(|(a, b)| a.1 != b.1).map(|(a, _)| a.0 / secs(60));
                println!("{} {} sums differ from nobody first at minute {:?}", war.0, plan.name, first);
            }
        }
        if let Some(base) = nobody {
            println!("{} nobody over {:?} at tick {}", war.0, base.over, base.tick);
        }
    }
}
