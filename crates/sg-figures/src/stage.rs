//! Who has a model at the moment: only what the camera sees, and a little round it. Models that are free wait in a pool for the next one of
//! their kind, for building one costs more than all else here.

use crate::{
    actor::{Actor, enter},
    coats::Coats,
    models::{Model, Models},
};
use bevy::{platform::collections::HashMap, prelude::*};
use sg_view::{
    Bodies, Body, Chosen, Eye, Game,
    c::{Event, KindId, ONE, PlayerId, Pos, UnitId, WreckId},
    height, place, spot,
};

/// Most new models in one frame, and most that wait.
const DOORWAY: usize = 16;
const WAITING: usize = 180;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    Unit(UnitId),
    Wreck(WreckId),
    /// A building of somebody else, as it was when last seen.
    Memory(UnitId),
    /// Has just fallen.
    Fallen(UnitId),
    /// What the player is about to build.
    Plan,
}

/// Beside [`Actor`]: how it is shown.
#[derive(Component)]
pub struct Figure {
    /// `None`: waits in the pool.
    pub who: Option<Who>,
    pub player: PlayerId,
    /// At its feet, in the air for flyers.
    pub at: Vec3,
    /// Height of the ground under it.
    pub ground: f32,
    pub yaw: f32,
    /// Of the model, for this one; `tall` and `wide` (half) in metres are of a size of 1.
    pub size: f32,
    pub tall: f32,
    pub wide: f32,
    /// Half the width one sees, for a size of 1; and how far it stands from its place, x and z.
    pub room: f32,
    pub aside: Vec2,
    pub flies: bool,
    pub building: bool,
    /// The stand-in is one metre high and must be stretched.
    pub plain: bool,
    pub shown: bool,
    pub lit: bool,
    pub fresh: bool,
    pub pace: f32,
    pub lean: Vec2,
    pub hop: f32,
    /// Swells and shrinks: moulting, melting.
    pub swell: f32,
    /// Seconds nobody has seen it.
    pub away: f32,
    /// Seconds since it fell.
    pub fallen: f32,
    /// Back into the pool.
    pub over: bool,
}
impl Figure {
    fn new(who: Who, kind: &sg_view::c::Kind, player: PlayerId, model: &Model, plain: bool) -> Figure {
        Figure {
            who: Some(who),
            player,
            at: Vec3::ZERO,
            ground: 0.0,
            yaw: 0.0,
            size: model.scale,
            tall: model.tall,
            wide: model.wide,
            room: model.room,
            aside: Vec2::ZERO,
            flies: kind.flies,
            building: kind.size.is_some(),
            plain,
            shown: false,
            lit: false,
            fresh: true,
            pace: 0.0,
            lean: Vec2::ZERO,
            hop: 0.0,
            swell: 1.0,
            away: 0.0,
            fallen: 0.0,
            over: false,
        }
    }
}

#[derive(Resource, Default)]
pub struct Stage {
    by: HashMap<Who, Entity>,
    /// By kind.
    free: HashMap<KindId, Vec<Entity>>,
    waiting: usize,
    round: Option<u32>,
}

/// What the camera sees.
pub struct Lens {
    from: Vec3,
    back: Quat,
    wide: Vec2,
    /// How much longer a slanted edge makes a radius.
    slant: Vec2,
}
impl Lens {
    pub fn new(eye: &Transform, projection: &Projection) -> Lens {
        let (fov, aspect) = match projection {
            Projection::Perspective(p) => (p.fov, p.aspect_ratio),
            _ => (0.8, 1.8),
        };
        let up = (fov * 0.5).tan();
        let wide = Vec2::new(up * aspect.max(0.1), up);
        let slant = Vec2::new((wide.x * wide.x + 1.0).sqrt(), (wide.y * wide.y + 1.0).sqrt());
        Lens { from: eye.translation, back: eye.rotation.inverse(), wide, slant }
    }
    /// A ball of radius `r`, at least partly.
    pub fn sees(&self, at: Vec3, r: f32) -> bool {
        let p = self.back * (at - self.from);
        let far = -p.z;
        far > -r && p.x.abs() < far * self.wide.x + r * self.slant.x && p.y.abs() < far * self.wide.y + r * self.slant.y
    }
}

