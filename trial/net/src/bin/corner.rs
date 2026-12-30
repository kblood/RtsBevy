//! Is it the corner or the number of the seat? Two equal computers on the map that draws the corner by lot (docs/MULTIPLAYER.md).
//! `corner <rig|brine|vit> <games> <threads> [level] [first seed]`: the seeds first .. first + games (first seed 1 by default).
use sg_contract::*;
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let people = match a.get(1).map(String::as_str) {
        Some("brine") => People::Brine,
        Some("vit") => People::Vit,
        _ => People::Rig,
    };
    let number = |i: usize, or: u64| a.get(i).and_then(|t| t.parse().ok()).unwrap_or(or);
    let (games, threads) = (number(2, 12), number(3, 3));
    let level = a.get(4).cloned().unwrap_or_else(|| "dice".into());
    let rules = sg_rules::rules();
    let first = number(5, 1);
    let (next, done) = (AtomicU64::new(first), Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= first + games {
                        return;
                    }
                    let seat = |team| Seat { people, team, computer: Some(Skill::Even) };
                    let setup = Setup { level: level.clone(), seed, seats: vec![seat(0), seat(1)] };
                    let mut w = sg_maps::start(&setup, &rules);
                    let home =
                        |w: &World, p: u8| w.units.iter().find(|(_, u)| u.player == PlayerId(p)).map_or(Pos { x: 0, y: 0 }, |u| u.1.at);
                    let (h, wide) = (home(&w, 0), home(&w, 1));
                    while w.over.is_none() && w.tick < secs(60) * 30 {
                        sg_sim::step(&mut w, &rules);
                    }
                    done.lock().unwrap().push((seed, w.over, (h.x < wide.x, h.y < wide.y), w.tick / 20));
                }
            });
        }
    });
    let done = done.into_inner().unwrap();
    let won = |t: u8| done.iter().filter(|d| d.1 == Some(t)).count();
    // Whoever began further west, and further north.
    let west = done.iter().filter(|d| d.1.is_some_and(|t| (t == 0) == d.2.0)).count();
    let north = done.iter().filter(|d| d.1.is_some_and(|t| (t == 0) == d.2.1)).count();
    let zero_west = done.iter().filter(|d| d.2.0).count();
    let decided = won(0) + won(1);
    println!(
        "{level} {people:?}: seat 0 won {}, seat 1 won {}, nobody {}; the western one won {west} of {decided}, the northern one {north}; seat 0 began west in {zero_west}",
        won(0),
        won(1),
        done.len() - decided
    );
}
