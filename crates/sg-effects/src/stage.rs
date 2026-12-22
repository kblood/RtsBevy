//! What the effects need to know of the running game: who stands where, where the ground is, and what the player can see.

use crate::{
    flows::Flow,
    guides::{Beacon, Tap},
    looks::*,
    pool::*,
    shots::Flight,
};
use bevy::{ecs::system::SystemParam, platform::collections::HashMap, prelude::*};
use sg_contract::{Ground, KindId, Pos, ShotId, ShotKind, Unit, UnitId};
use sg_view::{AIR, BASIN, Bodies, Game, Rig, facing, height, metres, place, pos_at, spot};

/// Everything that is shown now and what waits to be shown.
#[derive(Resource, Default)]
pub struct Effects {
    pub pool: Pool,
    pub looks: Looks,
    pub later: Vec<(f32, Cue)>,
    pub flows: Vec<Flow>,
    pub flights: HashMap<ShotId, Flight>,
    pub taps: Vec<Tap>,
    /// Where the chapter wants somebody.
    pub beacons: Vec<Beacon>,
    /// Drawn for this [`Game::round`].
    pub round: Option<u32>,
}
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    /// The next of several barrels, for the eye only.
    Barrel { unit: UnitId, act: Act, shot: ShotKind, to: Vec3 },
    /// Something bursts in a falling house or a wreck.
    Boom { at: Vec3, size: f32, kind: KindId },
}

/// Finds bones by name, where the last frame left them.
#[derive(SystemParam)]
pub struct Bones<'w, 's> {
    bodies: Res<'w, Bodies>,
    children: Query<'w, 's, &'static Children>,
    names: Query<'w, 's, &'static Name>,
    places: Query<'w, 's, &'static GlobalTransform>,
    found: Local<'s, HashMap<(Entity, u32), Entity>>,
}
impl Bones<'_, '_> {
    pub fn find(&mut self, who: UnitId, bone: &str) -> Option<Vec3> {
        let body = *self.bodies.0.get(&who)?;
        let key = (body, bone.bytes().fold(0x811C_9DC5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)));
        if let Some(at) = self.found.get(&key).and_then(|e| self.places.get(*e).ok()) {
            return Some(at.translation());
        }
        let e = self.children.iter_descendants(body).find(|e| self.names.get(*e).is_ok_and(|n| n.as_str() == bone))?;
        if self.found.len() > 4000 {
            self.found.clear();
        }
        self.found.insert(key, e);
        Some(self.places.get(e).ok()?.translation())
    }
}

