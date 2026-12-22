//! The running game and its clock.

use bevy::prelude::*;
use sg_contract::{Command, Event, HZ, KindId, Known, Map, Player, PlayerId, Rules, Setup, Tile, Unit, UnitId, What};
use sg_rules::Sheet;
use sg_story::{Say, Tale};
use std::path::PathBuf;

/// Everybody reads it. Written only here and through [`Game::order`].
#[derive(Resource)]
pub struct Game {
    pub sim: sg_contract::World,
    pub rules: Rules,
    /// By [`KindId`]: lengths of clips, colours and bones of attacks. `None` while the model does not exist yet.
    pub sheets: Vec<Option<Sheet>>,
    /// Whom the person at the screen plays.
    pub me: PlayerId,
    /// Everything is seen, for looking on.
    pub all_seeing: bool,
    /// What happened in the ticks of this frame, in order.
    pub events: Vec<Event>,
    /// A lesson or chapter; `None` in every other game.
    pub tale: Option<Tale>,
    /// What it said in the ticks of this frame; its orders are already in the queue.
    pub says: Vec<Say>,
    /// 0 to 1: how far the time of the picture is between the last tick and the next, for [`crate::between`].
    pub part: f32,
    /// Hundredths: 0 stands still (orders are carried out when it goes on), 50, 100, 200, 300.
    pub speed: u32,
    /// Another number for another game: drop everything you have drawn and draw all anew when it changes.
    pub round: u32,
    pub level: String,
    /// Every order of the player so far, for replays.
    pub played: Vec<Command>,
    ahead: f32,
}
impl Game {
    pub fn new(assets: &std::path::Path) -> Game {
        let rules = sg_rules::rules();
        let sheets = sg_rules::sheets(assets, &rules);
        let level = sg_maps::levels()[0].key.to_owned();
        let sim = sg_maps::start(&sg_maps::usual(&level, 1), &rules);
        Game {
            sim,
            rules,
            sheets,
            me: PlayerId(0),
            all_seeing: false,
            events: Vec::new(),
            tale: None,
            says: Vec::new(),
            part: 0.0,
            speed: 100,
            round: 0,
            level,
            played: Vec::new(),
            ahead: 0.0,
        }
    }
    /// The only way to change the game.
    pub fn command(&mut self, units: Vec<UnitId>, what: What) {
        let command = Command { tick: self.sim.tick + 1, by: self.me, units, what };
        self.played.push(command.clone());
        self.sim.queue.push(command);
    }
    pub fn map(&self) -> &Map {
        &self.sim.map
    }
    pub fn inside(&self, at: Vec3) -> Option<Tile> {
        let (x, y) = crate::tile_at(at)?;
        self.sim.map.at(x, y)
    }
    pub fn mine(&self) -> &Player {
        self.sim.player(self.me)
    }
    /// 0 never seen, 1 seen once, 2 seen now.
    pub fn known(&self, t: Tile) -> u8 {
        if self.all_seeing {
            return 2;
        }
        let nr = self.sim.map.nr(t);
        self.sim.known.get(usize::from(self.me.0)).and_then(|k: &Known| k.tiles.get(nr)).copied().unwrap_or(0)
    }
    /// Is this unit to be drawn?
    pub fn shows(&self, u: &Unit) -> bool {
        u.here() && (self.all_seeing || self.sim.sees(self.me, u))
    }
    pub fn sheet(&self, kind: KindId) -> Option<&Sheet> {
        self.sheets.get(usize::from(kind.0))?.as_ref()
    }
    fn begin(&mut self, sim: sg_contract::World, tale: Option<Tale>) {
        self.level.clone_from(&sim.level);
        self.sim = sim;
        self.tale = tale;
        self.events.clear();
        self.says.clear();
        self.played.clear();
        (self.part, self.ahead, self.speed) = (0.0, 0.0, 100);
        self.round += 1;
    }
}

/// What the program shows. `Paused` is the menu over the game.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Title,
    Play,
    Paused,
    Over,
}
/// Run condition for whatever only makes sense while there is a game on the screen.
pub fn in_game(mode: Res<Mode>) -> bool {
    *mode != Mode::Title
}

