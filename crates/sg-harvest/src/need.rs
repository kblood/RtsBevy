//! Numbers for the HUD and the computer player.

use crate::{board::*, *};

/// One base and its workers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    /// The main building.
    pub base: UnitId,
    pub at: Pos,
    /// At work on salt (a Reef counts as one), and how many are useful.
    pub salt: i32,
    pub salt_most: i32,
    /// At the vents that have one of our buildings, and how many are useful.
    pub glow: i32,
    pub glow_most: i32,
}
impl Need {
    /// So many more would be useful; below 0: too many.
    pub fn more(&self) -> i32 {
        self.salt_most + self.glow_most - self.salt - self.glow
    }
}

/// How many workers there are and how many more are useful, for each finished main building of `player`. A field belongs to the nearest.
pub fn need(w: &World, rules: &Rules, player: PlayerId) -> Vec<Need> {
    let reef = reef_kind(rules);
    let mut all: Vec<Need> = w
        .units
        .iter()
        .filter(|(_, u)| u.player == player && rules.kind(u.kind).main && receives(rules, u))
        .map(|(base, u)| Need { base, at: u.at, salt: 0, salt_most: 0, glow: 0, glow_most: 0 })
        .collect();
    let whose = |all: &[Need], at: Pos| {
        let near = all.iter().enumerate().min_by_key(|(_, n)| n.at.dist2(at))?;
        (near.1.at.dist(at) <= HOME_LAND).then_some(near.0)
    };
    let mut at_field: Vec<FieldId> =
        w.units.iter().filter(|(_, u)| u.gone.is_none() && u.player == player).filter_map(|(_, u)| field_of(reef, u)).collect();
    at_field.sort_unstable();
    for (f, x) in w.fields.iter().filter(|(_, x)| x.left > 0) {
        let Some(nr) = whose(&all, x.middle()) else { continue };
        let here = (at_field.partition_point(|a| *a <= f) - at_field.partition_point(|a| *a < f)) as i32;
        if x.good == Good::Salt {
            all[nr].salt += here;
            all[nr].salt_most += AT_CRYSTAL;
        } else if let Some(b) = x.used_by.and_then(|b| w.units.get(b)).filter(|b| b.player == player && b.finished()) {
            all[nr].glow += here;
            all[nr].glow_most += match rules.kind(b.kind).people {
                People::Rig => AT_PUMP,
                People::Brine => 0,
                People::Vit => 1,
            };
        }
    }
    all
}

/// Salt and Glow of the last minute.
pub fn a_minute(w: &World, player: PlayerId) -> (i32, i32) {
    let Some(i) = w.income.get(usize::from(player.0)) else { return (0, 0) };
    let of = |good: u8| i.recent.iter().filter(|r| r.1 == good && r.0 + secs(60) > w.tick).map(|r| r.2).sum();
    (of(0), of(1))
}
