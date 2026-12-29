//! Follows a chapter through the ticks: what is reached, who says something now, which waves go out. Never writes the world.

use crate::{Chapter, Deed, Face, ME, Want, When, Who, chapter, stage::GUARD};
use serde::{Deserialize, Serialize};
use sg_contract::*;

/// Between two steps, so that one sees that something was reached.
const BREATH: u32 = secs(2);
/// From the last goal to the end of the game: time for the last words.
const CURTAIN: u32 = secs(12);

/// What a tick of the story asks of the game around it.
#[derive(Clone, Debug, PartialEq)]
pub enum Say {
    /// Somebody speaks; about so many seconds long.
    Line {
        who: Face,
        words: Words,
        secs: u32,
    },
    /// Into `World::queue`, as it is.
    Order(Command),
    /// Number of the goal in [`Chapter::goals`].
    Reached(usize),
    /// New goals are open.
    Step(u8),
    Won,
    Lost,
}
/// A row of the list on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoalNow {
    pub nr: usize,
    pub text: Words,
    /// `have` of `need`; seconds when `clock`.
    pub have: i32,
    pub need: i32,
    pub clock: bool,
    pub done: bool,
    pub extra: bool,
    /// For a mark on the map: the middle and how far round it, in parts.
    pub place: Option<(Pos, i32)>,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
struct Score {
    /// How much so far; ticks for clocks.
    n: i32,
    done: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tale {
    key: String,
    step: u8,
    /// Tick at which this step began.
    since: u32,
    scores: Vec<Score>,
    said: Vec<bool>,
    sent: Vec<bool>,
    cast: Vec<(String, UnitId)>,
    high_tides: u32,
    losses: u32,
    won: Option<bool>,
}

/// Goods and buildings aside, everybody who can hurt somebody.
fn armed(rules: &Rules, u: &Unit) -> bool {
    let k = rules.kind(u.kind);
    k.size.is_none() && !k.worker && !k.weapons.is_empty() && u.image_until.is_none()
}
fn place(at: (u8, u8)) -> Pos {
    Tile::new(at.0, at.1).middle()
}
fn need(want: &Want) -> i32 {
    match *want {
        Want::Stand(_, n) | Want::Make(_, n) | Want::Fuse(_, n) | Want::Restart(n) | Want::Hatch(n) | Want::Raze(_, n) | Want::Tides(n) => {
            n
        }
        Want::Slay { much, .. } | Want::Bring { much, .. } => much,
        Want::Hold { secs: s, .. } => secs(s) as i32,
        Want::CallTide | Want::Focus(_) => 1,
    }
}

impl Tale {
    pub(crate) fn new(c: &Chapter, w: &World, cast: Vec<(String, UnitId)>) -> Tale {
        Tale {
            key: c.key.into(),
            since: w.tick,
            scores: vec![Score::default(); c.goals.len()],
            said: vec![false; c.cues.len()],
            sent: vec![false; c.waves.len()],
            cast,
            ..Tale::default()
        }
    }
    pub fn chapter(&self) -> Option<&'static Chapter> {
        chapter(&self.key)
    }
    pub fn won(&self) -> bool {
        self.won == Some(true)
    }
    pub fn lost(&self) -> bool {
        self.won == Some(false)
    }
    pub fn step(&self) -> u8 {
        self.step
    }
    /// Somebody the stage gave this name: for a ring under the feet, or the camera.
    pub fn named(&self, name: &str) -> Option<UnitId> {
        self.cast.iter().find(|c| c.0 == name).map(|c| c.1)
    }
    /// Those of this step and of all before, in order.
    pub fn goals(&self) -> Vec<GoalNow> {
        let Some(c) = self.chapter() else { return Vec::new() };
        let open = c.goals.iter().zip(&self.scores).enumerate().filter(|(_, (g, _))| g.step <= self.step);
        open.map(|(nr, (g, s))| {
            let clock = matches!(g.want, Want::Hold { .. });
            let part = if clock { HZ as i32 } else { 1 };
            let need = need(&g.want);
            let have = if s.done { need } else { s.n.min(need) };
            let place = match g.want {
                Want::Bring { at, near, .. } | Want::Hold { at, near, .. } => Some((place(at), near * ONE)),
                _ => None,
            };
            GoalNow { nr, text: g.text, have: have / part, need: need / part, clock, done: s.done, extra: g.extra, place }
        })
        .collect()
    }