/// Where somebody shall appear.
pub struct Entry {
    who: Who,
    kind: KindId,
    player: PlayerId,
    seed: u32,
    at: Vec3,
}

pub fn census(
    mut commands: Commands,
    game: Res<Game>,
    models: Res<Models>,
    coats: Res<Coats>,
    chosen: Res<Chosen>,
    eye: Single<(&Transform, &Projection), With<Eye>>,
    mut stage: ResMut<Stage>,
    mut bodies: ResMut<Bodies>,
    mut figures: Query<(&mut Actor, &mut Figure, &mut Visibility), Without<Eye>>,
    mut leaving: Local<Vec<(Who, Entity)>>,
    mut coming: Local<Vec<Entry>>,
) {
    let stage = &mut *stage;
    let sim = &game.sim;
    let lens = Lens::new(eye.0, eye.1);

    // ---- Who goes
    leaving.clear();
    let anew = stage.round != Some(game.round);
    stage.round = Some(game.round);
    for (who, e) in &stage.by {
        let stays = !anew
            && figures.get(*e).is_ok_and(|(actor, f, _)| {
                !f.over
                    && match who {
                        Who::Unit(id) => sim.units.get(*id).is_some_and(|u| u.kind == actor.kind),
                        Who::Wreck(id) => sim.wrecks.get(*id).is_some(),
                        Who::Memory(id) => remembered(&game, *id),
                        Who::Fallen(_) => true,
                        Who::Plan => chosen.ghost.is_some_and(|g| g.0 == actor.kind),
                    }
            });
        if !stays {
            leaving.push((*who, *e));
        }
    }
    for (who, e) in leaving.drain(..) {
        stage.by.remove(&who);
        if let Who::Unit(id) = who {
            bodies.0.remove(&id);
            commands.entity(e).remove::<Body>();
        }
        let Ok((mut actor, mut figure, mut visible)) = figures.get_mut(e) else { continue };
        // Those who fell before our eyes stay for a while: as a wreck, or for the last clip.
        let left = match who {
            Who::Unit(id) if !anew && figure.shown => falls(&game, id, actor.kind),
            Who::Wreck(_) if !anew && figure.shown => restarted(&game, figure.at, actor.kind),
            _ => None,
        };
        if let Some(now) = left.filter(|w| !stage.by.contains_key(w)) {
            (figure.who, figure.fallen, figure.away) = (Some(now), 0.0, 0.0);
            stage.by.insert(now, e);
            if let Who::Unit(id) = now {
                bodies.0.insert(id, e);
                commands.entity(e).insert(Body(id));
            }
            continue;
        }
        (figure.who, figure.shown, figure.lit, figure.over) = (None, false, false, false);
        actor.awake = false;
        *visible = Visibility::Hidden;
        if stage.waiting < WAITING {
            stage.waiting += 1;
            stage.free.entry(actor.kind).or_default().push(e);
        } else {
            commands.entity(e).despawn();
        }
    }

    // ---- Who comes
    coming.clear();
    for (id, u) in sim.units.iter() {
        let who = Who::Unit(id);
        if !stage.by.contains_key(&who) && game.shows(u) && sees(&lens, &models, u.kind, spot(&sim.map, &game.rules, u, game.part)) {
            coming.push(Entry { who, kind: u.kind, player: u.player, seed: id.0, at: place(u.at) });
        }
    }
    for (id, w) in sim.wrecks.iter() {
        let who = Who::Wreck(id);
        if !stage.by.contains_key(&who) && game.known(w.at.tile()) == 2 && sees(&lens, &models, w.kind, ground(&game, w.at)) {
            coming.push(Entry { who, kind: w.kind, player: w.player, seed: id.0, at: place(w.at) });
        }
    }
    let memories = sim.known.get(usize::from(game.me.0)).map_or(&[][..], |k| &k.remembered[..]);
    for r in memories.iter().filter(|_| !game.all_seeing) {
        let who = Who::Memory(r.unit);
        if !stage.by.contains_key(&who) && remembered(&game, r.unit) && sees(&lens, &models, r.kind, ground(&game, r.at)) {
            coming.push(Entry { who, kind: r.kind, player: r.player, seed: r.unit.0, at: place(r.at) });
        }
    }
    if let Some((kind, tile, _)) = chosen.ghost
        && !stage.by.contains_key(&Who::Plan)
    {
        coming.push(Entry { who: Who::Plan, kind, player: game.me, seed: 0, at: place(tile.middle()) });
    }
    let mut left = DOORWAY;
    for one in coming.drain(..) {
        let (Some(model), Some(kind)) = (models.get(one.kind), game.rules.kinds.get(usize::from(one.kind.0))) else { continue };
        let plain = matches!(model.file, crate::models::File::Missing);
        let figure = Figure::new(one.who, kind, one.player, model, plain);
        let e = match stage.free.get_mut(&one.kind).and_then(Vec::pop) {
            Some(e) => {
                stage.waiting = stage.waiting.saturating_sub(1);
                let Ok((mut actor, mut old, _)) = figures.get_mut(e) else { continue };
                actor.anew(one.seed);
                *old = figure;
                e
            }
            None if left > 0 => {
                let at = Transform::from_translation(one.at);
                let Some(e) = enter(&mut commands, &models, &coats, one.kind, one.player.0, one.seed, at) else { continue };
                left -= 1;
                commands.entity(e).insert(figure);
                e
            }
            None => continue,
        };
        stage.by.insert(one.who, e);
        if let Who::Unit(id) = one.who {
            bodies.0.insert(id, e);
            commands.entity(e).insert(Body(id));
        }
    }
}

