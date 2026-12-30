//! A readable line for each large event.

use sg_contract::*;
use std::collections::BTreeMap;

/// A fight is told as one line when nobody has fallen for so long.
const PAUSE: u32 = secs(6);

pub fn clock(tick: u32) -> String {
    format!("{:2}:{:02}", tick / HZ / 60, tick / HZ % 60)
}
pub fn who(w: &World, p: PlayerId) -> String {
    let people = w.players.get(usize::from(p.0)).map_or("?", |p| people(p.people));
    format!("{people}{}", p.0)
}
pub fn people(p: People) -> &'static str {
    match p {
        People::Rig => "rig",
        People::Brine => "brine",
        People::Vit => "vit",
    }
}
/// "3 rivet, 1 dozer", the most first.
pub fn listed(rules: &Rules, much: &BTreeMap<KindId, u32>) -> String {
    let mut all: Vec<_> = much.iter().filter(|(_, n)| **n > 0).collect();
    all.sort_by_key(|(k, n)| (std::cmp::Reverse(**n), **k));
    let all: Vec<String> = all.into_iter().map(|(k, n)| format!("{n} {}", rules.kind(*k).key)).collect();
    if all.is_empty() { "nobody".into() } else { all.join(", ") }
}

#[derive(Default)]
pub struct Story {
    /// Who has fallen in the fight that is going on.
    fallen: BTreeMap<PlayerId, BTreeMap<KindId, u32>>,
    from: u32,
    last: u32,
    at: Tile,
    first: BTreeMap<(PlayerId, KindId), ()>,
    refused: BTreeMap<String, u32>,
    lines: Vec<(u32, String)>,
}
impl Story {
    fn say(&mut self, tick: u32, line: String) {
        self.lines.push((tick, format!("  {} {line}", clock(tick))));
    }
    /// In the order of time: a fight is told when it is over, but belongs to where it began.
    pub fn lines(&self) -> Vec<&str> {
        let mut all: Vec<_> = self.lines.iter().collect();
        all.sort_by_key(|l| l.0);
        all.into_iter().map(|l| l.1.as_str()).collect()
    }
    pub fn hear(&mut self, w: &World, rules: &Rules, events: &[Event]) {
        let key = |k: KindId| rules.kind(k).key;
        let place = |p: Pos| format!("{},{}", p.tile().x, p.tile().y);
        for e in events {
            let t = w.tick;
            match *e {
                Event::Placed { kind, player, at, .. } => self.say(t, format!("{} begins {} at {}", who(w, player), key(kind), place(at))),
                Event::Built { kind, player, .. } if key(kind) != "reef" => self.say(t, format!("{} has {}", who(w, player), key(kind))),
                Event::Made { kind, player, .. } | Event::Fused { kind, player, .. } => {
                    if self.first.insert((player, kind), ()).is_none() {
                        self.say(t, format!("{} has its first {}", who(w, player), key(kind)));
                    }
                }
                Event::Learnt { player, upgrade, level } => {
                    let name = rules.upgrades.get(usize::from(upgrade.0)).map_or("?", |u| u.key);
                    self.say(t, format!("{} learns {name} {level}", who(w, player)));
                }
                Event::Fell { kind, player, at, by, .. } => {
                    if rules.kind(kind).size.is_some() {
                        self.say(t, format!("{} loses {} at {} to {}", who(w, player), key(kind), place(at), who(w, by)));
                    }
                    if self.fallen.is_empty() {
                        (self.from, self.at) = (t, at.tile());
                    }
                    self.last = t;
                    *self.fallen.entry(player).or_default().entry(kind).or_default() += 1;
                }
                Event::Restarted { kind, player, at } => {
                    self.say(t, format!("{} starts a wreck: {} at {}", who(w, player), key(kind), place(at)))
                }
                Event::Hatched { player, much, .. } if much >= 6 => self.say(t, format!("{} hatches {much}", who(w, player))),
                Event::Moulted { unit, age: 2, .. } => {
                    let kind = w.units.get(unit).map_or("?", |u| key(u.kind));
                    self.say(t, format!("a {kind} becomes an Elder"));
                }
                Event::Tide { high: true, called_by: Some(p) } => self.say(t, format!("{} calls the tide", who(w, p))),
                Event::Focused { player, on } => self.say(t, format!("{} turns the light to {on:?}", who(w, player))),
                Event::Packed { unit, open } => {
                    if let Some(u) = w.units.get(unit) {
                        self.say(
                            t,
                            format!(
                                "{} {} its {} at {}",
                                who(w, u.player),
                                if open { "unfolds" } else { "packs up" },
                                key(u.kind),
                                place(u.at)
                            ),
                        );
                    }
                }
                Event::Cast { ability, unit, player, at, .. } => {
                    let kind = w.units.get(unit).map_or("?", |u| key(u.kind));
                    self.say(t, format!("{} {kind}: {ability:?} at {}", who(w, player), place(at)));
                }
                Event::TornDown { kind, player, .. } => self.say(t, format!("{} tears down {}", who(w, player), key(kind))),
                Event::Refused { player, why } => *self.refused.entry(format!("{} {why:?}", who(w, player))).or_default() += 1,
                Event::Out { player } => self.say(t, format!("{} IS OUT", who(w, player))),
                Event::Over { team: DRAW } => self.say(t, "ALL OUT IN THE SAME TICK: A DRAW".to_owned()),
                Event::Over { team } => self.say(t, format!("TEAM {team} HAS WON")),
                _ => {}
            }
        }
        if !self.fallen.is_empty() && (self.last + PAUSE < w.tick || w.over.is_some()) {
            let fallen = std::mem::take(&mut self.fallen);
            let sides: Vec<String> = fallen.iter().map(|(p, much)| format!("{} loses {}", who(w, *p), listed(rules, much))).collect();
            let (from, at) = (self.from, self.at);
            self.say(from, format!("fight at {},{} ({} s): {}", at.x, at.y, (self.last - from) / HZ, sides.join("; ")));
        }
    }
    /// Once a minute: how everybody stands.
    pub fn minute(&mut self, w: &World, rules: &Rules) {
        let army = sg_sim::tally::armies(w, rules);
        let all: Vec<String> = w
            .player_ids()
            .map(|p| {
                let me = w.player(p);
                let mine = || w.units.iter().filter(move |(_, u)| u.player == p);
                let workers = mine().filter(|(_, u)| rules.kind(u.kind).worker || rules.kind(u.kind).key == "reef");
                let idle = mine().filter(|(_, u)| rules.kind(u.kind).worker && u.orders.is_empty()).count();
                let houses = mine().filter(|(_, u)| rules.kind(u.kind).size.is_some()).count();
                let gain = me.tally.income.iter().rev().take(6).sum::<u32>() / me.tally.income.len().clamp(1, 6) as u32;
                format!(
                    "{}: workers {} ({idle} idle), army {}, houses {houses}, room {}/{}, has {}+{}, gets {gain}",
                    who(w, p),
                    workers.count(),
                    army.get(usize::from(p.0)).copied().unwrap_or(0),
                    me.room_used,
                    me.room,
                    me.salt,
                    me.glow
                )
            })
            .collect();
        self.say(w.tick, format!("== {}", all.join(" | ")));
    }
    pub fn refusals(&self) -> String {
        self.refused.iter().map(|(why, n)| format!("{why} {n}")).collect::<Vec<_>>().join(", ")
    }
}
