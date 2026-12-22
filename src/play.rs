//! Plays without a window and takes pictures, for the farm: a fixed 30 frames a second of game time, as fast as the card draws.
//! Each picture looks at something worth seeing, and every seat has a computer. More arguments than main.rs knows of:
//! `--shots whole,base,fight,unit:mule,row:0-9,at:24:20:18:0.3:0.9` what to look at in turn (see [`Look`]; without it by level),
//! `--skip <seconds>` plays so long without drawing first, `--peoples rig,brine` and `--skills calm,sharp` for the seats in order,
//! `--coarse` long steps between two pictures and small ones only just before each: for computers without a graphics card.
//! `--chapter <key>` plays a lesson or chapter instead, with nobody in the first seat (and without `--skip`).
//! `--title` stays on the start screen; `--hands "<script>"` lets scripted hands play the first seat with mouse and keys (see
//! `hands.rs`), which also take pictures of their own and move the camera; with `--skip` a computer builds the base they find.
//!
//! Owner: lane `play`.

mod listen;
mod look;

pub use listen::ear;

use crate::hands::{Hands, HandsPlugin};
use bevy::{
    log::Level,
    prelude::*,
    render::renderer::RenderAdapterInfo,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
};
use look::{Look, base, looks_named, looks_of, rows, stand};
use sg_contract::{HZ, People, Setup, Skill, Unit, UnitId};
use sg_sim::check::Watch;
use sg_view::{Eye, Game, Mode, Rig, Screen, Show, StartChapter, StartGame};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    time::{Duration, Instant},
};

pub(crate) use look::{foot, on_ground, tall};

pub struct PlayPlugin {
    pub start: StartGame,
    pub out: PathBuf,
    /// Game time in all, and between two pictures.
    pub seconds: f32,
    pub every: f32,
}

#[derive(Resource)]
struct Run {
    start: StartGame,
    chapter: Option<StartChapter>,
    out: PathBuf,
    seconds: f32,
    every: f32,
    frames: u32,
    /// Seconds of game time drawn so far.
    clock: f32,
    /// How long this frame is, and whether it may be longer than a thirtieth of a second.
    step: f32,
    coarse: bool,
    taken: u32,
    /// Which picture the camera stands for. It stays until the last one is safely taken.
    aimed: u32,
    skip: u32,
    looks: Vec<Look>,
    names: Vec<String>,
    /// Whom the camera follows for this picture.
    whom: Option<UnitId>,
    /// Milliseconds of real time between two frames, and of each tick that was skipped.
    times: Vec<f32>,
    ticks: Vec<f32>,
    last: Option<Instant>,
    busy: u32,
    /// How many pictures of the hands are known.
    seen: usize,
    /// Frames since the time was up.
    ending: u32,
    title: bool,
    /// Nothing more to look at: ends before its time.
    done: bool,
    /// What must always be true and wasn't: by sort, how often, when first, what.
    watch: Watch,
    broken: BTreeMap<String, (u32, u32, String)>,
}
const FRAMES: f32 = 30.0;
/// With `--coarse`: one frame far from a picture, one near it, and how near that is. In seconds.
const LONG: f32 = 0.15;
const SHORT: f32 = 0.1;
const NEAR: f32 = 0.8;
/// Frames for loading models before the game starts, and for the last pictures to be written.
const LOAD: u32 = 90;
const LAST: u32 = 30;
/// These frames after the start and after a picture do not count: pipelines are made, the picture is read back.
const WARM: u32 = 45;
const AFTER_SHOT: u32 = 4;

