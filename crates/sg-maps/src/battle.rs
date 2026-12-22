//! The maps for a real game. Everything is painted for the first player; the brush gives the others the same.

use crate::{
    home::Home,
    paint::{Paint::*, Painter, Side, Turns},
};
use sg_contract::{Ground, World};

const SEA: crate::paint::Paint = Deep;

/// 96x96, two players. Two bays, one behind each main base: the sea leads from every natural base to the back door of the enemy.
pub fn twinbay() -> (World, Vec<Home>) {
    let mut p = Painter::new(96, 96, Turns::Half, 11);
    p.rim(2, Rock);
    // The north-east bay, and its arm along the north to the back of the first player's plateau. Its twin comes by itself.
    p.blob((84, 14), (21, 17), SEA);
    p.band(&[(72, 9), (56, 6), (41, 7)], 4, SEA);
    p.band(&[(88, 26), (90, 34)], 4, SEA);
    // The plateau of the first player, its ramp to the natural base in the south.
    p.blob((18, 20), (17, 15), Land(1));
    p.start((17, 18), 1, Side::Nw);
    // The landing: a beach that only swimmers and flyers reach, with a narrow way up.
    p.rect((37, 10), (42, 18), Rock);
    p.rect((38, 9), (41, 15), Land(0));
    p.ramp((34, 11), (37, 13), Side::W, 0);
    p.ramp((20, 34), (25, 38), Side::N, 0);
    p.base((16, 47), 0, Side::W, 7);
    // Third: open to the north shore. Fourth: a knoll over the enemy's bay, one ramp towards the middle.
    p.base((49, 21), 0, Side::N, 7);
    p.blob((36, 66), (11, 10), Land(1));
    p.base((36, 67), 1, Side::Sw, 7);
    p.ramp((37, 53), (42, 56), Side::S, 0);
    // The middle: two basins, dry only on the ridge between them.
    p.blob((41, 42), (10, 7), Basin);
    p.band(&[(33, 38), (30, 30)], 3, Basin);
    p.blob((62, 47), (4, 3), Rock);
    p.blob((29, 44), (2, 4), Rock);
    p.blob((36, 26), (3, 4), Rock);
    p.finish()
}

/// 112x96, two players. Hardly a wall anywhere: three wide pans that turn to mud at high tide decide when one can march.
pub fn saltflats() -> (World, Vec<Home>) {
    let mut p = Painter::new(112, 96, Turns::Half, 23);
    p.rim(2, Rock);
    // The great pan with its deep eye, one more at each side.
    p.blob((56, 48), (17, 12), Basin);
    p.blob((56, 48), (5, 3), SEA);
    p.blob((41, 22), (12, 8), Basin);
    p.blob((39, 21), (4, 2), SEA);
    p.band(&[(42, 28), (46, 38)], 3, Basin);
    // Main base on a low step with two broad ramps.
    p.blob((15, 48), (15, 14), Land(1));
    p.start((15, 48), 1, Side::W);
    p.ramp((29, 42), (32, 49), Side::W, 0);
    p.ramp((12, 62), (18, 65), Side::N, 0);
    // Two bases on each flank, and one more in the open in the north and south.
    p.base((17, 80), 0, Side::Sw, 7);
    p.base((17, 17), 0, Side::Nw, 7);
    p.base((66, 13), 0, Side::N, 7);
    // Something to hide behind.
    p.blob((27, 31), (4, 2), Rock);
    p.blob((36, 58), (2, 4), Rock);
    p.blob((56, 30), (3, 2), Rock);
    p.blob((32, 86), (3, 3), Rock);
    p.finish()
}

/// 128x128, four players. From each side of the map a channel runs to the lake in the middle; one goes over by the bridge or the fords.
pub fn fourtides() -> (World, Vec<Home>) {
    let mut p = Painter::new(128, 128, Turns::Quarter, 37);
    p.rim(2, Rock);
    // The lake and its ring of shallows.
    p.blob((64, 64), (20, 20), Basin);
    p.blob((64, 64), (11, 11), SEA);
    p.round((64, 64), (5, 5), 0, Land(0));
    // The western channel: mouth, bend, lake.
    p.blob((4, 77), (12, 8), SEA);
    p.band(&[(6, 78), (24, 77), (38, 70), (56, 66)], 3, SEA);
    // Fords near the lake, and halfway; a dry bridge near the natural base.
    p.band(&[(47, 58), (49, 76)], 5, Basin);
    p.band(&[(35, 64), (36, 80)], 2, Basin);
    p.rect((21, 70), (25, 84), Land(0));
    p.rect((21, 70), (25, 84), Free);
    // The plateau in the corner, with its ramp to the natural base in the south.
    p.blob((19, 19), (18, 17), Land(1));
    p.start((19, 19), 1, Side::Nw);
    p.ramp((20, 36), (25, 40), Side::N, 0);
    p.base((16, 54), 0, Side::W, 7);
    // Third: on the way to the middle. Fourth: a knoll, one ramp from the lake.
    p.base((58, 29), 0, Side::Ne, 7);
    p.blob((42, 48), (8, 7), Land(1));
    p.crystal((39, 45), 2000);
    p.crystal((40, 44), 2000);
    p.crystal((41, 44), 2000);
    p.ramp((49, 46), (52, 49), Side::W, 0);
    p.blob((41, 26), (3, 6), Rock);
    p.blob((30, 60), (3, 2), Rock);
    p.finish()
}

/// Is there deep water beside this tile? Swimmers come ashore here.
pub fn shore(w: &World, t: sg_contract::Tile) -> bool {
    crate::paint::sides(&w.map, t).any(|n| w.map[n].ground == Ground::Deep)
}
