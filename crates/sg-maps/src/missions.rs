//! One mission for each people. No script: where one stands at the start, and what the map offers, teach the rule.

use crate::{
    arena::draw_up,
    home::{self, Home, building, settle},
    paint::{Paint::*, Painter, Side, Turns},
};
use sg_contract::*;

const ME: PlayerId = PlayerId(0);
const FOE: PlayerId = PlayerId(1);
/// The old wrecks count as fallen so late: time enough to find them before they rust away.
const LIES: u32 = secs(10 * 60);

/// "Nothing is thrown away": a poor hollow (and an enemy no richer), a graveyard of machines, and rich salt further on, to which the whole base can drive.
pub fn rig(seats: &[Seat], setup: &Setup, rules: &Rules) -> World {
    let mut p = Painter::new(80, 64, Turns::None, 41);
    p.rim(3, Rock);
    // The heights in the north, home of the Vitrine, with two ways up.
    p.blob((62, 14), (20, 13), Land(1));
    p.rim(3, Rock);
    p.start((14, 48), 0, Side::Sw);
    p.salt(700);
    p.start((63, 15), 1, Side::Ne);
    p.salt(500);
    p.ramp((52, 26), (57, 29), Side::N, 0);
    p.ramp((40, 11), (43, 16), Side::E, 0);
    // A ridge with a gate round the hollow; behind it the graveyard.
    p.band(&[(2, 31), (16, 33), (25, 35), (28, 42)], 2, Rock);
    p.band(&[(27, 52), (26, 63)], 2, Rock);
    p.base((60, 48), 0, Side::Se, 8);
    p.base((17, 14), 0, Side::Nw, 7);
    p.salt(500);
    p.blob((44, 40), (3, 5), Rock);
    p.blob((30, 22), (6, 4), Basin);
    let (mut w, homes) = p.finish();
    let ([me, foe], true) = (first_two(&homes), w.map.starts.len() >= 2) else { return w };
    home::seat(&mut w, setup, seats, rules);
    settle(&mut w, rules, ME, me);
    w.player_mut(ME).salt = 250;
    place(&mut w, rules, ME, &[("bunkhouse", 20, 42), ("crewhall", 10, 39)]);
    troop(&mut w, rules, ME, &[("rivet", 6), ("torcher", 3)], (22, 47), (34, 47));
    for (key, x, y) in
        [("dozer", 34, 45), ("dozer", 37, 49), ("skipjack", 33, 51), ("skipjack", 40, 47), ("kettle", 38, 44), ("piledriver", 36, 54)]
    {
        wreck(&mut w, rules, key, Tile::new(x, y));
    }
    settle(&mut w, rules, FOE, foe);
    place(&mut w, rules, FOE, &[("heliostat", 55, 12), ("heliostat", 57, 8), ("kiln", 57, 18), ("oculus", 51, 20), ("oculus", 48, 9)]);
    // Enough to stop a rush with the first machines; whoever drives over there needs a second wave.
    troop(&mut w, rules, FOE, &[("gloss", 2), ("flint", 3), ("glint", 4)], (50, 15), (48, 30));
    // Two who look through the wreckage, too.
    troop(&mut w, rules, FOE, &[("flint", 2)], (47, 47), (34, 47));
    w
}

/// "The tide": a broad pan between the two. The eggs hatch when the sea comes in, and then it is the enemy who wades.
pub fn brine(seats: &[Seat], setup: &Setup, rules: &Rules) -> World {
    let mut p = Painter::new(88, 64, Turns::None, 43);
    p.band(&[(43, -2), (41, 20), (45, 40), (43, 66)], 11, Basin);
    p.rim(3, Rock);
    p.rect((60, 0), (87, 8), Rock);
    // By sea to the back of the enemy.
    p.band(&[(24, 6), (44, 5), (66, 6), (80, 12)], 3, Deep);
    p.blob((82, 14), (7, 8), Deep);
    p.start((14, 32), 0, Side::W);
    p.start((72, 38), 0, Side::Se);
    p.salt(1000);
    p.base((17, 53), 0, Side::Sw, 7);
    p.base((60, 14), 0, Side::Sw, 7);
    // The gate of the enemy; the beach in the north has none.
    p.band(&[(58, 26), (59, 33)], 2, Rock);
    p.band(&[(59, 43), (60, 57)], 2, Rock);
    p.blob((42, 30), (4, 3), Land(0));
    let (mut w, homes) = p.finish();
    let ([me, foe], true) = (first_two(&homes), w.map.starts.len() >= 2) else { return w };
    home::seat(&mut w, setup, seats, rules);
    settle(&mut w, rules, ME, me);
    // The first tide comes soon, and with it the first brood.
    w.tide.turns = secs(25);
    w.player_mut(ME).salt = 250;
    let mine = [("kelpbed", 20, 29), ("kelpbed", 15, 38), ("broodpool", 19, 35), ("grotto", 23, 30), ("tidespire", 25, 33)];
    place(&mut w, rules, ME, &mine);
    let pool = rules.named("broodpool");
    let eggs = ["nipper", "nipper", "nipper", "snapper", "snapper"].map(|k| (rules.named(k), 0));
    for (_, u) in w.units.iter_mut().filter(|(_, u)| u.kind == pool) {
        u.brine.eggs = eggs.to_vec();
    }
    troop(&mut w, rules, ME, &[("nipper", 4), ("volt", 2)], (28, 34), (44, 32));
    settle(&mut w, rules, FOE, foe);
    place(&mut w, rules, FOE, &[("bunkhouse", 70, 31), ("crewhall", 65, 45), ("nailpost", 63, 36), ("nailpost", 63, 41)]);
    troop(&mut w, rules, FOE, &[("rivet", 3)], (66, 38), (44, 38));
    w
}