    /// After each tick, with the events of that tick.
    pub fn watch(&mut self, w: &World, rules: &Rules, events: &[Event]) -> Vec<Say> {
        let mut out = Vec::new();
        let Some(c) = self.chapter() else { return out };
        if w.players.is_empty() {
            return out;
        }
        // A save of an older version of this chapter.
        self.scores.resize(c.goals.len(), Score::default());
        self.said.resize(c.cues.len(), false);
        self.sent.resize(c.waves.len(), false);
        if self.won.is_none() {
            let fell = self.follow_cast(w, c, events);
            for e in events {
                match e {
                    Event::Tide { high: true, .. } => self.high_tides += 1,
                    Event::Fell { player: ME, kind, .. } if rules.kind(*kind).size.is_none() => self.losses += 1,
                    _ => {}
                }
            }
            let let_go: Vec<bool> =
                c.goals.iter().map(|g| !g.extra && g.step == self.step && self.hopeless(w, rules, c, &g.want)).collect();
            for (nr, g) in c.goals.iter().enumerate() {
                let s = &mut self.scores[nr];
                let open = g.step == self.step || (g.extra && g.step < self.step);
                if s.done {
                    continue;
                }
                s.n = count(w, rules, events, &self.cast, &g.want, s.n, open);
                if open && (s.n >= need(&g.want) || let_go[nr]) {
                    s.done = true;
                    out.push(Say::Reached(nr));
                }
            }
            self.go_on(w, c, fell, &mut out);
        }
        self.speak(w, c, &mut out);
        if self.won.is_none() {
            self.send(w, rules, c, &mut out);
        }
        out
    }

    /// What a goal asks for has run out and nothing brings more: it is let go, or the story would stand still for ever.
    fn hopeless(&self, w: &World, rules: &Rules, c: &Chapter, want: &Want) -> bool {
        match want {
            // Mules took the wrecks apart, or they rusted away.
            Want::Restart(_) => !w.wrecks.iter().any(|(_, x)| x.hp > 0),
            // All waves are felled, but too few of them where they should have been.
            Want::Slay { .. } => {
                let comes = |x: &crate::Wave| matches!(x.when, When::Step(n) | When::Still(n, _) if n == self.step);
                let more = c.waves.iter().zip(&self.sent).any(|(x, sent)| !sent && comes(x));
                let foe = |u: &Unit| w.enemies(ME, u.player) && (armed(rules, u) || !u.base.queue.is_empty() || !u.brine.eggs.is_empty());
                let awake = w.player_ids().any(|p| w.enemies(ME, p) && w.player(p).computer.is_some());
                !more && !awake && !w.units.iter().any(|(_, u)| foe(u))
            }
            _ => false,
        }
    }

    /// Who starts a wreck, or climbs out of one, is still the same person. True when the hero is really gone.
    fn follow_cast(&mut self, w: &World, c: &Chapter, events: &[Event]) -> bool {
        let mut fell = false;
        for (name, id) in &mut self.cast {
            if name == GUARD || w.units.get(*id).is_some() {
                continue;
            }
            // The new ones of this tick, where it happened.
            let heir = |at: Pos, kind: Option<KindId>| {
                let new = w.units.iter().filter(|(_, u)| u.player == ME && u.born == w.tick && u.at.dist(at) < 4 * ONE);
                new.filter(|(_, u)| kind.is_none_or(|k| k == u.kind)).map(|r| r.0).next()
            };
            let next = events.iter().find_map(|e| match e {
                Event::Restarted { at, player: ME, kind } => heir(*at, Some(*kind)),
                _ => None,
            });
            let out_of = events.iter().find_map(|e| match e {
                Event::Fell { unit, at, .. } if unit == id => Some(*at),
                _ => None,
            });
            let climbed = out_of
                .filter(|at| events.iter().any(|e| matches!(e, Event::Bailed { at: b, player: ME, .. } if b == at)))
                .and_then(|at| heir(at, None));
            match climbed.or(if out_of.is_none() { next } else { None }) {
                Some(new) => *id = new,
                None => fell |= c.hero == Some(name.as_str()),
            }
        }
        fell
    }

