//! What each sort of animal does. Nothing here is written back to the game, and nobody shies from what the player can't see: an animal
//! that runs from nothing would give a hidden enemy away.

use crate::{
    files::Act,
    lay::{free, hash, smooth},
};
use bevy::prelude::*;
use sg_view::{
    Game, STEP, TILE,
    c::{Event, Ground, Map, ONE, Pos},
    height, place, pos_at,
};
use std::f32::consts::{PI, TAU};

/// In the order of the files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Flea,
    Snail,
    Ray,
    Moth,
    Wader,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Does {
    Rest,
    /// On its way; `true` in a hurry.
    Go(Vec2, bool),
    /// The snail in its kettle; `true`: coming out again.
    Hide(bool),
    /// The wader leaves the ground, flies, comes down from there.
    Start,
    Fly,
    Land(Vec3),
}

/// Metres a second as the clips are drawn, and in a hurry. Metres at which they shy.
const HOP: (f32, f32) = (1.6, 4.4);
const CRAWL: f32 = 0.18;
const STALK: f32 = 0.76;
const WINGS: f32 = 5.5;
const SHY_FLEA: f32 = 4.5;
const SHY_SNAIL: f32 = 2.6;
const SHY_WADER: f32 = 6.5;
const NOISE: f32 = 14.0;
/// How long the wader's start is, in seconds; and how high it flies.
const START: f32 = 0.7;
const HIGH: f32 = 6.5;
/// Level of the tide (0 to 1000) at which feet get wet.
const WET: i32 = 120;

pub struct Now<'a> {
    pub game: &'a Game,
    pub dt: f32,
    pub clock: f32,
}

pub struct Beast {
    pub sort: Sort,
    seed: i32,
    pub home: Vec3,
    level: u8,
    pub at: Vec3,
    yaw: f32,
    roll: f32,
    does: Does,
    /// Seconds until it thinks of something else; until it looks round again.
    wait: f32,
    look: f32,
    pub act: Act,
    /// Seconds in the clip.
    clock: f32,
    rolls: i32,
    pub size: f32,
    /// 0 to 1, for coming out of the fog.
    pub seen: f32,
    pub shown: bool,
    pub body: Option<Entity>,
    pub lamp: Option<Entity>,
}
impl Beast {
    pub fn new(sort: Sort, seed: i32, home: Vec3, level: u8) -> Beast {
        let luck = |n: i32| hash(seed, n, sort as i32);
        let size = match sort {
            Sort::Flea => 0.95,
            Sort::Ray => 1.15,
            _ => 1.0,
        };
        Beast {
            sort,
            seed,
            home,
            level,
            at: home,
            yaw: luck(11) * TAU,
            roll: 0.0,
            does: Does::Rest,
            wait: luck(12) * 4.0,
            look: luck(13) * 0.3,
            act: Act::Idle,
            clock: luck(14) * 3.0,
            rolls: 0,
            size: size * (0.85 + 0.3 * luck(15)),
            seen: 0.0,
            shown: false,
            body: None,
            lamp: None,
        }
    }
    pub fn flies(&self) -> bool {
        matches!(self.sort, Sort::Ray | Sort::Moth) || self.away()
    }
    /// Not on the ground at home.
    pub fn away(&self) -> bool {
        matches!(self.does, Does::Start | Does::Fly | Does::Land(_))
    }
    pub fn stands(&self, size: f32) -> Transform {
        Transform {
            translation: self.at,
            rotation: Quat::from_rotation_y(self.yaw) * Quat::from_rotation_z(self.roll),
            scale: Vec3::splat(size.max(0.001)),
        }
    }
    /// Where in the clip: loops go round, gestures stay on their last picture or run backwards.
    pub fn moment(&self, long: f32) -> f32 {
        let end = long - 0.002;
        match self.does {
            Does::Hide(true) | Does::Land(_) if self.act == Act::Special => (long - self.clock).clamp(0.0, end),
            _ if self.act == Act::Special => self.clock.min(end),
            _ => self.clock.rem_euclid(long),
        }
    }
    /// Something new each time, and yet the same for the same animal.
    fn luck(&mut self) -> f32 {
        self.rolls = self.rolls.wrapping_add(1);
        hash(self.seed, self.rolls, 40 + self.sort as i32)
    }
    fn play(&mut self, act: Act) {
        if self.act != act {
            (self.act, self.clock) = (act, 0.0);
        }
    }
    fn begin(&mut self, does: Does, act: Act) {
        self.does = does;
        (self.act, self.clock) = (act, 0.0);
    }
    fn ground(&self) -> Ground {
        if self.sort == Sort::Wader { Ground::Basin } else { Ground::Land }
    }
    fn flat(&self) -> Vec2 {
        Vec2::new(self.at.x, self.at.z)
    }
    fn turn(&mut self, way: Vec2, quick: f32, dt: f32) {
        if way.length_squared() > 1e-6 {
            let off = (way.x.atan2(way.y) - self.yaw + PI).rem_euclid(TAU) - PI;
            self.yaw += off * (1.0 - (-quick * dt).exp());
        }
    }

