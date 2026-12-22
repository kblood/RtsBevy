//! Glass breaks: what was fused falls apart into smaller shards. And while glass melts, every hit counts twice.

use crate::ground;
use sg_contract::*;

/// Health of the shards in percent, and with the upgrade `thick_lead`.
pub const LEFT: i32 = 40;
const LEFT_THICK: i32 = 70;
/// How far they fly.
pub const FAR: i32 = ONE * 3 / 2;

pub fn fallen(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let broken = |u: &Unit| {
        matches!(u.gone, Some(Gone::Killed(_))) && u.inside.is_none() && u.image_until.is_none() && !rules.kind(u.kind).fused_of.is_empty()
    };
    let ids: Vec<UnitId> = w.units.iter().filter(|(_, u)| broken(u)).map(|r| r.0).collect();
    for id in ids {
        let Some(u) = w.units.get(id) else { continue };
        let (kind, player, at, face) = (u.kind, u.player, u.at, u.face);
        let mut parts = rules.kind(kind).fused_of.clone();
        let hp = if w.player(player).knows(rules, "thick_lead") { LEFT_THICK } else { LEFT };
        let mut dice = w.dice(Stream::Vit, id.0);
        // A pair leaves one of its parts, all three leave two.
        parts.remove(dice.below(parts.len() as u32) as usize);
        out.push(Event::Shattered { kind, player, at });
        // Backwards, away from what broke it: they get a chance.
        let back = ground::way_of(Pos { x: -face.x, y: -face.y }) + 16 + dice.below(3) as usize - 1;
        let two = parts.len() > 1;
        for (i, part) in parts.into_iter().enumerate() {
            let moves = rules.kind(part).moves;
            let way = if two { back + 14 + 4 * i } else { back };
            // A Flare may break over the sea or over rock: its shard lands on the nearest shore, if there is one.
            let from = if ground::open(&w.map, at, moves) { Some(at) } else { ground::landing(&w.map, at, moves, 0, 0, 6 * ONE, &[]) };
            let Some(from) = from else { continue };
            let turned = [0, 1, 15, 2, 14, 3, 13, 5, 11, 8];
            let to = turned.into_iter().map(|t| ground::out_from(from, way + t, FAR)).find(|p| ground::clear(&w.map, from, *p, moves));
            // See `cast::thrown`.
            let orders = to.map(|p| Order::Cast(Ability::Blink, Target::Place(p))).into_iter().collect();
            w.ask_unit(NewUnit { face, hp, orders, ..NewUnit::of(part, player, from) });
        }
    }
}

/// Before the fight: how much those have who melt and therefore take double damage. (For false images `fight` counts twice itself.)
pub fn weigh(w: &mut World) {
    for (_, u) in w.units.iter_mut() {
        let frail = u.gone.is_none() && u.vit.melt.is_some();
        u.vit.frail = frail.then(|| (u.hp + u.shield, u.vit.frail.map_or(0, |f| f.1)));
    }
}
/// After the fight: what they lost, they lose once more in the next tick. What we asked for ourselves does not count.
pub fn twice(w: &mut World) {
    let mut asks = Vec::new();
    for (id, u) in w.units.iter_mut() {
        let Some((had, own)) = u.vit.frail else { continue };
        let lost = (had - u.hp - u.shield - own).max(0);
        let by = u.fight.last_hurt_by.filter(|_| u.gone.is_none() && lost > 0);
        u.vit.frail = Some((had, if by.is_some() { lost } else { 0 }));
        if let Some(by) = by {
            asks.push(Hurt { who: id, by, by_unit: None, damage: lost, pure: true });
        }
    }
    w.asks.hurt.append(&mut asks);
}
