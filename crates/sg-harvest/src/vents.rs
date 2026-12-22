//! Buildings on vents. The pump of the Rigfolk only holds the Mules' flasks (`mule`); Bloom and Still bring Glow by themselves.

use crate::{board::Board, *};

/// What comes at once.
const PUFF: i32 = 4;
/// Ticks from one to the next, times the salt that was spent on it: whatever the rules ask for a Bloom or a Still, it earns as much for its
/// price as a pump with three Mules (0.74 Glow a minute for each salt).
const WORTH: i32 = 6500;

/// How often a building brings Glow by itself.
fn every(rules: &Rules, k: &Kind) -> u32 {
    let worker = rules.kind(rules.worker_of(k.people)).salt;
    // The Siphon is gone, it became the Bloom. The Gleaner beside a Still doubles it, and is paid for by that.
    let (cost, puffs) = (k.salt + k.glow + worker, if k.people == People::Vit { 2 } else { 1 });
    (WORTH * puffs / cost.max(1)).clamp(10, 200) as u32
}

/// `Field::used_by`: pump, Bloom or Still on a vent (sites, too), the first Reef on a crystal.
pub fn who_stands_on(w: &mut World, rules: &Rules) {
    let reef = board::reef_kind(rules);
    let mut on: Vec<(Pos, UnitId)> = Vec::new();
    let mut reefs: Vec<(FieldId, UnitId)> = Vec::new();
    for (id, u) in w.units.iter().filter(|(_, u)| u.here() && !u.rig.packed && !u.rig.closing) {
        if Some(u.kind) == reef {
            reefs.extend(u.harvest.field.map(|f| (f, id)));
        } else if rules.kind(u.kind).on_vent {
            on.push((u.at, id));
        }
    }
    for (f, x) in w.fields.iter_mut() {
        x.used_by = match x.good {
            Good::Salt => reefs.iter().find(|r| r.0 == f).map(|r| r.1),
            Good::Glow => {
                let at = x.middle();
                on.iter().find(|o| o.0 == at).map(|o| o.1)
            }
        };
    }
}

pub fn step(w: &mut World, rules: &Rules, board: &Board, out: &mut Vec<Event>) {
    let tick = w.tick;
    let vents: Vec<(FieldId, UnitId, i32)> =
        w.fields.iter().filter(|(_, x)| x.good == Good::Glow).filter_map(|(f, x)| x.used_by.map(|b| (f, b, x.left))).collect();
    for (f, b, left) in vents {
        let Some(u) = w.units.get_mut(b).filter(|u| u.finished() && u.gone.is_none()) else { continue };
        u.harvest.field = Some(f);
        u.harvest.working = left > 0;
        let k = rules.kind(u.kind);
        if k.people == People::Rig {
            u.harvest.working &= board.in_pump.contains(&b);
            continue;
        }
        let every = every(rules, k);
        if left <= 0 {
            continue;
        }
        if u.harvest.until == 0 {
            u.harvest.until = tick + every;
        }
        if u.harvest.until > tick {
            continue;
        }
        u.harvest.until = tick + every;
        let (player, at) = (u.player, u.at);
        // A Gleaner standing at work at this vent warms it.
        let warm = board.at_work.iter().any(|a| a.1 == f && w.units.get(a.0).is_some_and(|g| g.player == player));
        let much = take(w, f, if warm { 2 * PUFF } else { PUFF }, out);
        earn(w, player, Good::Glow, much, at, out);
    }
}
