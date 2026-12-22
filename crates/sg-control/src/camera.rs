//! Moves the camera over the map.

use crate::{Input, Live, beam::Lens, mouse::Hand};
use bevy::{input::mouse::MouseScrollUnit, prelude::*, window::PrimaryWindow};
use sg_contract::PlayerId;
use sg_view::{Eye, Game, LookAt, Mode, Options, Pointer, Rig, Screen, TILE, height, place, pos_at};

/// Metres from the focus.
const CLOSEST: f32 = 15.0;
const FARTHEST: f32 = 50.0;
const USUAL: f32 = 34.0;
/// Dots at the rim of the window that push the camera.
const RIM: f32 = 4.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Spot {
    focus: Vec3,
    yaw: f32,
    pitch: f32,
    far: f32,
}
impl Spot {
    fn of(rig: &Rig) -> Spot {
        Spot { focus: rig.focus, yaw: rig.yaw, pitch: rig.pitch, far: rig.far }
    }
    fn stands(&self) -> Transform {
        let back = Quat::from_rotation_y(self.yaw) * Vec3::new(0.0, self.pitch.sin(), self.pitch.cos());
        Transform::from_translation(self.focus + back * self.far).looking_at(self.focus, Vec3::Y)
    }
}

#[derive(Resource, Default)]
pub(crate) struct View {
    /// Where the camera shall be; the rig follows softly.
    want: Spot,
    /// What this file left in the rig: anything else was put there by another, and is where it shall be from now on.
    wrote: Spot,
    glide: Vec2,
    at_edge: f32,
    mouse: Option<Vec2>,
}
impl View {
    pub fn go(&mut self, to: Vec3) {
        (self.want.focus.x, self.want.focus.z) = (to.x, to.z);
        self.glide = Vec2::ZERO;
    }
}

/// Steeper from far away, like a map; flatter when near, like a stage.
fn tilt(far: f32) -> f32 {
    0.78 + 0.24 * ((far - CLOSEST) / (FARTHEST - CLOSEST)).clamp(0.0, 1.0)
}
/// Nobody needs to look at more than a strip of nothing beside the map; below, the panels cover a good part of the picture.
fn inside(game: &Game, p: Vec3, far: f32) -> Vec3 {
    let (w, h) = (f32::from(game.map().wide) * TILE, f32::from(game.map().high) * TILE);
    let one = |v: f32, whole: f32, low: f32, high: f32| {
        let (low, high) = (low.min(whole * 0.5), (whole - high).max(whole * 0.5));
        v.clamp(low, high)
    };
    Vec3::new(one(p.x, w, far * 0.42, far * 0.42), p.y, one(p.z, h, far * 0.3, far * 0.08))
}
/// My main building, else where most of mine are, else where anybody is.
fn first_look(game: &Game) -> Spot {
    let of = |who: Option<PlayerId>| {
        let all = || game.sim.units.iter().filter(move |(_, u)| u.here() && who.is_none_or(|p| u.player == p)).map(|r| r.1);
        if let Some(main) = all().find(|u| who.is_some() && game.rules.kind(u.kind).main) {
            return Some(place(main.at));
        }
        let (sum, count) = all().fold((Vec3::ZERO, 0.0), |(s, n), u| (s + place(u.at), n + 1.0));
        (count > 0.0).then(|| sum / count)
    };
    let mine = if game.all_seeing { None } else { of(Some(game.me)) };
    let middle = Vec3::new(f32::from(game.map().wide), 0.0, f32::from(game.map().high)) * TILE * 0.5;
    let focus = mine.or_else(|| of(None)).unwrap_or(middle);
    let far = if mine.is_some() { USUAL } else { 42.0 };
    // Straight at it: further south, the vent behind the base would lie under the clock of the sea.
    Spot { focus: inside(game, focus, far), yaw: 0.0, pitch: tilt(far), far }
}

