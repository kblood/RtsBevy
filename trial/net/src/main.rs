//! What docs/MULTIPLAYER.md builds on, measured: do different machines come to the same world, and how large is what has to travel?
//! `prints [minutes]`: sums of whole wars, one line every two minutes of war; to be compared between machines.
//! `sizes`: orders, saves, sums, and how fast a machine catches up.
//! `wire`: two machines with a scripted person each; only orders travel, late and out of step.

use sg_contract::*;
use sg_sim::{player::Person, print_of, step};
use std::{collections::VecDeque, time::Instant};

const WARS: [(&str, u64, &str); 8] = [
    ("twinbay", 1, "rig:person brine:person"),
    ("saltflats", 7, "brine:person vit:person"),
    ("visiting", 3, "vit:person rig:person"),
    ("elbow", 5, "rig:sharp vit:person"),
    ("hightable", 2, "brine:sharp brine:person"),
    ("fourtides", 4, "rig:person brine:even vit:person rig:sharp"),
    ("neighbours", 6, "vit:person brine:even rig:person vit:sharp"),
    ("dice", 9, "rig:sharp brine:sharp vit:sharp brine:person"),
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
        // Two against two where the map is made for it.
        let team = if level == "neighbours" { i % 2 } else { i } as u8;
        Seat { people, team, computer }
    };
    Setup { level: level.into(), seed, seats: seats.split(' ').enumerate().map(seat).collect() }
}
fn persons(w: &World) -> Vec<Person> {
    w.player_ids().filter(|p| w.player(*p).computer.is_none()).map(Person::new).collect()
}

fn prints(minutes: u32) {
    let rules = sg_rules::rules();
    for war in WARS {
        let mut w = sg_maps::start(&setup(war), &rules);
        let mut people = persons(&w);
        let began = Instant::now();
        while w.over.is_none() && w.tick < secs(60) * minutes {
            for p in &mut people {
                let said = p.think(&w, &rules);
                w.queue.extend(said);
            }
            step(&mut w, &rules);
            if w.tick.is_multiple_of(secs(120)) || w.over.is_some() {
                println!("{} {} tick {} units {} {:016x}", war.0, war.1, w.tick, w.units.iter().count(), print_of(&w));
            }
        }
        eprintln!("{}: {} ticks in {} ms, over {:?}", war.0, w.tick, began.elapsed().as_millis(), w.over);
    }
}

fn sizes() {
    let rules = sg_rules::rules();
    for war in WARS {
        let first = sg_maps::start(&setup(war), &rules);
        let mut w = first.clone();
        let mut people = persons(&w);
        let mut orders: Vec<Command> = Vec::new();
        let mut most = 0;
        while w.over.is_none() && w.tick < secs(60) * 20 {
            let before = orders.len();
            for p in &mut people {
                let said = p.think(&w, &rules);
                orders.extend(said.iter().cloned());
                w.queue.extend(said);
            }
            most = most.max(orders[before..].iter().map(|c| postcard::to_allocvec(c).map_or(0, |b| b.len())).sum::<usize>());
            step(&mut w, &rules);
        }
        let small: Vec<usize> = orders.iter().map(|c| postcard::to_allocvec(c).map_or(0, |b| b.len())).collect();
        let text: usize = orders.iter().map(|c| serde_json::to_vec(c).map_or(0, |b| b.len())).sum();
        let t = Instant::now();
        let sum = print_of(&w);
        let print_us = t.elapsed().as_micros();
        let json = sg_maps::save(&w);
        let tight = postcard::to_allocvec(&w).map_or(0, |b| b.len());
        let t = Instant::now();
        let back = sg_maps::load(&json).map(|b| print_of(&b) == sum);
        let load_ms = t.elapsed().as_millis();
        // Back by the orders alone, as after a cut.
        let mut again = first.clone();
        let mut due = orders.iter().peekable();
        let t = Instant::now();
        while again.tick < w.tick {
            while let Some(c) = due.next_if(|c| c.tick <= again.tick + 1) {
                again.queue.push(c.clone());
            }
            step(&mut again, &rules);
        }
        let catch_ms = t.elapsed().as_millis();
        println!(
            "{:10} {:5} ticks {:3} units | {} orders of {} persons, {} bytes tight ({} at most), {} as text, most in one tick {} | save {} text {} tight, load {:?} {} ms | sum {} us | again {} ms = {} ticks/s, same {}",
            war.0,
            w.tick,
            w.units.iter().count(),
            orders.len(),
            people.len(),
            small.iter().sum::<usize>(),
            small.iter().max().unwrap_or(&0),
            text,
            most,
            json.len(),
            tight,
            back,
            load_ms,
            print_us,
            catch_ms,
            u128::from(w.tick) * 1000 / catch_ms.max(1),
            print_of(&again) == sum
        );
    }
}

