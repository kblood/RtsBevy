//! Every sound of the game in one table, and how it is made.

use crate::{dsp::*, music, signals as s, voices as v, weapons, world as w};
use v::{Mood, Side, Throat};
use weapons::Gun;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    // Everywhere.
    Click,
    Hover,
    Open,
    Close,
    Refused,
    Built(Side),
    Learnt(Side),
    Alarm(Side),
    Gong,
    Won,
    Lost,
    TideIn,
    TideOut,
    /// Chapters: who begins to speak (`None`: the moon), and how it goes.
    Speaks(Option<Side>),
    Reached,
    NextStep,
    ChapterWon,
    ChapterLost,
    // Somewhere.
    Say(Throat, u8, Mood),
    House(Side),
    Shoot(Gun),
    Hit(Gun),
    Skin(Side),
    Shield,
    Fall(Side, u8),
    Collapse(Side),
    Made(Side),
    Placed(Side),
    Torn,
    Harvest(Side),
    Brought(Side),
    Glow(Side),
    Busy(Side),
    Empty,
    Pack,
    Unpack,
    Bail,
    Restart,
    Wrecked,
    Whistle,
    Rocket,
    Hook,
    SetUp(Side),
    SetDown(Side),
    Hatch,
    Moult,
    Ink,
    Grab,
    Gulp,
    Conch,
    /// Place in [`w::MIXES`].
    Fuse(u8),
    Shatter,
    Focus(u8),
    Step,
    Images,
    Sweep,
    Crackle,
    // Rounds.
    Shore,
    Title,
    Calm(Side),
    Fight(Side),
}

/// Hands every cue over with its takes, in the order in which they are wanted: buttons first.
fn each(mut row: impl FnMut(Cue, u32, &dyn Fn(u32) -> Wave) -> bool) -> bool {
    use Cue::*;
    let first: [(Cue, u32, fn(u32) -> Wave); 5] =
        [(Click, 1, s::click), (Hover, 1, s::hover), (Open, 1, s::open), (Close, 1, s::close), (Refused, 1, s::refused)];
    let single: [(Cue, u32, fn(u32) -> Wave); 30] = [
        (TideIn, 1, w::tide_in),
        (TideOut, 1, w::tide_out),
        (Shield, 3, weapons::shield),
        (Shatter, 3, w::shatter),
        (Torn, 1, w::torn),
        (Empty, 1, w::empty),
        (Pack, 2, |i| w::pack(false, i)),
        (Unpack, 2, |i| w::pack(true, i)),
        (Bail, 1, w::bail),
        (Restart, 1, w::restart),
        (Wrecked, 2, w::wrecked),
        (Whistle, 1, w::whistle),
        (Rocket, 1, w::rocket),
        (Hook, 1, w::hook),
        (Hatch, 1, w::hatch),
        (Moult, 2, w::moult),
        (Ink, 1, w::ink),
        (Grab, 1, w::grab),
        (Gulp, 1, w::gulp),
        (Conch, 1, w::conch),
        (Step, 1, w::step),
        (Images, 1, w::images),
        (Sweep, 1, w::sweep),
        (Crackle, 3, w::crackle),
        (Gong, 1, s::gong),
        (Won, 1, s::won),
        (Reached, 1, s::reached),
        (NextStep, 1, s::next_step),
        (ChapterWon, 1, s::chapter_won),
        (ChapterLost, 1, s::chapter_lost),
    ];
    first.iter().all(|(cue, takes, make)| row(*cue, *takes, make))
        // Chapters begin with somebody who speaks.
        && [None, Some(Side::Rig), Some(Side::Brine), Some(Side::Vit)].iter().all(|x| row(Speaks(*x), 1, &|i| s::speaks(*x, i)))
        && Throat::ALL.iter().all(|t| {
            // People are all of one size; the rules give them different pitches.
            let sizes = if *t == Throat::Hum { 0..1 } else { 0..3 };
            sizes.into_iter().all(|size| {
                Mood::ALL
                    .iter()
                    .filter(|m| **m != Mood::Falling || *t == Throat::Hum)
                    .all(|m| row(Say(*t, size, *m), m.takes(), &|i| v::answer(*t, size, *m, i)))
            })
        })
        && Side::ALL.iter().all(|x| {
            let x = *x;
            row(House(x), 2, &|i| v::house(x, i))
                && row(Harvest(x), 3, &|i| w::harvest(x, i))
                && row(Brought(x), 3, &|i| w::brought(x, i))
                && row(Placed(x), 2, &|i| w::placed(x, i))
                && row(Built(x), 1, &|i| s::built(x, i))
                && row(Made(x), 1, &|i| s::made(x, i))
                && row(Busy(x), 3, &|i| w::busy(x, i))
                && row(Glow(x), 2, &|i| w::glow(x, i))
                && row(Alarm(x), 1, &|i| s::alarm(x, i))
                && row(Skin(x), 3, &|i| weapons::skin(x, i))
        })
        && Gun::ALL
            .iter()
            .all(|g| row(Shoot(*g), g.takes(), &|i| weapons::shoot(*g, i)) && row(Hit(*g), g.takes(), &|i| weapons::hit(*g, i)))
        && Side::ALL.iter().all(|x| {
            let x = *x;
            (0..3).all(|size| row(Fall(x, size), 3 - u32::from(size) / 2, &|i| weapons::fall(x, size, i)))
                && row(Collapse(x), 2, &|i| weapons::collapse(x, i))
                && row(Learnt(x), 1, &|i| s::learnt(x, i))
                && row(SetUp(x), 1, &|i| w::set_up(x, true, i))
                && row(SetDown(x), 1, &|i| w::set_up(x, false, i))
        })
        && single.iter().all(|(cue, takes, make)| row(*cue, *takes, make))
        && row(Lost, 1, &s::lost)
        && (0..w::MIXES.len() as u8).all(|mix| row(Fuse(mix), 1, &|i| w::fuse(mix, i)))
        && (0..3).all(|on| row(Focus(on), 1, &|i| w::focus(on, i)))
}
/// What goes round. The first piece of a game waits for both its layers, so they are made in pairs.
const ROUNDS: [(Cue, fn() -> Wave); 8] = [
    (Cue::Title, music::title),
    (Cue::Shore, music::shore),
    (Cue::Calm(Side::Rig), music::rig_calm),
    (Cue::Fight(Side::Rig), music::rig_fight),
    (Cue::Calm(Side::Brine), music::brine_calm),
    (Cue::Fight(Side::Brine), music::brine_fight),
    (Cue::Calm(Side::Vit), music::vit_calm),
    (Cue::Fight(Side::Vit), music::vit_fight),
];