impl Plugin for PlayPlugin {
    fn build(&self, app: &mut App) {
        let _ = std::fs::create_dir_all(&self.out);
        let args: Vec<String> = std::env::args().skip(1).collect();
        let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
        let mut looks = value("--shots").map(|s| looks_named(s)).unwrap_or_default();
        if looks.is_empty() {
            looks = looks_of(&self.start.0.level);
        }
        let script = value("--hands");
        let chapter = value("--chapter").and_then(|key| sg_story::chapter(key)).map(|c| StartChapter(c.key, self.start.0.seed));
        // Whoever skips ticks would also skip what the story says.
        let skip = value("--skip").filter(|_| chapter.is_none()).and_then(|s| s.parse().ok()).unwrap_or(0);
        let mut start = self.start.clone();
        seats(&mut start.0, value("--peoples"), value("--skills"), script.is_some() && skip == 0);
        if let Some(script) = script {
            app.insert_resource(Hands::new(script, self.out.clone())).add_plugins(HandsPlugin);
        }
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / FRAMES)))
            .insert_resource(Run {
                start,
                chapter,
                out: self.out.clone(),
                seconds: self.seconds,
                // Hands take their own pictures, unless both are asked for.
                every: if script.is_some() && value("--every").is_none() { f32::INFINITY } else { self.every.max(0.2) },
                frames: 0,
                clock: 0.0,
                step: 1.0 / FRAMES,
                coarse: args.iter().any(|a| a == "--coarse"),
                taken: 0,
                aimed: 0,
                skip,
                looks,
                names: Vec::new(),
                whom: None,
                times: Vec::new(),
                ticks: Vec::new(),
                last: None,
                busy: 0,
                seen: 0,
                ending: 0,
                title: args.iter().any(|a| a == "--title"),
                done: false,
                watch: Watch::default(),
                broken: BTreeMap::new(),
            })
            .add_systems(Update, run.before(Show::Sim))
            // After sg-control, which keeps the camera within what a player may do.
            .add_systems(Update, aim.after(Show::Control).before(Show::World));
    }
}

/// Who plays. Where nobody builds (`arena`, `showcase`) the level itself says who does what.
fn seats(setup: &mut Setup, people: Option<&String>, skills: Option<&String>, person: bool) {
    let skills: Vec<Skill> = skills
        .into_iter()
        .flat_map(|s| s.split(','))
        .map(|s| match s.trim() {
            "calm" => Skill::Calm,
            "sharp" => Skill::Sharp,
            _ => Skill::Even,
        })
        .collect();
    for (nr, word) in people.into_iter().flat_map(|p| p.split(',')).enumerate() {
        let people = match word.trim() {
            "rig" => People::Rig,
            "brine" => People::Brine,
            "vit" => People::Vit,
            _ => {
                eprintln!("--peoples: don't know {word:?}");
                continue;
            }
        };
        if let Some(seat) = setup.seats.get_mut(nr) {
            seat.people = people;
        }
    }
    if !to_look_at(&setup.level) {
        for (nr, seat) in setup.seats.iter_mut().enumerate() {
            let skill = skills.get(nr).or(skills.last()).copied().unwrap_or_default();
            seat.computer = (nr > 0 || !person).then_some(skill);
        }
    }
}
fn to_look_at(level: &str) -> bool {
    sg_maps::levels().iter().any(|l| l.key == level && l.seats == 0)
}

