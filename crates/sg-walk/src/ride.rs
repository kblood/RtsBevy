//! Into transports and out of them.

use crate::atlas::{Atlas, class_of};
use crate::body::is_house;
use crate::ground::{Footing, way_out};
use sg_contract::*;

/// So near one can climb in.
const DOOR: i32 = ONE / 2;
/// Between two who get out.
const ONE_BY_ONE: u32 = 4;
/// Who has not come nearer for so long gives up.
const TIRED: u32 = 12 * HZ;
/// Of full health, in percent, for those who climb out of a fallen transport; the second when it fell far from any ground.
const SHAKEN: i32 = 30;
const FAR_OUT: i32 = 60;

/// Those inside of what fell climb out, hurt. Also anybody whose carrier is gone and whose lane has not fetched him.
pub fn fallen(w: &mut World, rules: &Rules, atlas: &mut Atlas) {
    let mut out: Vec<(UnitId, Pos, PlayerId, bool)> = Vec::new();
    for (id, u) in w.units.iter() {
        let Some(inside) = u.inside.filter(|_| u.gone.is_none()) else { continue };
        match w.units.get(inside) {
            None => out.push((id, u.at, u.player, false)),
            Some(c) if c.gone.is_some() && c.cargo.contains(&id) => {
                let by = if let Some(Gone::Killed(by)) = c.gone { by } else { c.player };
                out.push((id, c.at, by, matches!(c.gone, Some(Gone::Killed(_)))));
            }
            _ => {}
        }
    }
    let mut taken = Vec::new();
    for (id, at, by, hurt) in out {
        let Some(u) = w.units.get(id) else { continue };
        let k = rules.kind(u.kind);
        let place = place_for(w, atlas, k, u.radius, at, None, &mut taken).unwrap_or(at);
        let share = if place.dist(at) > 4 * ONE { FAR_OUT } else { SHAKEN };
        let damage = rules.most_hp(u) * share / 100;
        if hurt {
            w.asks.hurt.push(Hurt { who: id, by, by_unit: None, damage, pure: true });
        }
        if let Some(u) = w.units.get_mut(id) {
            (u.inside, u.at, u.was, u.go) = (None, place, at, Go::Stay);
        }
    }
    // Who died or left inside without its carrier takes up no place any more.
    let hosts: Vec<UnitId> = w.units.iter().filter(|(_, u)| !u.cargo.is_empty()).map(|r| r.0).collect();
    for id in hosts {
        let Some(mut cargo) = w.units.get_mut(id).map(|u| std::mem::take(&mut u.cargo)) else { continue };
        cargo.retain(|c| w.units.get(*c).is_some_and(|c| c.inside == Some(id) && c.gone.is_none()));
        if let Some(u) = w.units.get_mut(id).filter(|u| u.gone.is_none()) {
            u.cargo = cargo;
        }
    }
}

pub fn orders(w: &mut World, rules: &Rules, atlas: &mut Atlas, out: &mut Vec<Event>) {
    let all: Vec<(UnitId, Order)> = w
        .units
        .iter()
        .filter(|(_, u)| u.here())
        .filter_map(|(id, u)| u.order().filter(|o| matches!(o, Order::Board(_) | Order::Unload(_))).map(|o| (id, *o)))
        .collect();
    let mut taken = Vec::new();
    for (id, order) in all {
        match order {
            Order::Board(into) => board(w, rules, id, into, out),
            Order::Unload(at) => unload(w, rules, atlas, id, at, &mut taken, out),
            _ => {}
        }
    }
}

/// Places taken in this transport.
pub fn load_of(w: &World, rules: &Rules, carrier: &Unit) -> u32 {
    carrier.cargo.iter().filter_map(|c| w.units.get(*c)).map(|c| u32::from(rules.kind(c.kind).bulk.max(1))).sum()
}

fn board(w: &mut World, rules: &Rules, id: UnitId, into: UnitId, out: &mut Vec<Event>) {
    let Some(u) = w.units.get(id) else { return };
    let k = rules.kind(u.kind);
    let player = u.player;
    let answer = match w.units.get(into) {
        Some(c) if c.here() && c.player == player && c.finished() && into != id => {
            let (holds, bulk) = (u32::from(rules.kind(c.kind).holds), u32::from(k.bulk.max(1)));
            if holds == 0 || k.flies || k.size.is_some() || k.holds > 0 {
                Err(Refusal::Target)
            } else if load_of(w, rules, c) + bulk > holds {
                Err(Refusal::Room)
            } else if u.walk.stuck > TIRED {
                Err(Refusal::Reach)
            } else {
                Ok(gap(rules, u, c) <= DOOR && !u.set)
            }
        }
        _ => Err(Refusal::Target),
    };
    let inside = answer == Ok(true);
    if let Some(u) = w.units.get_mut(id) {
        match answer {
            Ok(true) => {
                u.done();
                u.inside = Some(into);
                (u.fight.target, u.fight.blow) = (None, None);
            }
            Ok(false) => u.go = Go::Near(into, DOOR * 3 / 4),
            Err(why) => {
                u.done();
                out.push(Event::Refused { player, why });
            }
        }
    }
    if inside && let Some(c) = w.units.get_mut(into) {
        c.cargo.push(id);
    }
}

