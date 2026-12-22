//! What is allowed, and the first thing that is missing. The HUD asks this every frame: one walk through the units at most, nothing kept.

use crate::{make::free_places, room_of};
use sg_contract::*;

/// Free tiles between a main building and salt.
const MAIN_FROM_SALT: i32 = 3;
/// How far the mouse may be from a vent for a pump to jump on to it, in tiles.
const SNAP: i32 = 3;

/// May `by` put this building with its middle at `at`? For the preview, the computer player and the order itself. Only the place:
/// what must be built first and the price are asked for by [`may_make`]. Own units there don't matter, they step aside.
pub fn may_build(w: &World, rules: &Rules, by: PlayerId, kind: KindId, at: Tile) -> Result<(), Refusal> {
    ground(w, rules, by, kind, at)?;
    let Some(size) = rules.kinds.get(usize::from(kind.0)).and_then(|k| k.size) else { return Err(Refusal::Target) };
    let enemy = |id: &UnitId| w.units.get(*id).is_some_and(|u| w.enemies(by, u.player) && w.sees(by, u));
    if in_way(w, rules, middle_of(at, size), size, None).iter().any(enemy) { Err(Refusal::Place) } else { Ok(()) }
}

/// The same without those who only walk about there.
pub(crate) fn ground(w: &World, rules: &Rules, by: PlayerId, kind: KindId, at: Tile) -> Result<(), Refusal> {
    let k = rules.kinds.get(usize::from(kind.0)).ok_or(Refusal::Target)?;
    let size = k.size.ok_or(Refusal::Target)?;
    if usize::from(by.0) >= w.players.len() {
        return Err(Refusal::Target);
    }
    let vent = k.on_vent && size == (2, 2);
    let reef = k.on_vent && !vent;
    let known = w.known.get(usize::from(by.0)).map(|k| &k.tiles).filter(|t| !t.is_empty());
    let mut level = None;
    let mut wet = true;
    let mut place = true;
    for (x, y) in footprint(at, size) {
        let t = w.map.at(x, y).ok_or(Refusal::Place)?;
        let c = &w.map[t];
        let seen = known.is_none_or(|k| k.get(w.map.nr(t)).is_some_and(|v| *v > 0));
        let flat = *level.get_or_insert(c.level) == c.level && !c.ramp && c.ground == Ground::Land;
        place &= seen && flat && !c.blocked && (!c.keep_free || k.on_vent);
        wet &= c.wet;
    }
    if vent {
        let free = |id: Option<UnitId>| id.is_none_or(|id| w.units.get(id).is_none_or(|u| u.gone.is_some()));
        if !w.fields.iter().any(|(_, f)| f.good == Good::Glow && f.at == at && f.left > 0 && free(f.used_by)) {
            return Err(Refusal::Vent);
        }
    }
    if !place {
        return Err(Refusal::Place);
    }
    let mut by_salt = false;
    for (_, f) in w.fields.iter() {
        let far = apart(f.at, f.size(), at, size);
        by_salt |= f.good == Good::Salt && far == 0;
        if f.good == Good::Glow && far < 0 && !vent {
            return Err(Refusal::Vent);
        }
        if k.main && f.good == Good::Salt && far < MAIN_FROM_SALT {
            return Err(Refusal::Place);
        }
    }
    if reef && !by_salt {
        return Err(Refusal::Place);
    }
    // Two workers who begin in the same tick.
    for n in &w.asks.units {
        if let Some(s) = rules.kind(n.kind).size
            && apart(tile_of_middle(n.at, s), s, at, size) < 0
        {
            return Err(Refusal::Place);
        }
    }
    if k.needs_wet && !wet { Err(Refusal::Wet) } else { Ok(()) }
}
/// Free tiles between two footprints; 0 when they touch, below 0 when they cover each other.
fn apart(a: Tile, sa: (u8, u8), b: Tile, sb: (u8, u8)) -> i32 {
    let one = |a: u8, na: u8, b: u8, nb: u8| {
        let (a0, b0) = (i32::from(a) - i32::from(na) / 2, i32::from(b) - i32::from(nb) / 2);
        (b0 - a0 - i32::from(na)).max(a0 - b0 - i32::from(nb))
    };
    one(a.x, sa.0, b.x, sb.0).max(one(a.y, sa.1, b.y, sb.1))
}

/// From a place to the edge of a building there, 0 inside.
pub(crate) fn outside(at: Pos, middle: Pos, size: (u8, u8)) -> i32 {
    let over = |v: i32, m: i32, n: u8| ((v - m).abs() - i32::from(n) * ONE / 2).max(0);
    Pos::default().dist(Pos { x: over(at.x, middle.x, size.0), y: over(at.y, middle.y, size.1) })
}
/// Whoever stands on the ground a building would cover.
pub(crate) fn in_way(w: &World, rules: &Rules, middle: Pos, size: (u8, u8), but: Option<UnitId>) -> Vec<UnitId> {
    let mut all = w.around(middle, i32::from(size.0.max(size.1)) * ONE * 3 / 4);
    all.retain(|id| {
        Some(*id) != but
            && w.units.get(*id).is_some_and(|u| {
                let k = rules.kind(u.kind);
                // Half a foot on it doesn't count: `walk` pushes them off.
                u.here() && !k.flies && (k.size.is_none() || u.rig.packed) && outside(u.at, middle, size) < u.radius / 2
            })
    });
    all
}