    /// Nobody sees it. A wader need not come back all the way.
    pub fn missed(&mut self, game: &Game) {
        if self.away() && calm(game) {
            (self.at, self.roll) = (self.home, 0.0);
            self.begin(Does::Rest, Act::Idle);
        }
    }

    pub fn live(&mut self, now: &Now) {
        self.clock += now.dt;
        self.wait -= now.dt;
        self.look -= now.dt;
        match self.sort {
            Sort::Flea => self.flea(now),
            Sort::Snail => self.snail(now),
            Sort::Wader => self.wader(now),
            Sort::Ray | Sort::Moth => {}
        }
    }
    /// The nearest unit it shies from; asked a few times a second only.
    fn scare(&mut self, now: &Now, reach: f32) -> Option<Vec2> {
        if self.look > 0.0 {
            return None;
        }
        self.look = 0.2;
        near(now.game, self.at, reach)
    }
    /// Somewhere round its home.
    fn stroll(&mut self, map: &Map, reach: f32) -> Option<Vec2> {
        let (a, r) = (self.luck() * TAU, (0.3 + 0.7 * self.luck()) * reach);
        let to = Vec2::new(self.home.x + a.sin() * r, self.home.z + a.cos() * r);
        let good = |p: Vec2| free(map, p, self.ground(), self.level);
        (good(to) && good(self.flat().midpoint(to))).then_some(to)
    }
    /// One step on the ground; true when it is there.
    fn walk(&mut self, map: &Map, to: Vec2, by: f32) -> bool {
        let from = self.flat();
        let p = from.move_towards(to, by);
        (self.at.x, self.at.z) = (p.x, p.y);
        self.at.y = height(map, pos_at(self.at)) - 0.02;
        p.distance_squared(to) < 1e-4
    }

    fn flea(&mut self, now: &Now) {
        let map = now.game.map();
        if let Some(from) = self.scare(now, SHY_FLEA) {
            let here = self.flat();
            let away = (here - from).normalize_or(Vec2::Y);
            // Straight away if it can, else more and more to a side.
            let ways = [0.0_f32, 0.7, -0.7, 1.4, -1.4];
            let to = ways
                .iter()
                .map(|a| here + Vec2::from_angle(*a).rotate(away) * 4.0)
                .find(|to| free(map, *to, Ground::Land, self.level) && free(map, here.midpoint(*to), Ground::Land, self.level));
            if let Some(to) = to {
                self.does = Does::Go(to, true);
                self.play(Act::Walk);
            }
        }
        match self.does {
            Does::Go(to, hurry) => {
                if hurry {
                    // Quicker hops, not only wider ones.
                    self.clock += now.dt * 0.5;
                }
                // On the ground at the beginning and the end of the clip, which is 0.6 s long: only the air carries it.
                let part = (self.clock / 0.6).fract();
                let air = (0.2..0.8).contains(&part);
                let pace = if hurry { HOP.1 } else { HOP.0 };
                self.turn(to - self.flat(), if air { 4.0 } else { 14.0 }, now.dt);
                let there = self.walk(map, to, if air { pace / 0.6 * now.dt } else { 0.0 });
                if there && part > 0.86 {
                    self.wait = 0.4 + 3.0 * self.luck();
                    self.does = Does::Rest;
                    self.play(Act::Idle);
                }
            }
            _ if self.wait <= 0.0 => {
                self.wait = 0.5;
                if let Some(to) = self.stroll(map, 3.4) {
                    self.does = Does::Go(to, false);
                    self.play(Act::Walk);
                }
            }
            _ => {}
        }
    }

    fn snail(&mut self, now: &Now) {
        let map = now.game.map();
        if self.scare(now, SHY_SNAIL).is_some() {
            self.wait = 3.0;
            if self.does != Does::Hide(false) {
                self.begin(Does::Hide(false), Act::Special);
            }
        }
        match self.does {
            Does::Hide(false) if self.wait <= 0.0 => self.begin(Does::Hide(true), Act::Special),
            Does::Hide(true) if self.clock > 0.7 => {
                self.wait = 1.0;
                self.begin(Does::Rest, Act::Idle);
            }
            Does::Hide(_) => {}
            Does::Go(to, _) => {
                self.turn(to - self.flat(), 1.2, now.dt);
                if self.walk(map, to, CRAWL * now.dt) {
                    self.wait = 2.0 + 5.0 * self.luck();
                    self.does = Does::Rest;
                    self.play(Act::Idle);
                }
            }
            _ if self.wait <= 0.0 => {
                self.wait = 1.0;
                if let Some(to) = self.stroll(map, 1.3) {
                    self.does = Does::Go(to, false);
                    self.play(Act::Walk);
                }
            }
            _ => {}
        }
    }

