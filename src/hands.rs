//! A scripted person's hands, for automatic runs. Mouse and keys go in where Bevy puts the real ones, so everything after that is what
//! a player meets. `--hands "click mine; right salt; wait 5; box 200 150 900 600; key A; click tile 40 52; wait 3; shot attack"`
//!
//! Steps are divided by `;` and done one after the other, 0.4 s apart. A step may begin with a second of game time since the start
//! (`12.5 key S`) or with `+3`, so long after the step before.
//! - `wait 5`
//! - `at <place>` moves the mouse; `click <place>`, `double <place>`, `right <place>`: the same and presses. Without a place: where it is.
//! - `box <x> <y> <x> <y>` draws a box from dot to dot, `box tiles <x> <y> <x> <y>` over tiles; `down`, `up` hold and let go of the button
//! - `key A`, `key ctrl+1`, `key shift+tab` pressed and let go; `hold shift`, `free shift`. Names: letters, digits,
//!   `up` and so on for the arrows, or as in Bevy's KeyCode
//! - `wheel -3`; `go <place>` moves the camera there, as a click on the minimap does
//! - `shot <name>` takes a picture; `tell` notes in smoke.json what the player has and has chosen
//!
//! A place is `640 360` (dots), `tile 40 52`, `unit <key>` and `building <key>` (mine), `enemy` or `enemy <key>` (in sight), `mine` (a
//! soldier), `worker`, `base`, `salt`, `vent` (both the nearest to my base), `wreck`. Of several it is the one nearest to
//! the middle of the picture.
//!
//! Owner: lane `play`.

use crate::play::{foot, on_ground, tall};
use bevy::{
    input::{
        ButtonState, InputSystems,
        keyboard::{Key, KeyboardInput, NativeKey},
        mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel},
        touch::TouchPhase,
    },
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use sg_contract::{Good, Tile, Unit, UnitId};
use sg_view::{Chosen, Eye, Game, LookAt, Mode, Mouse, Screen, Tool, middle, place};
use std::{collections::BTreeMap, collections::VecDeque, path::PathBuf};

#[derive(Clone, Debug, PartialEq)]
enum Deed {
    Key(KeyCode, ButtonState),
    Button(MouseButton, ButtonState),
    Point(Goal),
    Go(Goal),
    Wheel(f32),
    Shot(String),
    Tell,
}
#[derive(Clone, Debug, PartialEq)]
enum Goal {
    /// Where the mouse is.
    Here,
    Dot(Vec2),
    Tile(Tile),
    /// Not yet looked for: the words.
    Named(Vec<String>),
    /// Found, and followed.
    Unit(UnitId),
    Spot(Vec3),
}

#[derive(Resource)]
pub struct Hands {
    steps: VecDeque<(f32, Deed)>,
    clock: f32,
    out: PathBuf,
    /// Where the mouse stays: a place in the world moves over the picture when the camera does.
    on: Option<Goal>,
    pub shots: Vec<String>,
    pub notes: Vec<String>,
    /// The game has been loaded: from now on the seconds count.
    pub go: bool,
}

/// Between two steps without a time; between the parts of a step.
const PAUSE: f32 = 0.4;
const BEAT: f32 = 0.12;

impl Hands {
    pub fn new(script: &str, out: PathBuf) -> Self {
        let mut hands = Self { steps: VecDeque::new(), clock: 0.0, out, on: None, shots: Vec::new(), notes: Vec::new(), go: false };
        let mut steps: Vec<(f32, Deed)> = Vec::new();
        // When the step before began, and when the next one may.
        let (mut before, mut next) = (0.0, PAUSE);
        for step in script.split([';', '\n']).map(str::trim).filter(|s| !s.is_empty()) {
            match read(step, before, next) {
                Some((at, end, deeds)) => {
                    (before, next) = (at, end);
                    steps.extend(deeds);
                }
                None => {
                    eprintln!("--hands: don't understand {step:?}");
                    hands.notes.push(format!("don't understand {step:?}"));
                }
            }
        }
        steps.sort_by(|a, b| a.0.total_cmp(&b.0));
        hands.steps = steps.into();
        hands
    }
    /// Seconds until the next step, so that long frames may be used till then.
    pub fn next(&self) -> Option<f32> {
        self.steps.front().map(|s| s.0 - self.clock)
    }
}

