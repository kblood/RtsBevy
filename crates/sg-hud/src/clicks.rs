//! What the buttons do.

use crate::{
    chart,
    desk::Desk,
    make::{find, own, walks},
    panes::{Board, Panes},
};
use bevy::{ecs::system::SystemParam, prelude::*};
use sg_contract::{KindId, Order, Pos, Refusal, Target, UnitId, What};
use sg_rules::keys;
use sg_view::{CardKey, Chosen, Game, LookAt, Marked, Mode, Mouse, Pointer, Ring, Tool, place};

/// The meaning of a click on a board.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Do {
    Take(Tool),
    /// To all who are chosen.
    All(What),
    /// Only to those of this kind.
    Kind(KindId, What),
    Page(bool),
    /// Choose only these, or no longer these.
    Pick(Vec<UnitId>),
    Drop(Vec<UnitId>),
    Find(UnitId),
    /// The next of several places.
    Next(Vec<Pos>),
    Idle,
    Map,
    MapOrder,
    /// Messages by number.
    Look(u32),
    Forget(u32),
    /// Whoever speaks may stop.
    Hush,
}

#[derive(SystemParam)]
pub(crate) struct Input<'w> {
    mouse: Res<'w, Mouse>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    keys: ResMut<'w, ButtonInput<KeyCode>>,
    mode: Res<'w, Mode>,
    time: Res<'w, Time>,
}
#[derive(SystemParam)]
pub(crate) struct Reach<'w> {
    game: ResMut<'w, Game>,
    tool: ResMut<'w, Tool>,
    chosen: ResMut<'w, Chosen>,
    look: MessageWriter<'w, LookAt>,
    mark: MessageWriter<'w, Marked>,
    ring: MessageWriter<'w, Ring>,
}

pub(crate) fn hands(
    mut input: Input,
    mut reach: Reach,
    mut letters: MessageReader<CardKey>,
    mut desk: ResMut<Desk>,
    mut panes: ResMut<Panes>,
    mut pointer: ResMut<Pointer>,
) {
    let (desk, panes) = (&mut *desk, &mut *panes);
    // `awake`: a click that closed a menu is not meant for us too. After loading, the pointer still speaks of the old map.
    if *input.mode != Mode::Play || !desk.awake || desk.round != Some(reach.game.round) {
        desk.point(None, input.time.elapsed_secs());
        desk.scrolls = false;
        letters.clear();
        return;
    }
    let shift = input.keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for CardKey(letter) in letters.read() {
        press(*letter, panes, desk, &mut reach, shift, input.time.elapsed_secs());
    }
    // One step back: from the buildings to the orders. `sg-control` comes later and would open the menu.
    if desk.page && *reach.tool == Tool::Select && pointer.from.is_none() && input.keys.just_pressed(KeyCode::Escape) {
        input.keys.clear_just_pressed(KeyCode::Escape);
        carry_out(Do::Page(false), desk, &mut reach, shift);
        desk.stale = true;
    }

    let left = input.buttons.just_pressed(MouseButton::Left);
    let right = input.buttons.just_pressed(MouseButton::Right);
    let dots = input.mouse.0.map(|m| panes.dots(m));
    if !input.buttons.pressed(MouseButton::Left) {
        desk.scrolls = false;
    }
    // While a box is drawn round units, the boards let the mouse pass.
    let over = dots.filter(|_| pointer.from.is_none()).and_then(|p| panes.at(p));
    pointer.on_panel = pointer.on_panel || over.is_some() || desk.scrolls;
    let mut lit = None;
    for (i, pane) in panes.all.iter_mut().enumerate() {
        let hit = over.filter(|o| o.0 == i && !desk.scrolls).and_then(|o| o.1);
        let news = pane.light(hit);
        if let Some(b) = hit.and_then(|h| pane.sheet.hits.get(h)) {
            if news && b.act.as_ref().is_some_and(|a| *a != Do::Map) {
                reach.ring.write(Ring::Hover);
            }
            if left || right {
                lit = if left { b.act.clone() } else { b.alt.clone() };
            }
        }
    }
    desk.point(over.and_then(|(i, hit)| Some((i, hit?))), input.time.elapsed_secs());

    let on_map = |panes: &Panes| Some(dots? - panes.pane(Board::Plot)?.at);
    if desk.scrolls
        && let Some(dot) = on_map(panes)
    {
        scroll(dot, &mut reach);
    }
    let Some(act) = lit else { return };
    desk.stale = true;
    match (&act, on_map(panes)) {
        // With an order in hand the map is as good a place as the world.
        (Do::Map, Some(dot)) if matches!(*reach.tool, Tool::Move | Tool::Attack | Tool::Patrol | Tool::Rally) => {
            let tool = *reach.tool;
            send(chart::there(&reach.game, dot), tool, shift, &mut reach);
            if !shift {
                *reach.tool = Tool::Select;
            }
        }
        (Do::Map, Some(dot)) => {
            desk.scrolls = true;
            scroll(dot, &mut reach);
        }
        (Do::MapOrder, Some(dot)) => {
            if *reach.tool == Tool::Select {
                send(chart::there(&reach.game, dot), Tool::Select, shift, &mut reach);
            }
        }
        _ => carry_out(act.clone(), desk, &mut reach, shift),
    }
}

