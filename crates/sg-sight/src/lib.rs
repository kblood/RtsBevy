//! What each side sees: fog, high ground, those who hide and those who find them, remembered buildings; and the small map.
//! Owner: lane `sight`, see docs/PLAN.md. Allies share everything.

#![forbid(unsafe_code)]

mod eye;
mod minimap;
#[cfg(test)]
mod tests;
mod who;

pub use minimap::{TEAM, minimap};

use eye::Eye;
use sg_contract::*;

/// Each side's fog is made anew every so many ticks, one side a tick: nobody notices a fifth of a second, and no tick has to do it all.
const ROUND: usize = 4;

/// The players of one team.
struct Side {
    /// As in `Unit::seen_by`.
    bits: u8,
    first: PlayerId,
}
impl Side {
    fn all(w: &World) -> Vec<Side> {
        let mut sides: Vec<Side> = Vec::new();
        for p in w.player_ids() {
            match sides.iter_mut().find(|s| !w.enemies(s.first, p)) {
                Some(s) => s.bits |= p.bit(),
                None => sides.push(Side { bits: p.bit(), first: p }),
            }
        }
        sides
    }
    fn has(&self, p: PlayerId) -> bool {
        self.bits & p.bit() != 0
    }
    /// What the side knows is written to all its players, so reading one is enough.
    fn known<'a>(&self, known: &'a [Known]) -> &'a Known {
        &known[usize::from(self.first.0)]
    }
    fn write(&self, known: &mut [Known], mut change: impl FnMut(&mut Known)) {
        for (i, k) in known.iter_mut().enumerate() {
            if self.has(PlayerId(i as u8)) {
                change(k);
            }
        }
    }
}

pub fn step(w: &mut World, rules: &Rules, _out: &mut Vec<Event>) {
    let sides = Side::all(w);
    let size = w.map.cells.len();
    // The first tick of a game: everybody sees at once.
    let fresh = w.known.len() != w.players.len() || w.known.iter().any(|k| k.tiles.len() != size);
    if fresh {
        w.known.resize_with(w.players.len(), Known::default);
        w.known.iter_mut().for_each(|k| k.tiles.resize(size, 0));
    }
    let turn = |nr: usize| fresh || (w.tick as usize + nr).is_multiple_of(ROUND);
    let due: Vec<bool> = (0..sides.len()).map(turn).collect();
    for (side, _) in sides.iter().zip(&due).filter(|(_, due)| **due) {
        fog(w, rules, side);
    }
    who::hide(w, rules);
    who::struck(w, &sides);
    who::see(w, rules, &sides);
    for (side, _) in sides.iter().zip(&due).filter(|(_, due)| **due) {
        who::remember(w, rules, side);
    }
}

fn fog(w: &mut World, rules: &Rules, side: &Side) {
    let mut tiles = std::mem::take(&mut w.known[usize::from(side.first.0)].tiles);
    for t in &mut tiles {
        *t = (*t).min(1);
    }
    for (_, u) in w.units.iter() {
        if side.has(u.player)
            && let Some(eye) = Eye::of(&w.map, rules, u, w.tick)
        {
            eye.light(&w.map, &mut tiles);
        }
    }
    for (_, z) in w.zones.iter() {
        if side.has(z.player)
            && let Some(eye) = Eye::of_flare(z, w.tick)
        {
            eye.light(&w.map, &mut tiles);
        }
    }
    side.write(&mut w.known, |k| k.tiles.clone_from(&tiles));
}

/// Is this tile in sight of the player, or of an ally?
pub fn sees_tile(w: &World, player: PlayerId, tile: Tile) -> bool {
    w.known.get(usize::from(player.0)).is_some_and(|k| k.sees(&w.map, tile))
}
/// Is this unit on the map and in sight of the player? One's own always are.
pub fn seen_now(w: &World, player: PlayerId, unit: UnitId) -> bool {
    w.units.get(unit).is_some_and(|u| u.here() && w.sees(player, u))
}
/// Remembered buildings that are not in sight: to be drawn as grey shadows, and to be attacked by memory.
pub fn ghosts(w: &World, player: PlayerId) -> impl Iterator<Item = &Remembered> {
    let known = w.known.get(usize::from(player.0)).map_or(&[][..], |k| &k.remembered);
    known.iter().filter(move |r| !seen_now(w, player, r.unit))
}
