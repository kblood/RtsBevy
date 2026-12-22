//! What light does by itself: the open Bastion's dome, the Viridian's green light, the Facet's bounce, the Flare's fire, the strike out of
//! Amaranth's veil.

use crate::{Keys, ground};
use sg_contract::*;

const DOME: i32 = 3 * ONE;
const GREEN: i32 = ONE * 5 / 2;
/// Areas look round this often, and what they give lasts a little longer.
const EVERY: u32 = 4;
const LASTS: u32 = 6;

/// A ray that passes a friendly Facet this near jumps on, this far, with so many percent of its damage.
const PASSES: i32 = 2 * ONE;
const BOUNCES: i32 = 5 * ONE;
const BOUNCED: i32 = 60;
/// One Facet serves so many ticks apart: a whole choir of Glints needs more than one.
const FACET_REST: u32 = 8;

/// How far a Gloss pushes, and how long it gathers strength for the next one.
const SHOVED: i32 = ONE * 3 / 4;
const SHOVE_REST: u32 = secs(4);

/// Fire where a Flare has struck: size, time, health for each half second.
const FIRE: i32 = ONE;
const BURNS: u32 = secs(3);
const FIRE_HURTS: i32 = 2;

pub fn step(w: &mut World, rules: &Rules, keys: &Keys, _out: &mut Vec<Event>) {
    let now = w.tick;
    let mut lamps: Vec<(UnitId, PlayerId, Pos, ZoneKind, i32)> = Vec::new();
    for (id, u) in w.units.iter_mut() {
        if !u.here() || u.image_until.is_some() {
            continue;
        }
        let kind = Some(u.kind);
        if kind == keys.viridian {
            lamps.push((id, u.player, u.at, ZoneKind::Light, GREEN));
        } else if kind == keys.amaranth && u.hidden {
            u.vit.veil = now;
        } else if u.set && u.busy_until <= now && rules.kind(u.kind).people == People::Vit {
            lamps.push((id, u.player, u.at, ZoneKind::Dome, DOME));
        }
    }
    zones(w, &lamps);
    for (id, player, at, kind, radius) in lamps {
        if !(now + id.0).is_multiple_of(EVERY) {
            continue;
        }
        for other in w.around(at, radius) {
            let Some(o) = w.units.get(other) else { continue };
            let friend = !w.enemies(player, o.player);
            let what = match kind {
                ZoneKind::Dome if friend => Affliction::Domed,
                ZoneKind::Light if rules.kind(o.kind).size.is_some() => continue,
                ZoneKind::Light if friend && o.hp < rules.most_hp(o) => Affliction::Mending,
                ZoneKind::Light if !friend => Affliction::Slowed,
                _ => continue,
            };
            w.asks.ail.push((other, Ailment { what, until: now + LASTS, by: player }));
        }
    }
    fires(w, rules);
}

/// One zone for each lamp, where it stands now.
fn zones(w: &mut World, lamps: &[(UnitId, PlayerId, Pos, ZoneKind, i32)]) {
    let now = w.tick;
    let ours = |z: &Zone| matches!(z.kind, ZoneKind::Dome | ZoneKind::Light);
    let mut has: Vec<UnitId> = Vec::new();
    for (_, z) in w.zones.iter_mut().filter(|(_, z)| ours(z)) {
        let lamp = lamps.iter().find(|l| z.of == Some(l.0) && z.kind == l.3);
        // Without its lamp it ends now.
        z.until = now;
        if let Some(l) = lamp {
            (z.at, z.until) = (l.2, now + 2);
            has.push(l.0);
        }
    }
    w.zones.retain(|_, z| !(ours(z) || z.kind == ZoneKind::Fire) || z.until > now);
    for (id, player, at, kind, radius) in lamps.iter().filter(|l| !has.contains(&l.0)) {
        w.zones.add(Zone { kind: *kind, player: *player, at: *at, radius: *radius, from: now, until: now + 2, of: Some(*id) });
    }
}

