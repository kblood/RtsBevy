//! The keyboard, except what moves the camera.

use crate::{
    Input, Live,
    beam::Lens,
    camera::View,
    choose::{self, all_of, is_army, is_worker},
    mouse::Hand,
    sense,
};
use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};
use sg_contract::{Event, Order, UnitId, What};
use sg_rules::keys as letters;
use sg_view::{CardKey, Chosen, Game, Mode, Ring, SaveGame, Tool, place};

const DIGITS: [KeyCode; 10] = [
    KeyCode::Digit0,
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];
const SPEEDS: [(KeyCode, u32); 4] = [(KeyCode::F5, 50), (KeyCode::F6, 100), (KeyCode::F7, 200), (KeyCode::F8, 300)];
/// Seconds in which the same digit again looks at the group.
const TWICE: f32 = 0.4;

/// What the keys remember.
#[derive(Default)]
pub(crate) struct Memory {
    /// Places of the last alarms, the newest last, and how many steps one has gone back.
    alarms: Vec<Vec3>,
    back: usize,
    /// The speed before the halt.
    resume: u32,
    /// The last digit and when.
    digit: Option<(usize, f32)>,
    worker: Option<UnitId>,
    main: Option<UnitId>,
}

pub(crate) fn keys(
    time: Res<Time>,
    input: Input,
    live: Res<Live>,
    lens: Res<Lens>,
    mut typed: MessageReader<KeyboardInput>,
    mut game: ResMut<Game>,
    mut mode: ResMut<Mode>,
    mut tool: ResMut<Tool>,
    mut chosen: ResMut<Chosen>,
    mut view: ResMut<View>,
    mut hand: ResMut<Hand>,
    mut card: MessageWriter<CardKey>,
    mut ring: MessageWriter<Ring>,
    mut save: MessageWriter<SaveGame>,
    mut memory: Local<Memory>,
) {
    let memory = &mut *memory;
    if live.new {
        *memory = Memory::default();
    }
    remember(&game, memory);
    if !live.on {
        typed.clear();
        return;
    }
    let hit = |k: KeyCode| input.keys.just_pressed(k);
    let (shift, ctrl, alt) = (input.shift(), input.ctrl(), input.alt());

    // By the letter on the key, not its place: they are elsewhere on other keyboards.
    for k in typed.read().filter(|k| k.state == ButtonState::Pressed && !k.repeat) {
        let Key::Character(c) = &k.logical_key else { continue };
        let Some(letter) = c.chars().next().filter(|c| c.is_alphabetic()).and_then(|c| c.to_uppercase().next()) else { continue };
        if ctrl {
            if letter == 'S' {
                save.write(SaveGame(0));
            }
        } else if !alt {
            card.write(CardKey(letter));
            plain(&mut game, &chosen, &mut tool, letter, shift);
        }
    }

    for (key, speed) in SPEEDS {
        if hit(key) {
            game.speed = speed;
            ring.write(Ring::Click);
        }
    }
    if hit(KeyCode::Pause) || hit(KeyCode::F9) {
        game.speed = if game.speed == 0 { memory.resume.max(50) } else { 0 };
        ring.write(Ring::Click);
    }

    if let Some(nr) = DIGITS.iter().position(|k| hit(*k)) {
        group(&game, &mut chosen, &mut view, memory, nr, (shift, ctrl), time.elapsed_secs());
    }
    if hit(KeyCode::Tab) && !alt && choose::next_kind(&game, &mut chosen, shift) {
        ring.write(Ring::Click);
    }
    if hit(KeyCode::Space) || hit(KeyCode::Home) {
        look_back(&game, &mut view, memory);
    }

    let mut wanted: Option<Vec<UnitId>> = None;
    if hit(KeyCode::F1) {
        let idle = all_of(&game, |u| u.here() && is_worker(&game, u) && u.orders.is_empty() && !u.harvest.working);
        if ctrl || shift {
            wanted = Some(idle);
        } else {
            memory.worker = next(&idle, memory.worker);
            if let Some(u) = memory.worker.and_then(|id| game.sim.units.get(id)) {
                view.go(place(u.at));
            }
            wanted = Some(memory.worker.into_iter().collect());
        }
    }
    if hit(KeyCode::F2) {
        wanted = Some(all_of(&game, |u| is_army(&game, u)));
    }
    if hit(KeyCode::F3) {
        wanted = Some(all_of(&game, |u| is_army(&game, u) && u.here() && choose::on_screen(&game, &lens, u)));
    }
    if hit(KeyCode::F4) && !alt {
        memory.main = next(&all_of(&game, |u| game.rules.kind(u.kind).main), memory.main);
        if let Some(u) = memory.main.and_then(|id| game.sim.units.get(id)) {
            view.go(place(u.at));
        }
        wanted = Some(memory.main.into_iter().collect());
    }
    match wanted {
        Some(units) if units.is_empty() || !choose::may_order(&game) => {
            ring.write(Ring::Refused);
        }
        Some(units) => {
            choose::set(&game, &mut chosen, units);
            tool.set_if_neq(Tool::Select);
        }
        None => {}
    }

    if hit(KeyCode::Escape) {
        if hand.let_go() {
            // The box is gone; that was all.
        } else if *tool != Tool::Select {
            *tool = Tool::Select;
            ring.write(Ring::Close);
        } else {
            *mode = Mode::Paused;
            ring.write(Ring::Open);
        }
    } else if hit(KeyCode::F10) {
        *mode = Mode::Paused;
        ring.write(Ring::Open);
    }
}