fn run(
    mut run: ResMut<Run>,
    mut commands: Commands,
    screen: Res<Screen>,
    mut game: ResMut<Game>,
    mut time: ResMut<TimeUpdateStrategy>,
    mut cameras: Query<&mut Camera>,
    mut hands: Option<ResMut<Hands>>,
    adapter: Option<Res<RenderAdapterInfo>>,
    mut start: MessageWriter<StartGame>,
    mut tell: MessageWriter<StartChapter>,
    mut exit: MessageWriter<AppExit>,
) {
    let run = &mut *run;
    run.frames += 1;
    if run.frames < LOAD {
        // Drawing nothing yet: give the loader threads some real time.
        std::thread::sleep(Duration::from_millis(15));
    }
    if run.frames == LOAD && !run.title {
        match run.chapter {
            Some(chapter) => {
                tell.write(chapter);
            }
            None => {
                start.write(run.start.clone());
            }
        }
    }
    let since = run.frames.saturating_sub(LOAD);
    if since == 0 {
        return;
    }
    if since == 1 && !run.title {
        begin(run, &mut game, hands.is_some());
    }
    look_after(run, &game);
    if let Some(hands) = &mut hands
        && !hands.go
    {
        hands.go = true;
    }

    let now = Instant::now();
    if let Some(last) = run.last.replace(now)
        && since > WARM
        && run.busy == 0
    {
        run.times.push(now.duration_since(last).as_secs_f32() * 1000.0);
    }
    run.busy = run.busy.saturating_sub(1);
    if run.busy == 0 && run.aimed != run.taken {
        (run.aimed, run.whom) = (run.taken, None);
    }

    run.clock += run.step;
    let next = (run.taken + 1) as f32 * run.every;
    let due = run.clock + 0.001 >= next;
    let over = run.done || run.clock > run.seconds + 0.001;
    if due
        && !over
        && let Some(image) = &screen.image
    {
        let look = run.look();
        run.taken += 1;
        let caption = caption(run, &game, &look);
        run.names.push(caption);
        run.busy = AFTER_SHOT;
        let file = run.out.join(format!("{:02}.png", run.taken));
        commands.spawn(Screenshot::image(image.clone())).observe(save_to_disk(file));
    }
    // Pictures the hands took since the last frame: keep drawing until they are saved.
    if let Some(hands) = &hands
        && hands.shots.len() > run.seen
    {
        (run.seen, run.busy) = (hands.shots.len(), AFTER_SHOT);
    }
    if run.coarse {
        let left = if due { run.every } else { next - run.clock };
        let left = left.min(hands.as_ref().and_then(|h| h.next()).unwrap_or(f32::INFINITY));
        run.step = if left > NEAR + LONG { LONG } else { SHORT };
        *time = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(run.step));
        // Far from a picture nothing is drawn at all.
        for mut camera in &mut cameras {
            let on = run.step < LONG || due || run.busy > 0;
            if camera.is_active != on {
                camera.is_active = on;
            }
        }
    }
    run.ending += u32::from(over);
    if run.ending > LAST {
        if let Some(hands) = &hands {
            run.taken += hands.shots.len() as u32;
            run.names.extend(hands.shots.iter().cloned());
        }
        let notes = hands.as_ref().map(|h| h.notes.clone()).unwrap_or_default();
        let fine = report(run, &game, &screen, adapter.as_deref(), &notes) && run.taken > 0;
        exit.write(if fine { AppExit::Success } else { AppExit::error() });
    }
}

/// The game has just been laid out: plays the time nobody wants to see.
fn begin(run: &mut Run, game: &mut Game, hands: bool) {
    while game.sim.tick < run.skip * HZ && game.sim.over.is_none() {
        let before = Instant::now();
        sg_sim::step(&mut game.sim, &game.rules);
        run.ticks.push(before.elapsed().as_secs_f32() * 1000.0);
        look_after(run, game);
    }
    if hands {
        // The computer built the base for the hands; from now on they play.
        if let Some(player) = game.sim.players.first_mut() {
            player.computer = None;
        }
        game.all_seeing = false;
    }
    if run.skip > 0 {
        // Whoever draws has missed all that; this lets them begin anew.
        game.round += 1;
    }
}

/// Is the world still sound? `Watch` itself passes over most ticks.
fn look_after(run: &mut Run, game: &Game) {
    for fault in run.watch.look(&game.sim, &game.rules) {
        let sort = fault.split(':').next().unwrap_or_default().to_owned();
        run.broken.entry(sort).or_insert((0, game.sim.tick, fault)).0 += 1;
    }
}

fn caption(run: &Run, game: &Game, look: &Look) -> String {
    let sim = &game.sim;
    let key = |id: &UnitId| sim.units.get(*id).map_or("", |u| game.rules.kind(u.kind).key);
    let what = match look {
        Look::Row(n) => rows(game).get(*n).map(|r| r.units.iter().map(key).collect::<Vec<_>>().join(" ")),
        _ => run.whom.as_ref().map(|id| key(id).to_owned()),
    };
    let tide = if sim.tide.high { "high" } else { "low" };
    format!("{:02}.png: {look:?} {} at tick {}, tide {tide}", run.taken, what.unwrap_or_default(), sim.tick)
}