fn fires(w: &mut World, rules: &Rules) {
    let half = HZ / 2;
    let burn: Vec<(PlayerId, Pos, i32, Option<UnitId>)> = w
        .zones
        .iter()
        .filter(|(id, z)| z.kind == ZoneKind::Fire && (w.tick + id.0).is_multiple_of(half))
        .map(|(_, z)| (z.player, z.at, z.radius, z.of))
        .collect();
    for (by, at, radius, by_unit) in burn {
        for who in w.around(at, radius) {
            if w.units.get(who).is_some_and(|u| w.enemies(by, u.player) && !rules.kind(u.kind).flies) {
                w.asks.hurt.push(Hurt { who, by, by_unit, damage: FIRE_HURTS, pure: true });
            }
        }
    }
}

/// After the fight: looks through the shots of this tick.
pub fn after(w: &mut World, rules: &Rules, keys: &Keys, out: &mut Vec<Event>) {
    let mut facets: Option<Vec<(UnitId, PlayerId, Pos)>> = None;
    let mut jumps = Vec::new();
    for e in out.iter() {
        let Event::Shot { unit, kind, player, shot, from, to, high, .. } = e else { continue };
        if Some(*kind) == keys.amaranth {
            ambush(w, rules, *unit);
        }
        if Some(*kind) == keys.gloss {
            shove(w, rules, *unit);
        }
        if Some(*kind) == keys.flare && !high {
            set_fire(w, *unit, *player, *to);
        }
        if matches!(shot, ShotKind::Ray | ShotKind::Beam) {
            let all = facets.get_or_insert_with(|| ready_facets(w, keys));
            if let Some(i) = passed(w, all, (*unit, *player), *from, *to)
                && let Some(jump) = bounce(w, rules, *unit, *shot, (*from, *to), all[i].2)
            {
                if let Some(f) = w.units.get_mut(all[i].0) {
                    f.vit.step_ready = w.tick + FACET_REST;
                }
                all.swap_remove(i);
                jumps.push(jump);
            }
        }
    }
    out.append(&mut jumps);
}

fn ready_facets(w: &World, keys: &Keys) -> Vec<(UnitId, PlayerId, Pos)> {
    let ready = |u: &Unit| Some(u.kind) == keys.facet && u.here() && u.image_until.is_none() && u.vit.step_ready <= w.tick;
    w.units.iter().filter(|(_, u)| ready(u)).map(|(id, u)| (id, u.player, u.at)).collect()
}
/// The friendly Facet nearest to the way of this ray.
fn passed(w: &World, facets: &[(UnitId, PlayerId, Pos)], (unit, by): (UnitId, PlayerId), from: Pos, to: Pos) -> Option<usize> {
    let near = |(i, f): (usize, &(UnitId, PlayerId, Pos))| (ground::off_line2(f.2, from, to), i);
    let of = facets.iter().enumerate().filter(|(_, f)| f.0 != unit && !w.enemies(by, f.1)).map(near).min()?;
    (of.0 <= i64::from(PASSES).pow(2)).then_some(of.1)
}

