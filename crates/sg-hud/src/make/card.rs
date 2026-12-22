//! The command card: orders of units above, what they can do in the middle, houses and fusions where there is room.

use super::{Make, own, thousandths};
use crate::{clicks::Do, words as say};
use sg_canvas::{AMBER, Card, Choice, Tip};
use sg_contract::{Ability, Aim, KindId, Order, People, Target, Unit, UnitId, UpgradeId, What, Words};
use sg_rules::keys;
use sg_view::Tool;

/// `sg-rules` has none for this one, which the right button does as well.
const HARVEST: char = 'G';
const BACK: usize = 14;

struct Places(Vec<Option<Choice<Do>>>);
impl Places {
    fn new() -> Places {
        Places(vec![None; Card::<Do>::PLACES])
    }
    fn put(&mut self, at: usize, c: Choice<Do>) {
        if let Some(place) = self.0.get_mut(at) {
            *place = Some(c);
        }
    }
    /// Into the next empty place from there on.
    fn add(&mut self, from: usize, c: Choice<Do>) {
        if let Some(place) = self.0.iter_mut().skip(from).find(|p| p.is_none()) {
            *place = Some(c);
        }
    }
}

impl Make<'_> {
    pub fn card(&self) -> Option<Card<Do>> {
        let ids = own(self.game, self.chosen);
        let units: Vec<&Unit> = ids.iter().filter_map(|id| self.game.sim.units.get(*id)).collect();
        let lead = self.chosen.lead.filter(|k| units.iter().any(|u| u.kind == *k)).or(units.first().map(|u| u.kind))?;
        let first: Vec<&Unit> = units.iter().copied().filter(|u| u.kind == lead).collect();
        let mut places = Places::new();
        if self.kind(lead)?.size.is_some() {
            self.house(&mut places, lead, &first);
        } else if self.desk.page && self.kind(lead)?.worker {
            self.buildings(&mut places, lead);
        } else {
            self.troop(&mut places, lead, &first, &ids);
        }
        Some(Card { places: places.0 })
    }

    fn button(&self, icon: &str, w: [Words; 2], key: char, act: Do) -> Choice<Do> {
        let tip = Tip { title: self.with_key(self.say(w[0]), key), ..self.tip(w) };
        let on = matches!(&act, Do::Take(t) if *t == self.tool);
        Choice { icon: icon.into(), key: key.into(), on, act: Some(act), tip, ..Choice::default() }
    }
    fn orders(&self, p: &mut Places, armed: bool) {
        let hold = What::Order { order: Order::Hold, queue: false };
        p.put(0, self.button("order.move", say::MOVE, keys::MOVE, Do::Take(Tool::Move)));
        p.put(1, self.button("order.stop", say::STOP, keys::STOP, Do::All(What::Stop)));
        p.put(2, self.button("order.hold", say::HOLD, keys::HOLD, Do::All(hold)));
        p.put(3, self.button("order.patrol", say::PATROL, keys::PATROL, Do::Take(Tool::Patrol)));
        if armed {
            p.put(4, self.button("order.attack", say::ATTACK, keys::ATTACK, Do::Take(Tool::Attack)));
        }
    }

    fn troop(&self, p: &mut Places, lead: KindId, first: &[&Unit], ids: &[UnitId]) {
        let Some(k) = self.kind(lead) else { return };
        self.orders(
            p,
            ids.iter().filter_map(|id| self.game.sim.units.get(*id)).any(|u| self.kind(u.kind).is_some_and(|k| !k.weapons.is_empty())),
        );
        if k.worker {
            p.put(10, self.button("order.build", say::BUILD, keys::BUILD, Do::Page(true)));
            p.add(5, self.button("order.gather", say::HARVEST, HARVEST, Do::Take(Tool::Harvest)));
        }
        if ["mule", "torcher", "hoist"].contains(&k.key) {
            p.add(5, self.button("order.mend", say::MEND, keys::MEND, Do::Take(Tool::Mend)));
        }
        for a in &k.abilities {
            if let Some(c) = self.ability(*a, lead, first) {
                p.add(5, c);
            }
        }
        if k.holds > 0 {
            let mut c = self.button("order.unload", say::UNLOAD, keys::UNLOAD, Do::Take(Tool::Unload));
            c.off = first.iter().all(|u| u.cargo.is_empty());
            p.add(5, c);
        }
        if k.people == People::Vit {
            for (kind, much, open) in sg_vit::possible(&self.game.sim, &self.game.rules, ids) {
                let Some(row) = self.kind(kind) else { continue };
                p.add(
                    5,
                    Choice {
                        icon: format!("kind.{}", row.key),
                        label: format!("x{much}"),
                        label_ink: AMBER,
                        key: row.hotkey.into(),
                        off: !open,
                        act: Some(Do::All(What::Fuse(kind))),
                        tip: self.fusion_tip(kind, open),
                        ..Choice::default()
                    },
                );
            }
        }
        // What the others in the group can do, as far as there is room.
        let others = ids
            .iter()
            .filter_map(|id| self.game.sim.units.get(*id))
            .filter(|u| u.kind != lead && self.kind(u.kind).is_some_and(|k| k.size.is_none()));
        let mut others: Vec<&Unit> = others.collect();
        others.sort_by_key(|u| u.kind);
        let mut there = k.abilities.clone();
        for same in others.chunk_by(|a, b| a.kind == b.kind) {
            let Some(kind) = same.first().map(|u| u.kind) else { continue };
            for a in self.kind(kind).map_or(&[][..], |k| &k.abilities) {
                if !there.contains(a)
                    && let Some(c) = self.ability(*a, kind, same)
                {
                    there.push(*a);
                    p.add(5, c);
                }
            }
        }
    }

    /// Off only when none of them can.
    fn ability(&self, a: Ability, lead: KindId, first: &[&Unit]) -> Option<Choice<Do>> {
        let r = self.game.rules.ability(a)?;
        let now = self.game.sim.tick;
        let rests = |u: &Unit| {
            let other = u.rig.rest_until.max(u.vit.step_ready).saturating_sub(now);
            if a == Ability::MirrorStep { 0 } else { u.brine.rests(a, now).max(other) }
        };
        let rest = first.iter().map(|u| rests(u)).min().unwrap_or(0);
        let off = !first.iter().any(|u| u.energy >= r.energy * 10 && rests(u) == 0);
        let act = if r.aim == Aim::None {
            Do::Kind(lead, What::Order { order: Order::Cast(a, Target::None), queue: false })
        } else {
            Do::Take(Tool::Cast(a))
        };
        Some(Choice {
            icon: format!("can.{a:?}"),
            key: r.hotkey.into(),
            on: self.tool == Tool::Cast(a) || a == Ability::Set && first.iter().all(|u| u.set),
            off,
            rest: if r.rest > 0 && rest > 0 { thousandths(rest, r.rest).max(1) } else { 0 },
            act: Some(act),
            tip: self.ability_tip(a, off),
            ..Choice::default()
        })
    }

    fn buildings(&self, p: &mut Places, worker: KindId) {
        for kind in self.game.rules.made_by(worker).take(BACK) {
            let Some(k) = self.kind(kind) else { continue };
            let may = sg_base::may_make(&self.game.sim, &self.game.rules, self.game.me, kind);
            p.add(
                0,
                Choice {
                    icon: format!("kind.{}", k.key),
                    key: k.hotkey.into(),
                    on: self.tool == Tool::Build(kind),
                    off: may.is_err(),
                    act: Some(Do::Take(Tool::Build(kind))),
                    tip: self.kind_tip(kind, may),
                    ..Choice::default()
                },
            );
        }
        // Its letter would be one of a building's; the right button and Esc do the same.
        let back = Choice { key: String::new(), ..self.button("order.back", say::BACK, ' ', Do::Page(false)) };
        p.put(BACK, back);
    }

    fn house(&self, p: &mut Places, lead: KindId, first: &[&Unit]) {
        let Some(k) = self.kind(lead) else { return };
        let down = |w| self.button("order.teardown", w, keys::TEAR_DOWN, Do::Kind(lead, What::TearDown));
        if first.iter().all(|u| !u.finished()) {
            return p.put(BACK, Choice { icon: "order.cancel".into(), ..down(say::GIVE_UP) });
        }
        if first.iter().all(|u| u.rig.packed) {
            self.orders(p, false);
            let key = self.game.rules.ability(Ability::Pack).map_or('F', |r| r.hotkey);
            return p.put(5, self.button("order.unfold", say::UNFOLD, key, Do::Take(Tool::Build(lead))));
        }
        let (sim, rules, me) = (&self.game.sim, &self.game.rules, self.game.me);
        for kind in rules.made_by(lead) {
            let Some(row) = self.kind(kind) else { continue };
            let may = sg_base::may_make(sim, rules, me, kind);
            p.add(
                0,
                Choice {
                    icon: format!("kind.{}", row.key),
                    label: if row.brood > 1 { format!("x{}", row.brood) } else { String::new() },
                    key: row.hotkey.into(),
                    off: may.is_err(),
                    act: Some(Do::Kind(lead, What::Make { kind, one: true })),
                    tip: self.kind_tip(kind, may),
                    ..Choice::default()
                },
            );
        }
        for (i, up) in rules.upgrades.iter().enumerate().filter(|(_, up)| up.at == lead) {
            let id = UpgradeId(i as u16);
            let level = self.game.mine().level(id);
            let may = sg_base::may_learn(sim, rules, me, id);
            p.add(
                0,
                Choice {
                    icon: format!("up.{}", up.key),
                    label: if up.levels > 1 { format!("{level}/{}", up.levels) } else { String::new() },
                    label_ink: AMBER,
                    key: up.hotkey.into(),
                    on: level >= up.levels.max(1),
                    off: may.is_err(),
                    act: may.is_ok().then_some(Do::Kind(lead, What::Learn(id))),
                    tip: self.upgrade_tip(id, may),
                    ..Choice::default()
                },
            );
        }
        if !k.weapons.is_empty() {
            let stop = self.button("order.stop", say::STOP, keys::STOP, Do::All(What::Stop));
            p.add(0, stop);
            p.add(0, self.button("order.attack", say::ATTACK, keys::ATTACK, Do::Take(Tool::Attack)));
        }
        if rules.made_by(lead).next().is_some() {
            p.add(10, self.button("order.rally", say::RALLY, keys::RALLY, Do::Take(Tool::Rally)));
        }
        if k.people == People::Rig {
            let mut c = self.button("can.Overtime", say::OVERTIME, keys::OVERTIME, Do::Kind(lead, What::Overtime));
            c.on = first.iter().any(|u| u.rig.overtime);
            p.add(10, c);
        }
        for a in &k.abilities {
            if let Some(c) = self.ability(*a, lead, first) {
                p.add(10, c);
            }
        }
        p.put(BACK, down(say::TEAR_DOWN));
    }
}