    fn go_on(&mut self, w: &World, c: &Chapter, fell: bool, out: &mut Vec<Say>) {
        let team = w.player(ME).team;
        let end = if fell || w.player(ME).lost {
            Some(false)
        } else if let Some(winner) = w.over {
            // Nobody is left to tell the rest of the story to. A draw (`DRAW`) is no team's win.
            Some(winner == team)
        } else {
            let ready = c.goals.iter().zip(&self.scores).all(|(g, s)| s.done || g.extra || g.step != self.step);
            if !ready || w.tick < self.since + BREATH {
                return;
            }
            if c.goals.iter().any(|g| !g.extra && g.step > self.step) {
                self.step += 1;
                self.since = w.tick;
                out.push(Say::Step(self.step));
                return;
            }
            Some(true)
        };
        let Some(won) = end else { return };
        self.won = Some(won);
        out.push(if won { Say::Won } else { Say::Lost });
        if w.over.is_none() {
            for p in w.player_ids().filter(|p| (w.player(*p).team == team) != won && !w.player(*p).lost) {
                out.push(Say::Order(Command { tick: w.tick + CURTAIN, by: p, units: Vec::new(), what: What::Surrender }));
            }
        }
    }

    fn now(&self, w: &World, when: When) -> bool {
        match when {
            When::Start => true,
            When::Time(s) => w.tick >= secs(s),
            When::Step(n) => self.step == n,
            When::Still(n, s) => self.step == n && self.won.is_none() && w.tick >= self.since + secs(s),
            When::Reached(nr) => self.scores.get(nr).is_some_and(|s| s.done),
            When::FirstLoss => self.losses > 0,
            When::Tide(n) => self.high_tides >= n,
            When::Won => self.won(),
            When::Lost => self.lost(),
        }
    }
    fn speak(&mut self, w: &World, c: &Chapter, out: &mut Vec<Say>) {
        for (nr, q) in c.cues.iter().enumerate() {
            let ended = self.won.is_some() && !matches!(q.when, When::Won | When::Lost | When::Reached(_));
            if !self.said[nr] && !ended && self.now(w, q.when) {
                self.said[nr] = true;
                // About fifteen letters a second, and a moment to look up.
                let secs = 2 + q.words[0].len().max(q.words[1].len()) as u32 / 15;
                out.push(Say::Line { who: q.who, words: q.words, secs });
            }
        }
    }
    fn send(&mut self, w: &World, rules: &Rules, c: &Chapter, out: &mut Vec<Say>) {
        for (nr, x) in c.waves.iter().enumerate() {
            if self.sent[nr] || !self.now(w, x.when) {
                continue;
            }
            self.sent[nr] = true;
            if w.players.get(usize::from(x.by.0)).is_none_or(|p| p.lost) {
                continue;
            }
            let theirs = w.units.iter().filter(|(_, u)| u.player == x.by && u.here() && u.finished());
            let order = |units: Vec<UnitId>, what: What| Say::Order(Command { tick: w.tick + 1, by: x.by, units, what });
            match x.deed {
                Deed::Make(what) => {
                    let houses: Vec<UnitId> = theirs.filter(|(_, u)| rules.kind(u.kind).size.is_some()).map(|r| r.0).collect();
                    for (key, n) in what {
                        let make = What::Make { kind: rules.named(key), one: true };
                        out.extend((0..*n).map(|_| order(houses.clone(), make.clone())));
                    }
                }
                Deed::Attack { at, flyers } => {
                    let stays = |id: UnitId| self.cast.iter().any(|c| c.0 == GUARD && c.1 == id);
                    let go = theirs.filter(|(id, u)| armed(rules, u) && !stays(*id) && (!flyers || rules.kind(u.kind).flies));
                    let go: Vec<UnitId> = go.map(|r| r.0).collect();
                    if !go.is_empty() {
                        out.push(order(go, What::Order { order: Order::AttackMove(place(at)), queue: false }));
                    }
                }
            }
        }
    }
}

