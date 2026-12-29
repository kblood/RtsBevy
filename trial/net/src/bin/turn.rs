//! The mirrored war: the player at the north-west corner against the player at the south-east one, the second's state turned
//! half round, tick by tick. A map that is a half turn of itself and a rule that does not look one way first gives equal
//! states; the first tick that differs is printed in full.
//! `turn <level> [seed] [minutes]`. Without a difference the last line says so.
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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let level = a.get(1).cloned().unwrap_or_else(|| "twinbay".into());
    let seed: u64 = a.get(2).and_then(|t| t.parse().ok()).unwrap_or(1);
    let minutes: u32 = a.get(3).and_then(|t| t.parse().ok()).unwrap_or(30);
    let rules = sg_rules::rules();
    let seats = vec![
        Seat { people: People::Rig, team: 0, computer: Some(Skill::Even) },
        Seat { people: People::Rig, team: 1, computer: Some(Skill::Even) },
    ];
    let mut w = sg_maps::start(&Setup { level: level.clone(), seed, seats }, &rules);
    let (wide, high) = (i32::from(w.map.wide) * ONE, i32::from(w.map.high) * ONE);
    let rot = |p: Pos| Pos { x: wide - p.x, y: high - p.y };
    let ids: Vec<PlayerId> = w.player_ids().collect();
    // The north-west one: the smaller sum of its start.
    let sum = |p: PlayerId| i32::from(w.map.starts[usize::from(p.0)].x) + i32::from(w.map.starts[usize::from(p.0)].y);
    let (nw, se) = if sum(ids[0]) <= sum(ids[1]) { (ids[0], ids[1]) } else { (ids[1], ids[0]) };
    println!(
        "{level} seed {seed}: north-west is player {} at {:?}, south-east is player {} at {:?}",
        nw.0,
        w.map.starts[usize::from(nw.0)],
        se.0,
        w.map.starts[usize::from(se.0)]
    );
    let state = |w: &World, p: PlayerId, turn: bool| -> Vec<String> {
        let f = |q: Pos| if turn { rot(q) } else { q };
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
    };
    let fields = |w: &World, turn: bool| -> Vec<String> {
        let mut out: Vec<String> = w
            .fields
            .iter()
            .map(|(_, fl)| {
                let m = if turn { rot(fl.middle()) } else { fl.middle() };
                format!("field {:?} {:?} left {}", fl.good, m, fl.left)
            })
            .collect();
        out.sort();
        out
    };
    // Cells that a player changes: buildings and wet ground.
    let cells = |w: &World, turn: bool| -> Vec<String> {
        let mut out = Vec::new();
        for t in w.map.tiles() {
            let o = if turn { Tile::new(w.map.wide - 1 - t.x, w.map.high - 1 - t.y) } else { t };
            let c = w.map[o];
            if c.blocked || c.wet {
                out.push(format!("{},{} {} {}", t.x, t.y, c.blocked, c.wet));
            }
        }
        out
    };
    while w.over.is_none() && w.tick < secs(60) * minutes {
        sg_sim::step(&mut w, &rules);
        let (mut p, mut q) = (state(&w, nw, false), state(&w, se, true));
        // Each side's lines hold its own salt; compare the lines as they are.
        let (hp, hq) = (hash(&mut p.clone()), hash(&mut q.clone()));
        let (fa, fb) = (fields(&w, false), fields(&w, true));
        let fields_same = fa == fb;
        let mut ca = cells(&w, false);
        let mut cb = cells(&w, true);
        ca.sort();
        cb.sort();
        let cells_same = ca == cb;
        let units_same = hp == hq;
        if !units_same || !fields_same || !cells_same {
            println!("tick {} differs: units {} fields {} cells {}", w.tick, units_same, fields_same, cells_same);
            p.sort();
            q.sort();
            let only_p: Vec<&String> = p.iter().filter(|l| !q.contains(l)).collect();
            let only_q: Vec<&String> = q.iter().filter(|l| !p.contains(l)).collect();
            println!("only north-west ({}):", only_p.len());
            for l in only_p.iter().take(8) {
                println!("  {l}");
            }
            println!("only south-east, turned ({}):", only_q.len());
            for l in only_q.iter().take(8) {
                println!("  {l}");
            }
            if !cells_same {
                let only: Vec<&String> = ca.iter().filter(|l| !cb.contains(l)).take(6).collect();
                println!("cells only in one: {only:?}");
            }
            if !fields_same {
                println!("fields differ: {:?}", fa.iter().filter(|l| !fb.contains(l)).take(6).collect::<Vec<_>>());
            }
            break;
        }
    }
    let winner = w.over.map_or("nobody".to_string(), |t| format!("team {t}"));
    println!("ended at tick {} with {winner}; north-west player is {:?}", w.tick, nw.0);
}
