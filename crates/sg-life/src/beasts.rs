//! The animals: a list that is thought about only where the camera looks, and models for those who have ever been seen.

use crate::{
    files::Files,
    lay::{self, Haunt, hash, smooth},
    marks::known,
    puppet::{Bones, Puppet, enter},
    ways::{Beast, Now, Sort, flock},
};
use bevy::prelude::*;
use sg_view::{Eye, Game, Glow, Mode, Options, TILE, height, middle, pos_at};

/// How many homes, how many in each, and tiles between two homes. With the rays and moths that makes 54 animals.
const FLEAS: (usize, usize, i32) = (6, 2, 12);
const SNAILS: (usize, usize, i32) = (10, 1, 9);
const WADERS: (usize, usize, i32) = (5, 2, 10);
const FLOCKS: (usize, usize) = (2, 5);
const MOTHS: usize = 12;
/// Moths at one lamp.
const CLOUD: usize = 3;
/// New models in one frame.
const DOORWAY: usize = 2;

#[derive(Resource, Default)]
pub struct Life {
    round: Option<u32>,
    list: Vec<Beast>,
    clock: f32,
    wait: f32,
    /// What shines on the screen.
    lamps: Vec<Entity>,
}

fn settle(game: &Game) -> Vec<Beast> {
    let map = game.map();
    let mut all = Vec::new();
    let mut add = |sort: Sort, haunt: Haunt, (most, each, apart): (usize, usize, i32)| {
        for t in lay::homes(map, haunt, most, apart) {
            for i in 0..each as i32 {
                let seed = (hash(t.x.into(), i, t.y.into()) * 1e6) as i32;
                let off = Vec3::new(hash(seed, 1, 0) - 0.5, 0.0, hash(seed, 2, 0) - 0.5) * TILE * 0.8;
                let home = middle(t) + off;
                all.push(Beast::new(sort, seed, home.with_y(height(map, pos_at(home))), map[t].level));
            }
        }
    };
    add(Sort::Flea, Haunt::Foot, FLEAS);
    add(Sort::Snail, Haunt::Shore, SNAILS);
    add(Sort::Wader, Haunt::Pool, WADERS);
    for i in 0..FLOCKS.0 * FLOCKS.1 {
        all.push(Beast::new(Sort::Ray, i as i32, Vec3::ZERO, 0));
    }
    for i in 0..MOTHS {
        all.push(Beast::new(Sort::Moth, i as i32, Vec3::ZERO, 0));
    }
    all
}

/// What the camera sees.
struct Lens {
    from: Vec3,
    back: Quat,
    wide: Vec2,
    /// How much longer a slanted edge makes a radius.
    slant: Vec2,
}
impl Lens {
    fn new(eye: &Transform, projection: &Projection) -> Lens {
        let (fov, aspect) = match projection {
            Projection::Perspective(p) => (p.fov, p.aspect_ratio),
            _ => (0.8, 1.8),
        };
        let up = (fov * 0.5).tan();
        let wide = Vec2::new(up * aspect.max(0.1), up);
        let slant = Vec2::new((wide.x * wide.x + 1.0).sqrt(), (wide.y * wide.y + 1.0).sqrt());
        Lens { from: eye.translation, back: eye.rotation.inverse(), wide, slant }
    }
    fn sees(&self, at: Vec3, r: f32) -> bool {
        let p = self.back * (at - self.from);
        let far = -p.z;
        far > -r && p.x.abs() < far * self.wide.x + r * self.slant.x && p.y.abs() < far * self.wide.y + r * self.slant.y
    }
}

