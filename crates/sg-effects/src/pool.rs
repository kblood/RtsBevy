//! All that flies: a flat pool of small things and of larger marks, with their physics. No engine but its vectors.

use bevy::math::Vec3;
use sg_shape::Ink;
use std::f32::consts::TAU;

/// Chance for the picture only; the simulation has its own.
#[derive(Clone, Copy, Debug)]
pub struct Rand(pub u32);
impl Rand {
    /// 0 up to 1.
    pub fn one(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    pub fn both(&mut self) -> f32 {
        self.one() * 2.0 - 1.0
    }
    pub fn within(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.one()
    }
    /// Any direction.
    pub fn dir(&mut self) -> Vec3 {
        let y = self.both();
        self.flat() * (1.0 - y * y).max(0.0).sqrt() + Vec3::Y * y
    }
    /// Any direction along the ground.
    pub fn flat(&mut self) -> Vec3 {
        let a = self.one() * TAU;
        Vec3::new(a.sin(), 0.0, a.cos())
    }
    /// Anywhere in a circle on the ground.
    pub fn disc(&mut self, radius: f32) -> Vec3 {
        self.flat() * (self.one().sqrt() * radius)
    }
    pub fn pick(&mut self, of: &[Ink]) -> Ink {
        of.get((self.one() * of.len() as f32) as usize).copied().unwrap_or([1.0; 4])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Round, with a soft edge: glow, smoke, dust.
    Soft,
    /// A tongue of fire that points where it goes.
    Flame,
    /// Something wet, drawn out behind.
    Drop,
    /// Drawn out along its way.
    Streak,
    /// Four long points.
    Star,
    /// A lump with three visible sides.
    Chunk,
    /// A long lump: splinters, bars.
    Splinter,
    /// A splinter of coloured glass that flashes when its face turns to the eye.
    Pane,
    /// Thin skin with a glint.
    Bubble,
    /// A dark wheel with a hub, seen from any side.
    Wheel,
    Plus,
    /// Flat ring on the ground.
    Ripple,
}
impl Form {
    pub fn is_solid(self) -> bool {
        matches!(self, Form::Chunk | Form::Splinter | Form::Pane | Form::Wheel)
    }
}

/// One small thing. An age under 0 waits.
#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub form: Form,
    pub at: Vec3,
    pub go: Vec3,
    /// Metres a second, each second, downwards.
    pub pull: f32,
    pub drag: f32,
    pub age: f32,
    pub life: f32,
    /// Half its width, at the beginning and at the end.
    pub size: f32,
    pub grow: f32,
    pub ink: Ink,
    pub end: Ink,
    /// Adds its light, instead of covering.
    pub add: bool,
    pub turn: f32,
    pub spin: f32,
    /// Jumps when it meets the ground, and stays there.
    pub lands: bool,
    /// Height of the ground below it: `Pool::floor` when it was made.
    pub floor: f32,
}
impl Default for Bit {
    fn default() -> Self {
        Bit {
            form: Form::Soft,
            at: Vec3::ZERO,
            go: Vec3::ZERO,
            pull: 0.0,
            drag: 0.0,
            age: 0.0,
            life: 0.5,
            size: 0.1,
            grow: 0.0,
            ink: [1.0; 4],
            end: [1.0; 4],
            add: true,
            turn: 0.0,
            spin: 0.0,
            lands: false,
            floor: 0.0,
        }
    }
}

/// What a larger mark looks like; drawn in `marks.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sign {
    /// Runs outwards over the ground; how thick, as a share of its size.
    Ring(f32),
    /// Light on the ground.
    Disc,
    /// Soap bubble round a body.
    Bubble,
    /// Half a ball of coloured panes in lead lines.
    Dome,
    /// Pillar of light, so high.
    Column(f32),
    /// The way of a blade: first angle, how far it sweeps, and how far the plane is tipped over.
    Arc {
        from: f32,
        sweep: f32,
        tilt: f32,
    },
    /// A lunge straight ahead.
    Thrust,
    /// Two rows of teeth that snap shut.
    Jaws,
    Bolt {
        to: Vec3,
    },
    /// Held from bone to foe: how much it wavers.
    Beam {
        to: Vec3,
        wave: f32,
    },
    /// A straight line of light that is there at once and thins out.
    Ray {
        to: Vec3,
    },
    /// What a shot leaves behind it: widest and brightest at its head. `by`: where it was half way back.
    Trail {
        by: Vec3,
        to: Vec3,
    },
    /// Rope or arm that sags by so many metres.
    Rope {
        to: Vec3,
        sag: f32,
    },
    /// Broken ground.
    Cracks,
    /// Sound: arcs that run ahead; the angle to each side.
    Waves(f32),
    /// Two ribbons of colour that wind together and melt into one; the second colour.
    Melt {
        with: Ink,
        high: f32,
    },
}
/// A larger shape. With a life of 0 it is drawn once.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub sign: Sign,
    pub at: Vec3,
    /// Round y; 0 looks along +z.
    pub turn: f32,
    pub size: f32,
    pub ink: Ink,
    pub age: f32,
    pub life: f32,
    pub add: bool,
    pub seed: u32,
}
impl Default for Mark {
    fn default() -> Self {
        Mark { sign: Sign::Disc, at: Vec3::ZERO, turn: 0.0, size: 1.0, ink: [1.0; 4], age: 0.0, life: 0.4, add: true, seed: 1 }
    }
}

