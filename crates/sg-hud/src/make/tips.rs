//! The longer words beside the mouse: price, needs, numbers.

use super::{Make, seconds};
use crate::words as say;
use sg_canvas::Tip;
use sg_contract::{Aim, Body, Kind, KindId, ONE, Refusal, Rules, Unit, UpgradeId, Weapon};
use sg_rules::words;

/// With one place behind the comma; the Danes write one.
pub(super) fn tenths(v: i32, lang: usize) -> String {
    let comma = if lang == 1 { ',' } else { '.' };
    if v % 10 == 0 { (v / 10).to_string() } else { format!("{}{comma}{}", v / 10, (v % 10).abs()) }
}

impl Make<'_> {
    pub(super) fn kind(&self, id: KindId) -> Option<&Kind> {
        self.game.rules.kinds.get(usize::from(id.0))
    }
    pub(super) fn name(&self, id: KindId) -> &'static str {
        self.kind(id).map_or("", |k| k.name[self.lang])
    }
    fn names(&self, ids: impl Iterator<Item = KindId>) -> String {
        ids.map(|k| self.name(k)).collect::<Vec<_>>().join(", ")
    }
    pub(super) fn with_key(&self, name: &str, key: char) -> String {
        if key.is_alphabetic() { format!("{name} ({key})") } else { name.into() }
    }
    fn price(&self, salt: i32, glow: i32, room: i32, ticks: u32) -> String {
        let mut all = Vec::new();
        let mut one = |much: i32, what: &str| {
            if much > 0 {
                all.push(format!("{much} {}", what.to_lowercase()));
            }
        };
        one(salt, self.say(words::good_name(sg_contract::Good::Salt)));
        one(glow, self.say(words::good_name(sg_contract::Good::Glow)));
        one(room, self.say(words::room_name(self.game.mine().people)));
        if ticks > 0 {
            all.push(format!("{} s", seconds(ticks)));
        }
        all.join(", ")
    }
    /// What is missing, by name if it is a building.
    fn why(&self, why: Refusal, maker: Option<KindId>, needs: &[KindId]) -> String {
        let missing = |id: &KindId| !self.game.sim.has(self.game.me, *id);
        let names = self.names(maker.iter().chain(needs).copied().filter(|id| missing(id)));
        if why == Refusal::Needs && !names.is_empty() {
            format!("{}: {names}", self.say(say::NEEDS))
        } else {
            self.say(say::refusal(why)).into()
        }
    }
    pub(super) fn kind_tip(&self, id: KindId, may: Result<(), Refusal>) -> Tip {
        let Some(k) = self.kind(id) else { return Tip::default() };
        let mut body = self.say(k.about).to_owned();
        if !k.weapons.is_empty() {
            let aims = |w: &dyn Fn(&Weapon) -> bool| k.weapons.iter().any(w);
            let at = match (aims(&|w| w.ground), aims(&|w| w.air)) {
                (true, true) => 0,
                (true, false) => 1,
                _ => 2,
            };
            body = format!("{body} {}.", self.say(say::AIMS[at]));
        }
        Tip {
            title: self.with_key(self.say(k.name), k.hotkey),
            body,
            foot: self.price(k.salt, k.glow, k.room * i32::from(k.brood.max(1)), k.time),
            warn: may.err().map_or_else(String::new, |why| self.why(why, None, &k.needs)),
        }
    }
    pub(super) fn upgrade_tip(&self, id: UpgradeId, may: Result<(), Refusal>) -> Tip {
        let rules = &self.game.rules;
        let Some(up) = rules.upgrades.get(usize::from(id.0)) else { return Tip::default() };
        let level = self.game.mine().level(id);
        let mut title = self.with_key(self.say(up.name), up.hotkey);
        if up.levels > 1 {
            title = format!("{title}  {} {level}/{}", self.say(say::LEVEL), up.levels);
        }
        let (salt, glow) = sg_base::price_of(&self.game.sim, rules, self.game.me, &sg_contract::Making::Upgrade(id));
        let all = level >= up.levels.max(1);
        Tip {
            title,
            body: self.say(up.about).into(),
            foot: if all { self.say(say::LEARNT).into() } else { self.price(salt, glow, 0, up.time) },
            warn: may.err().filter(|_| !all).map_or_else(String::new, |why| self.why(why, None, &up.needs)),
        }
    }
    pub(super) fn fusion_tip(&self, id: KindId, open: bool) -> Tip {
        let Some(k) = self.kind(id) else { return Tip::default() };
        // The rule of `sg_vit::unlocked`, in words.
        let house = |r: &Rules| r.ids().find(|b| r.kind(*b).key == if k.fused_of.len() > 2 { "basilica" } else { "crucible" });
        let needs = if k.needs.is_empty() { house(&self.game.rules).into_iter().collect() } else { k.needs.clone() };
        Tip {
            title: self.with_key(self.say(k.name), k.hotkey),
            body: self.say(k.about).into(),
            foot: format!("{}: {}", self.say(say::FROM), self.names(k.fused_of.iter().copied())),
            warn: if open { String::new() } else { self.why(Refusal::Needs, None, &needs) },
        }
    }
    pub(super) fn ability_tip(&self, a: sg_contract::Ability, off: bool) -> Tip {
        let Some(r) = self.game.rules.ability(a) else { return Tip::default() };
        let mut foot = Vec::new();
        if r.energy > 0 {
            foot.push(format!("{} {}", r.energy, self.say(say::ENERGY)));
        }
        if r.rest > 0 {
            foot.push(format!("{} s", seconds(r.rest)));
        }
        if r.aim != Aim::None && r.reach > 0 {
            foot.push(format!("{} {}", tenths(r.reach * 10 / ONE, self.lang), self.say(say::FIELDS)));
        }
        Tip {
            title: self.with_key(self.say(r.name), r.hotkey),
            body: self.say(r.about).into(),
            foot: foot.join(", "),
            warn: if off { self.say(say::refusal(Refusal::Energy)).into() } else { String::new() },
        }
    }
    pub(super) fn weapon_tip(&self, u: &Unit, by: &sg_contract::Player, w: &Weapon) -> Tip {
        let rules = &self.game.rules;
        let aims = match (w.ground, w.air) {
            (true, true) => 0,
            (true, false) => 1,
            _ => 2,
        };
        let bonus = w.bonus.map_or_else(String::new, |(b, much)| format!(" +{much} {}", self.say(against(b))));
        let reach = tenths(rules.reach_of(u, by, w) * 10 / ONE, self.lang);
        Tip {
            title: format!("{}{bonus}", rules.damage_of(u, by, w)),
            body: format!(
                "{} {} s. {}.",
                self.say(say::PER),
                tenths((w.pause * 10 / sg_contract::HZ) as i32, self.lang),
                self.say(say::AIMS[aims])
            ),
            foot: format!("{}: {reach} {}", self.say(say::REACH), self.say(say::FIELDS)),
            warn: String::new(),
        }
    }
}
pub(super) fn against(b: Body) -> sg_contract::Words {
    say::AGAINST[match b {
        Body::Soft => 0,
        Body::Hard => 1,
        Body::Huge => 2,
        Body::Building => 3,
    }]
}
