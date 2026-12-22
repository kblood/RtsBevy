//! Idle, walk and the end of attacks for all who are not at something else; where turrets point.

use sg_contract::*;

/// An attack or a landing in the world has its clip for so long; after that they stand or walk again.
const ATTACK: u32 = 24;
const SHOW: u32 = 20;
/// Work of those who have no order: somebody plays it anew all the time, or it is over.
const WORK: u32 = secs(2);

pub fn step(w: &mut World, rules: &Rules) {
    let tick = w.tick;
    // Aims first, as they need two units at once.
    for id in w.units.ids() {
        let Some(u) = w.units.get(id) else { continue };
        if !u.here() {
            continue;
        }
        let building = rules.kind(u.kind).size.is_some();
        let place = u.fight.blow_at.or_else(|| {
            let t = u.fight.blow.map(|b| b.2).or(u.fight.target)?;
            w.units.get(t).filter(|t| t.here()).map(|t| t.at)
        });
        let aim = place.map(|p| Pos { x: p.x - u.at.x, y: p.y - u.at.y }).filter(|d| *d != Pos::default());
        let Some(u) = w.units.get_mut(id) else { continue };
        if let Some(aim) = aim {
            u.aim = aim;
            // Who strikes looks there; while it walks, `walk` turns it.
            if !building && u.go == Go::Stay {
                u.face = aim;
            }
        } else if !building {
            u.aim = u.face;
        }
        let moving = u.walk.speed.x.abs() + u.walk.speed.y.abs() > ONE / 200;
        clip(u, building && !u.rig.packed, moving, tick);
    }
}

fn clip(u: &mut Unit, fixed: bool, moving: bool, tick: u32) {
    let age = tick.saturating_sub(u.clip_from);
    let rest = if u.set { Clip::SetIdle } else { Clip::Idle };
    let next = if moving && !fixed { Clip::Walk } else { rest };
    let over = match u.clip {
        Clip::AttackA | Clip::AttackB | Clip::SetAttack => u.fight.blow.is_none() && (age >= ATTACK || (moving && !fixed)),
        Clip::Idle | Clip::Walk | Clip::SetIdle => true,
        Clip::Spawn => age >= SHOW || (moving && !fixed),
        Clip::Special => u.busy_until <= tick && age >= SHOW,
        Clip::Work => !fixed && (moving || (u.orders.is_empty() && age >= WORK)),
        // Building sites and wagons that fold belong to others.
        Clip::Build | Clip::Death => false,
    };
    if over && u.finished() && u.rig.folding.is_none() {
        u.play(next, tick);
    }
}
