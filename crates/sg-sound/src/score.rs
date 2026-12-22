//! What goes round: the shore, and the music of the player's people in two layers whose loudness follows the game.

use crate::{Bank, bank::Cue, choose::side_of, loudness};
use bevy::{audio::Volume, prelude::*};
use sg_contract::{Event, HZ, Pos};
use sg_view::{Game, Mode, Options, Rig};

/// One round that is being played, and how loud it is now (0 to 1).
#[derive(Component)]
pub(crate) struct Layer {
    cue: Cue,
    loud: f32,
}

#[derive(Resource, Default)]
pub(crate) struct Score {
    /// How much of a fight there is, 0 to 1.
    fight: f32,
}

pub(crate) fn conduct(
    mut commands: Commands,
    bank: Res<Bank>,
    mut score: ResMut<Score>,
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    rig: Res<Rig>,
    time: Res<Time<Real>>,
    mut layers: Query<(Entity, &mut Layer, Option<&mut AudioSink>)>,
) {
    let passed = time.delta_secs().min(0.1);
    // A fight is felt at once and forgotten slowly.
    let playing = *mode == Mode::Play;
    let more = if playing { blows(&game, &rig) * 0.035 } else { 0.0 };
    score.fight = (score.fight + more - passed * if playing { 0.08 } else { 0.5 }).clamp(0.0, 1.0);
    let hot = (score.fight * 1.7 - 0.3).clamp(0.0, 1.0);

    let title = *mode == Mode::Title;
    let side = game.sim.players.get(usize::from(game.me.0)).map_or(crate::voices::Side::Rig, |p| side_of(p.people));
    let quiet = match *mode {
        Mode::Title | Mode::Play => 1.0,
        Mode::Paused => 0.45,
        Mode::Over => 0.6,
    };
    let sea = 0.32 + 0.5 * (game.sim.tide.level as f32 / 1000.0).clamp(0.0, 1.0);
    // Equal power: the sum stays as loud while one gives way to the other.
    let part = hot * std::f32::consts::FRAC_PI_2;
    let wanted: [(Cue, f32); 3] = if title {
        [(Cue::Title, 1.0), (Cue::Shore, 0.2), (Cue::Shore, 0.2)]
    } else {
        [(Cue::Calm(side), quiet * (0.12 + 0.88 * part.cos())), (Cue::Fight(side), quiet * part.sin()), (Cue::Shore, sea * quiet)]
    };

    let (music, sound) = (loudness(options.music), loudness(options.sound));
    let ease = (passed * 1.1).min(1.0);
    let mut there = [false; 3];
    for (entity, mut layer, sink) in &mut layers {
        let want = wanted.iter().position(|w| w.0 == layer.cue);
        if let Some(i) = want {
            there[i] = true;
        }
        let to = want.map_or(0.0, |i| wanted[i].1);
        layer.loud += (to - layer.loud) * ease;
        if want.is_none() && layer.loud < 0.01 {
            commands.entity(entity).despawn();
        } else if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(layer.loud * if layer.cue == Cue::Shore { sound } else { music }));
        }
    }
    // Both layers of a piece begin in the same moment, or they would not fit: the first waits until the second has been made.
    let clips = wanted.map(|(cue, _)| bank.only(cue));
    let ready = title || clips[0].is_some() && clips[1].is_some();
    let mut begun: Option<Cue> = None;
    for (i, clip) in clips.into_iter().enumerate() {
        let cue = wanted[i].0;
        let waits = cue != Cue::Shore && !ready;
        if there.iter().zip(&wanted).any(|(t, w)| *t && w.0 == cue) || begun == Some(cue) || waits {
            continue;
        }
        if let Some(clip) = clip {
            begun = Some(cue);
            commands.spawn((AudioPlayer::new(clip), PlaybackSettings::LOOP.with_volume(Volume::SILENT), Layer { cue, loud: 0.0 }));
        }
    }
}

/// Shots, hits and falls of this frame that concern the player: its own ones anywhere, others where it looks. Not more for a game that
/// runs faster.
fn blows(game: &Game, rig: &Rig) -> f32 {
    let focus = sg_view::pos_at(rig.focus);
    let near = |at: Pos| at.dist(focus) < 14 * sg_contract::ONE && game.known(at.tile()) == 2;
    let mine = |id| game.sim.units.get(id).is_some_and(|u| u.player == game.me);
    let sum: f32 = game
        .events
        .iter()
        .map(|e| match e {
            Event::Shot { player, from, .. } if *player == game.me || near(*from) => 0.6,
            Event::Hit { on, at, .. } if on.is_some_and(mine) || near(*at) => 0.6,
            Event::Fell { player, at, .. } if *player == game.me || near(*at) => 3.0,
            Event::Alarm { player, .. } if *player == game.me => 6.0,
            _ => 0.0,
        })
        .sum();
    // Large armies are no louder than this; at 60 frames a second about a third of them hold a tick.
    (sum * 100.0 / game.speed.max(50) as f32).min(120.0 / HZ as f32)
}