    fn wader(&mut self, now: &Now) {
        let map = now.game.map();
        let floor = self.home.y.max(height(map, pos_at(self.at)));
        let wet = now.game.sim.tide.level > WET;
        let on_foot = matches!(self.does, Does::Rest | Does::Go(..));
        if on_foot && wet && !self.shown {
            // The camera has just come here: it left long ago.
            self.begin(Does::Fly, Act::Fly);
            self.wait = 1.0;
            self.at = self.round(now.clock) + Vec3::Y * (self.home.y + HIGH);
        } else if on_foot && (wet || self.scare(now, SHY_WADER).is_some() || noise(now.game, self.at)) {
            self.begin(Does::Start, Act::Special);
        }
        match self.does {
            Does::Start => {
                self.at.y += 3.0 * smooth(START * 0.4, START, self.clock) * now.dt;
                if self.clock >= START {
                    self.begin(Does::Fly, Act::Fly);
                    self.wait = 6.0 + 5.0 * self.luck();
                }
            }
            Does::Fly => {
                // After a place that goes round over its home, a little ahead of it.
                let goal = self.round(now.clock + 0.8);
                let way = Vec2::new(goal.x, goal.z) - self.flat();
                let before = self.yaw;
                self.turn(way, 2.2, now.dt);
                let look = Vec2::new(self.yaw.sin(), self.yaw.cos());
                let p = self.flat() + look * WINGS * (0.7 + way.length() * 0.08).min(1.6) * now.dt;
                (self.at.x, self.at.z) = (p.x, p.y);
                let high = floor + HIGH + 0.6 * (now.clock * 0.7 + self.seed as f32).sin();
                self.at.y += (high - self.at.y) * (1.0 - (-0.9 * now.dt).exp());
                let lean = if now.dt > 0.0 { ((before - self.yaw) / now.dt * 0.4).clamp(-0.6, 0.6) } else { self.roll };
                self.roll += (lean - self.roll) * (1.0 - (-4.0 * now.dt).exp());
                if self.wait <= 0.0 {
                    self.wait = 1.5;
                    if calm(now.game) && near(now.game, self.home, SHY_WADER + 1.0).is_none() {
                        // `clock` counts from here on.
                        self.does = Does::Land(self.at);
                        self.clock = 0.0;
                    }
                }
            }
            Does::Land(from) => self.land(now, from),
            Does::Go(to, _) => {
                self.turn(to - self.flat(), 4.0, now.dt);
                if self.walk(map, to, STALK * now.dt) {
                    self.wait = 3.0 + 6.0 * self.luck();
                    self.does = Does::Rest;
                    self.play(Act::Idle);
                }
            }
            _ if self.wait <= 0.0 => {
                self.wait = 1.0;
                if let Some(to) = self.stroll(map, 4.0) {
                    self.does = Does::Go(to, false);
                    self.play(Act::Walk);
                }
            }
            _ => {}
        }
    }
    /// Down in a bow to a hand over its home, then the start backwards.
    fn land(&mut self, now: &Now, from: Vec3) {
        const HAND: f32 = 0.5;
        self.roll *= 1.0 - (3.0 * now.dt).min(1.0);
        if self.act == Act::Special {
            self.at = self.home + Vec3::Y * HAND * (1.0 - smooth(0.0, START * 0.7, self.clock));
            if self.clock >= START {
                self.at = self.home;
                self.wait = 2.0 + 3.0 * self.luck();
                self.begin(Does::Rest, Act::Idle);
            }
            return;
        }
        let to = self.home + Vec3::Y * HAND;
        let t = (self.clock * WINGS / from.distance(to).max(WINGS)).min(1.0);
        let new = Vec3::new(0.0, lerp(from.y, to.y, smooth(0.0, 1.0, t)), 0.0) + (from.lerp(to, t * (2.0 - t))).with_y(0.0);
        self.turn(Vec2::new(to.x - self.at.x, to.z - self.at.z), 5.0, now.dt);
        self.at = new;
        if t >= 1.0 {
            self.act = Act::Special;
            self.clock = 0.0;
        }
    }
    /// The circle over its home, at height 0.
    fn round(&self, clock: f32) -> Vec3 {
        let r = 7.0 + 3.0 * hash(self.seed, 31, 0);
        let side = if self.seed % 2 == 0 { 1.0 } else { -1.0 };
        let a = side * clock * WINGS / r + self.seed as f32;
        Vec3::new(self.home.x + r * a.sin(), 0.0, self.home.z + r * a.cos())
    }

