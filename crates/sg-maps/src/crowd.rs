//! Maps for more than two: three in a ring, two against two, and four round an archipelago.

use crate::{
    home::Home,
    paint::{CRYSTAL, Paint, Paint::*, Painter, Side, Turns},
};
use sg_contract::World;

/// 136x136, three players. Six plateaus in a ring, 60 degrees apart, and everybody has an empty one on each hand. Two turns by a third do not
/// fit on tiles, so the ring is laid by hand and half a turn gives its other side; the test below measures that nobody walks further.
pub fn chairs() -> (World, Vec<Home>) {
    let mut p = Painter::new(136, 136, Turns::Half, 67);
    p.rect((0, 0), (135, 135), Rock);
    p.round((68, 68), (45, 45), 1, Land(0));
    // The pool, and an arm of it to the foot of each plateau: a dry path runs between, below the cliff; the broad way goes through the pool.
    p.blob((68, 68), (25, 25), Basin);
    p.blob((68, 68), (11, 11), Deep);
    for end in [(98, 60), (90, 90), (60, 98)] {
        p.band(&[(68, 68), end], 2, Deep);
    }
    p.round((68, 68), (3, 3), 0, Rock);
    // Fords over the arms, where the way round the pool crosses them.
    for ford in [(92, 62), (86, 86), (62, 92)] {
        p.round(ford, (4, 4), 0, Basin);
    }
    // The salt lies away from the ramp: scouts must not have to push through those who harvest.
    let sites = [((118, 55), Side::Ne), ((105, 105), Side::Se), ((55, 118), Side::E)];
    for (at, _) in sites {
        p.round(at, (14, 14), 1, Land(1));
    }
    p.rim(3, Rock);
    for (at, back) in sites {
        p.start(at, 1, back);
    }
    // Second bases, clockwise behind each plateau and below the cliff of the next.
    p.base((118, 81), 0, Side::E, 7);
    p.base((81, 118), 0, Side::S, 7);
    p.base((31, 105), 0, Side::Sw, 7);
    p.ramp((110, 66), (115, 69), Side::N, 0);
    p.ramp((91, 109), (94, 114), Side::E, 0);
    p.ramp((41, 109), (44, 114), Side::E, 0);
    let (mut w, homes) = p.finish();
    // Every second plateau, 120 degrees apart; the others stay empty.
    const TAKEN: [usize; 3] = [0, 3, 4];
    w.map.starts = TAKEN.iter().filter_map(|i| w.map.starts.get(*i).copied()).collect();
    let homes = TAKEN.iter().filter_map(|i| homes.get(*i).cloned()).collect();
    (w, homes)
}

/// 136x112, two against two. Friends live one above the other in the west (or the east) and have one gate for both second bases.
pub fn neighbours() -> (World, Vec<Home>) {
    const HIGH: i32 = 112;
    let mut p = Painter::new(136, 112, Turns::Half, 71);
    // North and south are mirrored, too, so that both friends have the same.
    let both = |p: &mut Painter, a: (i32, i32), b: (i32, i32), paint: Paint| {
        p.rect(a, b, paint);
        p.rect((a.0, HIGH - 1 - b.1), (b.0, HIGH - 1 - a.1), paint);
    };
    let flip = |(x, y): (i32, i32)| (x, HIGH - y);
    p.rim(2, Rock);
    both(&mut p, (0, 0), (15, 9), Rock);
    // The sea along the edge, and the channels from there to the pan in the middle. They make an island of the salt between them.
    p.blob((68, 56), (14, 17), Basin);
    for sea in [vec![(38, 5), (68, 5)], vec![(56, 6), (56, 34), (64, 45)]] {
        p.band(&sea, 3, Deep);
        p.band(&sea.into_iter().map(flip).collect::<Vec<_>>(), 3, Deep);
    }
    both(&mut p, (51, 29), (61, 35), Basin);
    both(&mut p, (62, 33), (68, 41), Basin);
    // The one way through the middle that is always dry.
    p.rect((50, 54), (85, 57), Land(0));
    p.rect((50, 54), (85, 57), Free);
    for (at, back) in [((18, 19), Side::Nw), (flip((18, 19)), Side::Sw)] {
        p.round(at, (17, 16), 1, Land(1));
        p.rim(2, Rock);
        p.start(at, 1, back);
    }
    // The wall with the common gate.
    both(&mut p, (31, 33), (35, 44), Rock);
    p.base((17, 45), 0, Side::W, 7);
    p.base(flip((17, 45)), 0, Side::W, 7);
    p.base((45, 21), 0, Side::N, 7);
    p.base(flip((45, 21)), 0, Side::S, 7);
    // This one lies on the axis: half a turn gives its twin.
    p.base((68, 22), 0, Side::N, 7);
    p.salt(CRYSTAL + 300);
    both(&mut p, (43, 40), (45, 43), Rock);
    p.ramp((20, 34), (25, 37), Side::N, 0);
    p.ramp((20, HIGH - 38), (25, HIGH - 35), Side::S, 0);
    // Starts are north-west, south-east, south-west, north-east: players 0 and 2 are friends, 1 and 3 are, see `usual`.
    p.finish()
}

