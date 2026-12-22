//! What has happened, as long as it is worth telling: seals at the upper left, and why an order was refused.

use crate::words::{self as say};
use sg_contract::{Event, Good, KindId, Pos, Refusal, UnitId, Words};
use sg_view::Game;

#[derive(Clone, Debug)]
pub(crate) struct Item {
    pub nr: u32,
    /// Of the same sort only the newest stays.
    sort: Sort,
    pub icon: String,
    pub text: String,
    pub urgent: bool,
    pub at: Option<Pos>,
    pub who: Option<UnitId>,
    pub born: f32,
    pub read: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    Raid,
    Kind(KindId),
    Learnt(u16),
    Hatched,
    Grown,
    Empty,
    Out(u8),
    Sea,
    Notice,
}
#[derive(Default)]
pub(crate) struct Log {
    /// The newest first.
    pub items: Vec<Item>,
    count: u32,
    pub refused: Option<(Refusal, f32)>,
}
/// Seconds a message stays, one of an attack, and a refusal.
const STAYS: f32 = 14.0;
const RAID: f32 = 22.0;
const REFUSED: f32 = 2.2;
const MOST: usize = 6;

impl Log {
    fn tell(&mut self, now: f32, sort: Sort, icon: String, text: String, at: Option<Pos>, who: Option<UnitId>) {
        self.items.retain(|i| i.sort != sort);
        self.count += 1;
        let urgent = sort == Sort::Raid;
        self.items.insert(0, Item { nr: self.count, sort, icon, text, urgent, at, who, born: now, read: false });
        self.items.truncate(MOST);
    }
    /// Lets go of what is old. True if something has changed.
    pub fn age(&mut self, now: f32) -> bool {
        let before = (self.items.len(), self.refused.is_some());
        self.items.retain(|i| now - i.born < if i.urgent { RAID } else { STAYS });
        self.refused.take_if(|r| now - r.1 > REFUSED);
        before != (self.items.len(), self.refused.is_some())
    }
    /// True if there was something for us.
    pub fn hear(&mut self, game: &Game, lang: usize, now: f32) -> bool {
        let mut heard = false;
        for e in &game.events {
            heard |= self.event(game, lang, now, e);
        }
        heard
    }
    fn event(&mut self, game: &Game, lang: usize, now: f32, e: &Event) -> bool {
        let me = game.me;
        let row = |k: KindId| game.rules.kinds.get(usize::from(k.0));
        let icon = |k: KindId| row(k).map_or_else(String::new, |k| format!("kind.{}", k.key));
        let with = |what: Words, k: KindId| format!("{}: {}", what[lang], row(k).map_or("", |k| k.name[lang]));
        match *e {
            Event::Refused { player, why } if player == me => self.refused = Some((why, now)),
            // Who only looks on wants no news of one side.
            _ if game.all_seeing => return false,
            Event::Alarm { player, at, base } if player == me => {
                let text = if base { say::RAID_BASE } else { say::RAID };
                self.tell(now, Sort::Raid, "ui.alarm".into(), text[lang].into(), Some(at), None);
            }
            Event::Built { unit, kind, player, at } if player == me => {
                self.tell(now, Sort::Kind(kind), icon(kind), with(say::BUILT, kind), Some(at), Some(unit));
            }
            // Workers come all the time.
            Event::Made { unit, kind, player, at } if player == me && row(kind).is_some_and(|k| !k.worker) => {
                self.tell(now, Sort::Kind(kind), icon(kind), with(say::MADE, kind), Some(at), Some(unit));
            }
            Event::Fused { kind, player, at } if player == me => {
                self.tell(now, Sort::Kind(kind), icon(kind), with(say::FUSED, kind), Some(at), None);
            }
            Event::Restarted { at, player, kind } if player == me => {
                self.tell(now, Sort::Kind(kind), icon(kind), with(say::STARTED, kind), Some(at), None);
            }
            Event::Fell { kind, player, at, .. } if player == me && row(kind).is_some_and(|k| k.size.is_some()) => {
                self.tell(now, Sort::Kind(kind), icon(kind), with(say::FELL, kind), Some(at), None);
            }
            Event::Learnt { player, upgrade, level } if player == me => {
                let Some(up) = game.rules.upgrades.get(usize::from(upgrade.0)) else { return false };
                let level = if up.levels > 1 { format!(" {level}") } else { String::new() };
                let text = format!("{}: {}{level}", say::LEARNED[lang], up.name[lang]);
                self.tell(now, Sort::Learnt(upgrade.0), format!("up.{}", up.key), text, None, None);
            }
            Event::Hatched { player, at, much } if player == me && much > 0 => {
                let text = if much == 1 { say::HATCHED_ONE[lang].into() } else { format!("{much} {}", say::HATCHED[lang]) };
                self.tell(now, Sort::Hatched, "ui.egg".into(), text, Some(at), None);
            }
            Event::Moulted { unit, age, at } => {
                let Some(u) = game.sim.units.get(unit).filter(|u| u.player == me) else { return false };
                let name = row(u.kind).map_or("", |k| k.name[lang]);
                let text = format!("{name} {}: {}", say::GROWN[lang], sg_rules::words::age_name(age)[lang]);
                self.tell(now, Sort::Grown, icon(u.kind), text, Some(at), Some(unit));
            }
            Event::Empty { at, good } if game.known(at.tile()) == 2 => {
                let (icon, text) = if good == Good::Salt { ("ui.salt", say::EMPTY[0]) } else { ("ui.glow", say::EMPTY[1]) };
                self.tell(now, Sort::Empty, icon.into(), text[lang].into(), Some(at), None);
            }
            Event::Tide { called_by: Some(_), .. } => {
                self.tell(now, Sort::Sea, "ui.tide".into(), say::CALLED[lang].into(), None, None);
            }
            Event::Out { player } => {
                let people = game.sim.players.get(usize::from(player.0)).map_or("", |p| sg_rules::words::people_name(p.people)[lang]);
                self.tell(now, Sort::Out(player.0), "ui.kills".into(), format!("{people} {}.", say::OUT[lang]), None, None);
            }
            _ => return false,
        }
        true
    }
    /// Whether saving worked.
    pub fn notice(&mut self, now: f32, key: &str, lang: usize) {
        let icon = if key.ends_with("failed") { "ui.close" } else { "ui.done" };
        self.tell(now, Sort::Notice, icon.into(), say::notice(key)[lang].into(), None, None);
    }
}
