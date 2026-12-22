//! In the middle: one with everything about it, or many by their kinds.

use super::{Make, own, seconds, thousandths, tips::against, tips::tenths, walks};
use crate::{clicks::Do, panes::Model, words as say};
use bevy::{color::ColorToPacked, prelude::Color};
use sg_canvas::{Bar, Choice, Crowd, Face, Fact, Making, One, Tip, WHITE, skin};
use sg_contract::{Gain, Good, HZ, KindId, Making as Work, ONE, People, Player, Unit, UnitId, UpgradeId, What, When};
use sg_rules::words;

/// Beside the map and the card; wider than this it only hides the world.
const WIDEST: i32 = 430;
const SIDES: i32 = 110 + 174 + 8;

fn ink(c: Color) -> sg_canvas::Ink {
    c.to_srgba().to_u8_array()
}

impl Make<'_> {
    pub fn chosen(&self) -> Option<Model> {
        let units: Vec<(UnitId, &Unit)> = self.chosen.units.iter().filter_map(|id| Some((*id, self.game.sim.units.get(*id)?))).collect();
        let wide = (self.wide - SIDES).clamp(200, WIDEST);
        match units.as_slice() {
            [] => None,
            [(id, u)] => self.one(*id, u, wide).map(|o| Model::One(Box::new(o))),
            many => Some(Model::Crowd(self.crowd(many, wide))),
        }
    }

    fn health(&self, u: &Unit) -> i32 {
        thousandths(u.hp.max(0) as u32, self.game.rules.most_hp(u).max(1) as u32)
    }
    fn crowd(&self, units: &[(UnitId, &Unit)], wide: i32) -> Crowd<Do> {
        let mut units = units.to_vec();
        units.sort_by_key(|(id, u)| (u.kind, *id));
        let icon = |kind: KindId| self.kind(kind).map_or_else(String::new, |k| format!("kind.{}", k.key));
        let words = |kind: KindId, foot| Tip { foot: self.say(foot).into(), ..Tip::new(self.name(kind), "") };
        let faces = if units.len() <= Crowd::<Do>::room(wide) {
            let face = |(id, u): &(UnitId, &Unit)| Face {
                icon: icon(u.kind),
                health: self.health(u),
                count: 1,
                lead: self.chosen.lead == Some(u.kind),
                act: Some(Do::Pick(vec![*id])),
                alt: Some(Do::Drop(vec![*id])),
                tip: words(u.kind, say::PICK),
            };
            units.iter().map(face).collect()
        } else {
            // Too many for a picture each: one a kind, with the health of all.
            let face = |all: &[(UnitId, &Unit)]| {
                let (ids, kind): (Vec<UnitId>, KindId) = (all.iter().map(|r| r.0).collect(), all.first().map_or(KindId(0), |r| r.1.kind));
                Face {
                    icon: icon(kind),
                    health: all.iter().map(|r| self.health(r.1)).sum::<i32>() / all.len().max(1) as i32,
                    count: all.len() as u32,
                    lead: self.chosen.lead == Some(kind),
                    act: Some(Do::Pick(ids.clone())),
                    alt: Some(Do::Drop(ids)),
                    tip: words(kind, say::PICK_ALL),
                }
            };
            units.chunk_by(|a, b| a.1.kind == b.1.kind).map(face).collect()
        };
        Crowd { faces, wide }
    }

    fn one(&self, id: UnitId, u: &Unit, wide: i32) -> Option<One<Do>> {
        let (game, w) = (self.game, &self.game.sim);
        let k = self.kind(u.kind)?;
        let of = w.players.get(usize::from(u.player.0))?;
        let ours = !own(game, self.chosen).is_empty();
        let most = game.rules.most_hp(u);
        let bar = |have: i32, most: i32, ink, tip| Bar {
            share: thousandths(have.max(0) as u32, most.max(1) as u32),
            text: format!("{}/{most}", have.max(0)),
            ink,
            tip,
        };
        let mut bars = vec![bar(u.hp, most, skin::health_ink(self.health(u)), Tip::new(self.say(say::HEALTH), ""))];
        if k.shield > 0 {
            bars.push(bar(u.shield, k.shield, skin::SHIELD, self.tip(say::SHIELD)));
        }
        if k.energy > 0 {
            bars.push(bar(u.energy / 10, k.energy, skin::ENERGY, Tip::new(self.say(say::POWER), "")));
        }
        if k.people == People::Brine && k.size.is_none() && !k.worker {
            bars.push(self.growth(u));
        }
        let team = ink(sg_view::colour(u.player));
        // Whoever looks at a stranger's double must not learn that it is one.
        let image = u.image_until.filter(|_| ours).map(|t| seconds(t.saturating_sub(w.tick)));
        let mut below = self.state(u, of, ours);
        if let Some(left) = image {
            below = format!("{} ({left} s)", self.say(say::IMAGE));
        }
        Some(One {
            icon: format!("kind.{}", k.key),
            team,
            name: self.say(k.name).into(),
            below,
            bars,
            facts: self.facts(u, of),
            signs: self.signs(u),
            making: if ours { self.work(u) } else { None },
            act: Some(Do::Find(id)),
            tip: Tip { foot: self.say(say::FIND).into(), ..Tip::new(self.say(k.name), self.say(k.about)) },
            wide,
        })
    }

    /// Of the Brine: how far it is on the way to its next age.
    fn growth(&self, u: &Unit) -> Bar {
        let age = usize::from(u.age);
        let share = sg_brine::AGES.get(age).map_or(1000, |next| {
            let from = if age == 0 { 0 } else { sg_brine::AGES[age - 1] };
            thousandths(u.brine.grown.saturating_sub(from), next.saturating_sub(from))
        });
        Bar { share, text: self.say(words::age_name(u.age)).into(), ink: skin::FAIR, tip: self.tip(say::GROWTH) }
    }

    fn state(&self, u: &Unit, of: &Player, ours: bool) -> String {
        let (w, me) = (&self.game.sim, self.game.me);
        if !ours {
            let side = if w.players.len() > usize::from(me.0) && w.enemies(me, u.player) { say::FOE } else { say::FRIEND };
            return format!("{}: {}", self.say(side), self.say(words::people_name(of.people)));
        }
        if let Some(site) = &u.base.site {
            let done = sg_base::percent_done(&self.game.rules, u).unwrap_or(0);
            let waits = of.people == People::Rig && site.by.is_none();
            return if waits { self.say(say::NOBODY).into() } else { format!("{}: {done} %", self.say(say::SITE)) };
        }
        if u.rig.folding.is_some() {
            return self.say(say::FOLDING).into();
        }
        if u.rig.packed {
            return self.say(say::PACKED).into();
        }
        if u.base.stuck {
            return self.say(say::STUCK).into();
        }
        let doing = if walks(self.game, u) { self.say(say::doing(u.order(), u.clip)) } else { "" };
        if u.age > 0 {
            return format!("{}. {doing}", self.say(words::age_name(u.age)));
        }
        doing.into()
    }

    /// Levels of the upgrades that count for it.
    fn levels(&self, u: &Unit, of: &Player, counts: impl Fn(Gain) -> bool) -> u8 {
        let rows = self.game.rules.upgrades.iter().enumerate();
        let people = self.kind(u.kind).map(|k| k.people);
        rows.filter(|(_, up)| Some(up.people) == people && counts(up.gain)).map(|(i, _)| of.level(UpgradeId(i as u16))).sum()
    }
    fn facts(&self, u: &Unit, of: &Player) -> Vec<Fact> {
        let Some(k) = self.kind(u.kind) else { return Vec::new() };
        let rules = &self.game.rules;
        let mut facts = Vec::new();
        let usable = |when: When| match when {
            When::Always => true,
            When::OnlySet => u.set,
            When::NotSet => !u.set,
        };
        let better = self.levels(u, of, |g| matches!(g, Gain::Damage { air, .. } if air == k.flies));
        for w in k.weapons.iter().filter(|w| usable(w.when)) {
            let more = w.bonus.map_or_else(String::new, |(b, n)| format!(" (+{n} {})", self.say(against(b))));
            let pause = tenths((w.pause * 10 / HZ) as i32, self.lang);
            facts.push(Fact {
                icon: format!("shot.{:?}", w.shot),
                text: format!("{}{more} / {pause} s", rules.damage_of(u, of, w)),
                level: better,
                tip: self.weapon_tip(u, of, w),
            });
        }
        let plain = |icon: &str, text: String, tip: Tip| Fact { icon: icon.into(), text, level: 0, tip };
        let armour = if k.size.is_some() { 0 } else { self.levels(u, of, |g| matches!(g, Gain::Armour { air, .. } if air == k.flies)) };
        facts.push(Fact { level: armour, ..plain("ui.armour", rules.armour_of(u, of).to_string(), self.tip(say::ARMOUR)) });
        if !k.weapons.is_empty() {
            facts.push(plain("ui.kills", format!("{} {}", u.fight.kills, self.say(say::KILLS)), Tip::default()));
        }
        if k.gives_room > 0 {
            let name = self.say(words::room_name(k.people));
            facts.push(plain(
                &format!("ui.room.{:?}", k.people),
                format!("+{}", k.gives_room),
                Tip::new(name, self.say(say::ROOM_ABOUT[k.people as usize])),
            ));
        }
        if u.harvest.load > 0
            && let Some(good) = u.harvest.good
        {
            let icon = if good == Good::Salt { "ui.salt" } else { "ui.glow" };
            facts.push(plain(icon, u.harvest.load.to_string(), Tip::new(self.say(words::good_name(good)), "")));
        }
        // What lies under a pump, or before a planted Siphon.
        if let Some(f) = u.harvest.field.filter(|_| k.size.is_some()).and_then(|id| self.game.sim.fields.get(id)) {
            let icon = if f.good == Good::Salt { "ui.salt" } else { "ui.glow" };
            facts.push(plain(icon, format!("{} {}", f.left, self.say(say::LEFT)), Tip::new(self.say(words::good_name(f.good)), "")));
        }
        if walks(self.game, u) && k.speed > 0 {
            let pace = tenths(k.speed * HZ as i32 * 10 / ONE, self.lang);
            facts.push(plain("ui.speed", format!("{pace} {}", self.say(say::PACE)), Tip::new(self.say(say::SPEED), "")));
        }
        facts.push(plain("ui.sight", format!("{} {}", k.sight, self.say(say::FIELDS)), Tip::new(self.say(say::SIGHT), "")));
        facts
    }
    fn signs(&self, u: &Unit) -> Vec<(String, Tip)> {
        let now = self.game.sim.tick;
        let left = |until: u32| format!("{} s", seconds(until.saturating_sub(now)));
        let sign = |a: &sg_contract::Ailment| (format!("ail.{:?}", a.what), Tip { foot: left(a.until), ..self.tip(say::ailment(a.what)) });
        u.ails.iter().filter(|a| a.until > now).map(sign).collect()
    }

    /// A site, a queue, eggs, or who is on board.
    fn work(&self, u: &Unit) -> Option<Making<Do>> {
        let (rules, now) = (&self.game.rules, self.game.sim.tick);
        let share = sg_base::percent_done(rules, u).map(|p| p as i32 * 10);
        if u.base.site.is_some() {
            return Some(Making { places: Vec::new(), room: 0, share, text: String::new() });
        }
        let undo = |place: usize| Some(Do::All(What::Unmake { place: place as u8 }));
        let tip = |name: &str| Tip::new(name, self.say(say::GIVE_BACK));
        let mut places: Vec<Choice<Do>> = Vec::new();
        for (i, (kind, ripe)) in u.brine.eggs.iter().enumerate() {
            let Some(k) = self.kind(*kind) else { continue };
            places.push(Choice {
                icon: format!("kind.{}", k.key),
                rest: thousandths(ripe.saturating_sub(now), k.time),
                on: *ripe <= now,
                act: undo(i),
                tip: tip(self.say(k.name)),
                ..Choice::default()
            });
        }
        let eggs = places.len();
        for (i, what) in u.base.queue.iter().enumerate() {
            let (icon, name) = match what {
                Work::Unit(kind) => self.kind(*kind).map(|k| (format!("kind.{}", k.key), k.name))?,
                Work::Upgrade(up) => rules.upgrades.get(usize::from(up.0)).map(|up| (format!("up.{}", up.key), up.name))?,
            };
            places.push(Choice { icon, act: undo(eggs + i), tip: tip(self.say(name)), ..Choice::default() });
        }
        if let Some(what) = u.base.queue.first() {
            let (name, time) = match what {
                Work::Unit(kind) => (self.name(*kind), self.kind(*kind)?.time),
                Work::Upgrade(up) => rules.upgrades.get(usize::from(up.0)).map(|up| (self.say(up.name), up.time))?,
            };
            let left = seconds(time.saturating_sub(u.base.done));
            let text = format!("{}: {name}, {left} s", self.say(say::MAKING));
            return Some(Making { places, room: eggs + sg_base::QUEUE, share, text });
        }
        if eggs > 0 {
            let next = u.brine.eggs.iter().map(|e| sg_brine::hatches_at(&self.game.sim, rules, e.1)).min()?;
            let text = format!("{} {} s", self.say(say::HATCH), seconds(next.saturating_sub(now)));
            return Some(Making { places, room: sg_base::EGGS, share: None, text });
        }
        let inside = |id: &UnitId| {
            let k = self.kind(self.game.sim.units.get(*id)?.kind)?;
            Some(Choice { icon: format!("kind.{}", k.key), label_ink: WHITE, tip: Tip::new(self.say(k.name), ""), ..Choice::default() })
        };
        let cargo: Vec<Choice<Do>> = u.cargo.iter().filter_map(inside).collect();
        let holds = self.kind(u.kind).map_or(0, |k| usize::from(k.holds));
        (!cargo.is_empty()).then(|| Making {
            text: format!("{}: {}/{holds}", self.say(say::INSIDE), cargo.len()),
            room: holds.min(8),
            places: cargo,
            share: None,
        })
    }
}
