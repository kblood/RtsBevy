//! What `Cell::decor` means. The pictures choose size and turn from the place of the tile.

pub const NONE: u8 = 0;
/// Tufts of salt grass: dry land.
pub const GRASS: u8 = 1;
/// A few stones as large as a fist to as large as a head.
pub const STONES: u8 = 2;
/// Shells and starfish: basins and the shore.
pub const SHELLS: u8 = 3;
/// Bleached wood and rope from the sea: the shore.
pub const DRIFTWOOD: u8 = 4;
/// Ribs, plates and screws of the crashed fleet: anywhere on land.
pub const SCRAP: u8 = 5;
/// Low corals: basins.
pub const CORAL: u8 = 6;
/// Fans of kelp: basins and deep water.
pub const KELP: u8 = 7;
/// Small salt crystals without worth: near salt and in basins.
pub const CRUST: u8 = 8;
/// Shards of coloured glass: rare, high ground.
pub const SHARDS: u8 = 9;
/// Large landmarks, on rock only: a chalk needle, and the rib of a ship.
pub const NEEDLE: u8 = 10;
pub const HULL: u8 = 11;