/// How far a goal is after this tick. `open`: its step is running; only clocks and tides care.
fn count(w: &World, rules: &Rules, events: &[Event], cast: &[(String, UnitId)], want: &Want, n: i32, open: bool) -> i32 {
    let is = |kind: KindId, keys: &[&str]| keys.contains(&rules.kind(kind).key);
    let enemy = |p: PlayerId| w.players.len() > usize::from(p.0) && w.enemies(ME, p);
    let more = |f: &dyn Fn(&Event) -> i32| n + events.iter().map(f).sum::<i32>();
    match *want {
        Want::Stand(key, _) => {
            let stands = |u: &Unit| u.player == ME && u.finished() && u.gone.is_none() && !u.rig.packed && rules.kind(u.kind).key == key;
            w.units.iter().filter(|(_, u)| stands(u)).count() as i32
        }
        Want::Make(keys, _) => more(&|e| match e {
            Event::Made { player: ME, kind, .. } => i32::from(is(*kind, keys)),
            _ => 0,
        }),
        Want::Fuse(keys, _) => more(&|e| match e {
            Event::Fused { player: ME, kind, .. } => i32::from(is(*kind, keys)),
            _ => 0,
        }),
        Want::Restart(_) => more(&|e| i32::from(matches!(e, Event::Restarted { player: ME, .. }))),
        Want::Hatch(_) => more(&|e| match e {
            Event::Hatched { player: ME, much, .. } => i32::from(*much),
            _ => 0,
        }),
        Want::CallTide => more(&|e| i32::from(matches!(e, Event::Tide { high: true, called_by: Some(ME) }))),
        Want::Focus(f) => i32::from(w.player(ME).focus == f && w.player(ME).focus_next.is_none()),
        Want::Slay { wet, .. } => more(&|e| match e {
            Event::Fell { player, by: ME, kind, at, .. } => {
                i32::from(enemy(*player) && rules.kind(*kind).size.is_none() && (!wet || w.is_wet(*at)))
            }
            _ => 0,
        }),
        Want::Raze(keys, _) => more(&|e| match e {
            Event::Fell { player, kind, .. } | Event::TornDown { player, kind, .. } => i32::from(enemy(*player) && is(*kind, keys)),
            _ => 0,
        }),
        Want::Bring { who, at, near, .. } => there(w, rules, cast, who, at, near),
        Want::Hold { who, at, near, .. } => {
            let foe = |u: &Unit| enemy(u.player) && u.here() && armed(rules, u) && u.at.dist(place(at)) <= near * ONE;
            let held = open && there(w, rules, cast, who, at, near) > 0 && !w.units.iter().any(|(_, u)| foe(u));
            n + i32::from(held)
        }
        Want::Tides(_) if open => more(&|e| i32::from(matches!(e, Event::Tide { high: false, .. }))),
        Want::Tides(_) => 0,
    }
}
fn there(w: &World, rules: &Rules, cast: &[(String, UnitId)], who: Who, at: (u8, u8), near: i32) -> i32 {
    let is = |id: UnitId, u: &Unit| match who {
        Who::Any => rules.kind(u.kind).size.is_none() && !rules.kind(u.kind).worker,
        Who::Kind(key) => rules.kind(u.kind).key == key && !u.rig.packed && u.rig.folding.is_none(),
        Who::Named(name) => cast.iter().any(|c| c.0 == name && c.1 == id),
    };
    let ours = w.units.iter().filter(|(_, u)| u.player == ME && u.here() && u.finished() && u.image_until.is_none());
    ours.filter(|(id, u)| u.at.dist(place(at)) <= near * ONE && is(*id, u)).count() as i32
}