fn sees(lens: &Lens, models: &Models, kind: KindId, at: Vec3) -> bool {
    models.get(kind).is_some_and(|m| lens.sees(at + Vec3::Y * m.tall * 0.5, m.wide.max(m.tall * 0.6) + 2.5))
}
fn ground(game: &Game, at: Pos) -> Vec3 {
    place(at) + Vec3::Y * height(&game.sim.map, at)
}
/// In the list, and not to be seen itself.
fn remembered(game: &Game, id: UnitId) -> bool {
    let list = game.sim.known.get(usize::from(game.me.0)).map_or(&[][..], |k| &k.remembered[..]);
    !game.all_seeing && list.iter().any(|r| r.unit == id) && !game.sim.units.get(id).is_some_and(|u| game.shows(u))
}
/// What becomes of the model of one who is gone.
fn falls(game: &Game, id: UnitId, was: KindId) -> Option<Who> {
    let at = game.events.iter().find_map(|e| match e {
        Event::Fell { unit, kind, at, .. } if *unit == id && *kind == was => Some(*at),
        _ => None,
    })?;
    let near = |w: &sg_view::c::Wreck| w.kind == was && w.at.dist(at) < ONE && w.since + 3 > game.sim.tick;
    let wreck = game.sim.wrecks.iter().find(|(_, w)| near(w)).map(|(id, _)| Who::Wreck(id));
    Some(wreck.unwrap_or(Who::Fallen(id)))
}
/// Who has climbed out of a wreck: the same model gets up again.
fn restarted(game: &Game, at: Vec3, was: KindId) -> Option<Who> {
    let new = |u: &sg_view::c::Unit| u.kind == was && u.born + 4 > game.sim.tick && place(u.at).distance(at.with_y(0.0)) < 2.5;
    game.sim.units.iter().find(|(_, u)| new(u)).map(|(id, _)| Who::Unit(id))
}
