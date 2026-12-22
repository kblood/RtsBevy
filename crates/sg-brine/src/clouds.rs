//! Ink, poison and the light of the Lantern.

use crate::{
    beasts::{Beasts, all_of},
    cast::cloud,
};
use sg_contract::*;

/// How often it is looked who stands in them, and how long it works on after that.
const BEAT: u32 = 8;
const INK_LINGERS: u32 = BEAT + 3;
const POISON_LINGERS: u32 = 30;
/// Of a Lantern, from its middle.
const LIGHT: i32 = 3 * ONE;
const LIGHT_LINGERS: u32 = BEAT + 5;
/// A Puffer that is shot down pops.
const POP_WIDE: i32 = 3 * ONE / 2;
const POP_LASTS: u32 = secs(4);

pub fn step(w: &mut World, b: &Beasts) {
    let now = w.tick;
    w.zones.retain(|_, z| z.until > now || !matches!(z.kind, ZoneKind::Ink | ZoneKind::Poison));
    let clouds: Vec<Zone> = w
        .zones
        .iter()
        .filter(|(id, z)| matches!(z.kind, ZoneKind::Ink | ZoneKind::Poison) && (now + id.0).is_multiple_of(BEAT))
        .map(|r| r.1.clone())
        .collect();
    for z in clouds {
        let (what, lasts) = match z.kind {
            ZoneKind::Ink => (Affliction::Blinded, INK_LINGERS),
            _ => (Affliction::Poisoned, POISON_LINGERS),
        };
        for id in w.around(z.at, z.radius) {
            if w.units.get(id).is_some_and(|u| u.here() && w.enemies(z.player, u.player)) {
                w.asks.ail.push((id, Ailment { what, until: now + lasts, by: z.player }));
            }
        }
    }
    // Mended by one light or by three: it is the same. So they are spread over the army.
    for id in all_of(w, b.lantern) {
        let Some(u) = w.units.get(id).filter(|u| (now + id.0).is_multiple_of(BEAT) && !u.has(Affliction::Stunned, now)) else {
            continue;
        };
        let (by, at) = (u.player, u.at);
        for other in w.around(at, LIGHT) {
            if other != id
                && w.units.get(other).is_some_and(|o| o.here() && !w.enemies(by, o.player) && o.finished() && o.image_until.is_none())
            {
                w.asks.ail.push((other, Ailment { what: Affliction::Mending, until: now + LIGHT_LINGERS, by }));
            }
        }
    }
}
pub fn fallen(w: &mut World, b: &Beasts) {
    let popped: Vec<(PlayerId, Pos)> = w
        .units
        .iter()
        .filter(|(_, u)| u.kind == b.puffer && u.image_until.is_none() && u.inside.is_none() && matches!(u.gone, Some(Gone::Killed(_))))
        .map(|(_, u)| (u.player, u.at))
        .collect();
    for (player, at) in popped {
        cloud(w, ZoneKind::Poison, player, at, POP_WIDE, POP_LASTS);
    }
}
