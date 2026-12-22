//! Landmarks: large, still, on rock and outside of the map.

use crate::{
    files::{BEASTS, Files, LANDMARKS},
    lay,
    puppet::{Puppet, enter},
};
use bevy::prelude::*;
use sg_view::{Game, Glow, Mode, TILE};

struct Mark {
    kind: usize,
    at: Vec3,
    yaw: f32,
    body: Option<Entity>,
    lamp: Option<Entity>,
    /// 0 never seen, 1 known, 2 seen now; as it is shown at the moment.
    worn: Option<u8>,
}
#[derive(Resource, Default)]
pub struct Marks {
    round: Option<u32>,
    list: Vec<Mark>,
    wait: f32,
}

/// Those with a light: which one, where it is in the model, its colour.
const LAMPS: [(usize, Vec3, Color); 2] =
    [(1, Vec3::new(1.3, 2.2, 2.5), Color::srgb(1.0, 0.82, 0.48)), (2, Vec3::new(0.2, 1.0, 1.6), Color::srgb(1.0, 0.54, 0.16))];
/// By kind. The ribs are long, and nothing may reach out over ground where one walks: five metres from the middle.
const SIZES: [f32; LANDMARKS] = [0.85, 1.0, 1.0, 1.0, 1.0];
/// Seconds between two looks at the fog.
const PAUSE: f32 = 0.2;

/// 0 never seen, 1 seen once, 2 seen now, as the ground shows it: on the title everything lies open. Beyond the edge the last tiles go on.
pub fn known(game: &Game, mode: Mode, x: i32, z: i32) -> u8 {
    let map = game.map();
    let (x, z) = (x.clamp(0, (i32::from(map.wide) - 1).max(0)), z.clamp(0, (i32::from(map.high) - 1).max(0)));
    if mode == Mode::Title { 2 } else { map.at(x, z).map_or(0, |t| game.known(t)) }
}

pub fn stand(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    mode: Res<Mode>,
    files: Res<Files>,
    mut marks: ResMut<Marks>,
    mut bodies: Query<(&Puppet, &mut Visibility)>,
    mut painted: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let marks = &mut *marks;
    if marks.round != Some(game.round) {
        (marks.round, marks.wait) = (Some(game.round), 0.0);
        for m in marks.list.drain(..) {
            if let Some(e) = m.body {
                commands.entity(e).despawn();
            }
        }
        let first = lay::print(game.map()).unsigned_abs() as usize;
        let mark = |(i, p): (usize, lay::Place)| Mark {
            kind: (first % LANDMARKS + i) % LANDMARKS,
            at: p.at,
            yaw: p.yaw,
            body: None,
            lamp: None,
            worn: None,
        };
        marks.list.extend(lay::landmarks(game.map()).into_iter().enumerate().map(mark));
    }
    marks.wait -= time.delta_secs();
    if marks.wait > 0.0 {
        return;
    }
    marks.wait = PAUSE;
    for m in &mut marks.list {
        let (x, z) = ((m.at.x / TILE).floor() as i32, (m.at.z / TILE).floor() as i32);
        let look = (-1..=1).flat_map(|b| (-1..=1).map(move |a| (a, b))).map(|(a, b)| known(&game, *mode, x + a, z + b)).max().unwrap_or(0);
        if m.worn == Some(look) {
            continue;
        }
        let Some(e) = m.body else {
            if look > 0
                && let Some(file) = files.get(BEASTS + m.kind)
            {
                let at = Transform { translation: m.at, rotation: Quat::from_rotation_y(m.yaw), scale: Vec3::splat(SIZES[m.kind]) };
                let e = enter(&mut commands, file, at, false);
                if let Some((_, at, _)) = LAMPS.iter().find(|l| l.0 == m.kind) {
                    m.lamp = Some(commands.spawn((Transform::from_translation(*at), Visibility::default(), ChildOf(e))).id());
                }
                m.body = Some(e);
            }
            continue;
        };
        let Ok((puppet, mut visible)) = bodies.get_mut(e) else { continue };
        if !puppet.built() {
            continue;
        }
        m.worn = Some(look);
        *visible = if look == 0 { Visibility::Hidden } else { Visibility::Inherited };
        for (piece, own) in &puppet.pieces {
            if let Ok(mut paint) = painted.get_mut(*piece) {
                paint.0 = if look == 2 { own.clone() } else { files.dim.clone() };
            }
        }
        if let (Some(lamp), Some((_, _, colour))) = (m.lamp, LAMPS.iter().find(|l| l.0 == m.kind)) {
            if look == 2 {
                commands.entity(lamp).insert(Glow { colour: *colour, reach: 5.5, power: 0.7, flicker: 0.5 });
            } else {
                commands.entity(lamp).remove::<Glow>();
            }
        }
    }
}
