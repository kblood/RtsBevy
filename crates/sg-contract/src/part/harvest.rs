use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HarvestPart {
    /// On its back.
    pub load: i32,
    pub good: Option<Good>,
    /// The field it works at; a Reef's crystal, the vent under a pump.
    pub field: Option<FieldId>,
    /// The pump it is in or waits for, the building it carries to, or where the beam goes home.
    pub home: Option<UnitId>,
    pub until: u32,
    /// Standing at work: the beam or the crane is drawn.
    pub working: bool,
    /// Gleaner: where it wants to stand. Siphon: where it plants itself. Mule in a pump: where it comes out.
    pub spot: Option<Pos>,
    /// Where the last field or wreck was, to find the next one when it is gone.
    pub near: Option<Pos>,
    /// Where it last brought something home: a Yard that has driven on takes its Mules along.
    pub brought_at: Option<Pos>,
    /// Could not get there; not again before this tick.
    pub avoid: Option<(FieldId, u32)>,
    /// Fields in a row that it could not get to; after three it rests until `until` before it looks again.
    pub fails: u8,
    /// Told to stand somewhere: doesn't look for work by itself.
    pub stays: bool,
}
/// Glow and salt that came in, for the display "a minute".
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Income {
    /// Tick, 0 salt or 1 glow, how much. The last minute only.
    pub recent: Vec<(u32, u8, i32)>,
}
