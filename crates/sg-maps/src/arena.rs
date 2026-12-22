//! Three mixed armies march at each other from the first tick on, for looking and for measuring.

use crate::{
    home::{self, unit},
    paint::{Paint, Painter, Turns},
};
use sg_contract::*;

pub const MIDDLE: Tile = Tile::new(40, 36);
const CAMPS: [Tile; 3] = [Tile::new(17, 17), Tile::new(63, 17), Tile::new(40, 60)];
/// Tiles from one end of a rank to the other; parts between two of a rank.
const RANK: i32 = 17 * ONE;
const APART: i32 = ONE / 3;
/// From the first rank to the last, by people.
#[rustfmt::skip]
const ARMIES: [&[(&str, usize)]; 3] = [
    &[("dozer", 4), ("landship", 1), ("skipjack", 5), ("torcher", 4), ("rivet", 10), ("kettle", 4), ("bosun", 1), ("lookout", 4), ("boxcar", 2),
        ("hoist", 2), ("gull", 4), ("piledriver", 2), ("dredger", 2)],
    &[("bulwark", 4), ("leviathan", 1), ("nipper", 12), ("urchin", 4), ("courser", 3), ("volt", 4), ("snapper", 8), ("angler", 2), ("inkweaver", 1),
        ("lantern", 1), ("manta", 3), ("puffer", 2), ("nautilus", 2)],
    &[("pyre", 4), ("aurora", 1), ("gloss", 6), ("flint", 8), ("amaranth", 3), ("bastion", 2), ("glint", 8), ("viridian", 2), ("kaleido", 1),
        ("facet", 2), ("flare", 4), ("sunlance", 3), ("rosewindow", 1)],
];

pub fn make(seats: &[Seat], setup: &Setup, rules: &Rules) -> World {
    let mut p = Painter::new(80, 74, Turns::None, 3);
    p.rim(3, Paint::Rock);
    p.blob((40, 36), (9, 6), Paint::Basin);
    p.blob((40, 5), (9, 5), Paint::Deep);
    p.blob((12, 48), (7, 9), Paint::Deep);
    p.blob((68, 48), (7, 9), Paint::Deep);
    p.blob((20, 36), (2, 2), Paint::Rock);
    p.blob((60, 36), (2, 2), Paint::Rock);
    let (mut w, _) = p.finish();
    home::seat(&mut w, setup, seats, rules);
    w.map.starts = CAMPS.to_vec();
    for (nr, army) in ARMIES.into_iter().enumerate() {
        w.player_mut(PlayerId(nr as u8)).salt = 0;
        // To the middle, then through both other camps, until nobody is left.
        let goals = [MIDDLE, CAMPS[(nr + 1) % 3], CAMPS[(nr + 2) % 3]];
        let kinds: Vec<KindId> = army.iter().flat_map(|(key, n)| std::iter::repeat_n(rules.named(key), *n)).collect();
        draw_up(
            &mut w,
            rules,
            PlayerId(nr as u8),
            CAMPS[nr].middle(),
            MIDDLE.middle(),
            &kinds,
            &goals.map(|t| Order::AttackMove(t.middle())),
        );
    }
    w
}
/// Ranks one behind the other round `at`, all looking at `to`.
pub fn draw_up(w: &mut World, rules: &Rules, by: PlayerId, at: Pos, to: Pos, kinds: &[KindId], orders: &[Order]) {
    let far = at.dist(to).max(1);
    // Ahead and to the side, each one tile long.
    let ahead = Pos { x: (to.x - at.x) * ONE / far, y: (to.y - at.y) * ONE / far };
    let side = Pos { x: -ahead.y, y: ahead.x };
    let wide = |k: &KindId| 2 * rules.kind(*k).radius + APART;
    let mut ranks: Vec<Vec<KindId>> = Vec::new();
    let mut full = RANK;
    for k in kinds {
        if full + wide(k) > RANK {
            ranks.push(Vec::new());
            full = 0;
        }
        full += wide(k);
        if let Some(rank) = ranks.last_mut() {
            rank.push(*k);
        }
    }
    let deep = |rank: &[KindId]| rank.iter().map(wide).max().unwrap_or(0);
    let mut back = -ranks.iter().map(|r| deep(r)).sum::<i32>() / 2;
    for rank in &ranks {
        let row = back + deep(rank) / 2;
        back += deep(rank);
        let mut x = -rank.iter().map(wide).sum::<i32>() / 2;
        for k in rank {
            let col = x + wide(k) / 2;
            x += wide(k);
            let place = |a: i32, s: i32, at: i32| {
                at + (i64::from(s) * i64::from(col) / i64::from(ONE) - i64::from(a) * i64::from(row) / i64::from(ONE)) as i32
            };
            let spot = Pos { x: place(ahead.x, side.x, at.x), y: place(ahead.y, side.y, at.y) };
            let look = Pos { x: spot.x + ahead.x, y: spot.y + ahead.y };
            let id = unit(w, rules, by, *k, spot, look);
            if let Some(u) = w.units.get_mut(id) {
                u.orders = orders.to_vec();
            }
        }
    }
}