/// Where the preview should jump to when the mouse is at `at`: pumps on to the next vent. Others stay.
pub fn snap(w: &World, rules: &Rules, kind: KindId, at: Tile) -> Tile {
    if !rules.kinds.get(usize::from(kind.0)).is_some_and(|k| k.on_vent && k.size == Some((2, 2))) {
        return at;
    }
    let far = |t: Tile| i32::from(t.x.abs_diff(at.x)).max(i32::from(t.y.abs_diff(at.y)));
    let vents = w.fields.iter().filter(|(_, f)| f.good == Good::Glow).map(|(_, f)| f.at);
    vents.filter(|t| far(*t) <= SNAP).min_by_key(|t| far(*t)).unwrap_or(at)
}

/// Can `by` have this made now, a unit or a building? The first thing that is missing; for greying out buttons.
pub fn may_make(w: &World, rules: &Rules, by: PlayerId, kind: KindId) -> Result<(), Refusal> {
    let k = rules.kinds.get(usize::from(kind.0)).ok_or(Refusal::Target)?;
    let p = w.players.get(usize::from(by.0)).ok_or(Refusal::Target)?;
    if p.people != k.people || !k.fused_of.is_empty() {
        return Err(Refusal::Needs);
    }
    let maker = k.made_by.ok_or(Refusal::Needs)?;
    // A worker always has a free hand.
    stands(w, rules, by, maker, &k.needs, k.size.is_none(), |_| false)?;
    if k.size.is_none() {
        room(p, rules, kind)?;
    }
    pays(p, (k.salt, k.glow))
}
/// Can `by` learn the next level of this now?
pub fn may_learn(w: &World, rules: &Rules, by: PlayerId, upgrade: UpgradeId) -> Result<(), Refusal> {
    let up = rules.upgrades.get(usize::from(upgrade.0)).ok_or(Refusal::Target)?;
    let p = w.players.get(usize::from(by.0)).ok_or(Refusal::Target)?;
    if p.people != up.people {
        return Err(Refusal::Needs);
    }
    // Nothing left to learn.
    if p.level(upgrade) >= up.levels.max(1) {
        return Err(Refusal::Target);
    }
    stands(w, rules, by, up.at, &up.needs, true, |u| u.base.queue.contains(&Making::Upgrade(upgrade)))?;
    pays(p, price_of(w, rules, by, &Making::Upgrade(upgrade)))
}
/// Stands all that is needed, is there one that makes it with a place in its queue, and is it not `taken` elsewhere?
fn stands(
    w: &World,
    rules: &Rules,
    by: PlayerId,
    maker: KindId,
    needs: &[KindId],
    queue: bool,
    taken: impl Fn(&Unit) -> bool,
) -> Result<(), Refusal> {
    let mut missing: u32 = (0..needs.len().min(32)).fold(0, |m, i| m | 1 << i);
    let (mut there, mut free) = (false, false);
    for (_, u) in w.units.iter() {
        if u.player != by || u.gone.is_some() || !u.finished() || u.image_until.is_some() {
            continue;
        }
        if missing != 0
            && let Some(i) = needs.iter().take(32).position(|n| *n == u.kind)
        {
            missing &= !(1 << i);
        }
        if u.kind == maker {
            if taken(u) {
                return Err(Refusal::Queue);
            }
            there = true;
            free = free || !queue || free_places(rules, u) > 0;
        }
    }
    match (there && missing == 0, free) {
        (false, _) => Err(Refusal::Needs),
        (_, false) => Err(Refusal::Queue),
        _ => Ok(()),
    }
}
pub(crate) fn room(p: &Player, rules: &Rules, kind: KindId) -> Result<(), Refusal> {
    let more = room_of(rules, kind);
    if more > 0 && p.room_used + more > p.room { Err(Refusal::Room) } else { Ok(()) }
}
pub(crate) fn pays(p: &Player, (salt, glow): (i32, i32)) -> Result<(), Refusal> {
    if p.salt < salt {
        Err(Refusal::Salt)
    } else if p.glow < glow {
        Err(Refusal::Glow)
    } else {
        Ok(())
    }
}
/// Salt and Glow. For an upgrade: of its next level, half of the first price more for each one learnt.
pub fn price_of(w: &World, rules: &Rules, by: PlayerId, what: &Making) -> (i32, i32) {
    match what {
        Making::Unit(kind) => rules.kinds.get(usize::from(kind.0)).map_or((0, 0), |k| (k.salt, k.glow)),
        Making::Upgrade(id) => {
            let level = w.players.get(usize::from(by.0)).map_or(0, |p| i32::from(p.level(*id)));
            let dear = |n: i32| n + n * level / 2;
            rules.upgrades.get(usize::from(id.0)).map_or((0, 0), |u| (dear(u.salt), dear(u.glow)))
        }
    }
}
