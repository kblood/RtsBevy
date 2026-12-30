//! Where each computer puts its buildings, next to the turned twin of the other one (docs/BALANCE.md, hightable).
//! `layout <level> [seed] [minutes] [people] [swap] [together] [trace <from> <to>]`: one war in the game's own turns. Prints every building that is placed
//! for the north-west player and for the south-east player (turned half round), in the order of their ticks, and the
//! fields with their middles. A line pair is equal when the kind and the turned place agree.
use sg_contract::*;

fn people_of(word: Option<&String>) -> People {
    match word.map(String::as_str) {
        Some("brine") => People::Brine,
        Some("vit") => People::Vit,
        _ => People::Rig,
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let level = a.get(1).cloned().unwrap_or_else(|| "hightable".into());
    let seed: u64 = a.get(2).and_then(|t| t.parse().ok()).unwrap_or(1);
    let minutes: u32 = a.get(3).and_then(|t| t.parse().ok()).unwrap_or(12);
    let people = people_of(a.get(4));
    let swap = a.iter().any(|w| w == "swap");
    let rules = sg_rules::rules();
    let seats = vec![Seat { people, team: 0, computer: Some(Skill::Even) }, Seat { people, team: 1, computer: Some(Skill::Even) }];
    let mut w = sg_maps::start(&Setup { level: level.clone(), seed, seats }, &rules);
    let sum = |i: usize| i32::from(w.map.starts[i].x) + i32::from(w.map.starts[i].y);
    let nw: u8 = if sum(0) <= sum(1) { 0 } else { 1 };
    let nw = if swap { 1 - nw } else { nw };
    let (wide, high) = (i32::from(w.map.wide) * ONE, i32::from(w.map.high) * ONE);
    let turn = |p: Pos| Pos { x: wide - p.x, y: high - p.y };
    let (wid, hig) = (i32::from(w.map.wide), i32::from(w.map.high));
    // `trace <from> <to>` (ticks, after `layout`'s own arguments): every event of these ticks, with `together` thinking.
    let trace: Option<(u32, u32)> = a.iter().position(|w| w == "trace").and_then(|i| Some((a.get(i + 1)?.parse().ok()?, a.get(i + 2)?.parse().ok()?)));
    let together = a.iter().any(|w| w == "together");
    let mut placed: Vec<(u32, u8, String, Pos)> = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    for (_, f) in w.fields.iter() {
        fields.push(format!("field {:?} at {:?} turned {:?}", f.good, f.middle(), turn(f.middle())));
    }
    fields.sort();
    while w.over.is_none() && w.tick < secs(60) * minutes {
        let events = if together { sg_sim::step_together(&mut w, &rules) } else { sg_sim::step(&mut w, &rules) };
        if let Some((from, to)) = trace
            && (from..=to).contains(&w.tick)
        {
            for e in &events {
                println!("tick {} {:?}", w.tick, e);
            }
            for c in &w.now {
                println!("tick {} command {:?}", w.tick, c);
            }
            for id in [UnitId(13), UnitId(14)] {
                if let Some(u) = w.units.get(id) {
                    println!("tick {} unit {:?} orders {:?} go {:?} busy {} walk {:?}", w.tick, id, u.orders, std::mem::discriminant(&u.go), u.busy_until, u.walk.stuck);
                }
            }
        }
        for e in events {
            if let Event::Placed { kind, player, at, .. } | Event::Built { kind, player, at, .. } = e {
                let name = rules.kind(kind).key.to_string();
                if placed.iter().all(|p| !(p.1 == player.0 && p.2 == name && p.3 == at)) {
                    placed.push((w.tick, player.0, name, at));
                }
            }
        }
    }
    println!("{level} seed {seed} {people:?}: {hig}x{wid} tiles, north-west is player {nw}, {} minutes, tick {}", minutes, w.tick);
    for f in &fields {
        println!("  {f}");
    }
    let mine: Vec<&(u32, u8, String, Pos)> = placed.iter().filter(|p| p.1 == nw).collect();
    let theirs: Vec<&(u32, u8, String, Pos)> = placed.iter().filter(|p| p.1 != nw).collect();
    println!("north-west: {} placements; south-east: {} placements (turned)", mine.len(), theirs.len());
    let n = mine.len().max(theirs.len()).min(60);
    for i in 0..n {
        let left = mine.get(i).map_or(String::from("-"), |p| format!("t{:>5} {:<12} {:>3},{:<3}", p.0, p.2, p.3.x / ONE, p.3.y / ONE));
        let right = theirs.get(i).map_or(String::from("-"), |p| {
            let q = turn(p.3);
            format!("t{:>5} {:<12} {:>3},{:<3}", p.0, p.2, q.x / ONE, q.y / ONE)
        });
        println!("  {left:<36} | {right}");
    }
}
