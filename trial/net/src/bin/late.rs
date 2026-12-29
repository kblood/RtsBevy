//! Late saves for docs/MULTIPLAYER.md: how small does a world get when it has to be sent? Writes them to the folder given.
use sg_contract::*;
use sg_sim::{player::Person, step};
fn main() {
    let to = std::env::args().nth(1).expect("a folder");
    let rules = sg_rules::rules();
    for (level, seed, minutes) in [("twinbay", 1, 1), ("twinbay", 1, 8), ("neighbours", 6, 11), ("dice", 9, 15)] {
        let mut setup = sg_maps::usual(level, seed);
        setup.seats.iter_mut().take(1).for_each(|s| s.computer = None);
        let mut w = sg_maps::start(&setup, &rules);
        let mut p = Person::new(PlayerId(0));
        while w.over.is_none() && w.tick < secs(60) * minutes {
            let said = p.think(&w, &rules);
            w.queue.extend(said);
            step(&mut w, &rules);
        }
        let _ = std::fs::write(format!("{to}/{level}-{minutes}.json"), sg_maps::save(&w));
        let _ = std::fs::write(format!("{to}/{level}-{minutes}.bin"), postcard::to_allocvec(&w).unwrap_or_default());
    }
}