/// 140x140, four players in the middle of the sides. Four islands with rich salt, dry-shod only at low tide, and a dish of
/// salt between them.
pub fn buffet() -> (World, Vec<Home>) {
    let mut p = Painter::new(140, 140, Turns::Quarter, 83);
    p.rim(3, Rock);
    p.blob((136, 6), (17, 17), Rock);
    p.round((70, 70), (32, 32), 1, Basin);
    p.blob((89, 51), (16, 16), Basin);
    p.round((70, 70), (7, 7), 0, Deep);
    // Sounds between the islands, up to the shallows below each plateau.
    p.band(&[(70, 70), (70, 43)], 3, Deep);
    p.round((70, 18), (17, 15), 1, Land(1));
    p.rim(3, Rock);
    p.start((70, 18), 1, Side::Nw);
    p.base((100, 20), 0, Side::N, 7);
    p.base((118, 42), 0, Side::Ne, 7);
    p.base((89, 51), 0, Side::Sw, 7);
    p.salt(CRYSTAL + 500);
    // The dish in the middle: only swimmers and flyers land there, the others reach its salt from narrow shoals.
    p.round((70, 70), (4, 4), 0, Land(0));
    p.crystal((67, 67), 3000);
    p.band(&[(65, 65), (60, 60)], 1, Basin);
    // Cover on the way round.
    p.blob((106, 32), (2, 2), Rock);
    p.ramp((85, 17), (88, 22), Side::W, 0);
    p.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sg_contract::*;
    use std::{cmp::Reverse, collections::BinaryHeap};

    /// Tenths of a tile on foot from the free ground round `from`, before anything is built.
    fn walked(map: &Map, from: Tile) -> Vec<i32> {
        let mut far = vec![i32::MAX; map.cells.len()];
        far[map.nr(from)] = 0;
        let mut open = BinaryHeap::from([(Reverse(0), from)]);
        while let Some((Reverse(d), a)) = open.pop() {
            if d > far[map.nr(a)] {
                continue;
            }
            for (dx, dy) in (-1..=1).flat_map(|y| (-1..=1).map(move |x| (x, y))) {
                let Some(b) = map.at(i32::from(a.x) + dx, i32::from(a.y) + dy) else { continue };
                let to = d + if dx != 0 && dy != 0 { 14 } else { 10 };
                if to < far[map.nr(b)] && map.joined(a, b) {
                    far[map.nr(b)] = to;
                    open.push((Reverse(to), b));
                }
            }
        }
        far
    }
    /// What each player of a map walks: to every vent, the nearest first, and to the others.
    fn ways(w: &World) -> Vec<Vec<i32>> {
        let one = |s: &Tile| {
            let far = walked(&w.map, *s);
            let mut vents: Vec<i32> = w.fields.iter().filter(|f| f.1.good == Good::Glow).map(|f| far[w.map.nr(f.1.at)]).collect();
            vents.sort_unstable();
            vents.truncate(6);
            let mut foes: Vec<i32> = w.map.starts.iter().filter(|o| *o != s).map(|o| far[w.map.nr(*o)]).collect();
            foes.sort_unstable();
            vents.extend(foes);
            vents
        };
        w.map.starts.iter().map(one).collect()
    }
    /// Per cent for the long ways, tiles for the short ones. The vent of a second base lies on its near side for one friend of `neighbours` and
    /// on its far side for the other; opponents have the same.
    #[test]
    fn nobody_walks_further() {
        for (name, w, most, tiles) in [("chairs", chairs().0, 9, 3), ("neighbours", neighbours().0, 3, 13), ("buffet", buffet().0, 3, 3)] {
            let all = ways(&w);
            println!("{name}: {all:?}");
            for i in 0..all[0].len() {
                let (least, longest) = (all.iter().map(|a| a[i]).min().unwrap_or(0), all.iter().map(|a| a[i]).max().unwrap_or(0));
                assert!(longest < i32::MAX, "{name}: no way");
                assert!(
                    (longest - least) * 100 <= longest * most || longest - least <= tiles * 10,
                    "{name}: way {i} is {least} to {longest}"
                );
            }
        }
    }
}