struct Machine {
    w: World,
    person: Person,
    /// Newest tick of the other whose orders are here.
    heard: u32,
    said: u32,
    waits: u32,
    sums: Vec<(u32, u64)>,
}
/// Two machines, 10 ms at a time. Each says for every tick what its person ordered, `lead` ticks ahead; nobody runs a tick without both.
fn wire(lead: u32, way: u32, wobble: u32) {
    let rules = sg_rules::rules();
    for war in &WARS[..3] {
        let first = sg_maps::start(&setup(*war), &rules);
        let make = |p| Machine { w: first.clone(), person: Person::new(PlayerId(p)), heard: lead, said: lead, waits: 0, sums: Vec::new() };
        let mut m = [make(0), make(1)];
        // To machine 0 and to machine 1: when it arrives, for which tick, what.
        let mut lines: [VecDeque<(u32, u32, Vec<Command>)>; 2] = Default::default();
        let mut own: [Vec<Command>; 2] = Default::default();
        let mut due = [0u32, 50];
        let mut dice = 12345u32;
        for now in (0..).step_by(10) {
            if m.iter().all(|x| x.w.over.is_some() || x.w.tick >= secs(60) * 15) || now > 3_600_000 {
                break;
            }
            for i in 0..2 {
                while let Some((_, tick, orders)) = lines[i].pop_front_if(|l| l.0 <= now) {
                    m[i].heard = tick;
                    own[i].extend(orders);
                }
                if now < due[i] || m[i].w.over.is_some() || m[i].w.tick >= secs(60) * 15 {
                    continue;
                }
                let next = m[i].w.tick + 1;
                if m[i].said < next + lead {
                    let x = &mut m[i];
                    let mut said = x.person.think(&x.w, &rules);
                    x.said = next + lead;
                    said.iter_mut().for_each(|c| c.tick = next + lead);
                    own[i].extend(said.iter().cloned());
                    dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let there = now + way + (dice >> 16) % (wobble + 1);
                    // In order, as a stream brings it.
                    let there = there.max(lines[1 - i].back().map_or(0, |l| l.0));
                    lines[1 - i].push_back((there, next + lead, said));
                }
                if m[i].heard < next {
                    m[i].waits += 1;
                    continue;
                }
                let mut mine: Vec<Command> = own[i].extract_if(.., |c| c.tick == next).collect();
                // Whose order comes first decides who is served first, so it must be the same everywhere.
                mine.sort_by_key(|c| c.by);
                m[i].w.queue.extend(mine);
                let x = &mut m[i];
                step(&mut x.w, &rules);
                if x.w.tick.is_multiple_of(20) || x.w.over.is_some() {
                    x.sums.push((x.w.tick, print_of(&x.w)));
                }
                due[i] = now + 50;
            }
        }
        let same = m[0].sums.iter().zip(&m[1].sums).filter(|(a, b)| a == b).count();
        println!(
            "{} lead {lead} way {way}+{wobble} ms: ticks {} {}, {} of {} sums the same, stood still {} and {} times 10 ms, over {:?} {:?}",
            war.0,
            m[0].w.tick,
            m[1].w.tick,
            same,
            m[0].sums.len().max(m[1].sums.len()),
            m[0].waits,
            m[1].waits,
            m[0].w.over,
            m[1].w.over
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize, other: u32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(other);
    match args.first().map(String::as_str) {
        Some("sizes") => sizes(),
        Some("wire") => wire(number(1, 4), number(2, 60), number(3, 40)),
        _ => prints(number(1, 30)),
    }
}
