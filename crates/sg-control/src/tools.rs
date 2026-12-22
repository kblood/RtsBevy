//! The tools: what the left button does when it doesn't choose, and the ghost of a building.

use crate::{
    Input, Live,
    beam::Lens,
    choose,
    point::{self, Under},
    sense::{self, Deed},
};
use bevy::prelude::*;
use sg_base::{may_build, may_make, snap};
use sg_contract::{Ability, Aim, KindId, Order, Pos, Refusal, Target, Tile, Unit, UnitId, What};
use sg_view::{Chosen, Game, Pointer, TILE, Tool};

/// So many dots from the mouse a spell still finds somebody.
const NEAR: f32 = 45.0;

/// The tile by which a building of this kind is named when its middle shall be at the mouse, see [`sg_contract::footprint`].
fn tile_for(game: &Game, kind: KindId, at: Vec3) -> Option<Tile> {
    let (w, h) = game.rules.kinds.get(usize::from(kind.0))?.size?;
    let map = game.map();
    let one = |v: f32, size: u8, most: u8| {
        let size = i32::from(size);
        // Even ones lie round a corner of the tiles.
        let t = (v / TILE + if size % 2 == 0 { 0.5 } else { 0.0 }).floor() as i32;
        t.clamp(size / 2, (i32::from(most) - (size + 1) / 2).max(size / 2))
    };
    map.at(one(at.x, w, map.wide), one(at.z, h, map.high))
}

/// Where the building in the hand would stand, and whether it may.
pub(crate) fn ghost(game: Res<Game>, live: Res<Live>, tool: Res<Tool>, pointer: Res<Pointer>, mut chosen: ResMut<Chosen>) {
    let ghost = match (*tool, pointer.ground) {
        (Tool::Build(kind), Some(at)) if live.on && !pointer.on_panel => place_of(&game, kind, at),
        _ => None,
    };
    if chosen.ghost != ghost {
        chosen.ghost = ghost;
    }
}
fn place_of(game: &Game, kind: KindId, at: Vec3) -> Option<(KindId, Tile, bool)> {
    let tile = snap(&game.sim, &game.rules, kind, tile_for(game, kind, at)?);
    Some((kind, tile, may_build(&game.sim, &game.rules, game.me, kind, tile).is_ok()))
}

/// What a click with a tool comes to.
pub(crate) enum Did {
    Order(Deed),
    /// Not here, not him: the tool stays in the hand, and the player is told why.
    No(Refusal),
}

