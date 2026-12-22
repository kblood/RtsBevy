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
    // The plateau of the first player, with crags at its back.
    p.rect((0, 0), (33, 13), Rock);
    p.rect((0, 14), (5, 32), Rock);
    p.blob((18, 19), (17, 15), Land(1));
    p.start((17, 18), 1, Side::Nw);
    p.base((16, 48), 0, Side::W, 7);
    // Third: open to the north shore. Fourth: a knoll over the enemy's bay, one ramp towards the middle.
    p.base((51, 22), 0, Side::N, 7);
    p.blob((33, 62), (11, 9), Land(1));
    p.base((33, 62), 1, Side::Sw, 7);
    // The middle: two basins, dry only on the ridge between them.
    p.blob((41, 42), (10, 7), Basin);
    p.band(&[(33, 38), (30, 30)], 3, Basin);
    p.blob((62, 47), (4, 3), Rock);
    p.blob((29, 44), (2, 4), Rock);
    p.blob((37, 27), (3, 4), Rock);
    // The landing: a beach that only swimmers and flyers reach, with a narrow way up.
    p.rect((37, 8), (44, 17), Rock);
    p.rect((38, 8), (42, 14), Land(0));
    p.band(&[(48, 7), (37, 7)], 2, SEA);
    p.ramp((34, 11), (37, 13), Side::W, 0);
    // From the plateau to the natural base, and from the knoll to the middle.
    p.ramp((20, 34), (25, 38), Side::N, 0);
    p.ramp((43, 58), (46, 63), Side::W, 0);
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
    p.rim(2, Rock);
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

/// 128x128, four players. From each side of the map a channel runs to the lake in the middle; one goes over by the bridge or the ford.
pub fn fourtides() -> (World, Vec<Home>) {
    let mut p = Painter::new(128, 128, Turns::Quarter, 37);
    p.rim(2, Rock);
    // The lake with its needle of rock, and the ring of shallows.
    p.blob((64, 64), (19, 19), Basin);
    p.blob((64, 64), (11, 11), SEA);
    p.round((64, 64), (3, 3), 0, Rock);
    // The western channel: mouth, bend, lake.
    p.blob((4, 85), (12, 6), SEA);
    p.band(&[(6, 85), (30, 85), (43, 78), (56, 68)], 3, SEA);
    // The plateau in the corner.
    p.rect((0, 0), (34, 9), Rock);
    p.rect((0, 0), (9, 34), Rock);
    p.blob((19, 19), (18, 17), Land(1));
    p.rim(2, Rock);
    p.start((19, 19), 1, Side::Nw);
    // Natural base in the south, the third behind it on the channel, and rich salt on a knoll above both.
    p.base((16, 53), 0, Side::W, 7);
    p.base((29, 70), 0, Side::Sw, 7);
    p.blob((37, 45), (8, 7), Land(1));
    for at in [(35, 41), (36, 40), (38, 40), (39, 41)] {
        p.crystal(at, 2000);
    }
    p.blob((45, 60), (2, 3), Rock);
    p.blob((14, 40), (3, 2), Rock);
    p.ramp((20, 36), (25, 40), Side::N, 0);
    p.ramp((35, 52), (38, 55), Side::N, 0);
    // The bridge is dry at every tide, the ford near the lake is not.
    p.rect((34, 76), (38, 91), Land(0));
    p.rect((34, 76), (38, 91), Free);
    p.band(&[(47, 68), (52, 80)], 4, Basin);
    p.finish()
}

/// Is there deep water beside this tile? Swimmers come ashore here.
pub fn shore(w: &World, t: sg_contract::Tile) -> bool {
    crate::paint::sides(&w.map, t).any(|n| w.map[n].ground == Ground::Deep)
}
