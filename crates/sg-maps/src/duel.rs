//! Three more maps for two, each a different kind of evening. Painted for the player in the west; half a turn gives the other the same.

use crate::{
    home::Home,
    paint::{CRYSTAL, Paint::*, Painter, Side, Turns},
};
use sg_contract::World;

/// 112x88. A bay from north to south: a broad beach at low tide, two shores at high tide. In it lies an island with salt for each player.
pub fn visiting() -> (World, Vec<Home>) {
    let mut p = Painter::new(112, 88, Turns::Half, 41);
    p.rim(2, Rock);
    // The bay, and in it a channel that never falls dry. Between the channel and its twin lies the broad ford.
    p.band(&[(52, -4), (53, 20), (56, 44)], 17, Basin);
    p.band(&[(70, -4), (69, 16), (63, 32)], 3, Deep);
    // An arm of it to the beach of the enemy's third base.
    p.band(&[(69, 5), (80, 5)], 3, Deep);
    p.blob((17, 19), (17, 16), Land(1));
    p.rect((0, 0), (31, 8), Rock);
    p.rect((0, 9), (4, 32), Rock);
    p.start((16, 19), 1, Side::Nw);
    p.base((15, 53), 0, Side::W, 7);
    p.base((17, 75), 0, Side::Sw, 7);
    // The island: its crystals are richer, its feet are wet.
    p.base((53, 20), 0, Side::N, 7);
    p.salt(CRYSTAL + 400);
    // A dry sandbar over the channel, three tiles wide, from the island to the other shore.
    p.rect((61, 9), (76, 11), Land(0));
    p.rect((61, 9), (76, 11), Free);
    p.blob((37, 47), (2, 4), Rock);
    p.blob((36, 63), (3, 2), Rock);
    p.round((54, 41), (3, 2), 2, Rock);
    p.ramp((20, 36), (25, 39), Side::N, 0);
    p.finish()
}

/// 84x76. Main bases that look into each other's windows. The second base is a pocket behind the first; everything else lies in the street.
pub fn elbow() -> (World, Vec<Home>) {
    let mut p = Painter::new(84, 76, Turns::Half, 53);
    p.rim(2, Rock);
    // One plateau for the main base and the pocket north of it.
    p.blob((14, 38), (14, 12), Land(1));
    p.blob((14, 14), (14, 13), Land(1));
    p.rect((0, 20), (14, 31), Land(1));
    p.rim(2, Rock);
    p.start((14, 38), 1, Side::W);
    p.base((14, 14), 1, Side::Nw, 6);
    p.base((15, 62), 0, Side::Sw, 7);
    p.base((41, 12), 0, Side::N, 6);
    // The street: a pan round a wreck of a rock, and a canal from it to the third base.
    p.blob((42, 38), (9, 9), Basin);
    p.round((42, 38), (2, 3), 1, Rock);
    p.band(&[(36, 45), (31, 50)], 3, Basin);
    p.band(&[(32, 50), (28, 57)], 2, Deep);
    p.blob((33, 27), (3, 2), Rock);
    // Short and broad to the middle, narrow from the pocket, and down to the third base.
    p.ramp((28, 35), (30, 40), Side::W, 0);
    p.ramp((28, 13), (30, 15), Side::W, 0);
    p.ramp((13, 50), (17, 52), Side::N, 0);
    p.finish()
}

/// 128x112. Room for large armies, a moat that comes and goes, and the best salt of all on the hill in the middle.
pub fn hightable() -> (World, Vec<Home>) {
    let mut p = Painter::new(128, 112, Turns::Half, 67);
    p.rim(2, Rock);
    // The moat, and a bay from the north into it. Its twin comes from the south.
    p.blob((64, 56), (36, 26), Basin);
    p.band(&[(82, -4), (81, 16), (88, 32)], 5, Deep);
    p.blob((64, 56), (27, 17), Land(1));
    p.blob((19, 19), (18, 17), Land(1));
    p.rect((0, 0), (34, 8), Rock);
    p.rect((0, 9), (7, 33), Rock);
    p.start((19, 19), 1, Side::Nw);
    p.base((17, 54), 0, Side::W, 7);
    p.base((55, 14), 0, Side::N, 7);
    p.base((20, 90), 0, Side::Sw, 7);
    // The table itself: five crystals, but what crystals. The crown between is for those who climb or fly.
    p.base((51, 57), 1, Side::S, 5);
    p.salt(2 * CRYSTAL);
    p.round((64, 56), (4, 4), 1, Land(2));
    // A narrow dam over the bay, dry at every tide.
    p.rect((73, 11), (90, 13), Land(0));
    p.rect((73, 11), (90, 13), Free);
    p.blob((38, 32), (3, 2), Rock);
    p.blob((33, 75), (2, 4), Rock);
    p.blob((42, 98), (3, 2), Rock);
    p.ramp((22, 36), (27, 39), Side::N, 0);
    p.ramp((37, 18), (40, 20), Side::W, 0);
    // To the table: a broad ramp from the west, a narrow one from the north.
    p.ramp((34, 52), (37, 59), Side::E, 0);
    p.ramp((66, 36), (68, 39), Side::S, 0);
    p.finish()
}
