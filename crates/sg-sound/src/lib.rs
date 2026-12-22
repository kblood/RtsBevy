//! Sounds and music, all made by ourselves from numbers when the program starts. Opens the device only when this run may be heard.
//!
//! `dsp` and `tape` make waves, `weapons`, `world`, `signals`, `voices` and `music` make things of them, `bank` is the table of all,
//! `choose` turns events into sounds; here they are played: where on the shore, how loud, not too many. `score` plays the music.
//! Owner: lane `sound`.

#![forbid(unsafe_code)]

mod bank;
mod choose;
mod dsp;
mod music;
mod score;
mod signals;
mod tape;
mod voices;
mod weapons;
mod world;

use bank::Cue;
use bevy::{
    audio::{AudioPlugin, SpatialScale, Volume},
    prelude::*,
};
use choose::{Ear, Play, Rank, chime};
use dsp::Chance;
use sg_contract::UnitId;
use sg_view::{Chosen, Eye, Game, Mode, Options, Rig, Ring, Screen, Show, place, pos_at};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Mutex, mpsc},
};

pub struct SoundPlugin;
impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        // Runs that play by themselves never touch the sound device.
        if app.world().get_resource::<Screen>().is_none_or(|s| s.automatic) {
            return;
        }
        if !app.is_plugin_added::<AudioPlugin>() {
            app.add_plugins(AudioPlugin::default());
        }
        // Two at work, so that neither the first shot nor the music has to wait for the other.
        let (send, made) = mpsc::channel();
        let rounds = send.clone();
        let sounds = move || bank::make_sounds(|cue, file| send.send((cue, file)).is_ok());
        let music = move || bank::make_rounds(|cue, file| rounds.send((cue, file)).is_ok());
        let begun = [
            std::thread::Builder::new().name("sounds".into()).spawn(sounds),
            std::thread::Builder::new().name("music".into()).spawn(music),
        ];
        for e in begun.iter().filter_map(|b| b.as_ref().err()) {
            warn!("no thread for making sounds: {e}");
        }
        app.insert_resource(Bank { made: Mutex::new(made), clips: HashMap::new() })
            .insert_resource(Mind::default())
            .insert_resource(score::Score::default())
            .add_systems(Update, (take_in, listen, score::conduct).chain().in_set(Show::Sound));
    }
}

/// Sounds come in from the threads that make them.
#[derive(Resource)]
pub(crate) struct Bank {
    made: Mutex<mpsc::Receiver<(Cue, Vec<u8>)>>,
    clips: HashMap<Cue, Vec<Handle<AudioSource>>>,
}
impl Bank {
    fn clip(&self, cue: Cue, dice: &mut Chance) -> Option<Handle<AudioSource>> {
        let takes = self.clips.get(&cue)?;
        takes.get(dice.below(takes.len())).cloned()
    }
    /// For those with one take.
    pub(crate) fn only(&self, cue: Cue) -> Option<Handle<AudioSource>> {
        self.clips.get(&cue)?.first().cloned()
    }
}

/// One sound that is being heard.
#[derive(Component)]
struct Sounding {
    cue: Cue,
    rank: Rank,
    loud: f32,
}

/// Sounds at a time, without the music, and how many of these each [`Rank`] may fill.
const MOST: usize = 24;
const ROOM: [usize; 4] = [12, 18, 22, MOST];
/// Nobody hears two of the same as two when they are nearer together; it only gets loud.
const APART: f64 = 0.04;
/// Between two chimes of a chapter: a goal, the next step and somebody who speaks often come in one tick.
const CHIME: f64 = 0.65;

#[derive(Resource)]
struct Mind {
    dice: Chance,
    /// When each sound was last begun.
    last: HashMap<Cue, f64>,
    round: u32,
    chosen: Vec<UnitId>,
    /// Orders of the player that have been answered.
    played: usize,
    next_answer: f64,
    next_work: f64,
    /// Chimes of the chapter that still wait, with how loud they are.
    chimes: VecDeque<(Cue, f32)>,
    next_chime: f64,
}
impl Default for Mind {
    fn default() -> Self {
        Mind {
            dice: Chance::new(4711),
            last: HashMap::new(),
            round: u32::MAX,
            chosen: Vec::new(),
            played: 0,
            next_answer: 0.0,
            next_work: 0.0,
            chimes: VecDeque::new(),
            next_chime: 0.0,
        }
    }
}