/// When it begins, when the next one may begin, and what is done.
fn read(step: &str, before: f32, next: f32) -> Option<(f32, f32, Vec<(f32, Deed)>)> {
    use ButtonState::{Pressed, Released};
    use MouseButton::{Left, Right};
    let mut words: Vec<&str> = step.split_whitespace().collect();
    let first = *words.first()?;
    let at = if let Some(more) = first.strip_prefix('+') {
        words.remove(0);
        before + more.parse::<f32>().ok()?
    } else if let Ok(at) = first.parse::<f32>() {
        words.remove(0);
        at
    } else {
        next
    };
    let (verb, rest) = words.split_first()?;
    let number = |i: usize| rest.get(i).and_then(|w| w.parse::<f32>().ok());
    // Points in one frame, presses in a later one.
    let press = |button: MouseButton, times: i32| -> Option<Vec<(f32, Deed)>> {
        let mut deeds = vec![(at, Deed::Point(where_to(rest)?))];
        for i in 0..times {
            let t = at + BEAT * (1 + 2 * i) as f32;
            deeds.extend([(t, Deed::Button(button, Pressed)), (t + BEAT, Deed::Button(button, Released))]);
        }
        Some(deeds)
    };
    let deeds = match *verb {
        "wait" => return Some((at, at + number(0)?, Vec::new())),
        "at" => vec![(at, Deed::Point(where_to(rest)?))],
        "go" => vec![(at, Deed::Go(where_to(rest)?))],
        "click" => press(Left, 1)?,
        "double" => press(Left, 2)?,
        "right" => press(Right, 1)?,
        "down" => vec![(at, Deed::Button(Left, Pressed))],
        "up" => vec![(at, Deed::Button(Left, Released))],
        "box" => {
            let tiles = rest.first() == Some(&"tiles");
            let corner = |i: usize| {
                let i = i + usize::from(tiles);
                let (x, y) = (number(i)?, number(i + 1)?);
                Some(if tiles { Goal::Tile(Tile::new(x as u8, y as u8)) } else { Goal::Dot(Vec2::new(x, y)) })
            };
            vec![
                (at, Deed::Point(corner(0)?)),
                (at + BEAT, Deed::Button(Left, Pressed)),
                (at + 2.0 * BEAT, Deed::Point(corner(2)?)),
                (at + 4.0 * BEAT, Deed::Button(Left, Released)),
            ]
        }
        "key" => {
            let keys = rest.first()?.split('+').map(code).collect::<Option<Vec<KeyCode>>>()?;
            let down = keys.iter().enumerate().map(|(i, k)| (at + 0.01 * i as f32, Deed::Key(*k, Pressed)));
            let up = keys.iter().rev().enumerate().map(|(i, k)| (at + BEAT + 0.01 * i as f32, Deed::Key(*k, Released)));
            down.chain(up).collect()
        }
        "hold" => vec![(at, Deed::Key(code(rest.first()?)?, Pressed))],
        "free" => vec![(at, Deed::Key(code(rest.first()?)?, Released))],
        "wheel" => vec![(at, Deed::Wheel(number(0)?))],
        "shot" => vec![(at, Deed::Shot(rest.first()?.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect()))],
        "tell" => vec![(at, Deed::Tell)],
        _ => return None,
    };
    let end = deeds.last().map_or(at, |d| d.0);
    Some((at, end + PAUSE, deeds))
}
fn where_to(words: &[&str]) -> Option<Goal> {
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok());
    Some(match words.first().copied() {
        None => Goal::Here,
        Some("tile") => Goal::Tile(Tile::new(number(1)? as u8, number(2)? as u8)),
        Some("unit" | "building") if words.len() > 1 => Goal::Named(words.iter().map(|w| (*w).to_owned()).collect()),
        Some("enemy" | "mine" | "worker" | "base" | "salt" | "vent" | "wreck") => {
            Goal::Named(words.iter().map(|w| (*w).to_owned()).collect())
        }
        Some(_) => Goal::Dot(Vec2::new(number(0)?, number(1)?)),
    })
}

