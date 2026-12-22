//! What the menu knows and which page is open. No engine in here.

use crate::{report::Report, sketch::Sketch};
use sg_contract::{KindId, People, Seat, Setup, Skill, World};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    None,
    Title,
    New,
    /// Lessons and chapters.
    Story,
    Missions,
    Codex,
    Load,
    Save,
    Options,
    Pause,
    Result,
    /// The result is put aside to look at the field; only a small button is left.
    Aside,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opt {
    Language,
    Sound,
    Music,
    Quality,
    Hud,
    Edge,
    Full,
    Calm,
}
impl Opt {
    pub const ALL: [Opt; 8] = [Opt::Language, Opt::Sound, Opt::Music, Opt::Quality, Opt::Hud, Opt::Edge, Opt::Full, Opt::Calm];
}

/// A page of the codex.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Leaf {
    /// How to play, and the keys.
    #[default]
    Basics,
    /// The keys on a page of their own, where the window is small.
    Keys,
    People(People),
    Kind(KindId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Go(Page),
    Back,
    /// The newest of the saves.
    Continue,
    Level(usize),
    /// Of a chair at the table, by number: one further, or back with the right button.
    Who(u8, i8),
    People(u8, i8),
    Team(u8, i8),
    Another,
    /// The field with the number of the game: digits go there.
    Seed,
    Begin,
    Mission(usize),
    /// Choose one of the story, and begin it.
    Chapter(usize),
    Tell,
    /// Of the opponent in missions.
    Skill(i8),
    Leaf(Leaf),
    /// All units and buildings in rows, to walk among them.
    Parade,
    Load(u8),
    Save(u8),
    /// One further, and round again at the end.
    Turn(Opt),
    /// A small arrow or a place on a bar: the keyboard passes over these.
    Nudge(Opt, i8),
    Set(Opt, u8),
    Language,
    Resume,
    Surrender,
    Leave,
    Quit,
    /// The same game from the beginning.
    Again,
}
impl Act {
    pub fn by_keys(self) -> bool {
        !matches!(self, Act::Nudge(..) | Act::Set(..))
    }
    /// The same button, pushed to the left or to the right by the arrow keys.
    pub fn sideways(self, by: i8) -> Option<Act> {
        match self {
            Act::Turn(o) => Some(Act::Nudge(o, by)),
            Act::Who(n, _) => Some(Act::Who(n, by)),
            Act::People(n, _) => Some(Act::People(n, by)),
            Act::Team(n, _) => Some(Act::Team(n, by)),
            Act::Skill(_) => Some(Act::Skill(by)),
            _ => None,
        }
    }
}