    /// A moth at its lamp.
    pub fn circle(&mut self, lamp: Vec3, clock: f32) {
        let own = self.seed as f32 * 2.4;
        let t = clock * (1.5 + 0.5 * hash(self.seed, 32, 0)) + own;
        let spot = |t: f32| {
            let r = 0.75 + 0.35 * (t * 0.73 + own).sin();
            lamp + Vec3::new(r * t.sin(), 0.45 + 0.35 * (t * 1.31).sin(), r * (t * 0.93).cos())
        };
        self.at = spot(t);
        let way = spot(t + 0.05) - self.at;
        self.yaw = way.x.atan2(way.z);
    }
}

/// Where a ray is: its flock goes round the whole map, over and over, never twice the same way.
pub fn flock(b: &mut Beast, map: &Map, clock: f32, nr: usize, of: usize) {
    let half = Vec2::new(f32::from(map.wide), f32::from(map.high)) * TILE / 2.0;
    let seed = of as f32;
    let (reach, quick) = (half * 0.92, 4.3 / half.max_element().max(20.0));
    let lead = |t: f32| {
        let (a, b) = (t * quick + seed * 2.6, t * quick * 2.3 + seed * 1.9);
        half + reach * (Vec2::new(a.sin(), a.cos()) * 0.78 + Vec2::new(b.sin(), b.cos()) * 0.2)
    };
    let ahead = |t: f32| {
        let way = lead(t + 0.4) - lead(t);
        way.x.atan2(way.y)
    };
    let yaw = ahead(clock);
    let bend = (ahead(clock + 0.8) - yaw + PI).rem_euclid(TAU) - PI;
    // A loose wedge; everybody drifts a little in it.
    let (row, own) = (nr.div_ceil(2) as f32, b.seed as f32 * 1.7);
    let side = if nr.is_multiple_of(2) { 1.0 } else { -1.0 };
    let off = Vec2::new(side * row * 1.9 + 0.5 * (clock * 0.5 + own).sin(), -row * 1.6 + 0.6 * (clock * 0.37 + own).cos());
    let (sin, cos) = yaw.sin_cos();
    let p = lead(clock) + Vec2::new(off.x * cos + off.y * sin, off.y * cos - off.x * sin);
    // Over every cliff and over the flyers of the game.
    b.at = Vec3::new(p.x, 4.6 * STEP + 0.5 * (clock * 0.6 + own).sin(), p.y);
    b.yaw = yaw;
    b.roll = (-bend * 1.4).clamp(-0.6, 0.6);
    // Five seconds of beating, then a long glide, not all at once.
    let act = if (clock * 0.11 + own * 0.13).fract() < 0.45 { Act::Walk } else { Act::Idle };
    b.play(act);
}

/// No water coming, none there.
fn calm(game: &Game) -> bool {
    !game.sim.tide.high && game.sim.tide.level <= WET
}
/// Those who walk or fly near and can be seen. Buildings scare nobody.
fn near(game: &Game, at: Vec3, reach: f32) -> Option<Vec2> {
    let parts = (reach / TILE * ONE as f32) as i32;
    let here = Vec2::new(at.x, at.z);
    let flat = |p: Pos| {
        let p = place(p);
        Vec2::new(p.x, p.z)
    };
    let scares = |u: &sg_view::c::Unit| {
        game.shows(u) && (u.rig.packed || game.rules.kinds.get(usize::from(u.kind.0)).is_some_and(|k| k.size.is_none()))
    };
    let all = game.sim.around(pos_at(at), parts);
    let units = all.iter().filter_map(|id| game.sim.units.get(*id)).filter(|u| scares(u));
    units.map(|u| flat(u.at)).min_by(|a, b| a.distance_squared(here).total_cmp(&b.distance_squared(here)))
}
/// Fighting that the player sees, in this frame.
fn noise(game: &Game, at: Vec3) -> bool {
    let here = pos_at(at);
    let parts = (NOISE / TILE * ONE as f32) as i32;
    game.events.iter().any(|e| match e {
        Event::Hit { at, .. } | Event::Fell { at, .. } => at.dist(here) < parts && game.known(at.tile()) == 2,
        _ => false,
    })
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