fn code(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    const OTHERS: [KeyCode; 38] = [
        F1,
        F2,
        F3,
        F4,
        F5,
        F6,
        F7,
        F8,
        F9,
        F10,
        F11,
        F12,
        Escape,
        Space,
        Tab,
        Enter,
        Backspace,
        Delete,
        Home,
        End,
        PageUp,
        PageDown,
        ArrowUp,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        ShiftLeft,
        ShiftRight,
        ControlLeft,
        ControlRight,
        AltLeft,
        Minus,
        Equal,
        Comma,
        Period,
        NumpadAdd,
        NumpadSubtract,
        Pause,
    ];
    const LETTERS: [KeyCode; 36] = [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV,
        KeyW, KeyX, KeyY, KeyZ, Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ];
    let name: String = match name.to_ascii_lowercase().as_str() {
        "shift" => "ShiftLeft".into(),
        "ctrl" => "ControlLeft".into(),
        "alt" => "AltLeft".into(),
        "esc" => "Escape".into(),
        "up" | "down" | "left" | "right" => format!("Arrow{name}"),
        other => other.to_owned(),
    };
    LETTERS
        .into_iter()
        .find(|k| letter(*k).is_some_and(|l| l.eq_ignore_ascii_case(&name)))
        .or_else(|| LETTERS.into_iter().chain(OTHERS).find(|k| format!("{k:?}").eq_ignore_ascii_case(&name)))
}
/// "Q" or "7".
fn letter(key: KeyCode) -> Option<String> {
    let name = format!("{key:?}");
    name.strip_prefix("Key").or_else(|| name.strip_prefix("Digit")).map(str::to_owned)
}
/// What the key means on a keyboard with English letters.
fn sign(key: KeyCode, shift: bool) -> Key {
    if let Some(letter) = letter(key) {
        return Key::Character(if shift { letter.into() } else { letter.to_lowercase().into() });
    }
    match key {
        KeyCode::Escape => Key::Escape,
        KeyCode::Enter => Key::Enter,
        KeyCode::Space => Key::Space,
        KeyCode::Tab => Key::Tab,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Delete => Key::Delete,
        KeyCode::ArrowUp => Key::ArrowUp,
        KeyCode::ArrowDown => Key::ArrowDown,
        KeyCode::ArrowLeft => Key::ArrowLeft,
        KeyCode::ArrowRight => Key::ArrowRight,
        KeyCode::ShiftLeft | KeyCode::ShiftRight => Key::Shift,
        KeyCode::ControlLeft | KeyCode::ControlRight => Key::Control,
        KeyCode::AltLeft => Key::Alt,
        KeyCode::Minus | KeyCode::NumpadSubtract => Key::Character("-".into()),
        KeyCode::Equal | KeyCode::NumpadAdd => Key::Character("+".into()),
        KeyCode::Comma => Key::Character(",".into()),
        KeyCode::Period => Key::Character(".".into()),
        _ => Key::Unidentified(NativeKey::Unidentified),
    }
}

pub struct HandsPlugin;

impl Plugin for HandsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, work.before(InputSystems).run_if(resource_exists::<Hands>));
        app.add_systems(PostUpdate, point.run_if(resource_exists::<Hands>));
    }
}

