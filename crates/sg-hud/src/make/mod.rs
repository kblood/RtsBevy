//! Fills the boards with what the game says.

mod card;
mod chosen;
pub(crate) mod find;
mod tips;

use crate::{clicks::Do, desk::Desk, words as say};
use sg_canvas::{AMBER, Choice, Gauge, Goods, NewsList, Plot, Report, Said, Switch, TideClock, Tip, skin};
use sg_contract::{Focus, Good, HZ, LOW_TIDE, People, Player, Refusal, Unit, UnitId, What, Words};
use sg_rules::words;
use sg_view::{Chosen, Game, Tool};

pub(crate) struct Make<'a> {
    pub game: &'a Game,
    pub desk: &'a Desk,
    pub chosen: &'a Chosen,
    pub tool: Tool,
    /// 0 English, 1 Danish.
    pub lang: usize,
    pub now: f32,
    /// The bright half of a beat.
    pub beat: bool,
    /// Of the screen, in dots of the HUD.
    pub wide: i32,
}

/// Those of the chosen ones that take orders from us.
pub(crate) fn own(game: &Game, chosen: &Chosen) -> Vec<UnitId> {
    let ours = |id: &UnitId| game.sim.units.get(*id).is_some_and(|u| u.player == game.me && u.gone.is_none());
    if game.all_seeing { Vec::new() } else { chosen.units.iter().copied().filter(ours).collect() }
}
/// A unit, or a house on its wheels.
pub(crate) fn walks(game: &Game, u: &Unit) -> bool {
    u.rig.packed || game.rules.kinds.get(usize::from(u.kind.0)).is_some_and(|k| k.size.is_none())
}
/// Rounded up: nobody waits "0 s".
fn seconds(ticks: u32) -> u32 {
    ticks.div_ceil(HZ)
}
fn thousandths(part: u32, of: u32) -> i32 {
    (u64::from(part.min(of)) * 1000 / u64::from(of.max(1))) as i32
}

