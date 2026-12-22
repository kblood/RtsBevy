//! A game to see again: how it began, and what the person at the screen ordered. Computers and chapters give their own orders anew,
//! so a chapter has to begin with [`crate::begin`] and its tale has to be watched as in the first game.

use crate::{ME, Tale, begin};
use serde::{Deserialize, Serialize};
use sg_contract::*;

/// Counts up when old recordings can no longer be read.
const REPLAY: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Start {
    Game(Setup),
    Chapter { key: String, seed: u64 },
}
impl Start {
    /// `None`: no such chapter.
    pub fn begin(&self, rules: &Rules) -> Option<(World, Option<Tale>)> {
        match self {
            Start::Game(setup) => Some((sg_maps::start(setup, rules), None)),
            Start::Chapter { key, seed } => begin(key, *seed, rules).map(|(w, tale)| (w, Some(tale))),
        }
    }
}

/// Why a file is no recording for this game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bad {
    Broken,
    /// Whole, but of a game with other rules, maps or chapters: it would go another way.
    Older,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replay {
    pub start: Start,
    /// Of the first world and the rules.
    stamp: u64,
    /// The recording reaches to this tick.
    pub until: u32,
    /// By tick. Only those of the person, never those of the chapter.
    orders: Vec<Command>,
}
impl Replay {
    /// `first`: the world as [`Start::begin`] made it.
    pub fn new(start: Start, first: &World, rules: &Rules) -> Replay {
        Replay { start, stamp: stamp(first, rules), until: first.tick, orders: Vec::new() }
    }
    pub fn note(&mut self, c: &Command) {
        self.orders.push(c.clone());
    }
    /// Whose turn it is in this tick; into `World::queue` before the step.
    pub fn due(&self, tick: u32) -> &[Command] {
        let from = self.orders.partition_point(|c| c.tick < tick);
        let to = self.orders.partition_point(|c| c.tick <= tick);
        &self.orders[from..to]
    }
    /// As a file: what happened up to this tick.
    pub fn write(&self, tick: u32) -> Vec<u8> {
        let mut r = self.clone();
        r.until = tick;
        // One given while the clock stood still belongs to the next tick; the save holds it, too.
        r.orders.retain(|c| c.tick <= tick + 1);
        serde_json::to_vec(&(REPLAY, r)).unwrap_or_default()
    }
    /// The recording with the world and the tale it begins with.
    pub fn read(bytes: &[u8], rules: &Rules) -> Result<(Replay, World, Option<Tale>), Bad> {
        // The number alone first: the rest of an old one may not even have the right shape.
        let (version, _): (u32, serde::de::IgnoredAny) = serde_json::from_slice(bytes).map_err(|_| Bad::Broken)?;
        if version != REPLAY {
            return Err(Bad::Older);
        }
        let (_, r): (u32, Replay) = serde_json::from_slice(bytes).map_err(|_| Bad::Broken)?;
        if !r.orders.is_sorted_by_key(|c| c.tick) || r.orders.iter().any(|c| c.by != ME) {
            return Err(Bad::Broken);
        }
        let (w, tale) = r.start.begin(rules).ok_or(Bad::Older)?;
        if stamp(&w, rules) != r.stamp {
            return Err(Bad::Older);
        }
        Ok((r, w, tale))
    }
}

/// FNV-1a.
fn stamp(w: &World, rules: &Rules) -> u64 {
    let rules = format!("{rules:?}");
    let bytes = sg_maps::save(w);
    bytes.iter().chain(rules.as_bytes()).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chapter_begins_with_its_stage() {
        let rules = sg_rules::rules();
        for c in crate::chapters() {
            let start = Start::Chapter { key: c.key.into(), seed: 5 };
            let (w, _) = start.begin(&rules).expect("a chapter");
            let mut r = Replay::new(start, &w, &rules);
            let order = |tick| Command { tick, by: ME, units: Vec::new(), what: What::Stop };
            (1..4).for_each(|t| r.note(&order(t)));
            let (back, again, tale) = Replay::read(&r.write(2), &rules).expect("a recording can be read");
            assert_eq!(sg_maps::save(&w), sg_maps::save(&again));
            assert_eq!(tale.and_then(|t| t.chapter()).map(|c| c.key), Some(c.key));
            assert_eq!((back.until, back.due(2)), (2, &[order(2)][..]));
        }
    }
    #[test]
    fn old_and_broken_files_are_refused() {
        let rules = sg_rules::rules();
        let start = Start::Game(sg_maps::usual("twinbay", 1));
        let (w, _) = start.begin(&rules).expect("a game");
        let mut r = Replay::new(start, &w, &rules);
        let whole = r.write(9);
        let bad = |bytes: &[u8]| Replay::read(bytes, &rules).err();
        assert_eq!(bad(&whole), None);
        assert_eq!(bad(b""), Some(Bad::Broken));
        assert_eq!(bad(&whole[..whole.len() / 2]), Some(Bad::Broken));
        assert_eq!(bad(b"[0,{}]"), Some(Bad::Older));
        r.start = Start::Chapter { key: "gone".into(), seed: 1 };
        assert_eq!(bad(&r.write(9)), Some(Bad::Older));
        r.stamp ^= 1;
        r.start = Start::Game(sg_maps::usual("twinbay", 1));
        assert_eq!(bad(&r.write(9)), Some(Bad::Older));
    }
}