/// "Red, yellow and blue make everything": many small ones to fuse, and a mirror on a shelf where no way leads up.
pub fn vit(seats: &[Seat], setup: &Setup, rules: &Rules) -> World {
    let mut p = Painter::new(72, 72, Turns::None, 47);
    p.rim(3, Rock);
    p.rect((0, 60), (12, 71), Rock);
    p.blob((15, 56), (15, 13), Land(1));
    p.rim(3, Rock);
    p.start((15, 57), 1, Side::Sw);
    p.ramp((29, 52), (32, 57), Side::W, 0);
    // The shelf: no ramp. From its edge one looks down on the way between the two.
    p.blob((18, 20), (13, 10), Land(2));
    p.base((16, 19), 2, Side::Nw, 7);
    p.salt(2000);
    p.start((56, 15), 0, Side::Ne);
    p.base((55, 56), 0, Side::Se, 7);
    p.blob((44, 38), (9, 6), Basin);
    p.band(&[(44, 34), (42, 22)], 2, Basin);
    p.blob((62, 34), (4, 3), Deep);
    p.blob((38, 10), (3, 5), Rock);
    p.blob((40, 47), (4, 2), Rock);
    let (mut w, homes) = p.finish();
    let ([me, foe], true) = (first_two(&homes), w.map.starts.len() >= 2) else { return w };
    home::seat(&mut w, setup, seats, rules);
    settle(&mut w, rules, ME, me);
    w.player_mut(ME).salt = 100;
    place(
        &mut w,
        rules,
        ME,
        &[("heliostat", 10, 49), ("heliostat", 14, 48), ("kiln", 22, 62), ("crucible", 19, 49), ("mirror", 22, 57), ("mirror", 21, 21)],
    );
    troop(&mut w, rules, ME, &[("gloss", 3), ("flint", 3), ("glint", 3)], (26, 55), (44, 40));
    settle(&mut w, rules, FOE, foe);
    place(
        &mut w,
        rules,
        FOE,
        &[("kelpbed", 61, 20), ("kelpbed", 57, 21), ("broodpool", 52, 20), ("stinger", 48, 18), ("stinger", 50, 11), ("tidespire", 49, 15)],
    );
    troop(&mut w, rules, FOE, &[("bulwark", 2), ("nipper", 6), ("snapper", 4)], (47, 23), (44, 38));
    w
}

/// The homes of both; for a map that has fewer an empty one, and the caller stops.
fn first_two(homes: &[Home]) -> [&Home; 2] {
    static NOWHERE: Home = Home { at: Tile::new(0, 0), salt: Vec::new() };
    [homes.first().unwrap_or(&NOWHERE), homes.get(1).unwrap_or(&NOWHERE)]
}
fn place(w: &mut World, rules: &Rules, by: PlayerId, what: &[(&str, u8, u8)]) {
    for (key, x, y) in what {
        building(w, rules, by, rules.named(key), Tile::new(*x, *y));
    }
}
/// Drawn up at a tile, looking at another.
fn troop(w: &mut World, rules: &Rules, by: PlayerId, who: &[(&str, usize)], at: (u8, u8), to: (u8, u8)) {
    let kinds: Vec<KindId> = who.iter().flat_map(|(key, n)| std::iter::repeat_n(rules.named(key), *n)).collect();
    draw_up(w, rules, by, Tile::new(at.0, at.1).middle(), Tile::new(to.0, to.1).middle(), &kinds, &[]);
}
/// A machine that fell here long ago.
fn wreck(w: &mut World, rules: &Rules, key: &str, at: Tile) {
    let kind = rules.named(key);
    let k = rules.kind(kind);
    let mut dice = Dice::new(u64::from(at.x) * 257 + u64::from(at.y));
    let face = Pos { x: dice.between(-ONE, ONE), y: dice.between(1, ONE) };
    let row = Wreck { kind, player: ME, at: at.middle(), face, hp: k.hp / 2, salt: k.salt * 2 / 5, since: LIES, started: 0, by: None };
    w.wrecks.add(row);
}