/// Writes `smoke.json`; false when that didn't work.
fn report(run: &mut Run, game: &Game, screen: &Screen, adapter: Option<&RenderAdapterInfo>, notes: &[String]) -> bool {
    let sim = &game.sim;
    let players: Vec<serde_json::Value> = sim
        .player_ids()
        .map(|id| {
            let p = sim.player(id);
            let mut kinds: BTreeMap<&str, u32> = BTreeMap::new();
            let mine = |u: &&Unit| u.player == id && u.gone.is_none();
            for u in sim.units.iter().map(|(_, u)| u).filter(mine) {
                *kinds.entry(game.rules.kind(u.kind).key).or_default() += 1;
            }
            serde_json::json!({
                "people": p.people, "team": p.team, "computer": p.computer, "salt": p.salt, "glow": p.glow, "room": [p.room_used, p.room],
                "lost": p.lost, "made": p.tally.made, "killed": p.tally.killed, "units": kinds,
            })
        })
        .collect();
    let (errors, warnings) = (listen::heard(Level::ERROR), listen::heard(Level::WARN));
    let broken: Vec<String> = run.broken.values().map(|(times, tick, what)| format!("{times}x, first at tick {tick}: {what}")).collect();
    let report = serde_json::json!({
        "schema": "rts-bevy.smoke.v1", "pass": run.taken > 0 && errors.is_empty() && run.broken.is_empty(), "pictures": run.names, "notes": notes,
        "errors": errors, "warnings": warnings, "broken": broken,
        "level": game.level, "seed": sim.seed, "tick": sim.tick, "print": format!("{:016x}", sg_sim::print_of(sim)), "over": sim.over,
        "units": sim.units.len(), "wrecks": sim.wrecks.len(), "shots": sim.shots.len(), "players": players,
        "adapter": adapter.map(|a| a.name.clone()), "backend": adapter.map(|a| format!("{:?}", a.backend)),
        "size": [screen.size.x, screen.size.y],
        "frame_ms": spread(&mut run.times), "skipped_tick_ms": spread(&mut run.ticks),
    });
    println!("{report:#}");
    std::fs::write(run.out.join("smoke.json"), format!("{report:#}")).is_ok()
}
fn spread(times: &mut [f32]) -> serde_json::Value {
    times.sort_by(f32::total_cmp);
    let at = |hundredths: usize| times.get((times.len() * hundredths / 100).min(times.len().saturating_sub(1))).copied();
    let mean = times.iter().sum::<f32>() / times.len().max(1) as f32;
    serde_json::json!({ "many": times.len(), "mean": mean, "median": at(50), "p95": at(95), "p99": at(99), "most": times.last() })
}

impl Run {
    fn look(&self) -> Look {
        self.looks.get(self.aimed as usize % self.looks.len().max(1)).cloned().unwrap_or(Look::Whole)
    }
    /// How often the same look was taken before.
    fn again(&self, look: &Look) -> usize {
        (0..self.aimed as usize).filter(|i| self.looks.get(i % self.looks.len().max(1)) == Some(look)).count()
    }
}

fn aim(
    mut run: ResMut<Run>,
    mut game: ResMut<Game>,
    mode: Res<Mode>,
    mut rig: ResMut<Rig>,
    hands: Option<Res<Hands>>,
    mut eye: Query<&mut Transform, With<Eye>>,
) {
    if *mode == Mode::Title || hands.is_some() {
        return;
    }
    // Also where the level itself gives some seats to nobody.
    if !game.all_seeing {
        game.all_seeing = true;
    }
    let look = run.look();
    let rows_only = || run.looks.iter().all(|l| matches!(l, Look::Whole | Look::Row(_)));
    if matches!(look, Look::Row(n) if n > 0 && n >= rows(&game).len()) || run.aimed as usize >= run.looks.len() && rows_only() {
        run.done = true;
    }
    let nr = run.again(&look);
    let found = stand(&game, &look, nr, &mut run.whom).or_else(|| base(&game, 0));
    let Some(at) = found.or_else(|| stand(&game, &Look::Whole, 0, &mut None)) else { return };
    (rig.focus, rig.far, rig.yaw, rig.pitch) = (at.focus, at.far, at.yaw, at.pitch);
    let back = Quat::from_rotation_y(at.yaw) * Vec3::new(0.0, at.pitch.sin(), at.pitch.cos());
    for mut eye in &mut eye {
        *eye = Transform::from_translation(at.focus + back * at.far).looking_at(at.focus, Vec3::Y);
    }
}
