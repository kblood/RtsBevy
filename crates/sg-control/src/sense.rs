//! What a click means for those who are chosen. `sg-sim` fits it to each of them: crew man a wreck, workers take it apart, and so on.

use crate::{choose, point::Under};
use sg_contract::{Good, Order, Pos, Target, UnitId, What};
use sg_view::{Chosen, Game, Pointer, place, pos_at};

/// An order that is ready to go.
#[derive(Clone, Debug)]
pub(crate) struct Deed {
    pub units: Vec<UnitId>,
    pub what: What,
    /// The mark on the ground.
    pub at: Pos,
    pub hostile: bool,
}

/// Where the mouse is, on the map.
pub(crate) fn ground(game: &Game, pointer: &Pointer) -> Option<Pos> {
    let p = pos_at(pointer.ground?);
    let map = game.map();
    let one = |v: i32, n: u8| v.clamp(0, i32::from(n) * sg_contract::ONE - 1);
    Some(Pos { x: one(p.x, map.wide), y: one(p.y, map.high) })
}

/// Those who can go somewhere, and the buildings that stand.
fn parted(game: &Game, chosen: &Chosen) -> (Vec<UnitId>, Vec<UnitId>) {
    let walks = |id: &UnitId| game.sim.units.get(*id).is_some_and(|u| choose::walks(game, u));
    choose::own(game, chosen).into_iter().partition(walks)
}

/// Right click.
pub(crate) fn right(game: &Game, chosen: &Chosen, pointer: &Pointer, under: &Under, queue: bool) -> Option<Deed> {
    let (movers, houses) = parted(game, chosen);
    let at = ground(game, pointer)?;
    if movers.is_empty() {
        return towers(game, &houses, pointer, queue).or_else(|| rally(game, houses, pointer));
    }
    let go = |order: Order, at: Pos, hostile: bool| Deed { units: movers.clone(), what: What::Order { order, queue }, at, hostile };
    let target = pointer.unit.and_then(|id| Some((id, game.sim.units.get(id)?)));
    // Somebody who is told to go to himself is to go a little aside.
    if let Some((id, u)) = target.filter(|(id, _)| movers != [*id]) {
        if game.sim.enemies(game.me, u.player) {
            return Some(go(Order::Attack(id), u.at, true));
        }
        // The pump stands on the vent: workers are sent into it.
        let vent = game.sim.fields.iter().find(|(_, f)| f.good == Good::Glow && f.used_by == Some(id));
        let workers = movers.iter().any(|id| game.sim.units.get(*id).is_some_and(|u| choose::is_worker(game, u)));
        if let Some((field, _)) = vent.filter(|_| workers && u.finished() && u.player == game.me) {
            return Some(go(Order::Harvest(field), u.at, false));
        }
        let k = game.rules.kind(u.kind);
        let order = if u.finished() && k.holds > 0 && u.player == game.me { Order::Board(id) } else { Order::Help(id) };
        return Some(go(order, u.at, false));
    }
    if let Some((id, at)) = under.remembered {
        return Some(go(Order::Attack(id), at, true));
    }
    if let Some((id, w)) = pointer.wreck.and_then(|id| Some((id, game.sim.wrecks.get(id)?))) {
        return Some(go(Order::Man(id), w.at, false));
    }
    if let Some((id, f)) = pointer.field.and_then(|id| Some((id, game.sim.fields.get(id)?))) {
        return Some(go(Order::Harvest(id), f.middle(), false));
    }
    Some(go(Order::Move(at), at, false))
}
/// Towers shoot at whom one shows them.
fn towers(game: &Game, houses: &[UnitId], pointer: &Pointer, queue: bool) -> Option<Deed> {
    let id = pointer.unit?;
    let u = game.sim.units.get(id).filter(|u| game.sim.enemies(game.me, u.player))?;
    let armed = |id: &UnitId| game.sim.units.get(*id).is_some_and(|h| !game.rules.kind(h.kind).weapons.is_empty());
    let units: Vec<UnitId> = houses.iter().copied().filter(armed).collect();
    (!units.is_empty()).then(|| Deed { units, what: What::Order { order: Order::Attack(id), queue }, at: u.at, hostile: true })
}

/// Where new ones go. Only for buildings that make somebody.
pub(crate) fn rally(game: &Game, mut houses: Vec<UnitId>, pointer: &Pointer) -> Option<Deed> {
    houses.retain(|id| game.sim.units.get(*id).is_some_and(|u| makes(game, u.kind)));
    let at = ground(game, pointer)?;
    if houses.is_empty() {
        return None;
    }
    let field = |id| Some((What::RallyField(id), game.sim.fields.get(id)?.middle()));
    let (what, at) = if let Some((id, u)) = pointer.unit.and_then(|id| Some((id, game.sim.units.get(id)?)))
        && u.player == game.me
    {
        let vent = game.sim.fields.iter().find(|(_, f)| f.good == Good::Glow && f.used_by == Some(id)).map(|r| r.0);
        vent.and_then(field).unwrap_or((What::Rally(Target::Unit(id)), u.at))
    } else {
        pointer.field.and_then(field).unwrap_or((What::Rally(Target::Place(at)), at))
    };
    Some(Deed { units: houses, what, at, hostile: false })
}
pub(crate) fn makes(game: &Game, kind: sg_contract::KindId) -> bool {
    game.rules.kind(kind).size.is_some() && game.rules.made_by(kind).next().is_some()
}

/// The middle of a group, for the way back of a patrol.
pub(crate) fn middle(game: &Game, units: &[UnitId]) -> Option<Pos> {
    let all: Vec<Pos> = units.iter().filter_map(|id| game.sim.units.get(*id)).map(|u| u.at).collect();
    let n = i64::try_from(all.len()).ok().filter(|n| *n > 0)?;
    let sum = |of: fn(&Pos) -> i32| (all.iter().map(|p| i64::from(of(p))).sum::<i64>() / n) as i32;
    Some(Pos { x: sum(|p| p.x), y: sum(|p| p.y) })
}
/// Where most of a group is, for the camera: the one with the most others near it.
pub(crate) fn heart(game: &Game, units: &[UnitId]) -> Option<bevy::math::Vec3> {
    let all: Vec<Pos> = units.iter().filter_map(|id| game.sim.units.get(*id)).map(|u| u.at).collect();
    let near = |p: &Pos| all.iter().filter(|o| p.dist(**o) < 8 * sg_contract::ONE).count();
    // One in some is enough for a large army.
    let step = (all.len() / 40).max(1);
    all.iter().step_by(step).max_by_key(|p| near(p)).map(|p| place(*p))
}