/// `sg_view::Options`, without the engine.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Choices {
    pub danish: bool,
    pub sound: u8,
    pub music: u8,
    pub quality: u8,
    pub hud: u8,
    pub edge: bool,
    pub full: bool,
    pub calm: bool,
}
impl Choices {
    /// The value of a choice and the highest it can have.
    pub fn of(&self, opt: Opt) -> (u8, u8) {
        match opt {
            Opt::Language => (u8::from(self.danish), 1),
            Opt::Sound => (self.sound, 10),
            Opt::Music => (self.music, 10),
            Opt::Quality => (self.quality, 2),
            Opt::Hud => (self.hud, 5),
            Opt::Edge => (u8::from(self.edge), 1),
            Opt::Full => (u8::from(self.full), 1),
            Opt::Calm => (u8::from(self.calm), 1),
        }
    }
    pub fn set(&mut self, opt: Opt, to: u8) {
        let to = to.min(self.of(opt).1);
        match opt {
            Opt::Language => self.danish = to > 0,
            Opt::Sound => self.sound = to,
            Opt::Music => self.music = to,
            Opt::Quality => self.quality = to,
            Opt::Hud => self.hud = to,
            Opt::Edge => self.edge = to > 0,
            Opt::Full => self.full = to > 0,
            Opt::Calm => self.calm = to > 0,
        }
    }
    /// One further; past the end it begins again.
    pub fn turn(&mut self, opt: Opt) {
        let (now, most) = self.of(opt);
        self.set(opt, if now >= most { 0 } else { now + 1 });
    }
    /// One up or down; what has only two values changes in either direction.
    pub fn nudge(&mut self, opt: Opt, by: i8) {
        let (now, most) = self.of(opt);
        if most == 1 { self.turn(opt) } else { self.set(opt, now.saturating_add_signed(by)) }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Who {
    Person,
    Computer(Skill),
    #[default]
    Nobody,
}
impl Who {
    const LINE: [Who; 5] = [Who::Person, Who::Computer(Skill::Calm), Who::Computer(Skill::Even), Who::Computer(Skill::Sharp), Who::Nobody];
}
/// A place at the table. Only the first can be the person at the screen, and it is never empty.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Chair {
    pub who: Who,
    /// `None`: chance decides.
    pub people: Option<People>,
    pub team: u8,
}

/// One further or back in a row, round at the ends.
fn round<T: Copy + PartialEq>(row: &[T], now: T, by: i8) -> T {
    let n = row.len() as i32;
    let at = row.iter().position(|t| *t == now).unwrap_or(0) as i32;
    row[(at + i32::from(by)).rem_euclid(n.max(1)) as usize]
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub nr: u8,
    /// Key of the level; empty when the list of saves does not know it.
    pub level: String,
    pub seconds: u32,
    pub people: Option<People>,
    /// Minutes since it was written.
    pub age: u64,
}

/// A level as the menu shows it; the words come from `sg-maps`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Land {
    pub key: String,
    pub name: [&'static str; 2],
    pub about: [&'static str; 2],
    pub seats: u8,
}

/// The three missions, in order: key of the level, and whose they are.
pub const MISSIONS: [(&str, People); 3] = [("m1rig", People::Rig), ("m2brine", People::Brine), ("m3vit", People::Vit)];

#[derive(Clone, Debug, Default)]
pub struct Book {
    pub page: Page,
    /// The page to which Back leads from options, codex and saves.
    pub from: Page,
    pub choices: Choices,
    /// Newest first.
    pub slots: Vec<Slot>,
    /// Runs that play by themselves have nowhere to keep them.
    pub keeps: bool,
    pub lands: Vec<Land>,
    /// Index into [`Book::maps`].
    pub level: usize,
    pub chairs: [Chair; 4],
    pub skill: Skill,
    /// Index into `sg_story::chapters`.
    pub chapter: usize,
    /// Keys of the chapters that were won.
    pub told: Vec<String>,
    pub seed: u64,
    pub sketch: Sketch,
    pub leaf: Leaf,
    pub report: Report,
    /// The game under the pause menu.
    pub stand: Slot,
    /// A button that asked "sure?" and waits for the second push.
    pub asked: Option<Act>,
    /// Key of a line at the foot of the page.
    pub note: Option<&'static str>,
    /// Seconds, for the sea.
    pub now: f32,
}
impl Book {
    pub fn new(lands: Vec<Land>, seed: u64, keeps: bool) -> Book {
        let chair = |who, people, team| Chair { who, people, team };
        let chairs = [
            chair(Who::Person, Some(People::Rig), 0),
            chair(Who::Computer(Skill::Even), Some(People::Brine), 1),
            chair(Who::Nobody, None, 2),
            chair(Who::Nobody, None, 3),
        ];
        Book { lands, seed, keeps, chairs, skill: Skill::Calm, ..Book::default() }
    }
    pub fn da(&self) -> usize {
        usize::from(self.choices.danish)
    }
    /// Those one can choose.
    pub fn maps(&self) -> impl Iterator<Item = &Land> {
        self.lands.iter().filter(|l| l.seats > 1)
    }
    pub fn map(&self) -> Option<&Land> {
        self.maps().nth(self.level)
    }
    pub fn has(&self, level: &str) -> bool {
        self.lands.iter().any(|l| l.key == level)
    }
    pub fn go(&mut self, page: Page) {
        if matches!(self.page, Page::Title | Page::Pause | Page::Result) {
            self.from = self.page;
        }
        self.page = page;
        (self.asked, self.note) = (None, None);
    }
    /// Where Escape leads; `None` when the menu closes or nothing happens.
    pub fn back(&self) -> Option<Page> {
        match self.page {
            Page::New | Page::Story | Page::Missions | Page::Load | Page::Save | Page::Options | Page::Codex => Some(self.from),
            Page::Aside => Some(Page::Result),
            _ => None,
        }
    }
    /// Everything that is reached from the start screen lies on its shore.
    pub fn ashore(&self) -> bool {
        self.page == Page::Title || self.from == Page::Title && self.back().is_some()
    }
    pub fn slot(&self, nr: u8) -> Option<&Slot> {
        self.slots.iter().find(|s| s.nr == nr)
    }
    /// Whether this push must be repeated before it counts.
    pub fn asks(&mut self, act: Act) -> bool {
        let risky = match act {
            Act::Surrender => true,
            Act::Again => self.page == Page::Pause,
            Act::Save(nr) => self.slot(nr).is_some(),
            Act::Load(_) | Act::Parade => self.from == Page::Pause,
            _ => false,
        };
        let ask = risky && self.asked != Some(act);
        self.asked = ask.then_some(act);
        ask
    }
    pub fn type_digit(&mut self, digit: u64) {
        if self.seed < 100_000_000 {
            self.seed = self.seed * 10 + digit;
        }
    }

    // ---- the story ----
    pub fn has_chapter(&self) -> bool {
        self.chapter < sg_story::chapters().len()
    }
    /// The first that was not won yet lies open.
    pub fn turn_page(&mut self) {
        let all = sg_story::chapters();
        self.chapter = all.iter().position(|c| !self.told.iter().any(|t| t == c.key)).unwrap_or(0);
    }

    // ---- the table ----
    pub fn seats(&self) -> usize {
        self.map().map_or(2, |l| usize::from(l.seats)).clamp(1, 4)
    }
    /// The number a chair has as a player, for its colour: empty ones don't count.
    pub fn player(&self, chair: usize) -> Option<usize> {
        let sits = |c: &Chair| c.who != Who::Nobody;
        (chair < self.seats() && sits(&self.chairs[chair])).then(|| self.chairs[..chair].iter().filter(|c| sits(c)).count())
    }
    pub fn turn_who(&mut self, chair: u8, by: i8) {
        let Some(c) = self.chairs.get_mut(usize::from(chair)) else { return };
        c.who = if chair == 0 { round(&Who::LINE[..4], c.who, by) } else { round(&Who::LINE[1..], c.who, by) };
    }
    pub fn turn_people(&mut self, chair: u8, by: i8) {
        const LINE: [Option<People>; 4] = [Some(People::Rig), Some(People::Brine), Some(People::Vit), None];
        if let Some(c) = self.chairs.get_mut(usize::from(chair)) {
            c.people = round(&LINE, c.people, by);
        }
    }
    pub fn turn_team(&mut self, chair: u8, by: i8) {
        if let Some(c) = self.chairs.get_mut(usize::from(chair)) {
            c.team = round(&[0, 1, 2, 3], c.team, by);
        }
    }
    /// A map with more places invites somebody to each.
    pub fn choose(&mut self, level: usize) {
        let other = self.level != level;
        self.level = level;
        // Two against two on a map that is made for it, else each for himself.
        let key = self.map().map(|l| l.key.clone()).filter(|_| other);
        for (nr, seat) in key.iter().flat_map(|key| sg_maps::usual(key, 0).seats).enumerate() {
            if let Some(chair) = self.chairs.get_mut(nr) {
                chair.team = seat.team;
            }
        }
        for i in 1..self.seats() {
            if self.chairs[i].who == Who::Nobody {
                self.chairs[i].who = Who::Computer(Skill::Even);
            }
        }
    }
    fn sitting(&self) -> impl Iterator<Item = (usize, &Chair)> {
        self.chairs.iter().take(self.seats()).enumerate().filter(|(_, c)| c.who != Who::Nobody)
    }
    /// Why the game cannot begin: key of a text.
    pub fn hindered(&self) -> Option<&'static str> {
        let mut teams: Vec<u8> = self.sitting().map(|(_, c)| c.team).collect();
        let n = teams.len();
        teams.sort_unstable();
        teams.dedup();
        match () {
            _ if self.map().is_none() => Some("no-map"),
            _ if n < 2 => Some("alone"),
            _ if teams.len() < 2 => Some("one-team"),
            _ => None,
        }
    }
    pub fn setup(&self) -> Option<Setup> {
        if self.hindered().is_some() {
            return None;
        }
        let seat = |(i, c): (usize, &Chair)| Seat {
            people: c.people.unwrap_or(People::ALL[(scramble(self.seed.wrapping_add(i as u64 * 7919)) % 3) as usize]),
            team: c.team,
            computer: match c.who {
                Who::Computer(skill) => Some(skill),
                _ => None,
            },
        };
        Some(Setup { level: self.map()?.key.clone(), seed: self.seed, seats: self.sitting().map(seat).collect() })
    }
    /// The table as it was when the program was last used.
    pub fn sit_as(&mut self, setup: &Setup) {
        let at = self.maps().position(|l| l.key == setup.level);
        if let Some(at) = at {
            self.level = at;
        }
        for (i, c) in self.chairs.iter_mut().enumerate() {
            match setup.seats.get(i) {
                Some(s) => *c = Chair { who: s.computer.map_or(Who::Person, Who::Computer), people: Some(s.people), team: s.team % 4 },
                None => c.who = Who::Nobody,
            }
        }
        // Only one person sits at this screen.
        for c in &mut self.chairs[1..] {
            if c.who == Who::Person {
                c.who = Who::Computer(Skill::Even);
            }
        }
    }
    pub fn turn_skill(&mut self, by: i8) {
        self.skill = round(&[Skill::Calm, Skill::Even, Skill::Sharp], self.skill, by);
    }
    pub fn mission(&self, nr: usize) -> Option<Setup> {
        let key = MISSIONS.get(nr)?.0;
        let mut setup = self.has(key).then(|| sg_maps::usual(key, self.seed))?;
        setup.seats.iter_mut().filter(|s| s.computer.is_some()).for_each(|s| s.computer = Some(self.skill));
        Some(setup)
    }
}

fn scramble(n: u64) -> u64 {
    let n = (n ^ (n >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let n = (n ^ (n >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    n ^ (n >> 31)
}

/// How the running game began, read from itself: it may come from a save or the command line.
pub fn setup_of(w: &World) -> Setup {
    let seats = w.players.iter().map(|p| Seat { people: p.people, team: p.team, computer: p.computer }).collect();
    Setup { level: w.level.clone(), seed: w.seed, seats }
}

pub fn clock(seconds: u32) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
