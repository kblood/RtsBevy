//! Keys of the orders that every unit has. The tables never use them for buttons shown beside these; the test at the end of `lib.rs` watches it.

/// For units.
pub const ATTACK: char = 'A';
pub const STOP: char = 'S';
pub const HOLD: char = 'H';
pub const PATROL: char = 'P';
pub const MOVE: char = 'M';
/// Torcher, Hoist, Mule.
pub const MEND: char = 'E';
/// Transports: everybody out.
pub const UNLOAD: char = 'U';
/// Workers, if the buildings are on a page of their own.
pub const BUILD: char = 'B';
pub const UNITS: [char; 8] = [ATTACK, STOP, HOLD, PATROL, MOVE, MEND, UNLOAD, BUILD];

/// For buildings.
pub const TEAR_DOWN: char = 'X';
pub const RALLY: char = 'Y';
/// `What::Overtime`, only the Rigfolk.
pub const OVERTIME: char = 'O';
pub const BUILDINGS: [char; 3] = [TEAR_DOWN, RALLY, OVERTIME];