/// The button with this letter. Those of all units are `sg-control`'s, unless the letter means something else on this card too.
fn press(letter: char, panes: &Panes, desk: &mut Desk, reach: &mut Reach, shift: bool, now: f32) {
    let Some(card) = panes.pane(Board::Card).and_then(|p| p.card()) else { return };
    let mut buf = [0; 4];
    let key: &str = letter.encode_utf8(&mut buf);
    let Some(button) = card.places.iter().flatten().find(|b| b.key == key) else { return };
    if button.off {
        reach.ring.write(Ring::Refused);
        // A person who hears only a buzz learns nothing.
        if let Some(why) = button.act.as_ref().and_then(|a| why_not(&reach.game, a)) {
            desk.log.refused = Some((why, now));
            desk.stale = true;
        }
        return;
    }
    let Some(act) = button.act.clone() else { return };
    let plain =
        matches!(act, Do::Take(Tool::Move | Tool::Attack | Tool::Patrol) | Do::All(What::Stop | What::Order { order: Order::Hold, .. }));
    if plain
        && [keys::ATTACK, keys::MOVE, keys::PATROL, keys::STOP, keys::HOLD].contains(&letter)
        && !taken(&reach.game, &reach.chosen, letter)
    {
        return;
    }
    desk.stale = true;
    carry_out(act, desk, reach, shift);
}
/// Why a button that is off can't be used now.
fn why_not(game: &Game, act: &Do) -> Option<Refusal> {
    match act {
        Do::Take(Tool::Build(kind)) | Do::Kind(_, What::Make { kind, .. }) => {
            sg_base::may_make(&game.sim, &game.rules, game.me, *kind).err()
        }
        Do::Take(Tool::Cast(_)) | Do::Kind(_, What::Order { order: Order::Cast(..), .. }) => Some(Refusal::Energy),
        Do::All(What::Fuse(_)) => Some(Refusal::Needs),
        _ => None,
    }
}
/// The same question as in `sg-control`: then it leaves the letter to us.
fn taken(game: &Game, chosen: &Chosen, letter: char) -> bool {
    let Some(lead) = chosen.lead else { return false };
    let Some(k) = game.rules.kinds.get(usize::from(lead.0)) else { return false };
    let casts = k.abilities.iter().any(|a| game.rules.ability(*a).is_some_and(|r| r.hotkey == letter));
    casts || game.rules.made_by(lead).any(|m| game.rules.kind(m).hotkey == letter)
}

