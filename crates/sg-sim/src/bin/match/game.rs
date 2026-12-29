//! Whole games.

use crate::{
    args::{Args, side_by_side},
    story::{Story, clock, listed, who},
};
use sg_contract::*;
use sg_sim::{check::Watch, player::Person, tally};
use std::{collections::BTreeMap, fmt::Write, time::Instant};

struct Plan {
    level: String,
    seats: Vec<(People, Option<Skill>)>,
    ticks: u32,
    story: bool,
    times: bool,
    twin: bool,
    brief: bool,
}
struct Told {
    text: String,
    winner: Option<u8>,
    ticks: u32,
    broken: usize,
}

pub fn games(rules: &Rules, args: &Args) -> Result<bool, String> {
    let level = args.text("--level").unwrap_or("twinbay").to_owned();
    let Some(known) = sg_maps::levels().into_iter().find(|l| l.key == level) else {
        return Err(format!("no level {level}; there are {:?}", sg_maps::levels().iter().map(|l| l.key).collect::<Vec<_>>()));
    };
    let names = args.list("--peoples");
    let mut peoples = Vec::new();
    for n in &names {
        peoples.push(match *n {
            "rig" => People::Rig,
            "brine" => People::Brine,
            "vit" => People::Vit,
            _ => return Err(format!("no people {n}: rig, brine, vit")),
        });
    }
    let mut skills = Vec::new();
    for s in args.list("--skills") {
        skills.push(match s {
            "calm" => Some(Skill::Calm),
            "even" => Some(Skill::Even),
            "sharp" => Some(Skill::Sharp),
            "person" => None,
            _ => return Err(format!("no skill {s}: calm, even, sharp, person")),
        });
    }
    let many = if peoples.is_empty() { usize::from(known.seats) } else { peoples.len().max(usize::from(known.seats)) };
    let seats = (0..many)
        .map(|i| {
            let people = if peoples.is_empty() { People::ALL[i % 3] } else { peoples[i % peoples.len()] };
            (people, if skills.is_empty() { Some(Skill::Even) } else { skills[i % skills.len()] })
        })
        .collect();
    let plan = Plan {
        level,
        seats,
        ticks: secs(60) * args.number("--minutes", 30),
        story: args.flag("--story"),
        times: args.flag("--times"),
        twin: args.flag("--twin"),
        brief: args.flag("--brief"),
    };
    let (seed, games) = (args.number("--seed", 1), args.number("--games", 1).max(1));
    let told = side_by_side(games as usize, args.threads(), |nr| {
        let t = play(rules, &plan, u64::from(seed) + nr as u64);
        // Each as soon as it is over; long runs are easier to bear.
        println!("{}", t.text);
        t
    });
    if games > 1 {
        let mut wins: BTreeMap<String, u32> = BTreeMap::new();
        for t in &told {
            let name = t.winner.map_or("nobody".into(), |team| {
                if team == DRAW {
                    "draw".into()
                } else {
                    plan.seats.get(usize::from(team)).map_or("?".into(), |s| format!("{:?}{team}", s.0))
                }
            });
            *wins.entry(name).or_default() += 1;
        }
        let mean = told.iter().map(|t| t.ticks).sum::<u32>() / games;
        println!("{games} games, {} on average: {wins:?}, {} broken", clock(mean), told.iter().filter(|t| t.broken > 0).count());
    }
    Ok(told.iter().all(|t| t.broken == 0))
}