fn work(
    mut hands: ResMut<Hands>,
    time: Res<Time>,
    screen: Res<Screen>,
    held: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut keys: MessageWriter<KeyboardInput>,
    mut buttons: MessageWriter<MouseButtonInput>,
    mut wheel: MessageWriter<MouseWheel>,
    game: Res<Game>,
    seen: (Res<Chosen>, Res<Tool>, Res<Mode>, Res<Mouse>),
    eye: Query<&Transform, With<Eye>>,
    mut look: MessageWriter<LookAt>,
) {
    // Nobody looks at it: there is no window in these runs.
    let window = Entity::PLACEHOLDER;
    let hands = &mut *hands;
    if !hands.go {
        return;
    }
    hands.clock += time.delta_secs();
    // The mouse arrives in one frame and presses in a later one, and lets go in a third, as with a person.
    let (mut moved, mut pressed) = (false, false);
    while hands.steps.front().is_some_and(|s| s.0 <= hands.clock) {
        let wait = match hands.steps.front() {
            Some((_, Deed::Button(_, state))) => moved || pressed && *state == ButtonState::Released,
            Some((_, Deed::Key(_, ButtonState::Released) | Deed::Point(_))) => pressed,
            _ => false,
        };
        if wait {
            break;
        }
        let Some((_, deed)) = hands.steps.pop_front() else { break };
        match deed {
            Deed::Key(key_code, state) => {
                pressed |= state == ButtonState::Pressed;
                let shift = held.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
                let logical_key = sign(key_code, shift);
                let text = match &logical_key {
                    Key::Character(c) if state == ButtonState::Pressed => Some(c.clone()),
                    _ => None,
                };
                keys.write(KeyboardInput { key_code, logical_key, state, text, repeat: false, window });
            }
            Deed::Button(button, state) => {
                pressed |= state == ButtonState::Pressed;
                buttons.write(MouseButtonInput { button, state, window });
            }
            Deed::Wheel(y) => {
                wheel.write(MouseWheel { unit: MouseScrollUnit::Line, x: 0.0, y, window, phase: TouchPhase::Moved });
            }
            Deed::Shot(name) => {
                if let Some(image) = &screen.image {
                    commands.spawn(Screenshot::image(image.clone())).observe(save_to_disk(hands.out.join(format!("{name}.png"))));
                    hands.shots.push(name);
                }
            }
            Deed::Tell => {
                let (chosen, tool, mode, mouse) = &seen;
                hands.notes.push(told(&game, chosen, **tool, **mode, mouse.0));
            }
            Deed::Go(on) => {
                let on = found(on, &game, eye.single().ok(), hands);
                look.write_batch(on.and_then(|on| spot(&on, &game)).map(LookAt));
            }
            Deed::Point(Goal::Here) => {}
            Deed::Point(on) => {
                if let Some(on) = found(on, &game, eye.single().ok(), hands) {
                    (hands.on, moved) = (Some(on), true);
                }
            }
        }
    }
}

/// After the camera has moved, for the next frame.
fn point(
    mut hands: ResMut<Hands>,
    game: Res<Game>,
    screen: Res<Screen>,
    mut mouse: ResMut<Mouse>,
    eye: Query<(&Transform, &Projection), With<Eye>>,
) {
    let Some(on) = hands.on.clone() else { return };
    if let Goal::Dot(dot) = on {
        mouse.0 = Some(dot);
        return;
    }
    let Ok((at, Projection::Perspective(lens))) = eye.single() else { return };
    let size = screen.size.as_vec2();
    let dot = spot(&on, &game).and_then(|spot| {
        let local = at.compute_affine().inverse().transform_point3(spot);
        if local.z > -0.1 {
            return None;
        }
        let up = 1.0 / (lens.fov * 0.5).tan();
        let flat = Vec2::new(local.x * up / (size.x / size.y), local.y * up) / -local.z;
        Some(Vec2::new((flat.x + 1.0) * 0.5 * size.x, (1.0 - flat.y) * 0.5 * size.y))
    });
    match dot {
        // At the very edge the camera would begin to move.
        Some(dot) if dot.cmpge(Vec2::splat(3.0)).all() && dot.cmple(size - 4.0).all() => mouse.0 = Some(dot),
        _ => {
            // A person can't point at that either.
            let note = format!("{:.1} s: {on:?} is not in the picture", hands.clock);
            hands.notes.push(note);
            hands.on = None;
        }
    }
}