pub(crate) fn left(game: &Game, chosen: &Chosen, tool: Tool, pointer: &Pointer, under: &Under, lens: &Lens, input: &Input) -> Did {
    let queue = input.shift();
    let units = choose::own(game, chosen);
    let Some(at) = sense::ground(game, pointer).filter(|_| !units.is_empty()) else { return Did::No(Refusal::Target) };
    let target = pointer.unit.and_then(|id| Some((id, game.sim.units.get(id)?)));
    let foe = target.filter(|(_, u)| game.sim.enemies(game.me, u.player));
    let friend = target.filter(|(_, u)| !game.sim.enemies(game.me, u.player));
    let go =
        |order: Order, at: Pos, hostile: bool| Did::Order(Deed { units: units.clone(), what: What::Order { order, queue }, at, hostile });
    match tool {
        Tool::Select => Did::No(Refusal::Target),
        Tool::Build(kind) => {
            let Some((_, tile, _)) = pointer.ground.and_then(|g| place_of(game, kind, g)) else { return Did::No(Refusal::Place) };
            if let Err(why) = may_build(&game.sim, &game.rules, game.me, kind, tile) {
                return Did::No(why);
            }
            // One that is packed already is paid.
            let own = units.iter().any(|id| game.sim.units.get(*id).is_some_and(|u| u.kind == kind));
            if !own && let Err(why) = may_make(&game.sim, &game.rules, game.me, kind) {
                return Did::No(why);
            }
            let at = game.rules.kind(kind).size.map_or(at, |size| sg_contract::middle_of(tile, size));
            go(Order::Build(kind, tile), at, false)
        }
        Tool::Move => match friend.filter(|(id, _)| units != [*id]) {
            Some((id, u)) => go(Order::Follow(id), u.at, false),
            None => go(Order::Move(at), at, false),
        },
        Tool::Attack => match (foe, under.remembered) {
            (Some((id, u)), _) => go(Order::Attack(id), u.at, true),
            (None, Some((id, at))) => go(Order::Attack(id), at, true),
            // With Ctrl the ground itself, and wrecks: nobody shall start them again.
            _ if input.ctrl() => go(Order::AttackGround(at), at, true),
            _ => match pointer.wreck.and_then(|id| game.sim.wrecks.get(id)) {
                Some(w) => go(Order::AttackGround(w.at), w.at, true),
                None => go(Order::AttackMove(at), at, true),
            },
        },
        Tool::Patrol => {
            let from = sense::middle(game, &units).unwrap_or(at);
            go(Order::Patrol(from, at), at, false)
        }
        Tool::Harvest => {
            let pump = target.and_then(|(id, _)| game.sim.fields.iter().find(|(_, f)| f.used_by == Some(id)).map(|r| r.0));
            let field = pointer.field.or(pump).and_then(|id| Some((id, game.sim.fields.get(id)?)));
            let wreck = pointer.wreck.and_then(|id| Some((id, game.sim.wrecks.get(id)?)));
            match (field, wreck) {
                (Some((id, f)), _) => go(Order::Harvest(id), f.middle(), false),
                (_, Some((id, w))) => go(Order::Scrap(id), w.at, false),
                _ => Did::No(Refusal::Target),
            }
        }
        Tool::Mend => match (friend, pointer.wreck.and_then(|id| Some((id, game.sim.wrecks.get(id)?)))) {
            (Some((id, u)), _) => go(if u.finished() { Order::Mend(id) } else { Order::Help(id) }, u.at, false),
            (_, Some((id, w))) => go(Order::Man(id), w.at, false),
            _ => Did::No(Refusal::Target),
        },
        Tool::Unload => go(Order::Unload(at), at, false),
        Tool::Rally => match sense::rally(game, units, pointer) {
            Some(deed) => Did::Order(deed),
            None => Did::No(Refusal::Target),
        },
        Tool::Cast(ability) => match aim(game, ability) {
            Aim::None => go(Order::Cast(ability, Target::None), at, false),
            Aim::Place => {
                // Flyers are seen elsewhere than where they are on the map.
                let at = target.map_or(at, |(_, u)| u.at);
                go(Order::Cast(ability, Target::Place(at)), at, hurts(ability))
            }
            Aim::Unit => match victim(game, chosen, ability, pointer, lens, input).and_then(|id| Some((id, game.sim.units.get(id)?))) {
                Some((id, u)) => go(Order::Cast(ability, Target::Unit(id)), u.at, hurts(ability)),
                None => Did::No(Refusal::Target),
            },
        },
    }
}

pub(crate) fn aim(game: &Game, ability: Ability) -> Aim {
    game.rules.ability(ability).map_or(Aim::None, |r| r.aim)
}
pub(crate) fn hurts(ability: Ability) -> bool {
    matches!(ability, Ability::Hook | Ability::Grab | Ability::Swallow | Ability::Ink | Ability::Sweep)
}

/// Whom this would take: the one under the mouse or, in a crowd, the nearest that fits.
pub(crate) fn victim(game: &Game, chosen: &Chosen, ability: Ability, pointer: &Pointer, lens: &Lens, input: &Input) -> Option<UnitId> {
    let may = |id: UnitId, u: &Unit| fits(game, chosen, ability, id, u);
    if let Some(id) = pointer.unit
        && game.sim.units.get(id).is_some_and(|u| may(id, u))
    {
        return Some(id);
    }
    let dot = input.mouse.0?;
    let beam = lens.beam(dot)?;
    if let Some(id) = point::unit(game, lens, &beam, f32::MAX, may) {
        return Some(id);
    }
    let near = game.sim.units.iter().filter(|(id, u)| game.shows(u) && may(*id, u));
    let near = near.filter_map(|(id, u)| {
        let far = lens.dot(point::feet(game, u) + Vec3::Y * point::tall(game, u.kind) * 0.5)?.distance(dot);
        (far < NEAR).then_some((far, id))
    });
    near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|r| r.1)
}
fn fits(game: &Game, chosen: &Chosen, ability: Ability, id: UnitId, u: &Unit) -> bool {
    let k = game.rules.kind(u.kind);
    let foe = game.sim.enemies(game.me, u.player);
    match ability {
        Ability::Hook | Ability::Grab => foe && k.size.is_none(),
        Ability::Swallow => foe && k.size.is_none() && k.body != sg_contract::Body::Huge,
        Ability::Images => u.player == game.me && k.size.is_none() && u.image_until.is_none(),
        Ability::MirrorStep => u.player == game.me && k.relay && u.finished(),
        _ => !chosen.units.contains(&id),
    }
}