pub(crate) fn camera(
    time: Res<Time>,
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    screen: Res<Screen>,
    live: Res<Live>,
    input: Input,
    pointer: Res<Pointer>,
    hand: Res<Hand>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut looks: MessageReader<LookAt>,
    mut rig: ResMut<Rig>,
    mut view: ResMut<View>,
    mut lens: ResMut<Lens>,
    mut eye: Query<(&mut Transform, &Projection), With<Eye>>,
) {
    let dt = time.delta_secs().min(0.1);
    let Ok((mut at, projection)) = eye.single_mut() else { return };
    if *mode == Mode::Title {
        // The start screen may do with it what it likes.
        looks.clear();
        return;
    }
    let view = &mut *view;
    if live.new {
        view.want = first_look(&game);
        view.glide = Vec2::ZERO;
        let far = view.want.far * 1.4;
        (rig.focus, rig.yaw, rig.pitch, rig.far, rig.shake) = (view.want.focus, 0.0, 1.05, far, 0.0);
        looks.clear();
    } else if Spot::of(&rig) != view.wrote {
        view.want = Spot::of(&rig);
    }
    for l in looks.read() {
        view.go(l.0);
    }
    if live.on {
        let focused = window.is_some_and(|w| w.focused);
        steer(view, &rig, &input, &pointer, &screen, options.edge_scroll && focused && !screen.automatic, hand.boxing(), dt);
    }
    view.want.focus = inside(&game, view.want.focus, view.want.far);
    view.want.focus.y = height(game.map(), pos_at(view.want.focus)).max(0.0);

    // Quick for the way, slow for hills: else the picture nods on every ramp.
    let (k, slow) = (1.0 - (-14.0 * dt).exp(), 1.0 - (-3.0 * dt).exp());
    let to = view.want.focus;
    let was = rig.focus;
    rig.focus = Vec3::new(was.x + (to.x - was.x) * k, was.y + (to.y - was.y) * slow, was.z + (to.z - was.z) * k);
    rig.yaw += (view.want.yaw - rig.yaw) * k;
    rig.pitch += (view.want.pitch - rig.pitch) * k;
    rig.far += (view.want.far - rig.far) * k;
    view.wrote = Spot::of(&rig);

    let mut stands = view.wrote.stands();
    if rig.shake > 0.0 {
        if !options.calm {
            let (t, by) = (time.elapsed_secs(), rig.shake.min(1.5) * 0.35);
            let off = Vec3::new((t * 47.0).sin() + (t * 71.0).sin() * 0.5, (t * 53.0).sin() + (t * 83.0).cos() * 0.5, 0.0) * by;
            stands.translation += stands.rotation * off;
        }
        let left = rig.shake.min(1.5) * (-5.0 * dt).exp();
        rig.shake = if left < 0.005 { 0.0 } else { left };
    }
    *at = stands;
    let fov = if let Projection::Perspective(p) = projection { p.fov } else { 0.75 };
    *lens = Lens { eye: stands.translation, turn: stands.rotation, fov, size: screen.size.as_vec2() };
}

fn steer(view: &mut View, rig: &Rig, input: &Input, pointer: &Pointer, screen: &Screen, edges: bool, boxing: bool, dt: f32) {
    use KeyCode::*;
    let mouse = input.mouse.0;
    let size = screen.size.as_vec2();
    let dragging = input.buttons.pressed(MouseButton::Middle);
    let axis = |more: KeyCode, less: KeyCode| f32::from(input.keys.pressed(more)) - f32::from(input.keys.pressed(less));
    let mut go = Vec2::new(axis(ArrowRight, ArrowLeft), axis(ArrowUp, ArrowDown));
    let mut edge = Vec2::ZERO;
    if edges
        && !dragging
        && let Some(p) = mouse
    {
        let side = |v: f32, whole: f32| f32::from(v >= whole - RIM) - f32::from(v < RIM);
        edge = Vec2::new(side(p.x, size.x), -side(p.y, size.y));
    }
    // Not for a mouse that only passes on its way out of the window.
    view.at_edge = if edge == Vec2::ZERO { 0.0 } else { view.at_edge + dt };
    if go == Vec2::ZERO && view.at_edge > 0.08 {
        go = edge;
    }
    let speed = 8.0 + rig.far * 0.9;
    view.glide = view.glide.lerp(go.normalize_or_zero() * speed, 1.0 - (-16.0 * dt).exp());
    let turn = Quat::from_rotation_y(rig.yaw);
    view.want.focus += turn * Vec3::new(view.glide.x, 0.0, -view.glide.y) * dt;

    if dragging
        && !boxing
        && !pointer.on_panel
        && let (Some(now), Some(last)) = (mouse, view.mouse)
    {
        // The ground sticks to the mouse.
        let by = now - last;
        let metres = 2.0 * rig.far * 0.394 / size.y.max(1.0);
        view.want.focus += turn * Vec3::new(-by.x, 0.0, -by.y / rig.pitch.sin().max(0.4)) * metres;
    }
    view.mouse = mouse;

    let lines = match input.scroll.unit {
        MouseScrollUnit::Line => input.scroll.delta.y,
        MouseScrollUnit::Pixel => input.scroll.delta.y / 60.0,
    };
    // Keys zoom to the middle, for the mouse may be anywhere.
    let keyed = axis(PageUp, PageDown) * 9.0 * dt;
    let wheel = if pointer.on_panel { 0.0 } else { lines };
    if wheel == 0.0 && keyed == 0.0 {
        return;
    }
    let was = view.want.far;
    let far = (was * 0.88_f32.powf((wheel + keyed).clamp(-6.0, 6.0))).clamp(CLOSEST, FARTHEST);
    view.want.pitch = (view.want.pitch + tilt(far) - tilt(was)).clamp(0.6, 1.3);
    view.want.far = far;
    // What is under the mouse stays there.
    if wheel != 0.0
        && let Some(g) = pointer.ground
    {
        let f = view.want.focus;
        let share = far / was;
        (view.want.focus.x, view.want.focus.z) = (g.x + (f.x - g.x) * share, g.z + (f.z - g.z) * share);
    }
}