fn play(rules: &Rules, plan: &Plan, seed: u64) -> Told {
    let seats = plan.seats.iter().enumerate().map(|(i, (people, computer))| Seat { people: *people, team: i as u8, computer: *computer });
    let setup = Setup { level: plan.level.clone(), seed, seats: seats.collect() };
    let mut w = sg_maps::start(&setup, rules);
    let mut persons: Vec<Person> =
        w.player_ids().filter(|p| w.player(*p).computer.is_none() && plan.level != "arena").map(Person::new).collect();
    let mut twin = plan.twin.then(|| w.clone());
    let mut watch = Watch::default();
    let mut story = Story::default();
    let mut broken: BTreeMap<String, (u32, u32, String)> = BTreeMap::new();
    let mut made: BTreeMap<PlayerId, BTreeMap<KindId, u32>> = BTreeMap::new();
    let mut times: Vec<(&'static str, Vec<u32>)> = Vec::new();
    let mut whole: Vec<u32> = Vec::new();
    while w.over.is_none() && w.tick < plan.ticks {
        for p in &mut persons {
            let said = p.think(&w, rules);
            w.queue.extend(said);
        }
        watch.before(&w, rules);
        if let Some(t) = &mut twin {
            t.queue.clone_from(&w.queue);
        }
        let (began, mut nr) = (Instant::now(), 0);
        let mut last = began;
        let events = sg_sim::step_with(&mut w, rules, |lane| {
            let now = Instant::now();
            if times.len() <= nr {
                times.push((lane, Vec::new()));
            }
            times[nr].1.push((now - last).as_micros() as u32);
            (last, nr) = (now, nr + 1);
        });
        whole.push(began.elapsed().as_micros() as u32);
        story.hear(&w, rules, &events);
        for e in &events {
            if let Event::Made { kind, player, .. } | Event::Built { kind, player, .. } | Event::Fused { kind, player, .. } = *e {
                *made.entry(player).or_default().entry(kind).or_default() += 1;
            }
            if let Event::Restarted { kind, player, .. } = *e {
                *made.entry(player).or_default().entry(kind).or_default() += 1;
            }
        }
        for fault in watch.look(&w, rules) {
            note(&mut broken, w.tick, fault);
        }
        if let Some(t) = &mut twin {
            sg_sim::step(t, rules);
            if w.tick.is_multiple_of(secs(30)) || w.over.is_some() {
                let (a, b) = (sg_maps::save(&w), sg_maps::save(t));
                if a != b {
                    note(&mut broken, w.tick, format!("twin: a loaded game goes another way: {}", difference(&a, &b)));
                }
                // From now on out of its own save.
                match sg_maps::load(&b) {
                    Ok(again) => *t = if a == b { again } else { w.clone() },
                    Err(why) => note(&mut broken, w.tick, format!("save: {why}")),
                }
            }
        }
        if w.tick.is_multiple_of(secs(60)) && plan.story {
            story.minute(&w, rules);
        }
    }
    let text = tell(&w, rules, plan, seed, &story, &broken, &made, &mut times, &mut whole);
    Told { text, winner: w.over, ticks: w.tick, broken: broken.len() }
}
fn note(broken: &mut BTreeMap<String, (u32, u32, String)>, tick: u32, fault: String) {
    let sort = fault.split(':').next().unwrap_or_default().to_owned();
    broken.entry(sort).or_insert((0, tick, fault)).0 += 1;
}
/// Where two saves begin to differ.
fn difference(a: &[u8], b: &[u8]) -> String {
    let at = a.iter().zip(b).position(|(a, b)| a != b).unwrap_or(a.len().min(b.len()));
    let part = |s: &[u8]| String::from_utf8_lossy(&s[at.saturating_sub(120).min(s.len())..(at + 60).min(s.len())]).into_owned();
    format!("...{}\n     or ...{}", part(a), part(b))
}

fn tell(
    w: &World,
    rules: &Rules,
    plan: &Plan,
    seed: u64,
    story: &Story,
    broken: &BTreeMap<String, (u32, u32, String)>,
    made: &BTreeMap<PlayerId, BTreeMap<KindId, u32>>,
    times: &mut [(&'static str, Vec<u32>)],
    whole: &mut [u32],
) -> String {
    let mut s = String::new();
    if plan.story {
        for line in story.lines() {
            let _ = writeln!(s, "{line}");
        }
    }
    let army = tally::armies(w, rules);
    let army = |p: PlayerId| army.get(usize::from(p.0)).copied().unwrap_or(0);
    let winner = match w.over {
        Some(DRAW) => "a draw: all out in the same tick".to_owned(),
        Some(team) => w.player_ids().filter(|p| w.player(*p).team == team).map(|p| who(w, p)).collect::<Vec<_>>().join("+") + " wins",
        None => {
            let ahead = w.player_ids().max_by_key(|p| army(*p) + w.player(*p).tally.razed * 200).map_or(String::new(), |p| who(w, p));
            format!("nobody wins ({ahead} is ahead)")
        }
    };
    let whole_line = summary(whole);
    let _ = writeln!(s, "{} seed {seed}: {winner} after {}; {whole_line}; {:016x}", plan.level, clock(w.tick), sg_sim::print_of(w));
    if !plan.brief {
        for p in w.player_ids() {
            let t = &w.player(p).tally;
            let peak = t.army.iter().max().copied().unwrap_or(0);
            let income = t.income.iter().max().copied().unwrap_or(0);
            let _ = writeln!(
                s,
                "  {:7} army {} (at most {peak}), salt {} glow {} (at most {income} a minute), made {} built {} killed {} lost {} razed {}",
                who(w, p),
                army(p),
                t.salt,
                t.glow,
                t.made,
                t.built,
                t.killed,
                t.lost,
                t.razed
            );
            if let Some(m) = made.get(&p) {
                let _ = writeln!(s, "          {}", listed(rules, m));
            }
        }
        let no = story.refusals();
        if !no.is_empty() {
            let _ = writeln!(s, "  refused: {no}");
        }
    }
    if plan.times {
        for (lane, t) in times.iter_mut() {
            let _ = writeln!(s, "  {lane:>8} {}", summary(t));
        }
    }
    for (much, tick, fault) in broken.values() {
        let _ = writeln!(s, "BROKEN {} seed {seed}, {much} times, first at {} (tick {tick}): {fault}", plan.level, clock(*tick));
    }
    s.truncate(s.trim_end().len());
    s
}
/// Microseconds into "0.52 ms a tick, p99 1.20, most 3.10".
fn summary(t: &mut [u32]) -> String {
    t.sort_unstable();
    let ms = |us: u32| f64::from(us) / 1000.0;
    let mean = t.iter().map(|x| u64::from(*x)).sum::<u64>() as f64 / t.len().max(1) as f64 / 1000.0;
    let p99 = t.get(t.len() * 99 / 100).copied().unwrap_or(0);
    format!("{mean:.3} ms a tick, p99 {:.2}, most {:.2}", ms(p99), ms(t.last().copied().unwrap_or(0)))
}