/// One frame's view of the game.
#[derive(Clone, Copy)]
pub struct Stage<'a> {
    pub game: &'a Game,
    pub focus: Vec3,
    pub far: f32,
}
impl<'a> Stage<'a> {
    pub fn new(game: &'a Game, rig: &Rig) -> Stage<'a> {
        Stage { game, focus: rig.focus, far: rig.far * 1.5 + 16.0 }
    }
    /// Near enough to be on the screen.
    pub fn near(&self, at: Vec3) -> bool {
        let (x, z) = (at.x - self.focus.x, at.z - self.focus.z);
        x * x + z * z < self.far * self.far
    }
    /// Near enough, and seen by the player at this moment.
    pub fn shows(&self, at: Vec3) -> bool {
        self.near(at) && self.game.inside(at).is_some_and(|t| self.game.known(t) == 2)
    }
    /// The same for something large: its middle or one of its sides.
    pub fn shows_round(&self, at: Vec3, r: f32) -> bool {
        self.shows(at) || [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].iter().any(|d| self.shows(at + *d * r * 0.8))
    }
    /// The unit, if it is to be drawn and on the screen.
    pub fn seen(&self, id: UnitId) -> Option<(&'a Unit, Vec3)> {
        let u = self.game.sim.units.get(id).filter(|u| self.game.shows(u))?;
        let at = self.feet(u);
        self.near(at).then_some((u, at))
    }
    pub fn feet(&self, u: &Unit) -> Vec3 {
        spot(self.game.map(), &self.game.rules, u, self.game.part)
    }
    /// The sheet of the sea against the level beside it, in metres; `sg-terrain` draws the same.
    fn sea(&self) -> f32 {
        let t = (self.game.sim.tide.level as f32 / 1000.0).clamp(0.0, 1.0);
        -0.77 + 0.53 * t * t * (3.0 - 2.0 * t)
    }
    /// Is there open water now? Its height.
    pub fn water(&self, at: Vec3) -> Option<f32> {
        let cell = self.game.map().get(self.game.inside(at)?)?;
        let base = f32::from(cell.level) * sg_view::STEP;
        match cell.ground {
            Ground::Deep => Some(base + self.sea()),
            Ground::Basin if self.sea() > -BASIN => Some(base + self.sea()),
            _ => None,
        }
    }
    pub fn is_damp(&self, at: Vec3) -> bool {
        self.game.inside(at).and_then(|t| self.game.map().get(t)).is_some_and(|c| c.wet || c.ground == Ground::Basin)
    }
    /// Ground or water, whichever is higher.
    pub fn ground(&self, at: Vec3) -> f32 {
        let ground = height(self.game.map(), pos_at(at));
        self.water(at).map_or(ground, |w| w.max(ground))
    }
    /// On the ground there.
    pub fn floor(&self, p: Pos) -> Vec3 {
        let at = place(p);
        at.with_y(self.ground(at))
    }
    /// Where a shot at this place hits: in the air or a little over the ground.
    pub fn goal(&self, p: Pos, high: bool) -> Vec3 {
        self.floor(p) + Vec3::Y * if high { AIR + 0.6 } else { 0.5 }
    }
    /// The middle of the body of a unit.
    pub fn chest(&self, looks: &Looks, u: &Unit) -> Vec3 {
        let tall = looks.of_unit(u).map_or(1.4, |l| if l.building { l.tall * 0.4 } else { l.tall * 0.55 });
        self.feet(u) + Vec3::Y * tall
    }
    /// The part of a line of light that lies in what the player sees, from the end backwards.
    pub fn clip(&self, from: Vec3, to: Vec3) -> Option<(Vec3, Vec3)> {
        const STEPS: u32 = 14;
        let mut seen = None;
        for i in 0..=STEPS {
            let at = to.lerp(from, i as f32 / STEPS as f32);
            if self.shows(at) {
                seen = Some(match seen {
                    None => (at, at),
                    Some((_, end)) => (at, end),
                });
            } else if seen.is_some() {
                break;
            }
        }
        seen.filter(|(a, b)| a.distance_squared(*b) > 0.01)
    }
    /// Where its shot leaves now. Somebody in a transport shoots out of a hatch.
    pub fn muzzle(&self, looks: &Looks, bones: &mut Bones, id: UnitId, act: Act, to: Option<Vec3>) -> Option<Vec3> {
        let mut id = id;
        let mut u = self.game.sim.units.get(id)?;
        if let Some(car) = u.inside {
            id = car;
            u = self.game.sim.units.get(car)?;
        }
        let feet = self.feet(u);
        let l = looks.of_unit(u)?;
        let Some(m) = l.muzzle(act) else { return Some(feet + Vec3::Y * l.tall * 0.6) };
        // A model that sleeps or is not there yet leaves its bones somewhere else.
        let reach = l.tall * 2.0 + l.wide + 3.0;
        if let Some(at) = m.bone.as_ref().and_then(|b| bones.find(id, b)).filter(|b| b.distance_squared(feet) < reach * reach) {
            return Some(at);
        }
        let look = if l.building { u.aim } else { u.face };
        let turn = match to.map(|to| to - feet).filter(|w| w.x * w.x + w.z * w.z > 0.04) {
            Some(way) => Quat::from_rotation_y(way.x.atan2(way.z)),
            None => facing(look),
        };
        Some(feet + turn * m.from)
    }
    /// Which of the attacks in its sheet it is at.
    pub fn act(&self, id: UnitId) -> Act {
        use sg_contract::Clip;
        match self.game.sim.units.get(id).map(|u| (u.clip, u.set)) {
            Some((Clip::AttackB, _)) => Act::B,
            Some((Clip::SetAttack, _) | (_, true)) => Act::Set,
            _ => Act::A,
        }
    }
}

/// Angle round y of a way over the ground, as [`ahead`] reads it.
pub fn turn_of(way: Vec3) -> f32 {
    if way.x * way.x + way.z * way.z < 1e-6 { 0.0 } else { way.x.atan2(way.z) }
}
pub fn wide(parts: i32) -> f32 {
    metres(parts)
}