fn take_in(mut bank: ResMut<Bank>, mut sources: ResMut<Assets<AudioSource>>) {
    let bank = &mut *bank;
    let Ok(made) = bank.made.get_mut() else { return };
    while let Ok((cue, file)) = made.try_recv() {
        bank.clips.entry(cue).or_default().push(sources.add(AudioSource { bytes: file.into() }));
    }
}

/// Of the player's choice from 0 to 10: ears hear in powers.
pub(crate) fn loudness(choice: u8) -> f32 {
    (f32::from(choice.min(10)) / 10.0).powi(2)
}

fn listen(
    mut commands: Commands,
    bank: Res<Bank>,
    mut mind: ResMut<Mind>,
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    rig: Res<Rig>,
    chosen: Res<Chosen>,
    time: Res<Time<Real>>,
    eye: Query<&GlobalTransform, With<Eye>>,
    sounding: Query<(Entity, &Sounding)>,
    mut rings: MessageReader<Ring>,
) {
    let mind = &mut *mind;
    let now = time.elapsed_secs_f64();
    if mind.round != game.round {
        mind.round = game.round;
        mind.chosen.clear();
        mind.played = 0;
        mind.chimes.clear();
    }
    let mut dice = mind.dice.clone();
    let mut ear = Ear { world: &game.sim, rules: &game.rules, me: game.me, dice: &mut dice, out: Vec::new() };
    for ring in rings.read() {
        let (cue, loud) = match ring {
            Ring::Click => (Cue::Click, 0.42),
            Ring::Hover => (Cue::Hover, 0.12),
            Ring::Open => (Cue::Open, 0.36),
            Ring::Close => (Cue::Close, 0.34),
            Ring::Refused => (Cue::Refused, 0.4),
        };
        ear.play(cue, None, loud, 1.0, Rank::Signal);
    }
    if *mode == Mode::Title {
        mind.chimes.clear();
    } else {
        game.events.iter().for_each(|e| ear.hear(e));
        for (cue, loud) in game.says.iter().filter_map(|s| chime(s, game.sim.over.is_some())) {
            // Several lines at once are shown one after the other; one chime is enough for them.
            let sort = std::mem::discriminant(&cue);
            if mind.chimes.iter().all(|c| std::mem::discriminant(&c.0) != sort) {
                mind.chimes.push_back((cue, loud));
            }
        }
        if now >= mind.next_chime
            && let Some((cue, loud)) = mind.chimes.pop_front()
        {
            mind.next_chime = now + CHIME;
            ear.play(cue, None, loud, 1.0, Rank::Signal);
        }
    }
    if *mode == Mode::Play {
        answer(mind, &game, &chosen, &mut ear, now);
        if game.speed > 0 && now >= mind.next_work {
            mind.next_work = now + f64::from(ear.dice.between(0.22, 0.6));
            ear.work(pos_at(rig.focus), |at| game.known(at.tile()) == 2);
        }
    }
    let plays = ear.out;
    mind.dice = dice;
    if options.sound == 0 || plays.is_empty() {
        return;
    }

    // As loud as it is where the camera looks; nothing is heard out of the fog.
    let right = eye.single().map_or(Vec3::X, |t| *t.right());
    let near = 9.0 + rig.far * 0.35;
    let closeness = (30.0 / rig.far.max(1.0)).clamp(0.6, 1.3);
    let mut ready: Vec<(Play, f32)> = Vec::with_capacity(plays.len());
    for mut p in plays {
        let mut pan = 0.0;
        if let Some(at) = p.at {
            if game.known(at.tile()) != 2 {
                continue;
            }
            let mut from = place(at) - rig.focus;
            from.y = 0.0;
            pan = (from.dot(right) / near).clamp(-1.0, 1.0) * 0.8;
            p.loud *= closeness / (1.0 + from.length_squared() / (near * near));
        }
        if p.loud > 0.03 {
            ready.push((p, pan));
        }
    }
    ready.sort_by(|a, b| b.0.rank.cmp(&a.0.rank).then(b.0.loud.total_cmp(&a.0.loud)));

    let mut count: HashMap<Cue, usize> = HashMap::new();
    let mut heard_now: Vec<(Entity, Rank, f32)> = Vec::with_capacity(MOST);
    for (entity, s) in &sounding {
        *count.entry(s.cue).or_default() += 1;
        heard_now.push((entity, s.rank, s.loud));
    }
    let mut total = heard_now.len();
    // In a crowd everybody is a little quieter, so that the sum stays below what the device can do.
    let volume = loudness(options.sound) * 2.0 / (1.0 + total as f32 / 12.0).sqrt();
    for (p, pan) in ready {
        let (gap, most) = p.cue.limits();
        let same = count.entry(p.cue).or_default();
        if *same >= most || mind.last.get(&p.cue).is_some_and(|t| now - t < gap.max(APART)) {
            continue;
        }
        let Some(clip) = bank.clip(p.cue, &mut mind.dice) else { continue };
        if total >= ROOM[p.rank as usize] {
            // Only a signal pushes somebody out: the least of those below it.
            let least = heard_now
                .iter()
                .enumerate()
                .filter(|(_, h)| h.1 < Rank::Signal)
                .min_by(|a, b| a.1.1.cmp(&b.1.1).then(a.1.2.total_cmp(&b.1.2)));
            let Some((i, _)) = least.filter(|_| p.rank == Rank::Signal) else { continue };
            commands.entity(heard_now.swap_remove(i).0).try_despawn();
            total -= 1;
        }
        *same += 1;
        total += 1;
        mind.last.insert(p.cue, now);
        let pitch = p.pitch * if p.at.is_some() { mind.dice.between(0.94, 1.06) } else { 1.0 };
        commands.spawn((
            AudioPlayer::new(clip),
            heard(p.loud * volume, pitch, p.at.map(|_| pan)),
            ear_place(pan),
            Sounding { cue: p.cue, rank: p.rank, loud: p.loud },
        ));
    }
}

