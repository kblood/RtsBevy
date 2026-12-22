use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct VitPart {
    /// Fusing into that. All parts are named, itself, too; the first leads.
    pub fusing: Option<(KindId, Vec<UnitId>)>,
    /// Where the parts meet.
    pub meet: Pos,
    /// All parts are together and melt until then: they glow, and every hit counts twice.
    pub melt: Option<u32>,
    /// It waits for partners: for what (`None`: for anything), and until when.
    pub wish: Option<KindId>,
    pub wait: u32,
    /// Mirror: steps again from this tick on. Amaranth, Kaleido, Aurora: the same for their ability. Facet: for its bounce.
    pub step_ready: u32,
    /// Mirror: somebody stands before it since then, and will step in a moment.
    pub charging: Option<u32>,
    pub sweep: Option<Sweep>,
    /// For whoever takes double damage: health and shield before this tick's fight, and the part of the loss that was our own asking.
    pub frail: Option<(i32, i32)>,
    /// Amaranth: last tick at which it was hidden.
    pub veil: u32,
}
/// Aurora's beam on its way over the field, from 45 degrees on one side of `toward` to 45 on the other.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sweep {
    /// A direction.
    pub toward: Pos,
    pub from: u32,
    pub until: u32,
    /// Everybody is hit once.
    pub hit: Vec<UnitId>,
}
impl Sweep {
    /// Direction of the beam at this tick, of any length but 0.
    pub fn beam(&self, tick: u32) -> Pos {
        let all = self.until.saturating_sub(self.from).max(1) as i32;
        let done = (tick.saturating_sub(self.from) as i32).min(all);
        let p = self.toward;
        let (a, b) = (Pos { x: p.x + p.y, y: p.y - p.x }, Pos { x: p.x - p.y, y: p.x + p.y });
        let between = |a: i32, b: i32| a + (i64::from(b - a) * i64::from(done) / i64::from(all)) as i32;
        Pos { x: between(a.x, b.x), y: between(a.y, b.y) }
    }
}