impl Make<'_> {
    fn say(&self, w: Words) -> &'static str {
        w[self.lang]
    }
    fn tip(&self, w: [Words; 2]) -> Tip {
        Tip::new(self.say(w[0]), self.say(w[1]))
    }

    pub fn goods(&self, me: &Player) -> Goods {
        let short = |why: Refusal| self.beat && self.desk.log.refused.is_some_and(|r| r.0 == why);
        let good = |good: Good, icon: &str, have: i32, ink, about, why| {
            let come = find::income(self.game, good);
            let name = self.say(words::good_name(good));
            Gauge {
                icon: icon.into(),
                text: have.to_string(),
                ink: if short(why) { skin::BAD } else { ink },
                below: format!("+{come}"),
                tip: Tip { foot: format!("{come} {}", self.say(say::INCOME)), ..Tip::new(name, self.say(about)) },
            }
        };
        let full = me.room_used >= me.room;
        let name = self.say(words::room_name(me.people));
        let ink = match () {
            _ if short(Refusal::Room) || full => skin::BAD,
            _ if me.room - me.room_used <= 4 => skin::FAIR,
            _ => skin::GOOD,
        };
        let room = Gauge {
            icon: format!("ui.room.{:?}", me.people),
            text: format!("{}/{}", me.room_used, me.room),
            ink,
            below: name.into(),
            tip: Tip::new(name, self.say(say::ROOM_ABOUT[me.people as usize])),
        };
        Goods {
            gauges: vec![
                good(Good::Salt, "ui.salt", me.salt, skin::SALT, say::SALT_ABOUT, Refusal::Salt),
                good(Good::Glow, "ui.glow", me.glow, skin::GLOW, say::GLOW_ABOUT, Refusal::Glow),
                room,
            ],
        }
    }

    pub fn tide(&self) -> TideClock {
        let w = &self.game.sim;
        let t = &w.tide;
        let whole = if t.high { sg_brine::stays(w, &self.game.rules) } else { LOW_TIDE };
        let left = if t.turns == 0 { whole } else { t.turns.saturating_sub(w.tick) };
        let seconds = seconds(left);
        let alarm = !t.high && seconds <= 5;
        let word = match () {
            _ if alarm => say::COMES,
            _ if t.high => say::HIGH,
            _ => say::LOW,
        };
        TideClock {
            high: t.high,
            level: t.level,
            share: 1000 - thousandths(left, whole),
            seconds,
            word: self.say(word).into(),
            alarm,
            beat: self.beat,
            tip: Tip::new(self.say(if t.high { say::HIGH } else { say::LOW }), self.say(say::TIDE_ABOUT)),
        }
    }

    pub fn news(&self) -> Option<NewsList<Do>> {
        let row = |i: &crate::log::Item| Report {
            icon: i.icon.clone(),
            text: i.text.clone(),
            urgent: i.urgent,
            beat: self.beat && !i.read && self.now - i.born < 6.0,
            act: (i.at.is_some() || i.who.is_some()).then_some(Do::Look(i.nr)),
            alt: Some(Do::Forget(i.nr)),
            tip: Tip::new("", self.say(say::FORGET)),
        };
        let rows: Vec<Report<Do>> = self.desk.log.items.iter().map(row).collect();
        (!rows.is_empty()).then_some(NewsList { rows })
    }

    pub fn plot(&self) -> Plot<Do> {
        let s = self.game.sim.tick / HZ;
        let idle = if self.game.all_seeing { 0 } else { find::idle(self.game).len() };
        let button = Choice {
            icon: "ui.idle".into(),
            label: idle.to_string(),
            label_ink: AMBER,
            act: Some(Do::Idle),
            tip: self.tip(say::IDLE),
            ..Choice::default()
        };
        Plot {
            picture: self.desk.map.clone(),
            act: Some(Do::Map),
            alt: Some(Do::MapOrder),
            tip: Tip::default(),
            clock: if s < 3600 { format!("{}:{:02}", s / 60, s % 60) } else { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) },
            clock_tip: self.tip(say::CLOCK),
            buttons: if idle > 0 { vec![button] } else { Vec::new() },
        }
    }

    /// What a people has for everybody at once: the Focus, the eggs, the wrecks.
    pub fn switch(&self, me: &Player) -> Option<Switch<Do>> {
        if self.game.all_seeing {
            return None;
        }
        let choices = match me.people {
            People::Vit => [Focus::Kiln, Focus::Ward, Focus::Edge].map(|f| self.focus(me, f)).into(),
            People::Brine => self.eggs().into_iter().collect(),
            People::Rig => self.scrap(),
        };
        (!choices.is_empty()).then_some(Switch { choices })
    }
    fn focus(&self, me: &Player, f: Focus) -> Choice<Do> {
        let whole = sg_vit::change_time(&self.game.rules, me);
        let comes = me.focus_next.filter(|n| n.0 == f).map(|n| n.1.saturating_sub(self.game.sim.tick));
        Choice {
            icon: format!("ui.{f:?}"),
            label: self.say(words::focus_name(f)).into(),
            on: me.focus == f,
            rest: comes.map_or(0, |left| thousandths(left, whole).max(1)),
            act: Some(Do::All(What::Focus(f))),
            tip: Tip::new(self.say(words::focus_name(f)), self.say(words::focus_about(f))),
            ..Choice::default()
        }
    }
    fn eggs(&self) -> Option<Choice<Do>> {
        let w = &self.game.sim;
        let nests: Vec<(UnitId, &Unit)> = find::mine(self.game).filter(|(_, u, _)| !u.brine.eggs.is_empty()).map(|r| (r.0, r.1)).collect();
        let eggs = || nests.iter().flat_map(|(_, u)| u.brine.eggs.iter());
        let next = eggs().map(|e| sg_brine::hatches_at(w, &self.game.rules, e.1)).min()?;
        let ripe = eggs().filter(|e| e.1 <= w.tick).count();
        let left = seconds(next.saturating_sub(w.tick));
        Some(Choice {
            icon: "ui.egg".into(),
            label: format!("{ripe}/{}  {left} s", eggs().count()),
            label_ink: if ripe > 0 { skin::GOOD } else { sg_canvas::WHITE },
            act: Some(Do::Pick(nests.iter().map(|n| n.0).collect())),
            tip: Tip { foot: format!("{} {left} s", self.say(say::HATCH)), ..self.tip(say::EGGS) },
            ..Choice::default()
        })
    }
    fn scrap(&self) -> Vec<Choice<Do>> {
        let mut all = Vec::new();
        let late: Vec<UnitId> = find::mine(self.game).filter(|(_, u, _)| u.rig.overtime).map(|r| r.0).collect();
        if !late.is_empty() {
            all.push(Choice {
                icon: "can.Overtime".into(),
                label: late.len().to_string(),
                label_ink: skin::FAIR,
                act: Some(Do::Pick(late)),
                tip: Tip::new(self.say(say::OVERTIME[0]), self.say(say::WORKS_LATE)),
                ..Choice::default()
            });
        }
        let wrecks = find::wrecks(self.game);
        if !wrecks.is_empty() {
            all.push(Choice {
                icon: "ui.wreck".into(),
                label: wrecks.len().to_string(),
                act: Some(Do::Next(wrecks)),
                tip: Tip { foot: self.say(say::FIND).into(), ..self.tip(say::WRECKS) },
                ..Choice::default()
            });
        }
        all
    }

    /// Why something can't be done, else what the next click will do.
    pub fn said(&self) -> Option<Said> {
        if let Some((why, _)) = self.desk.log.refused {
            return Some(Said { text: self.say(say::refusal(why)).into(), bad: true });
        }
        let (name, how) = match self.tool {
            Tool::Select => return None,
            Tool::Build(kind) => (self.game.rules.kinds.get(usize::from(kind.0))?.name, say::PLACE),
            Tool::Move => (say::MOVE[0], say::CLICK),
            Tool::Attack => (say::ATTACK[0], say::CLICK),
            Tool::Patrol => (say::PATROL[0], say::CLICK),
            Tool::Harvest => (say::HARVEST[0], say::CLICK),
            Tool::Mend => (say::MEND[0], say::CLICK),
            Tool::Unload => (say::UNLOAD[0], say::CLICK),
            Tool::Rally => (say::RALLY[0], say::CLICK),
            Tool::Cast(a) => (self.game.rules.ability(a)?.name, say::CLICK),
        };
        Some(Said { text: format!("{}: {}", self.say(name), self.say(how)), bad: false })
    }
}
