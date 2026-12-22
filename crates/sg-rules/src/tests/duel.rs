//! Paper fights: two groups of the same price walk at each other on an open field. No walls, no fog, no abilities, no tide; so the numbers only
//! show who is made to beat whom. The table: `cargo test -p sg-rules --offline table -- --ignored --nocapture`.

use super::*;

/// What a group costs. Glow counts more than salt, and most for those who get the least of it.
const PRICE: i32 = 900;

struct One {
    side: usize,
    at: Pos,
    hp: i32,
    slow: u32,
    burn: u32,
    struck: bool,
    ready: Vec<u32>,
}
fn value(r: &Rules, id: KindId) -> i32 {
    let (salt, glow) = worth(r, id);
    salt + glow * if r.kind(id).people == People::Rig { 3 } else { 5 } / 2
}
/// Percent of its price that the winner has left; below 0 when the second one wins.
pub fn duel(r: &Rules, a: &str, b: &str) -> i32 {
    let ids = [r.named(a), r.named(b)];
    let mut all: Vec<One> = Vec::new();
    let many = ids.map(|id| (PRICE / value(r, id)).max(1));
    for (side, id) in ids.into_iter().enumerate() {
        let k = r.kind(id);
        for i in 0..many[side] {
            // Rows of seven.
            let (row, place) = (i / 7, i % 7);
            let gap = k.radius * 5 / 2;
            let away = 6 * ONE + row * gap;
            let at = Pos { x: if side == 0 { -away } else { away }, y: (place - many[side].min(7) / 2) * gap };
            all.push(One { side, at, hp: k.hp + k.shield, slow: 0, burn: 0, struck: false, ready: vec![0; k.weapons.len()] });
        }
    }
    for now in 0..secs(90) {
        for i in 0..all.len() {
            if all[i].hp <= 0 {
                continue;
            }
            let me = all[i].side;
            let (k, foe) = (r.kind(ids[me]), r.kind(ids[1 - me]));
            // As `sg-fight` has it: two points every half second.
            if all[i].burn > now && now % 10 == 0 {
                all[i].hp -= 2;
            }
            let from = all[i].at;
            let mut near: Vec<(i32, usize)> = (0..all.len())
                .filter(|j| all[*j].side != me && all[*j].hp > 0)
                .map(|j| ((from.dist(all[j].at) - k.radius - foe.radius).max(0), j))
                .collect();
            near.sort_unstable();
            let Some(&(first, _)) = near.first() else { continue };
            let mut in_reach = false;
            for (n, w) in k.weapons.iter().enumerate() {
                // The Angler comes up with its first bite.
                let set = k.key == "piledriver" || k.key == "angler" && !all[i].struck;
                let fits = if foe.flies { w.air } else { w.ground } && w.when != if set { When::NotSet } else { When::OnlySet };
                if !fits {
                    continue;
                }
                let Some(&(_, at)) = near.iter().find(|x| x.0 >= w.least && x.0 <= w.reach) else { continue };
                in_reach = true;
                if all[i].ready[n] > now {
                    continue;
                }
                all[i].ready[n] = now + w.pause;
                let full = w.damage + w.bonus.map_or(0, |b| if b.0 == foe.body { b.1 } else { 0 });
                let full = if k.key == "angler" && !all[i].struck { full * 3 } else { full };
                all[i].struck = true;
                let target = all[at].at;
                let mut jumps = w.jumps;
                let mut hits = vec![(at, full)];
                for &(_, j) in near.iter().filter(|x| x.1 != at) {
                    let d = (target.dist(all[j].at) - foe.radius).max(0);
                    // Beside the line: the area of the triangle over its base.
                    let (x, y, u, v) = (target.x - from.x, target.y - from.y, all[j].at.x - from.x, all[j].at.y - from.y);
                    let beside = ((i64::from(x) * i64::from(v) - i64::from(y) * i64::from(u)).abs() / i64::from(from.dist(target).max(1))) as i32;
                    if w.line && beside <= foe.radius && from.dist(all[j].at) <= w.reach + k.radius + foe.radius {
                        hits.push((j, full));
                    } else if w.splash > 0 && d <= w.splash {
                        hits.push((j, full / 2));
                    } else if jumps > 0 && d <= 2 * ONE {
                        jumps -= 1;
                        hits.push((j, full));
                    }
                }
                for (j, much) in hits {
                    all[j].hp -= (much - foe.armour).max(1);
                    match w.afflicts {
                        Some((Affliction::Slowed, t)) => all[j].slow = now + t,
                        Some((Affliction::Burning | Affliction::Poisoned, t)) => all[j].burn = now + t,
                        _ => {}
                    }
                }
                if k.key == "urchin" {
                    all[i].hp = 0;
                }
            }
            if !in_reach && first > 0 && k.key != "piledriver" {
                // Up to the nearest that still has room round it.
                let crowd = |j: usize| {
                    let round = 6 * (k.radius + foe.radius) / (2 * k.radius);
                    let close = all.iter().enumerate();
                    close.filter(|(n, o)| *n != i && o.side == me && o.hp > 0 && o.at.dist(all[j].at) < k.radius + foe.radius + ONE / 3).count()
                        < round as usize
                };
                let to = near.iter().find(|x| crowd(x.1)).unwrap_or(&near[0]).1;
                let step = if all[i].slow > now { k.speed / 2 } else { k.speed };
                // Buildings and those that are set stay; others stop at the edge.
                let most = (from.dist(all[to].at) - k.radius - foe.radius).max(0);
                all[i].at = from.toward(all[to].at, step.min(most));
            }
        }
        if [0, 1].iter().any(|s| all.iter().all(|o| o.side != *s || o.hp <= 0)) {
            break;
        }
    }
    let left = |s: usize| {
        let full = i64::from(r.kind(ids[s]).hp + r.kind(ids[s]).shield) * i64::from(many[s]);
        (all.iter().filter(|o| o.side == s).map(|o| i64::from(o.hp.max(0))).sum::<i64>() * 100 / full) as i32
    };
    left(0) - left(1)
}

const FIGHTERS: [&[&str]; 3] = [
    &["rivet", "torcher", "lookout", "skipjack", "dozer", "hoist", "piledriver", "kettle", "gull", "dredger", "landship"],
    &["nipper", "snapper", "urchin", "volt", "courser", "bulwark", "angler", "inkweaver", "nautilus", "puffer", "manta", "leviathan"],
    &["flint", "glint", "gloss", "pyre", "sunlance", "bastion", "flare", "viridian", "amaranth", "aurora", "rosewindow"],
];

#[test]
#[ignore = "prints the table for docs/BALANCE.md"]
fn table() {
    let r = rules();
    for (rows, cols) in [(0, 1), (0, 2), (1, 2)] {
        print!("\n{:>10}", "");
        FIGHTERS[cols].iter().for_each(|c| print!("{:>7}", &c[..c.len().min(6)]));
        println!("   mean");
        let mut down = vec![0; FIGHTERS[cols].len()];
        for a in FIGHTERS[rows] {
            print!("{a:>10}");
            let mut sum = 0;
            for (i, b) in FIGHTERS[cols].iter().enumerate() {
                let d = duel(&r, a, b);
                (sum, down[i]) = (sum + d, down[i] + d);
                print!("{d:>7}");
            }
            println!("{:>7}", sum / FIGHTERS[cols].len() as i32);
        }
        print!("{:>10}", "mean");
        down.iter().for_each(|d| print!("{:>7}", d / FIGHTERS[rows].len() as i32));
        println!();
    }
}
