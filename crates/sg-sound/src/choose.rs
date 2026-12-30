//! What happened, as sounds. Knows the contract, not the engine.

use crate::{
    bank::Cue,
    dsp::Chance,
    voices::{Mood, Side, Throat},
    weapons::Gun,
    world::MIXES,
};
use sg_contract::{
    Ability, Event, Focus, Good, Kind, KindId, ONE, Order, People, PlayerId, Pos, Rules, ShotKind, Target, UnitId, What, World,
};
use sg_story::Say;

/// Who gives way when too many sound at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    /// Work, small steps.
    Murmur,
    Blow,
    /// Somebody falls, fuses, answers.
    Deed,
    /// Alarm, tide, buttons.
    Signal,
}

#[derive(Clone, Copy, Debug)]
pub struct Play {
    pub cue: Cue,
    /// `None` is heard everywhere.
    pub at: Option<Pos>,
    pub loud: f32,
    pub pitch: f32,
    pub rank: Rank,
}

pub struct Ear<'a> {
    pub world: &'a World,
    pub rules: &'a Rules,
    pub me: PlayerId,
    pub dice: &'a mut Chance,
    pub out: Vec<Play>,
}

pub fn side_of(p: People) -> Side {
    match p {
        People::Rig => Side::Rig,
        People::Brine => Side::Brine,
        People::Vit => Side::Vit,
    }
}
fn gun_of(shot: ShotKind, side: Side) -> Gun {
    match shot {
        ShotKind::Blow => Gun::Blow(side),
        ShotKind::Nail => Gun::Nail,
        ShotKind::Harpoon => Gun::Harpoon,
        ShotKind::Flame => Gun::Flame,
        ShotKind::Pile => Gun::Pile,
        ShotKind::Flak => Gun::Flak,
        ShotKind::Bomb => Gun::Bomb,
        ShotKind::Bubble => Gun::Bubble,
        ShotKind::Spines => Gun::Spines,
        ShotKind::Lightning => Gun::Lightning,
        ShotKind::Pearl => Gun::Pearl,
        ShotKind::Poison => Gun::Poison,
        ShotKind::Sting => Gun::Sting,
        ShotKind::Ray => Gun::Ray,
        ShotKind::Beam => Gun::Beam,
        ShotKind::Fire => Gun::Fire,
        ShotKind::Shard => Gun::Shard,
    }
}
fn heavy(gun: Gun) -> bool {
    matches!(gun, Gun::Pile | Gun::Bomb | Gun::Pearl | Gun::Beam | Gun::Harpoon)
}
/// 0 small, 1 middle, 2 the largest, by half their width.
fn size_of(k: &Kind) -> u8 {
    match k.radius {
        r if r < ONE / 4 => 0,
        r if r < ONE * 13 / 20 => 1,
        _ => 2,
    }
}
/// Everybody has a tone of its own, always the same.
fn own_pitch(k: &Kind) -> f32 {
    match k.key {
        "rivet" => 1.16,
        "torcher" => 0.86,
        "lookout" => 1.0,
        "bosun" => 0.74,
        key => 0.92 + 0.02 * (key.bytes().map(u32::from).sum::<u32>() % 9) as f32,
    }
}

/// What a chapter tells, as a chime and how loud. `over`: the game has ended with it, and its fanfare is enough.
pub fn chime(say: &Say, over: bool) -> Option<(Cue, f32)> {
    match say {
        Say::Line { who, .. } => Some((Cue::Speaks(who.people().map(side_of)), 0.2)),
        Say::Reached(_) => Some((Cue::Reached, 0.28)),
        Say::Step(_) => Some((Cue::NextStep, 0.24)),
        Say::Won if !over => Some((Cue::ChapterWon, 0.36)),
        Say::Lost if !over => Some((Cue::ChapterLost, 0.36)),
        Say::Won | Say::Lost | Say::Order(_) => None,
    }
}