/// From the Facet to the nearest enemy that was not the target.
fn bounce(w: &mut World, rules: &Rules, unit: UnitId, shot: ShotKind, (from, to): (Pos, Pos), at: Pos) -> Option<Event> {
    let u = w.units.get(unit).filter(|u| u.image_until.is_none())?;
    let k = rules.kind(u.kind);
    let weapon = k.weapons.iter().find(|x| x.shot == shot)?;
    let good = |o: &Unit| {
        let flies = rules.kind(o.kind).flies;
        o.here()
            && w.enemies(u.player, o.player)
            && w.sees(u.player, o)
            && !o.has(Affliction::Domed, w.tick)
            && if flies { weapon.air } else { weapon.ground }
            // A long beam has already gone through everybody on its line.
            && if weapon.line { ground::off_line2(o.at, from, to) } else { o.at.dist2(to) } > i64::from(o.radius).pow(2)
    };
    let mut best: Option<(bool, i64, UnitId, Pos)> = None;
    for id in w.around(at, BOUNCES) {
        let Some(o) = w.units.get(id) else { continue };
        let row = (rules.kind(o.kind).size.is_some(), o.at.dist2(at), id, o.at);
        if Some(id) != u.fight.target && good(o) && best.is_none_or(|b| (row.0, row.1, row.2) < (b.0, b.1, b.2)) {
            best = Some(row);
        }
    }
    let (_, _, who, there) = best?;
    let damage = (rules.damage_of(u, w.player(u.player), weapon) * BOUNCED / 100).max(1);
    let by = u.player;
    w.asks.hurt.push(Hurt { who, by, by_unit: Some(unit), damage, pure: false });
    Some(Event::Jump { shot, from: at, to: there })
}

/// A Gloss pushes with its whole pane, but not with every blow, or nobody would ever get to strike back.
fn shove(w: &mut World, rules: &Rules, unit: UnitId) {
    let now = w.tick;
    let Some(u) = w.units.get(unit).filter(|u| u.image_until.is_none() && u.vit.step_ready <= now) else { return };
    let Some((id, o)) = u.fight.target.and_then(|t| Some((t, w.units.get(t)?))) else { return };
    let k = rules.kind(o.kind);
    let near = u.at.dist(o.at) <= u.radius + o.radius + ONE;
    if !near || u.at == o.at || !o.here() || k.size.is_some() || k.body == Body::Huge || k.flies || o.set || matches!(o.go, Go::Flung(..)) {
        return;
    }
    let to = o.at.toward(u.at, -SHOVED);
    if !ground::clear(&w.map, o.at, to, k.moves) {
        return;
    }
    if let Some(o) = w.units.get_mut(id) {
        o.go = Go::Flung(to, SHOVED / 5);
    }
    if let Some(u) = w.units.get_mut(unit) {
        u.vit.step_ready = now + SHOVE_REST;
    }
}

/// The first strike out of the veil counts twice.
fn ambush(w: &mut World, rules: &Rules, unit: UnitId) {
    let Some(u) = w.units.get(unit) else { return };
    let Some(weapon) = rules.kind(u.kind).weapons.first() else { return };
    // `sight` may lift the veil when the arm goes up, before the blow lands.
    if u.vit.veil == 0 || u.vit.veil + weapon.windup + 2 < w.tick || u.image_until.is_some() {
        return;
    }
    let (Some(who), by) = (u.fight.target.or(u.fight.blow.map(|b| b.2)), u.player) else { return };
    let reach = rules.reach_of(u, w.player(by), weapon) + ONE * 3 / 4;
    if w.units.get(who).is_none_or(|t| !t.here() || gap(rules, u, t) > reach) {
        return;
    }
    let damage = rules.damage_of(u, w.player(by), weapon);
    w.asks.hurt.push(Hurt { who, by, by_unit: Some(unit), damage, pure: false });
    if let Some(u) = w.units.get_mut(unit) {
        u.vit.veil = 0;
    }
}

/// Where it already burns, it burns longer.
fn set_fire(w: &mut World, unit: UnitId, player: PlayerId, at: Pos) {
    let now = w.tick;
    if w.units.get(unit).is_none_or(|u| u.image_until.is_some()) {
        return;
    }
    let near = i64::from(FIRE).pow(2);
    let old = w.zones.iter_mut().find(|(_, z)| z.kind == ZoneKind::Fire && z.player == player && z.at.dist2(at) < near);
    match old {
        Some((_, z)) => z.until = now + BURNS,
        None => {
            w.zones.add(Zone { kind: ZoneKind::Fire, player, at, radius: FIRE, from: now, until: now + BURNS, of: Some(unit) });
        }
    }
}
