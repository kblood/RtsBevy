//! Lessons and chapters over the simulation: three lessons, and a story in six chapters. Data and a watcher, no engine.
//!
//! How to call it:
//! * **Menu**: [`chapters`] in order, lessons first (`lesson`), with `name`, `about`, `minutes`. Before the game it may show `opening`,
//!   after a won one `ending`.
//! * **Start**: [`begin`] gives the world AND the [`Tale`]; put the world where `sg_maps::start` would have gone, keep the tale beside it.
//!   Never start a chapter through `sg_maps::start` alone: the stage would be missing.
//! * **Running game**: after EVERY tick (not frame) `tale.watch(&world, &rules, &events_of_this_tick)`. Of what it returns, push each
//!   [`Say::Order`] into `World::queue` (never into a [`Replay`]: there the tale gives them anew), and give the rest to the HUD. When a tale is won or lost it lets the
//!   losing side surrender some seconds later, so `World::over` and the result page come by themselves.
//! * **HUD**: [`Tale::goals`] for the list, with place marks for the small map; [`Say::Line`] one after the other, each for `secs`, with
//!   [`Face::name`] and the model named by [`Face::portrait`]. Skip lines, never goals.
//! * **Save**: the tale is serialisable; store it beside the world. A tale of a chapter that no longer exists says nothing and never ends.
//!
//! Owner: lane `story`.

#![forbid(unsafe_code)]

mod lessons;
mod part_one;
mod part_two;
mod replay;
mod stage;
mod tale;
#[cfg(test)]
mod tests;

pub use replay::{Bad, Replay, Start};
pub use stage::Stage;
pub use tale::{GoalNow, Say, Tale};

use sg_contract::*;

/// The person at the screen, and the first opponent.
pub const ME: PlayerId = PlayerId(0);
pub const FOE: PlayerId = PlayerId(1);

/// Who speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// Captain of the Rigfolk: brave, loud, has never read a manual to the end.
    Gerda,
    /// Voice of the Brine: a whole reef that speaks as one and does not always agree.
    Murmur,
    /// Keeper of the Vitrine: polite, exact, a little afraid of the dark.
    Wick,
    /// Gerda's cousin, dealer in scrap. Has a receipt for everything.
    Halvor,
    /// The moon itself.
    Moon,
}
impl Face {
    pub fn name(self) -> Words {
        match self {
            Face::Gerda => ["Captain Gerda Bolt", "Kaptajn Gerda Bolt"],
            Face::Murmur => ["Murmur", "Mumlen"],
            Face::Wick => ["Keeper Wick", "Vogter Væge"],
            Face::Halvor => ["Cousin Halvor", "Fætter Halvor"],
            Face::Moon => ["Low Ebb", "Lavvande"],
        }
    }
    /// Key of the model that shows the face; the moon has none.
    pub fn portrait(self) -> Option<&'static str> {
        match self {
            Face::Gerda => Some("bosun"),
            Face::Murmur => Some("lantern"),
            Face::Wick => Some("kaleido"),
            Face::Halvor => Some("boxcar"),
            Face::Moon => None,
        }
    }
    pub fn people(self) -> Option<People> {
        match self {
            Face::Gerda | Face::Halvor => Some(People::Rig),
            Face::Murmur => Some(People::Brine),
            Face::Wick => Some(People::Vit),
            Face::Moon => None,
        }
    }
}