#[derive(Message, Clone, Debug)]
pub struct StartGame(pub Setup);
/// Key of a lesson or chapter of `sg-story`, and the number of the game.
#[derive(Message, Clone, Copy, Debug)]
pub struct StartChapter(pub &'static str, pub u64);
/// Slots 0 to 9; 0 is the quick save.
#[derive(Message, Clone, Copy, Debug)]
pub struct SaveGame(pub u8);
#[derive(Message, Clone, Copy, Debug)]
pub struct LoadGame(pub u8);
#[derive(Message, Clone, Copy, Debug)]
pub struct QuitToTitle;
/// Whether a save or load worked, for the HUD: key of a text.
#[derive(Message, Clone, Debug)]
pub struct Notice(pub String);

/// Where saves and options go; `None` for runs that play by themselves: they keep nothing.
#[derive(Resource, Clone, Debug, Default)]
pub struct Folder(pub Option<PathBuf>);
impl Folder {
    pub fn slot(&self, nr: u8) -> Option<PathBuf> {
        Some(self.0.as_ref()?.join(format!("save-{nr}.json")))
    }
    /// How far the chapter is, beside the world. Not there for other games.
    fn tale(&self, nr: u8) -> Option<PathBuf> {
        Some(self.0.as_ref()?.join(format!("save-{nr}.tale.json")))
    }
}

pub(crate) fn manage(
    mut game: ResMut<Game>,
    mut mode: ResMut<Mode>,
    folder: Res<Folder>,
    mut start: MessageReader<StartGame>,
    mut chapter: MessageReader<StartChapter>,
    mut save: MessageReader<SaveGame>,
    mut load: MessageReader<LoadGame>,
    mut quit: MessageReader<QuitToTitle>,
    mut notice: MessageWriter<Notice>,
) {
    for s in start.read() {
        let sim = sg_maps::start(&s.0, &game.rules);
        // Nobody at the screen: a game of computers to look at.
        game.all_seeing = s.0.seats.iter().all(|s| s.computer.is_some());
        game.begin(sim, None);
        *mode = Mode::Play;
    }
    for StartChapter(key, seed) in chapter.read() {
        let Some((sim, tale)) = sg_story::begin(key, *seed, &game.rules) else { continue };
        game.all_seeing = false;
        game.begin(sim, Some(tale));
        *mode = Mode::Play;
    }
    for s in save.read() {
        let done = folder.slot(s.0).is_some_and(|file| {
            let _ = file.parent().map(std::fs::create_dir_all);
            std::fs::write(file, sg_maps::save(&game.sim)).is_ok()
        });
        if let Some(file) = folder.tale(s.0).filter(|_| done) {
            // An old one must not tell its story in another game.
            let _ = match game.tale.as_ref().and_then(|t| serde_json::to_vec(t).ok()) {
                Some(tale) => std::fs::write(file, tale),
                None => std::fs::remove_file(file),
            };
        }
        notice.write(Notice(if done { "notice.saved" } else { "notice.save-failed" }.into()));
    }
    for l in load.read() {
        let read = folder.slot(l.0).and_then(|f| std::fs::read(f).ok()).ok_or(String::new()).and_then(|b| sg_maps::load(&b));
        match read {
            Ok(sim) => {
                let tale = folder.tale(l.0).and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok());
                game.begin(sim, tale);
                *mode = Mode::Play;
            }
            Err(_) => {
                notice.write(Notice("notice.load-failed".into()));
            }
        }
    }
    if quit.read().count() > 0 {
        *mode = Mode::Title;
    }
}

/// Lets the simulation catch up with the clock, at most three ticks a frame at normal speed.
pub(crate) fn tick(mut game: ResMut<Game>, mut mode: ResMut<Mode>, time: Res<Time>) {
    let game = &mut *game;
    game.events.clear();
    game.says.clear();
    if *mode != Mode::Play {
        return;
    }
    game.ahead += time.delta_secs().min(0.15) * game.speed as f32 / 100.0 * HZ as f32;
    while game.ahead >= 1.0 {
        game.ahead -= 1.0;
        let events = sg_sim::step(&mut game.sim, &game.rules);
        let says = game.tale.as_mut().map(|t| t.watch(&game.sim, &game.rules, &events)).unwrap_or_default();
        for say in says {
            match say {
                Say::Order(command) => {
                    game.played.push(command.clone());
                    game.sim.queue.push(command);
                }
                say => game.says.push(say),
            }
        }
        game.events.extend(events);
    }
    game.part = game.ahead;
    if game.sim.over.is_some() {
        *mode = Mode::Over;
    }
}
