//! Camera, what is under the mouse, whom the player has chosen, and all orders by mouse and keyboard.
//!
//! Owner: lane `control`. Systems go into `Update`, in `Show::Control`.
//!
//! Mouse: left chooses (click, box, Shift adds or takes away, double or Ctrl for all of a kind on the screen), right orders what makes
//! sense there, Shift puts it behind the other orders; middle button drags the ground, the wheel zooms to the mouse, edges scroll.
//! Keys: arrows move, Page up and down zoom. Letters go to the command card ([`sg_view::CardKey`]); where the card has no such letter,
//! A attack, S stop, H hold, P patrol, M move. Ctrl + digit keeps a group, Shift + digit adds to it, the digit calls it, twice looks
//! there. Tab the next kind. Space and Home the last alarms, backwards. F1 next idle worker (Ctrl: all), F2 the army, F3 the army on
//! the screen, F4 next main building. F5 to F8 speeds, Pause or F9 halts. Ctrl + S quick save, F10 menu, F11 full screen.
//! Esc drops the box, then the tool, then opens the menu.

#![forbid(unsafe_code)]

mod beam;
mod boxes;
mod camera;
mod choose;
mod heirs;
mod keys;
mod marks;
mod mouse;
mod outlines;
mod point;
mod sense;
mod tools;

use bevy::{
    ecs::system::SystemParam,
    input::mouse::AccumulatedMouseScroll,
    prelude::*,
    window::{CursorIcon, PrimaryWindow, SystemCursorIcon, WindowMode},
};
use sg_view::{Chosen, Game, Mode, Mouse, Options, Pointer, Screen, Show, Tool};

pub struct ControlPlugin;
impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Live>()
            .init_resource::<camera::View>()
            .init_resource::<beam::Lens>()
            .init_resource::<point::Under>()
            .init_resource::<mouse::Hand>()
            .add_systems(Startup, (marks::prepare, boxes::prepare))
            .add_systems(
                Update,
                (
                    begin,
                    heirs::settle,
                    keys::keys,
                    camera::camera,
                    point::point,
                    mouse::mouse,
                    tools::ghost,
                    marks::marks,
                    boxes::boxes,
                    window,
                )
                    .chain()
                    .in_set(Show::Control),
            );
    }
}

/// Whether the player may act in this frame. False in the first frame after a menu, whose keys and clicks are not meant for the world.
#[derive(Resource, Default)]
pub(crate) struct Live {
    pub on: bool,
    /// The first frame of another game.
    pub new: bool,
    round: u32,
    last: Mode,
}

#[derive(SystemParam)]
pub(crate) struct Input<'w> {
    pub keys: Res<'w, ButtonInput<KeyCode>>,
    pub buttons: Res<'w, ButtonInput<MouseButton>>,
    pub scroll: Res<'w, AccumulatedMouseScroll>,
    pub mouse: Res<'w, Mouse>,
}
impl Input<'_> {
    pub fn shift(&self) -> bool {
        self.keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
    }
    pub fn ctrl(&self) -> bool {
        self.keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
    }
    pub fn alt(&self) -> bool {
        self.keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])
    }
}

fn begin(
    game: Res<Game>,
    mode: Res<Mode>,
    mut live: ResMut<Live>,
    mut tool: ResMut<Tool>,
    mut chosen: ResMut<Chosen>,
    mut pointer: ResMut<Pointer>,
    mut hand: ResMut<mouse::Hand>,
) {
    live.new = live.round != game.round;
    if live.new {
        live.round = game.round;
        *tool = Tool::Select;
        *chosen = Chosen::default();
        *pointer = Pointer { on_panel: pointer.on_panel, ..default() };
        *hand = mouse::Hand::default();
        // With the main building in the hand the card shows at once what one can do first.
        if choose::may_order(&game) {
            let main = choose::all_of(&game, |u| u.finished() && game.rules.kind(u.kind).main);
            choose::set(&game, &mut chosen, main.into_iter().take(1).collect());
        }
    }
    live.on = *mode == Mode::Play && live.last == Mode::Play && !live.new;
    live.last = *mode;
}

/// Full screen, and what the mouse looks like.
fn window(
    mut commands: Commands,
    screen: Res<Screen>,
    live: Res<Live>,
    pointer: Res<Pointer>,
    tool: Res<Tool>,
    keys: Res<ButtonInput<KeyCode>>,
    mut options: ResMut<Options>,
    window: Option<Single<(Entity, &mut Window), With<PrimaryWindow>>>,
    mut shown: Local<SystemCursorIcon>,
) {
    let Some(window) = window else { return };
    if screen.automatic {
        return;
    }
    let (entity, mut window) = window.into_inner();
    if keys.just_pressed(KeyCode::F11) {
        options.full_screen = !options.full_screen;
    }
    let full = window.mode != WindowMode::Windowed;
    if options.is_changed() && full != options.full_screen {
        window.mode = if options.full_screen { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    }
    let icon = match *tool {
        _ if !live.on || pointer.on_panel => SystemCursorIcon::Default,
        Tool::Select => SystemCursorIcon::Default,
        Tool::Build(_) => SystemCursorIcon::Cell,
        _ => SystemCursorIcon::Crosshair,
    };
    if *shown != icon {
        *shown = icon;
        commands.entity(entity).insert(CursorIcon::System(icon));
    }
}