/// The camera goes to the place on the map.
fn scroll(dot: IVec2, reach: &mut Reach) {
    let at = place(chart::there(&reach.game, dot));
    reach.look.write(LookAt(at));
}
/// An order for a place on the map: units go, buildings send their new ones there.
fn send(at: Pos, tool: Tool, queue: bool, reach: &mut Reach) {
    let game = &mut *reach.game;
    let units = own(game, &reach.chosen);
    let (movers, houses): (Vec<UnitId>, Vec<UnitId>) =
        units.into_iter().partition(|id| game.sim.units.get(*id).is_some_and(|u| walks(game, u)));
    if !movers.is_empty() && tool != Tool::Rally {
        let from = movers.first().and_then(|id| game.sim.units.get(*id)).map_or(at, |u| u.at);
        let order = match tool {
            Tool::Attack => Order::AttackMove(at),
            Tool::Patrol => Order::Patrol(from, at),
            _ => Order::Move(at),
        };
        game.command(movers, What::Order { order, queue });
    } else if !houses.is_empty() {
        game.command(houses, What::Rally(Target::Place(at)));
    } else {
        return;
    }
    reach.mark.write(Marked { at, hostile: tool == Tool::Attack });
    reach.ring.write(Ring::Click);
}

fn carry_out(act: Do, desk: &mut Desk, reach: &mut Reach, shift: bool) {
    let mut ring = Ring::Click;
    let game = &mut *reach.game;
    match act {
        Do::Take(tool) => *reach.tool = tool,
        Do::All(what) => {
            let units = own(game, &reach.chosen);
            game.command(units, more(what, shift));
        }
        Do::Kind(kind, what) => {
            let mut units = own(game, &reach.chosen);
            units.retain(|id| game.sim.units.get(*id).is_some_and(|u| u.kind == kind));
            game.command(units, more(what, shift));
        }
        Do::Page(open) => {
            desk.page = open;
            *reach.tool = Tool::Select;
            ring = if open { Ring::Open } else { Ring::Close };
        }
        Do::Pick(units) => choose(units, &mut reach.chosen, game),
        Do::Drop(less) => {
            let units = reach.chosen.units.iter().copied().filter(|id| !less.contains(id)).collect();
            choose(units, &mut reach.chosen, game);
        }
        Do::Find(id) => {
            reach.look.write_batch(game.sim.units.get(id).map(|u| LookAt(place(u.at))));
        }
        Do::Next(places) => {
            desk.last = desk.last.wrapping_add(1);
            let next = places.get(desk.last % places.len().max(1));
            reach.look.write_batch(next.map(|p| LookAt(place(*p))));
        }
        Do::Idle => {
            let idle = find::idle(game);
            let at = idle.iter().position(|id| reach.chosen.units == [*id]).map_or(0, |i| i + 1);
            if let Some(id) = idle.get(at).or(idle.first()).copied() {
                reach.look.write_batch(game.sim.units.get(id).map(|u| LookAt(place(u.at))));
                choose(vec![id], &mut reach.chosen, game);
            }
        }
        Do::Look(nr) => {
            if let Some(item) = desk.log.items.iter_mut().find(|i| i.nr == nr) {
                item.read = true;
                // Whoever it is about may have walked on since.
                let now = item.who.and_then(|id| game.sim.units.get(id)).filter(|u| u.here()).map(|u| u.at);
                reach.look.write_batch(now.or(item.at).map(|p| LookAt(place(p))));
            }
        }
        Do::Forget(nr) => {
            ring = Ring::Close;
            desk.log.items.retain(|i| i.nr != nr);
        }
        Do::Hush => {
            ring = Ring::Close;
            desk.talk.hush();
        }
        // Need the place of the mouse; done above.
        Do::Map | Do::MapOrder => return,
    }
    reach.ring.write(ring);
}
/// With shift: one in every building instead of one in all, and orders after those they have.
fn more(what: What, shift: bool) -> What {
    match what {
        What::Make { kind, .. } if shift => What::Make { kind, one: false },
        What::Order { order, .. } => What::Order { order, queue: shift },
        other => other,
    }
}
fn choose(units: Vec<UnitId>, chosen: &mut Chosen, game: &Game) {
    let kind = |id: &UnitId| game.sim.units.get(*id).map(|u| u.kind);
    if !units.iter().any(|id| chosen.lead.is_some() && kind(id) == chosen.lead) {
        chosen.lead = units.iter().find_map(kind);
    }
    chosen.units = units;
}