/// A light for a moment.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: Vec3,
    pub ink: Ink,
    pub power: f32,
    pub reach: f32,
    pub age: f32,
    pub life: f32,
}

#[derive(Debug)]
pub struct Pool {
    pub bits: Vec<Bit>,
    pub marks: Vec<Mark>,
    pub lamps: Vec<Lamp>,
    /// Drawn once and forgotten.
    pub moments: Vec<Mark>,
    pub rand: Rand,
    /// Most bits at once.
    pub most: usize,
    /// How many of the bits a recipe asks for are really made.
    pub rich: f32,
    /// Seconds of this frame, in the time of the game.
    pub dt: f32,
    /// Seconds since the start, for whatever turns or wavers by itself.
    pub now: f32,
    pub calm: bool,
    /// Height of the ground where the next things are made.
    pub floor: f32,
    /// Asked for in this frame: how strongly, and where.
    pub shakes: Vec<(Vec3, f32)>,
}
impl Default for Pool {
    fn default() -> Self {
        Pool {
            bits: Vec::with_capacity(4096),
            marks: Vec::with_capacity(128),
            lamps: Vec::with_capacity(32),
            moments: Vec::with_capacity(16),
            rand: Rand(0x9E37_79B9),
            most: 4000,
            rich: 1.0,
            dt: 0.0,
            now: 0.0,
            calm: false,
            floor: 0.0,
            shakes: Vec::new(),
        }
    }
}
impl Pool {
    pub fn clear(&mut self) {
        self.bits.clear();
        self.marks.clear();
        self.lamps.clear();
        self.moments.clear();
        self.shakes.clear();
    }
    pub fn put(&mut self, b: Bit) {
        if self.bits.len() < self.most {
            self.bits.push(Bit { floor: self.floor, ..b });
        }
    }
    /// `n` of them, fewer on a low quality; the fraction is left to chance.
    pub fn burst(&mut self, n: f32, mut make: impl FnMut(&mut Rand) -> Bit) {
        let n = (n * self.rich).max(0.0) + self.rand.one();
        for _ in 0..n as usize {
            let b = make(&mut self.rand);
            self.put(b);
        }
    }
    /// So many a second, called every frame.
    pub fn rate(&mut self, a_second: f32, make: impl FnMut(&mut Rand) -> Bit) {
        self.burst(a_second * self.dt, make);
    }
    pub fn mark(&mut self, mut m: Mark) {
        if self.marks.len() < 600 {
            if m.seed == 1 {
                m.seed = (self.rand.one() * 1e6) as u32 + 2;
            }
            self.marks.push(m);
        }
    }
    /// A mark that is drawn in this frame only, though it has an age.
    pub fn once(&mut self, m: Mark) {
        self.moments.push(m);
    }
    pub fn lamp(&mut self, at: Vec3, ink: Ink, power: f32, reach: f32, life: f32) {
        if self.lamps.len() < 64 {
            self.lamps.push(Lamp { at, ink, power, reach, age: 0.0, life });
        }
    }
    pub fn shake(&mut self, at: Vec3, how: f32) {
        if !self.calm {
            self.shakes.push((at, how));
        }
    }
    pub fn step(&mut self, dt: f32) {
        self.dt = dt;
        self.moments.clear();
        self.now = (self.now + dt) % 3600.0;
        for b in &mut self.bits {
            b.age += dt;
            if b.age <= 0.0 {
                continue;
            }
            b.go.y -= b.pull * dt;
            b.go *= (1.0 - b.drag * dt).max(0.0);
            b.at += b.go * dt;
            b.turn += b.spin * dt;
            if b.lands && b.at.y < b.floor + 0.05 && b.go.y < 0.0 {
                b.at.y = b.floor + 0.05;
                b.go = Vec3::new(b.go.x * 0.55, b.go.y * -0.35, b.go.z * 0.55);
                b.spin *= 0.5;
            }
        }
        self.bits.retain(|b| b.age < b.life);
        for m in &mut self.marks {
            m.age += dt;
        }
        self.marks.retain(|m| m.age < m.life);
        for l in &mut self.lamps {
            l.age += dt;
        }
        self.lamps.retain(|l| l.age < l.life);
    }
}

pub fn mix(a: Ink, b: Ink, t: f32) -> Ink {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]
}
/// The same colour with another alpha.
pub fn thin(c: Ink, alpha: f32) -> Ink {
    [c[0], c[1], c[2], alpha]
}
pub fn clear(c: Ink) -> Ink {
    thin(c, 0.0)
}
/// Towards white, for the middle of a flame.
pub fn pale(c: Ink, by: f32) -> Ink {
    let most = c[0].max(c[1]).max(c[2]).max(0.2);
    mix(c, [most, most, most, c[3]], by)
}
/// Fast at first, then slower.
pub fn ease(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}
/// Direction along the ground of a turn round y.
pub fn ahead(turn: f32) -> Vec3 {
    Vec3::new(turn.sin(), 0.0, turn.cos())
}