fn unload(w: &mut World, rules: &Rules, atlas: &mut Atlas, id: UnitId, at: Pos, taken: &mut Vec<(Pos, i32)>, out: &mut Vec<Event>) {
    let now = w.tick;
    let Some(c) = w.units.get(id) else { return };
    let go = Go::To(at, ONE / 4);
    let (here, player, flies) = (c.at, c.player, rules.kind(c.kind).flies);
    let first = c.cargo.iter().copied().find(|p| w.units.get(*p).is_some_and(|u| u.gone.is_none() && u.inside == Some(id)));
    let there = c.arrived(go) || (c.walk.of == go && c.walk.stuck > TIRED);
    let wait = c.walk.next_out > now;
    let Some(passenger) = first else {
        if let Some(c) = w.units.get_mut(id) {
            c.cargo.clear();
            c.done();
        }
        return;
    };
    let place = if there && !wait {
        w.units.get(passenger).and_then(|u| {
            // Out of a truck one steps on the ground it stands on, not up a cliff.
            let door = (!flies).then(|| here.tile());
            place_for(w, atlas, rules.kind(u.kind), u.radius, here, door, taken).filter(|p| p.dist(here) < 6 * ONE)
        })
    } else {
        None
    };
    if let Some(p) = place
        && let Some(u) = w.units.get_mut(passenger)
    {
        (u.inside, u.at, u.was, u.go) = (None, p, p, Go::Stay);
        u.face = Pos { x: p.x - here.x, y: p.y - here.y + 1 };
        taken.push((p, u.radius));
    }
    if let Some(c) = w.units.get_mut(id) {
        c.go = go;
        if place.is_some() {
            c.cargo.retain(|p| *p != passenger);
            c.walk.next_out = now + ONE_BY_ONE;
        } else if there && !wait {
            // Water, rock, or a crowd below.
            c.done();
            out.push(Event::Refused { player, why: Refusal::Place });
        }
    }
}

/// The nearest place without anybody on it where such a one can stand; `door`: one can walk there from this tile.
pub fn place_for(
    w: &World,
    atlas: &mut Atlas,
    k: &Kind,
    radius: i32,
    at: Pos,
    door: Option<Tile>,
    taken: &mut Vec<(Pos, i32)>,
) -> Option<Pos> {
    if k.flies {
        return Some(at);
    }
    let class = class_of(radius);
    atlas.need(k.moves, class);
    let g = Footing::of(atlas, k.moves, class, radius)?;
    let others: Vec<(Pos, i32)> =
        w.around(at, 6 * ONE).into_iter().filter_map(|id| w.units.get(id)).filter(|u| u.here()).map(|u| (u.at, u.radius)).collect();
    let empty = |p: Pos| {
        others.iter().chain(taken.iter()).all(|(q, r)| {
            let keep = i64::from(r + radius);
            q.dist2(p) >= keep * keep
        })
    };
    let from = door.map(|t| g.small.label(t));
    // Finer than tiles while it is near: half steps in growing squares.
    for ring in 0..=10 {
        let mut best: Option<(i64, Pos)> = None;
        for (x, y) in crate::atlas::ring_of(0, 0, ring) {
            let p = Pos { x: at.x + x * ONE / 2, y: at.y + y * ONE / 2 };
            if p.x < 0 || p.y < 0 || !g.free(p.tile(), p) || g.net.label(p.tile()) == 0 || !empty(p) {
                continue;
            }
            if from.is_some_and(|l| l != 0 && l != g.small.label(p.tile())) {
                continue;
            }
            let d = p.dist2(at);
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, p));
            }
        }
        if let Some((_, p)) = best {
            taken.push((p, radius));
            return Some(p);
        }
    }
    way_out(atlas, &g, k.moves, at, None, |p| from.is_none_or(|l| l == 0 || l == g.small.label(p.tile())))
}

/// Passengers travel with their carrier.
pub fn along(w: &mut World, rules: &Rules) {
    let moved: Vec<(UnitId, Pos)> = w
        .units
        .iter()
        .filter(|(_, u)| !u.cargo.is_empty() && !is_house(rules, u))
        .flat_map(|(_, c)| c.cargo.iter().map(|p| (*p, c.at)))
        .collect();
    for (id, at) in moved {
        if let Some(u) = w.units.get_mut(id)
            && u.inside.is_some()
        {
            u.at = at;
        }
    }
}