impl Ear<'_> {
    pub fn play(&mut self, cue: Cue, at: Option<Pos>, loud: f32, pitch: f32, rank: Rank) {
        self.out.push(Play { cue, at, loud, pitch, rank });
    }
    fn here(&mut self, cue: Cue, at: Pos, loud: f32, rank: Rank) {
        self.play(cue, Some(at), loud, 1.0, rank);
    }
    fn kind(&self, kind: KindId) -> Option<&Kind> {
        self.rules.kinds.get(usize::from(kind.0))
    }
    fn side(&self, kind: KindId) -> Side {
        self.kind(kind).map_or(Side::Rig, |k| side_of(k.people))
    }
    pub fn my_side(&self) -> Side {
        self.world.players.get(usize::from(self.me.0)).map_or(Side::Rig, |p| side_of(p.people))
    }
    /// The voice of this kind. Buildings have no moods.
    pub fn say(&mut self, kind: KindId, mood: Mood, at: Option<Pos>, loud: f32) {
        let Some(k) = self.kind(kind) else { return };
        let (side, pitch) = (side_of(k.people), own_pitch(k));
        let cue = match side {
            _ if k.size.is_some() => Cue::House(side),
            Side::Rig if k.crew => Cue::Say(Throat::Hum, 0, mood),
            Side::Rig => Cue::Say(Throat::Toot, size_of(k), mood),
            Side::Brine => Cue::Say(Throat::Sea, size_of(k), mood),
            Side::Vit => Cue::Say(Throat::Glass, size_of(k), mood),
        };
        self.play(cue, at, loud, pitch, Rank::Deed);
    }
    /// Somebody of the player's answers, or shows that it was looked at.
    pub fn chosen(&mut self, units: &[UnitId], lead: Option<KindId>) {
        let first = units.iter().find(|id| lead.is_none() || self.world.units.get(**id).map(|u| u.kind) == lead).or(units.first());
        if let Some(u) = first.and_then(|id| self.world.units.get(*id)) {
            let loud = if u.player == self.me { 0.42 } else { 0.2 };
            self.say(u.kind, Mood::Asked, None, loud);
        }
    }
    pub fn ordered(&mut self, units: &[UnitId], what: &What) {
        let mood = match what {
            What::Order { order, .. } => match order {
                Order::Attack(_) | Order::AttackMove(_) | Order::AttackGround(_) => Mood::Angry,
                // The ability itself is heard.
                Order::Cast(_, Target::None) => return,
                _ => Mood::Going,
            },
            What::Fuse(_) => Mood::Going,
            _ => return,
        };
        // Buildings that get an order (drive, unfold) speak only when nobody else can.
        let world = self.world;
        let kinds = || units.iter().filter_map(|id| world.units.get(*id)).map(|u| u.kind);
        let walks = |k: &KindId| self.rules.kinds.get(usize::from(k.0)).is_some_and(|k| k.size.is_none());
        if let Some(kind) = kinds().find(walks).or_else(|| kinds().next()) {
            self.say(kind, mood, None, 0.42);
        }
    }

    pub fn hear(&mut self, event: &Event) {
        let me = self.me;
        match *event {
            Event::Shot { kind, shot, from, .. } => {
                let gun = gun_of(shot, self.side(kind));
                let size = self.kind(kind).map_or(0, |k| if k.size.is_some() { 1 } else { size_of(k) });
                let loud = [0.24, 0.32, 0.42][usize::from(size)] + if heavy(gun) { 0.14 } else { 0.0 };
                self.play(Cue::Shoot(gun), Some(from), loud, [1.08, 1.0, 0.86][usize::from(size)], Rank::Blow);
            }
            Event::Jump { shot, from, .. } => self.play(Cue::Shoot(gun_of(shot, Side::Vit)), Some(from), 0.2, 1.25, Rank::Murmur),
            Event::Hit { shot, at, splash, on, damage, shield, .. } => self.hit(shot, at, splash, on, damage, shield),
            Event::Fell { kind, player, at, .. } => {
                let Some(k) = self.kind(kind) else { return };
                let (side, size, building, pitch) = (side_of(k.people), size_of(k), k.size.is_some(), own_pitch(k));
                let flesh = side == Side::Rig && !k.machine && !building;
                let more = if player == me { 1.15 } else { 1.0 };
                if building {
                    self.here(Cue::Collapse(side), at, 0.85 * more, Rank::Signal);
                } else if flesh {
                    self.play(Cue::Say(Throat::Hum, 0, Mood::Falling), Some(at), 0.42 * more, pitch, Rank::Deed);
                } else {
                    self.play(Cue::Fall(side, size), Some(at), [0.42, 0.56, 0.9][usize::from(size)] * more, pitch, Rank::Deed);
                }
            }
            Event::Alarm { player, base, .. } if player == me => {
                self.play(Cue::Alarm(self.my_side()), None, if base { 0.6 } else { 0.34 }, 1.0, Rank::Signal);
            }
            Event::Placed { kind, player, at, .. } => {
                self.here(Cue::Placed(self.side(kind)), at, if player == me { 0.5 } else { 0.35 }, Rank::Deed);
            }
            Event::Built { kind, player, at, .. } => {
                if player == me {
                    self.play(Cue::Built(self.side(kind)), None, 0.38, 1.0, Rank::Signal);
                } else {
                    self.here(Cue::Made(self.side(kind)), at, 0.4, Rank::Deed);
                }
            }
            Event::Made { kind, player, at, .. } => {
                if player == me {
                    self.play(Cue::Made(self.side(kind)), None, 0.16, 1.0, Rank::Deed);
                    self.say(kind, Mood::Asked, Some(at), 0.36);
                } else {
                    self.here(Cue::Made(self.side(kind)), at, 0.24, Rank::Murmur);
                }
            }
            Event::Learnt { player, .. } if player == me => self.play(Cue::Learnt(self.my_side()), None, 0.42, 1.0, Rank::Signal),
            Event::Refused { player, .. } if player == me => self.play(Cue::Refused, None, 0.4, 1.0, Rank::Signal),
            Event::TornDown { at, .. } => self.here(Cue::Torn, at, 0.6, Rank::Deed),
            Event::Brought { player, good, at, .. } => {
                let side = self.world.players.get(usize::from(player.0)).map_or(Side::Rig, |p| side_of(p.people));
                let cue = if good == Good::Salt { Cue::Brought(side) } else { Cue::Glow(side) };
                self.here(cue, at, if player == me { 0.15 } else { 0.08 }, Rank::Murmur);
            }
            Event::Empty { at, .. } => self.here(Cue::Empty, at, 0.36, Rank::Deed),
            Event::Bailed { at, .. } => self.here(Cue::Bail, at, 0.42, Rank::Deed),
            Event::Restarted { at, .. } => self.here(Cue::Restart, at, 0.62, Rank::Deed),
            Event::Wrecked { wreck, at } => {
                let kind = self.world.wrecks.get(wreck).and_then(|w| self.kind(w.kind));
                let size = kind.map_or(1, |k| if k.size.is_some() { 2 } else { size_of(k) });
                let (loud, pitch) = [(0.3, 1.2), (0.38, 1.0), (0.5, 0.8)][usize::from(size)];
                self.play(Cue::Wrecked, Some(at), loud, pitch, Rank::Deed);
            }
            Event::Packed { unit, open } => self.at_unit(if open { Cue::Unpack } else { Cue::Pack }, unit, 0.5),
            Event::Tide { high, called_by } => {
                if called_by.is_some() {
                    self.play(Cue::Conch, None, 0.4, 1.0, Rank::Signal);
                }
                // One must notice it: the sea decides half of all fights.
                self.play(if high { Cue::TideIn } else { Cue::TideOut }, None, if high { 0.62 } else { 0.4 }, 1.0, Rank::Signal);
            }
            Event::Hatched { at, .. } => self.here(Cue::Hatch, at, 0.5, Rank::Deed),
            Event::Moulted { age, at, .. } => {
                let old = age >= 2;
                self.play(Cue::Moult, Some(at), if old { 0.6 } else { 0.45 }, if old { 0.8 } else { 1.05 }, Rank::Deed);
            }
            Event::Fused { kind, at, .. } => self.here(Cue::Fuse(self.mix_of(kind)), at, 0.55, Rank::Deed),
            Event::Shattered { at, .. } => self.here(Cue::Shatter, at, 0.6, Rank::Deed),
            Event::Focused { player, on } if player == me => {
                let on = match on {
                    Focus::Kiln => 0,
                    Focus::Ward => 1,
                    Focus::Edge => 2,
                };
                self.play(Cue::Focus(on), None, 0.42, 1.0, Rank::Signal);
            }
            Event::Stepped { from, to, .. } => {
                self.here(Cue::Step, to, 0.42, Rank::Deed);
                self.here(Cue::Step, from, 0.36, Rank::Deed);
            }
            Event::Cast { ability, at, to, .. } => self.cast(ability, at, to),
            Event::Set { unit, on } => {
                if let Some(u) = self.world.units.get(unit) {
                    let side = self.side(u.kind);
                    self.here(if on { Cue::SetUp(side) } else { Cue::SetDown(side) }, u.at, 0.5, Rank::Deed);
                }
            }
            Event::Out { player } if player != me => self.play(Cue::Gong, None, 0.45, 1.0, Rank::Signal),
            Event::Over { team } => {
                // Whoever only looks on is glad for the winner. A draw (`DRAW`) is no team, so the players hear a loss.
                let mine = self.world.players.get(usize::from(me.0)).is_none_or(|p| p.team == team || p.computer.is_some());
                self.play(if mine { Cue::Won } else { Cue::Lost }, None, 0.6, 1.0, Rank::Signal);
            }
            _ => {}
        }
    }

    fn at_unit(&mut self, cue: Cue, unit: UnitId, loud: f32) {
        if let Some(u) = self.world.units.get(unit) {
            self.here(cue, u.at, loud, Rank::Deed);
        }
    }
    fn hit(&mut self, shot: ShotKind, at: Pos, splash: i32, on: Option<UnitId>, damage: i32, shield: bool) {
        // Nobody knows any more who struck; from the shot one can only tell when it was no blow. A blow sounds like the one it hits.
        let on = on.and_then(|id| self.world.units.get(id)).and_then(|u| self.kind(u.kind));
        let struck = on.map(|k| (side_of(k.people), k.people == People::Rig && !k.machine && k.size.is_none()));
        let gun = gun_of(shot, struck.map_or(Side::Rig, |s| if s.1 { Side::Brine } else { s.0 }));
        let force = (damage.max(1) as f32 / 40.0).sqrt().clamp(0.35, 1.2);
        let loud = 0.26 * force + if splash > 0 { 0.16 } else { 0.0 };
        self.here(Cue::Hit(gun), at, loud, Rank::Blow);
        if shield {
            self.play(Cue::Shield, Some(at), 0.2, 1.0, Rank::Murmur);
        } else if let Some((side, false)) = struck
            && self.dice.unit() < 0.6
        {
            self.play(Cue::Skin(side), Some(at), 0.18 * force, 1.15 - 0.25 * force, Rank::Murmur);
        }
    }
    fn cast(&mut self, ability: Ability, at: Pos, to: Pos) {
        let (cue, at, loud) = match ability {
            // They have events of their own.
            Ability::Set | Ability::Pack => return,
            Ability::Hook => (Cue::Hook, at, 0.55),
            Ability::Overtime => (Cue::Whistle, at, 0.5),
            Ability::Flare => (Cue::Rocket, at, 0.5),
            Ability::Ink => (Cue::Ink, to, 0.5),
            Ability::Grab => (Cue::Grab, at, 0.5),
            Ability::Puff => (Cue::Shoot(Gun::Poison), at, 0.5),
            Ability::Swallow => (Cue::Gulp, at, 0.7),
            Ability::CallTide => (Cue::Conch, at, 0.6),
            Ability::Blink | Ability::MirrorStep => (Cue::Step, at, 0.42),
            Ability::Images => (Cue::Images, to, 0.42),
            Ability::Sweep => (Cue::Sweep, at, 0.7),
        };
        self.here(cue, at, loud, Rank::Deed);
    }
    /// Which colours a kind was fused of, as a place in [`MIXES`].
    fn mix_of(&self, kind: KindId) -> u8 {
        let mut mix = [0u8; 3];
        for part in self.kind(kind).map_or(&[][..], |k| &k.fused_of) {
            match self.kind(*part).map(|k| k.key) {
                Some("flint") => mix[0] += 1,
                Some("glint") => mix[1] += 1,
                Some("gloss") => mix[2] += 1,
                _ => {}
            }
        }
        MIXES.iter().position(|m| *m == mix).unwrap_or(MIXES.len() - 1) as u8
    }

    /// Work that goes on where one looks: one that digs, one building that makes something, one fire; by chance. `sees` says whether a
    /// place is in sight.
    pub fn work(&mut self, focus: Pos, sees: impl Fn(Pos) -> bool) {
        let near = |at: Pos| at.dist(focus) < 13 * ONE && sees(at);
        let mut found = [None::<(Cue, Pos)>; 3];
        let mut seen = [0u32; 3];
        let mut offer = |which: usize, cue: Cue, at: Pos, dice: &mut Chance| {
            seen[which] += 1;
            if dice.unit() * seen[which] as f32 <= 1.0 {
                found[which] = Some((cue, at));
            }
        };
        for (_, u) in self.world.units.iter() {
            if !u.here() || !u.finished() || !near(u.at) {
                continue;
            }
            let Some(k) = self.rules.kinds.get(usize::from(u.kind.0)) else { continue };
            let side = side_of(k.people);
            if u.harvest.working || k.key == "reef" {
                offer(0, Cue::Harvest(side), u.at, self.dice);
            }
            if k.on_vent {
                offer(1, Cue::Glow(side), u.at, self.dice);
            } else if k.size.is_some() && !u.base.queue.is_empty() {
                offer(1, Cue::Busy(side), u.at, self.dice);
            }
        }
        for (_, z) in self.world.zones.iter() {
            if z.kind == sg_contract::ZoneKind::Fire && near(z.at) {
                offer(2, Cue::Crackle, z.at, self.dice);
            }
        }
        for ((cue, at), loud) in found.into_iter().zip([0.15, 0.13, 0.22]).filter_map(|(f, loud)| Some((f?, loud))) {
            self.here(cue, at, loud, Rank::Murmur);
        }
    }
}