/// Those who were just chosen, or have just been sent, say something; not more often than one likes to hear.
fn answer(mind: &mut Mind, game: &Game, chosen: &Chosen, ear: &mut Ear, now: f64) {
    if mind.chosen != chosen.units {
        // Fewer than before is no choice: somebody fell.
        let new = chosen.units.iter().any(|id| !mind.chosen.contains(id)) || (chosen.units.len() == 1 && mind.chosen.len() != 2);
        mind.chosen.clone_from(&chosen.units);
        if new && now >= mind.next_answer {
            ear.chosen(&chosen.units, chosen.lead);
            mind.next_answer = now + 0.25;
        }
    }
    if game.played.len() != mind.played {
        let before = mind.played.min(game.played.len());
        mind.played = game.played.len();
        let last = game.played[before..].last();
        if let Some(c) = last.filter(|_| now >= mind.next_answer) {
            let many = ear.out.len();
            ear.ordered(&c.units, &c.what);
            if ear.out.len() > many {
                mind.next_answer = now + 0.6;
            }
        }
    }
}

/// Bevy's stereo is made for ears in the world. We have worked out side and distance ourselves, so the sound sits just in front of
/// ears at the origin (2 to each side; the scale halves it all), where only the side counts.
fn ear_place(pan: f32) -> Transform {
    Transform::from_xyz(2.0 * pan, 0.0, 2.0)
}
fn heard(loud: f32, speed: f32, pan: Option<f32>) -> PlaybackSettings {
    PlaybackSettings {
        // The two ears get about 0.4 each of what sits in the middle.
        volume: Volume::Linear(if pan.is_some() { loud * 2.2 } else { loud }),
        speed: speed.clamp(0.4, 2.5),
        spatial: pan.is_some(),
        spatial_scale: pan.map(|_| SpatialScale::new(0.5)),
        ..PlaybackSettings::DESPAWN
    }
}