/// Makes all sounds one after another and hands each over as a WAV file, until nobody wants them any more.
pub fn make_sounds(mut give: impl FnMut(Cue, Vec<u8>) -> bool) {
    each(|cue, takes, make| (0..takes).all(|take| give(cue, wav(&even(make(take), RATE), RATE, 1))));
}
/// The same for music and the shore: two sides, and level already.
pub fn make_rounds(mut give: impl FnMut(Cue, Vec<u8>) -> bool) {
    let _ = ROUNDS.iter().all(|(cue, make)| give(*cue, wav(&make(), MUSIC, 2)));
}

impl Cue {
    /// Seconds until the same may be heard again, never below 0.04, and how many of it at a time.
    pub fn limits(self) -> (f64, usize) {
        match self {
            Cue::Shoot(Gun::Beam | Gun::Pile | Gun::Bomb) | Cue::Hit(Gun::Pile | Gun::Bomb | Gun::Pearl) => (0.09, 3),
            Cue::Shoot(Gun::Flame | Gun::Fire) => (0.14, 3),
            Cue::Shoot(_) | Cue::Hit(_) => (0.05, 4),
            Cue::Skin(_) | Cue::Shield => (0.07, 3),
            Cue::Fall(..) => (0.06, 4),
            Cue::Say(..) => (0.1, 2),
            Cue::Harvest(_) | Cue::Busy(_) | Cue::Glow(_) | Cue::Brought(_) => (0.15, 2),
            Cue::Hover => (0.04, 2),
            Cue::Click | Cue::Open | Cue::Close => (0.04, 3),
            Cue::Refused => (0.35, 1),
            Cue::Alarm(_) => (6.0, 1),
            Cue::Gong | Cue::TideIn | Cue::TideOut | Cue::Won | Cue::Lost => (2.0, 1),
            Cue::Built(_) | Cue::Learnt(_) | Cue::Made(_) => (0.4, 1),
            Cue::Speaks(_) | Cue::Reached | Cue::NextStep | Cue::ChapterWon | Cue::ChapterLost => (0.4, 1),
            Cue::Wrecked => (0.25, 2),
            _ => (0.1, 2),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing clips, nothing is silent, all are about equally loud to an ear. `examples/listen.rs` prints the numbers.
    #[test]
    fn every_sound_is_heard_and_none_clips() {
        let check = |round: bool, cue: Cue, file: Vec<u8>| {
            let wave: Wave = file[44..].chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32_000.0).collect();
            let peak = wave.iter().fold(0.0f32, |a, x| a.max(x.abs()));
            assert!(peak < 0.75, "{cue:?} reaches {peak}");
            if round {
                // Both ends join: no larger step there than anywhere else.
                let usual = wave.windows(3).map(|w| (w[2] - w[0]).abs()).fold(0.0, f32::max);
                assert!((wave[wave.len() - 2] - wave[0]).abs() <= usual, "{cue:?} clicks");
            } else {
                assert!(ear(&wave, RATE) > -30.0, "{cue:?} is too quiet");
            }
            true
        };
        make_sounds(|cue, file| check(false, cue, file));
        make_rounds(|cue, file| check(true, cue, file));
    }
}