/// Looks for what the words mean, now: afterwards the mouse stays on that one.
fn found(on: Goal, game: &Game, eye: Option<&Transform>, hands: &mut Hands) -> Option<Goal> {
    let Goal::Named(words) = on else {
        return if on == Goal::Here { hands.on.clone() } else { Some(on) };
    };
    let sim = &game.sim;
    let main = sim.units.iter().map(|(_, u)| u).filter(|u| u.player == game.me && u.here() && game.rules.kind(u.kind).main);
    let home = main.map(|u| place(u.at)).next();
    let (word, key) = (words[0].as_str(), words.get(1).map(String::as_str));
    let fits = |u: &Unit| {
        let k = game.rules.kind(u.kind);
        let mine = u.player == game.me;
        match word {
            "worker" => mine && k.worker,
            "mine" => mine && !k.worker && k.size.is_none(),
            "base" => mine && k.main,
            "enemy" => sim.enemies(game.me, u.player) && game.shows(u) && key.is_none_or(|key| k.key == key),
            _ => mine && key == Some(k.key),
        }
    };
    let ahead = |p: Vec3| match eye {
        Some(eye) => 1.0 - (p - eye.translation).normalize_or_zero().dot(*eye.forward()),
        None => 0.0,
    };
    let near = |p: Vec3| home.map_or_else(|| ahead(p), |home| home.distance(p));
    let nearest = |all: &mut dyn Iterator<Item = Vec3>| all.min_by(|a, b| near(*a).total_cmp(&near(*b))).map(Goal::Spot);
    let of = |good: Good| {
        nearest(&mut sim.fields.iter().filter(|(_, f)| f.good == good && f.left > 0 && f.used_by.is_none()).map(|(_, f)| place(f.middle())))
    };
    let on = match word {
        "salt" => of(Good::Salt),
        "vent" => of(Good::Glow),
        "wreck" => nearest(&mut sim.wrecks.iter().map(|(_, w)| place(w.at))),
        _ => {
            let all = sim.units.iter().filter(|(_, u)| u.here() && fits(u));
            all.min_by(|a, b| ahead(foot(game, a.1)).total_cmp(&ahead(foot(game, b.1)))).map(|(id, _)| Goal::Unit(id))
        }
    };
    if on.is_none() {
        hands.notes.push(format!("{:.1} s: there is no {}", hands.clock, words.join(" ")));
    }
    on
}

/// The place in the world; `None` for a dot of the picture and for whoever has fallen.
fn spot(on: &Goal, game: &Game) -> Option<Vec3> {
    let map = &game.sim.map;
    Some(match on {
        Goal::Tile(t) => on_ground(map, middle(*t)),
        Goal::Spot(p) => on_ground(map, *p) + Vec3::Y * 0.3,
        Goal::Unit(id) => {
            let u = game.sim.units.get(*id).filter(|u| u.here())?;
            foot(game, u) + Vec3::Y * tall(game, u) * 0.4
        }
        Goal::Here | Goal::Dot(_) | Goal::Named(_) => return None,
    })
}

fn told(game: &Game, chosen: &Chosen, tool: Tool, mode: Mode, mouse: Option<Vec2>) -> String {
    let sim = &game.sim;
    let mut kinds: BTreeMap<&str, u32> = BTreeMap::new();
    for u in chosen.units.iter().filter_map(|id| sim.units.get(*id)) {
        *kinds.entry(game.rules.kind(u.kind).key).or_default() += 1;
    }
    let first = chosen.units.first().and_then(|id| sim.units.get(*id)).map(|u| (u.at.tile(), u.orders.clone(), u.base.queue.clone()));
    let goods = sim.players.get(usize::from(game.me.0)).map(|p| (p.salt, p.glow, p.room_used, p.room));
    format!(
        "tick {}, {mode:?}, salt glow room {goods:?}, tool {tool:?}, mouse {mouse:?}, chosen {kinds:?}, first {first:?}, last order {:?}",
        sim.tick,
        game.played.last().map(|c| &c.what)
    )
}