fn remember(game: &Game, memory: &mut Memory) {
    for e in &game.events {
        if let Event::Alarm { player, at, .. } = e
            && *player == game.me
        {
            let at = place(*at);
            memory.alarms.retain(|p| p.distance(at) > 16.0);
            memory.alarms.push(at);
            if memory.alarms.len() > 8 {
                memory.alarms.remove(0);
            }
            memory.back = 0;
        }
    }
    if game.speed > 0 {
        memory.resume = game.speed;
    }
}
/// To the last alarm, again to the one before it; home when nothing has happened yet.
fn look_back(game: &Game, view: &mut View, memory: &mut Memory) {
    let nr = memory.alarms.len().checked_sub(1 + memory.back);
    if let Some(at) = nr.and_then(|n| memory.alarms.get(n)).copied() {
        view.go(at);
        memory.back = (memory.back + 1) % memory.alarms.len();
    } else if let Some((_, u)) = game.sim.units.iter().find(|(_, u)| u.player == game.me && game.rules.kind(u.kind).main) {
        view.go(place(u.at));
    }
}
/// The one behind `last`, round and round.
fn next(all: &[UnitId], last: Option<UnitId>) -> Option<UnitId> {
    all.iter().find(|id| last.is_none_or(|l| **id > l)).or(all.first()).copied()
}

fn group(game: &Game, chosen: &mut Chosen, view: &mut View, memory: &mut Memory, nr: usize, (shift, ctrl): (bool, bool), now: f32) {
    if ctrl {
        // An empty hand empties the group: so one gets rid of it.
        chosen.groups[nr] = choose::own(game, chosen);
        return;
    }
    if shift {
        for id in choose::own(game, chosen) {
            if !chosen.groups[nr].contains(&id) {
                chosen.groups[nr].push(id);
            }
        }
        return;
    }
    let there: Vec<UnitId> =
        chosen.groups[nr].iter().copied().filter(|id| game.sim.units.get(*id).is_some_and(|u| choose::mine(game, u))).collect();
    if there.is_empty() {
        return;
    }
    let twice = memory.digit.is_some_and(|(d, t)| d == nr && now - t < TWICE);
    memory.digit = Some((nr, now));
    if twice && let Some(at) = sense::heart(game, &there) {
        view.go(at);
    }
    choose::set(game, chosen, there);
}

/// The orders that every unit has. The card of the HUD knows these letters, too, and says the same; so they work whatever it shows.
/// Where a worker builds something by this letter, the card alone decides.
fn plain(game: &mut Game, chosen: &Chosen, tool: &mut Tool, letter: char, queue: bool) {
    let units: Vec<UnitId> = choose::own(game, chosen)
        .into_iter()
        .filter(|id| game.sim.units.get(*id).is_some_and(|u| choose::walks(game, u) || !game.rules.kind(u.kind).weapons.is_empty()))
        .collect();
    let taken = chosen.lead.is_some_and(|lead| {
        let k = game.rules.kind(lead);
        let casts = k.abilities.iter().any(|a| game.rules.ability(*a).is_some_and(|r| r.hotkey == letter));
        casts || game.rules.made_by(lead).any(|m| game.rules.kind(m).hotkey == letter)
    });
    if units.is_empty() || taken {
        return;
    }
    let new = match letter {
        letters::ATTACK => Tool::Attack,
        letters::MOVE => Tool::Move,
        letters::PATROL => Tool::Patrol,
        letters::STOP => {
            game.command(units, What::Stop);
            Tool::Select
        }
        letters::HOLD => {
            game.command(units, What::Order { order: Order::Hold, queue });
            Tool::Select
        }
        _ => return,
    };
    *tool = new;
}
