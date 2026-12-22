//! Whom the player has chosen: rules of choosing, without mouse and keys.

use crate::{
    beam::Lens,
    point::{feet, tall},
};
use bevy::prelude::*;
use sg_contract::{KindId, Unit, UnitId};
use sg_view::{Chosen, Game};
use std::cmp::Reverse;

/// Is there a person who may give orders?
pub(crate) fn may_order(game: &Game) -> bool {
    game.sim.players.get(usize::from(game.me.0)).is_some_and(|p| p.computer.is_none() && !p.lost)
}
/// Mine, and to be reached by orders. A worker in the pump counts, cargo doesn't.
pub(crate) fn mine(game: &Game, u: &Unit) -> bool {
    u.player == game.me && u.gone.is_none() && (u.inside.is_none() || u.inside == u.harvest.home)
}
pub(crate) fn walks(game: &Game, u: &Unit) -> bool {
    game.rules.kind(u.kind).size.is_none() || u.rig.packed
}
pub(crate) fn is_worker(game: &Game, u: &Unit) -> bool {
    game.rules.kind(u.kind).worker
}
/// Fights, or at least belongs to those who do.
pub(crate) fn is_army(game: &Game, u: &Unit) -> bool {
    let k = game.rules.kind(u.kind);
    k.size.is_none() && !k.worker
}

/// Mine among the chosen, for an order.
pub(crate) fn own(game: &Game, chosen: &Chosen) -> Vec<UnitId> {
    if !may_order(game) {
        return Vec::new();
    }
    chosen.units.iter().copied().filter(|id| game.sim.units.get(*id).is_some_and(|u| mine(game, u))).collect()
}
/// Those of mine that fit, in the order of ids.
pub(crate) fn all_of(game: &Game, fits: impl Fn(&Unit) -> bool) -> Vec<UnitId> {
    game.sim.units.iter().filter(|(_, u)| mine(game, u) && fits(u)).map(|r| r.0).collect()
}

/// The most precious kinds first: their buttons are shown. Workers behind the army, buildings last.
fn sort(game: &Game, units: &mut Vec<UnitId>) {
    units.retain(|id| game.sim.units.get(*id).is_some());
    units.sort_by_cached_key(|id| {
        let kind = game.sim.units.get(*id).map(|u| u.kind).unwrap_or_default();
        let k = game.rules.kind(kind);
        (k.size.is_some(), k.worker, Reverse(k.room * 100 + k.salt + k.glow), kind, *id)
    });
    units.dedup();
}
/// The kinds among them, in the order of the list.
pub(crate) fn kinds(game: &Game, units: &[UnitId]) -> Vec<KindId> {
    let mut all: Vec<KindId> = Vec::new();
    for u in units.iter().filter_map(|id| game.sim.units.get(*id)) {
        if !all.contains(&u.kind) {
            all.push(u.kind);
        }
    }
    all
}
pub(crate) fn set(game: &Game, chosen: &mut Chosen, mut units: Vec<UnitId>) {
    sort(game, &mut units);
    if chosen.units != units {
        chosen.lead = kinds(game, &units).first().copied();
        chosen.units = units;
    }
}
/// With Shift. A stranger is never one of a group.
pub(crate) fn add(game: &Game, chosen: &mut Chosen, more: Vec<UnitId>) {
    let lead = chosen.lead;
    let mut all = own(game, chosen);
    all.extend(more);
    set(game, chosen, all);
    if let Some(lead) = lead
        && chosen.lead != Some(lead)
        && kinds(game, &chosen.units).contains(&lead)
    {
        chosen.lead = Some(lead);
    }
}
pub(crate) fn take(game: &Game, chosen: &mut Chosen, less: &[UnitId]) {
    let left: Vec<UnitId> = chosen.units.iter().copied().filter(|id| !less.contains(id)).collect();
    let lead = chosen.lead;
    set(game, chosen, left);
    if kinds(game, &chosen.units).iter().any(|k| Some(*k) == lead) {
        chosen.lead = lead;
    }
}
pub(crate) fn next_kind(game: &Game, chosen: &mut Chosen, back: bool) -> bool {
    let all = kinds(game, &chosen.units);
    if all.len() < 2 {
        return false;
    }
    let at = all.iter().position(|k| Some(*k) == chosen.lead).unwrap_or(0);
    let step = if back { all.len() - 1 } else { 1 };
    chosen.lead = Some(all[(at + step) % all.len()]);
    true
}

/// A click on `on`; `all`: everybody of its kind on the screen.
pub(crate) fn click(game: &Game, lens: &Lens, chosen: &mut Chosen, on: UnitId, shift: bool, all: bool) {
    let Some(u) = game.sim.units.get(on) else { return };
    if !(mine(game, u) && may_order(game)) {
        // One looks at a stranger; he doesn't join.
        if !shift {
            set(game, chosen, vec![on]);
        }
        return;
    }
    if all {
        let kind = u.kind;
        // A building that isn't finished has other buttons.
        let state = |u: &Unit| (u.finished(), u.rig.packed);
        let like = state(u);
        let same = all_of(game, |x| x.kind == kind && state(x) == like && x.here() && on_screen(game, lens, x));
        if shift { add(game, chosen, same) } else { set(game, chosen, same) }
    } else if !shift {
        set(game, chosen, vec![on]);
    } else if chosen.units.contains(&on) {
        take(game, chosen, &[on]);
    } else {
        add(game, chosen, vec![on]);
    }
}
fn body(game: &Game, lens: &Lens, u: &Unit) -> Option<Vec2> {
    lens.dot(feet(game, u) + Vec3::Y * tall(game, u.kind) * 0.4)
}
pub(crate) fn on_screen(game: &Game, lens: &Lens, u: &Unit) -> bool {
    body(game, lens, u).is_some_and(|d| d.cmpge(Vec2::ZERO).all() && d.cmple(lens.size).all())
}
/// Units before buildings before strangers.
pub(crate) fn boxed(game: &Game, lens: &Lens, chosen: &mut Chosen, a: Vec2, b: Vec2, shift: bool) {
    // A box that only touches one is meant for it, too.
    let (low, high) = (a.min(b) - 5.0, a.max(b) + 5.0);
    let within = |u: &Unit| body(game, lens, u).is_some_and(|d| d.cmpge(low).all() && d.cmple(high).all());
    let mut found = Vec::new();
    if may_order(game) {
        found = all_of(game, |u| u.here() && walks(game, u) && within(u));
        if found.is_empty() {
            found = all_of(game, |u| u.here() && within(u));
        }
    }
    if found.is_empty() {
        let middle = (a + b) * 0.5;
        let strangers = game.sim.units.iter().filter(|(_, u)| game.shows(u) && within(u));
        let near = strangers.filter_map(|(id, u)| Some((body(game, lens, u)?.distance(middle), id)));
        if let Some((_, id)) = near.min_by(|a, b| a.0.total_cmp(&b.0))
            && !shift
        {
            set(game, chosen, vec![id]);
        }
        return;
    }
    if !shift {
        set(game, chosen, found);
    } else if found.iter().all(|id| chosen.units.contains(id)) {
        take(game, chosen, &found);
    } else {
        add(game, chosen, found);
    }
}