pub fn roam(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    files: Res<Files>,
    mut life: ResMut<Life>,
    eye: Single<(&Transform, &Projection), With<Eye>>,
    lights: Query<(Entity, &Glow, &GlobalTransform)>,
    mut bodies: Query<(&mut Transform, &mut Visibility, &mut Puppet), Without<Eye>>,
    mut bones: Bones,
) {
    let life = &mut *life;
    if life.round != Some(game.round) {
        life.round = Some(game.round);
        for b in life.list.drain(..) {
            if let Some(e) = b.body {
                commands.entity(e).despawn();
            }
        }
        life.list = settle(&game);
        life.lamps.clear();
        life.wait = 0.0;
    }
    let real = time.delta_secs().min(0.1);
    let dt = real
        * match *mode {
            Mode::Title | Mode::Over => 1.0,
            Mode::Paused => 0.0,
            Mode::Play => game.speed as f32 / 100.0,
        };
    life.clock += dt;
    let lens = Lens::new(eye.0, eye.1);
    let lamp = |e: Entity| lights.get(e).ok().filter(|l| l.1.power > 0.3).map(|l| l.2.translation()).filter(|at| lens.sees(*at, 2.0));
    life.wait -= real;
    if life.wait <= 0.0 {
        life.wait = 0.5;
        life.lamps.clear();
        life.lamps.extend(lights.iter().map(|l| l.0).filter(|e| lamp(*e).is_some()));
        // The same lamps in the same order as last time, so that nobody changes over for nothing.
        life.lamps.sort_unstable();
    }

    let mut doorway = DOORWAY;
    let (mut ray, mut moth) = (0, 0);
    for (nr, b) in life.list.iter_mut().enumerate() {
        // ---- Is it on the screen? The ones that fly over the whole map are where the clock says.
        let mut wanted = options.quality > 0 || nr.is_multiple_of(2);
        match b.sort {
            Sort::Ray => {
                flock(b, game.map(), life.clock, ray % FLOCKS.1, ray / FLOCKS.1);
                ray += 1;
            }
            Sort::Moth => {
                if b.lamp.is_none_or(|e| lamp(e).is_none()) && b.seen <= 0.0 {
                    b.lamp = life.lamps.get(moth / CLOUD).copied();
                }
                match b.lamp.and_then(lamp) {
                    Some(at) => b.circle(at, life.clock),
                    None => wanted = false,
                }
                moth += 1;
            }
            _ => {}
        }
        let in_view = lens.sees(b.at, 2.5) || (b.away() && lens.sees(b.home, 2.5));
        if !in_view {
            if b.shown
                && let Some(e) = b.body
                && let Ok((_, mut visible, mut puppet)) = bodies.get_mut(e)
            {
                *visible = Visibility::Hidden;
                puppet.sleep(&mut bones);
            }
            (b.shown, b.seen) = (false, 0.0);
            b.missed(&game);
            continue;
        }

        // ---- What it does
        let now = Now { game: &game, dt, clock: life.clock };
        b.live(&now);

        // ---- How much of it is seen: it grows and shrinks at the edge of the fog, and what flies is not in the way of the camera
        let (x, z) = ((b.at.x / TILE).floor() as i32, (b.at.z / TILE).floor() as i32);
        let clear = known(&game, *mode, x, z) == 2 && (b.flies() || !lay::cell(game.map(), x, z).blocked);
        b.seen = (b.seen + if wanted && clear { real * 3.0 } else { -real * 4.0 }).clamp(0.0, 1.0);
        let near = if b.flies() { smooth(7.0, 12.0, b.at.distance(lens.from)) } else { 1.0 };
        let size = b.size * smooth(0.0, 1.0, b.seen) * near;

        // ---- Its model
        let Some(file) = files.get(b.sort as usize) else { continue };
        let Some(e) = b.body else {
            if size > 0.0 && doorway > 0 {
                doorway -= 1;
                b.body = Some(enter(&mut commands, file, b.stands(0.01), b.sort == Sort::Moth));
            }
            continue;
        };
        let Ok((mut at, mut visible, mut puppet)) = bodies.get_mut(e) else { continue };
        let shown = size > 0.01 && puppet.pose(&mut bones, file, b.act, b.moment(file.seconds[b.act as usize]));
        if shown {
            *at = b.stands(size);
        } else if b.shown {
            puppet.sleep(&mut bones);
        }
        if shown != b.shown {
            b.shown = shown;
            *visible = if shown { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
}