/// Which of the player's own a goal means.
#[derive(Clone, Copy, Debug)]
pub enum Who {
    /// Anybody but workers and buildings.
    Any,
    /// Units, or a finished building that is not packed.
    Kind(&'static str),
    /// Somebody the stage gave a name.
    Named(&'static str),
}
#[derive(Clone, Copy, Debug)]
pub enum Want {
    /// So many finished buildings of this kind stand.
    Stand(&'static str, i32),
    /// So many units of these kinds were made since the start.
    Make(&'static [&'static str], i32),
    Fuse(&'static [&'static str], i32),
    /// Wrecks started again.
    Restart(i32),
    /// Out of eggs, all together.
    Hatch(i32),
    CallTide,
    Focus(Focus),
    /// Enemies felled that were no buildings; `wet`: only those on wet ground.
    Slay {
        much: i32,
        wet: bool,
    },
    /// Buildings of the enemy brought down.
    Raze(&'static [&'static str], i32),
    /// So many of them at the same time within so many tiles of a place.
    Bring {
        who: Who,
        much: i32,
        at: (u8, u8),
        near: i32,
    },
    /// Somebody of ours is there and no armed enemy; seconds. The clock waits when it is not so.
    Hold {
        who: Who,
        at: (u8, u8),
        near: i32,
        secs: u32,
    },
    /// The sea has gone out again so many times since this step began.
    Tides(i32),
}
#[derive(Clone, Copy, Debug)]
pub struct Goal {
    /// All goals of a step are open together; the next step begins when all but the extra ones are reached.
    pub step: u8,
    pub text: Words,
    pub want: Want,
    /// Not needed for winning.
    pub extra: bool,
}
const fn goal(step: u8, want: Want, text: Words) -> Goal {
    Goal { step, text, want, extra: false }
}
const fn extra(step: u8, want: Want, text: Words) -> Goal {
    Goal { step, text, want, extra: true }
}

/// Each comes true at most once for a line or a wave.
#[derive(Clone, Copy, Debug)]
pub enum When {
    Start,
    /// Seconds of the game.
    Time(u32),
    /// A step begins.
    Step(u8),
    /// A step is still not done after so many seconds.
    Still(u8, u32),
    /// Number of the goal in the chapter.
    Reached(usize),
    /// One of ours has fallen for the first time.
    FirstLoss,
    /// The sea comes in for the n-th time.
    Tide(u32),
    Won,
    Lost,
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub when: When,
    pub who: Face,
    pub words: Words,
}
const fn cue(when: When, who: Face, words: Words) -> Cue {
    Cue { when, who, words }
}
#[derive(Clone, Copy, Debug)]
pub enum Deed {
    /// Into the queues of their buildings, as far as goods and room reach.
    Make(&'static [(&'static str, u8)]),
    /// All who are armed and not on guard go there and attack on the way. `flyers`: only those.
    Attack { at: (u8, u8), flyers: bool },
}
#[derive(Clone, Copy, Debug)]
pub struct Wave {
    pub when: When,
    pub by: PlayerId,
    pub deed: Deed,
}
const fn wave(when: When, deed: Deed) -> Wave {
    Wave { when, by: FOE, deed }
}
const fn attack(x: u8, y: u8) -> Deed {
    Deed::Attack { at: (x, y), flyers: false }
}

pub struct Chapter {
    pub key: &'static str,
    pub lesson: bool,
    /// Whom one plays.
    pub people: People,
    pub name: Words,
    /// For the menu.
    pub about: Words,
    /// About how long.
    pub minutes: u8,
    /// Read before the first tick.
    pub opening: Words,
    /// Read after winning.
    pub ending: Words,
    pub level: &'static str,
    pub seats: &'static [Seat],
    pub goals: &'static [Goal],
    pub cues: &'static [Cue],
    pub waves: &'static [Wave],
    /// Who must not fall, by the name the stage gave.
    pub hero: Option<&'static str>,
    pub stage: fn(&mut Stage),
}
impl Chapter {
    pub fn setup(&self, seed: u64) -> Setup {
        Setup { level: self.level.into(), seed, seats: self.seats.to_vec() }
    }
}
const fn seat(people: People, team: u8, computer: Option<Skill>) -> Seat {
    Seat { people, team, computer }
}

/// Three lessons, then six chapters, in the order one plays them.
pub fn chapters() -> Vec<&'static Chapter> {
    lessons::LESSONS.iter().chain(&part_one::CHAPTERS).chain(&part_two::CHAPTERS).collect()
}
pub fn chapter(key: &str) -> Option<&'static Chapter> {
    chapters().into_iter().find(|c| c.key == key)
}
/// The world with its stage set, and the tale that watches it. `None`: no such chapter.
pub fn begin(key: &str, seed: u64, rules: &Rules) -> Option<(World, Tale)> {
    let c = chapter(key)?;
    let mut w = sg_maps::start(&c.setup(seed), rules);
    let cast = Stage::set(&mut w, rules, c.stage);
    let tale = Tale::new(c, &w, cast);
    Some((w, tale))
}
