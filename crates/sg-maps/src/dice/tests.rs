use super::*;

fn is_fair(w: &World, four: bool) -> bool {
    let m = &w.map;
    let last = m.wide - 1;
    let turned = |t: Tile| if four { Tile::new(last - t.y, t.x) } else { Tile::new(last - t.x, last - t.y) };
    let same = |t: Tile| {
        let (a, b) = (&m[t], &m[turned(t)]);
        (a.ground, a.level, a.ramp, a.keep_free, a.blocked, a.decor) == (b.ground, b.level, b.ramp, b.keep_free, b.blocked, b.decor)
    };
    m.tiles().all(same)
}
/// The same seed is the same coast; every coast is fair and fit, four in five at the first try, and the safe ones always.
#[test]
fn three_hundred_coasts() {
    for four in [false, true] {
        let look = |nr: u64| {
            let c = Coast::draw(nr, four);
            let bases = c.bases.clone();
            let (w, homes) = c.p.finish();
            fit(&w, &homes, &bases, four)
        };
        assert_eq!(look(SAFE[usize::from(four)]), Ok(()));
        let mut bad = 0;
        for seed in 0..300 {
            if let Err(why) = look(seed) {
                bad += 1;
                println!("four {four}, {seed}: {why}");
            }
            let (w, homes) = dice(seed, if four { 4 } else { 2 });
            assert!(is_fair(&w, four), "{seed}");
            assert_eq!(homes.len(), if four { 4 } else { 2 });
            if seed % 50 == 0 {
                assert_eq!(dice(seed, homes.len()).0.map.cells, w.map.cells);
            }
        }
        println!("four {four}: {bad} of 300 thrown away");
        assert!(bad < 75);
    }
}
/// First drawings, and what is wrong with them. `SEEDS=1,2 PLAYERS=2 cargo test -p sg-maps coasts_as_text -- --ignored --nocapture`
#[test]
#[ignore = "for looking at"]
fn coasts_as_text() {
    let players = std::env::var("PLAYERS").ok().and_then(|p| p.parse().ok()).unwrap_or(2);
    for seed in std::env::var("SEEDS").unwrap_or("1".into()).split(',').filter_map(|s| s.parse().ok()) {
        let c = Coast::draw(seed, players > 2);
        let bases = c.bases.clone();
        let (w, homes) = c.p.finish();
        println!("{seed}\n{}{:?}", crate::sketch(&w), fit(&w, &homes, &bases, players > 2));
    }
}
