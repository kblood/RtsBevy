//! What a computer player knows: its own, what `sight` says it sees, and what it remembers. Nobody else in this crate looks at the units of
//! others in the world.

use crate::hand::Purse;
use sg_contract::*;

pub type Seen<'a> = (UnitId, &'a Unit);

/// So long it counts on an army it has seen.
const MEMORY: u32 = secs(150);
/// Groups in `MindPart::group`.
pub const HOME: u8 = 1;
pub const ATTACK: u8 = 2;
pub const SCOUT: u8 = 3;
pub const HARASS: u8 = 4;

pub struct Eyes<'a> {
    pub w: &'a World,
    pub rules: &'a Rules,
    pub me: PlayerId,
    pub people: People,
    pub skill: Skill,
    pub now: u32,
    pub mine: Vec<Seen<'a>>,
    /// Enemies in sight now; units and buildings.
    pub foes: Vec<Seen<'a>>,
    /// Finished main buildings that stand, the oldest first.
    pub mains: Vec<Seen<'a>>,
    pub home: Pos,
    pub purse: Purse,
    /// By kind: how many are finished, and how many are being made or ordered.
    done: Vec<i32>,
    coming: Vec<i32>,
}

impl<'a> Eyes<'a> {
    /// `None` when nothing is left.
    pub fn look(w: &'a World, rules: &'a Rules, me: PlayerId, skill: Skill) -> Option<Eyes<'a>> {
        let player = w.player(me);
        let mut mine = Vec::new();
        let mut foes = Vec::new();
        for (id, u) in w.units.iter() {
            if u.gone.is_some() {
                continue;
            }
            if u.player == me {
                mine.push((id, u));
            } else if u.inside.is_none() && w.enemies(me, u.player) && w.sees(me, u) {
                foes.push((id, u));
            }
        }
        let main = |s: &&Seen| rules.kind(s.1.kind).main;
        let mains: Vec<Seen> = mine.iter().filter(main).filter(|(_, u)| u.finished() && !u.rig.packed).copied().collect();
        let first = mains
            .first()
            .or_else(|| mine.iter().find(|s| rules.kind(s.1.kind).size.is_some()))
            .or_else(|| mine.iter().find(|s| s.1.here()))?;
        let home = first.1.at;
        let mut e = Eyes {
            w,
            rules,
            me,
            people: player.people,
            skill,
            now: w.tick,
            mine,
            foes,
            mains,
            home,
            purse: Purse { salt: player.salt, glow: player.glow, room: player.room.min(200) - player.room_used },
            done: vec![0; rules.kinds.len()],
            coming: vec![0; rules.kinds.len()],
        };
        e.count();
        Some(e)
    }
    fn count(&mut self) {
        let (rules, mine) = (self.rules, std::mem::take(&mut self.mine));
        for (_, u) in &mine {
            let nr = usize::from(u.kind.0);
            if u.image_until.is_some() || nr >= self.done.len() {
                continue;
            }
            if u.finished() { self.done[nr] += 1 } else { self.coming[nr] += 1 }
            let queue = u.base.queue.iter().filter_map(|m| if let Making::Unit(k) = m { Some(*k) } else { None });
            for k in queue.chain(u.brine.eggs.iter().map(|x| x.0)) {
                if let Some(n) = self.coming.get_mut(usize::from(k.0)) {
                    *n += i32::from(rules.kind(k).brood.max(1));
                }
            }
            if !rules.kind(u.kind).worker {
                continue;
            }
            // On the way to a place where nothing stands yet: the price is still to pay.
            for o in &u.orders {
                if let Order::Build(k, at) = o
                    && let Some(size) = rules.kinds.get(usize::from(k.0)).and_then(|k| k.size)
                    && !mine.iter().any(|(_, b)| b.kind == *k && tile_of_middle(b.at, size) == *at)
                {
                    self.coming[usize::from(k.0)] += 1;
                    self.purse.take(rules.kind(*k).salt, rules.kind(*k).glow);
                }
            }
        }
        self.mine = mine;
    }

    pub fn kind(&self, u: &Unit) -> &'a Kind {
        self.rules.kind(u.kind)
    }
    pub fn named(&self, key: &str) -> Option<KindId> {
        self.rules.kinds.iter().position(|k| k.key == key).map(|i| KindId(i as u16))
    }
    pub fn is(&self, u: &Unit, key: &str) -> bool {
        self.kind(u).key == key
    }
    pub fn done(&self, k: KindId) -> i32 {
        self.done.get(usize::from(k.0)).copied().unwrap_or(0)
    }
    pub fn coming(&self, k: KindId) -> i32 {
        self.coming.get(usize::from(k.0)).copied().unwrap_or(0)
    }
    pub fn all(&self, k: KindId) -> i32 {
        self.done(k) + self.coming(k)
    }
    pub fn counts(&self) -> Vec<i32> {
        self.done.iter().zip(&self.coming).map(|(a, b)| a + b).collect()
    }
    /// Kinds of the own people that are so.
    pub fn sort(&self, so: impl Fn(&Kind) -> bool) -> Option<KindId> {
        self.rules.ids().find(|k| self.rules.kind(*k).people == self.people && so(self.rules.kind(*k)))
    }
    pub fn worker(&self) -> KindId {
        self.rules.worker_of(self.people)
    }
    pub fn workers(&self) -> impl Iterator<Item = Seen<'a>> + '_ {
        self.mine.iter().copied().filter(|(_, u)| self.kind(u).worker && u.finished())
    }
    pub fn buildings(&self) -> impl Iterator<Item = Seen<'a>> + '_ {
        self.mine.iter().copied().filter(|(_, u)| self.kind(u).size.is_some())
    }
    /// All that can be led into a fight and stand on the map.
    pub fn fighters(&self) -> impl Iterator<Item = Seen<'a>> + '_ {
        self.mine.iter().copied().filter(|(_, u)| u.here() && u.image_until.is_none() && self.fights(u.kind))
    }
    pub fn fights(&self, k: KindId) -> bool {
        let k = self.rules.kind(k);
        !k.worker && k.size.is_none()
    }
    pub fn group(&self, group: u8) -> impl Iterator<Item = Seen<'a>> + '_ {
        self.fighters().filter(move |(_, u)| u.mind.group == group)
    }

    /// What a unit of this kind has cost, glow counted half as much again.
    pub fn worth(&self, k: KindId) -> i32 {
        let kind = self.rules.kind(k);
        if !kind.fused_of.is_empty() {
            return kind.fused_of.iter().map(|p| self.price(*p)).sum::<i32>() * 115 / 100;
        }
        self.price(k)
    }
    fn price(&self, k: KindId) -> i32 {
        let kind = self.rules.kind(k);
        (kind.salt + kind.glow * 3 / 2) / i32::from(kind.brood.max(1))
    }
    /// How much it counts in a fight: its price, less when hurt, more when old; buildings only when they shoot.
    pub fn power(&self, u: &Unit) -> i32 {
        let k = self.kind(u);
        if k.worker || (k.size.is_some() && (k.weapons.is_empty() || !u.finished())) {
            return 0;
        }
        let worth = if k.size.is_some() { self.worth(u.kind) * 3 / 2 } else { self.worth(u.kind) };
        let full = (self.rules.most_hp(u) + k.shield).max(1);
        let left = (u.hp + u.shield).clamp(0, full);
        // Half its worth hangs on its health: also the last blow counts.
        let worth = worth * (100 + 30 * i32::from(u.age)) / 100;
        worth / 2 + (i64::from(worth / 2) * i64::from(left) / i64::from(full)) as i32
    }
    pub fn foe_power(&self, at: Pos, tiles: i32) -> i32 {
        self.foes.iter().filter(|(_, u)| near(u.at, at, tiles)).map(|(_, u)| self.power(u)).sum()
    }
    /// Towers of enemies near there that are only remembered.
    pub fn guard_power(&self, at: Pos, tiles: i32) -> i32 {
        let armed = |r: &&Remembered| !self.rules.kind(r.kind).weapons.is_empty() && !self.foes.iter().any(|f| f.0 == r.unit);
        let old = self.old_buildings().filter(|r| near(r.at, at, tiles)).filter(armed);
        old.map(|r| self.worth(r.kind) * 3 / 2).sum()
    }
    pub fn own_power(&self, at: Pos, tiles: i32) -> i32 {
        self.mine.iter().filter(|(_, u)| u.here() && u.image_until.is_none() && near(u.at, at, tiles)).map(|(_, u)| self.power(u)).sum()
    }
    /// Can a unit of this kind strike that one at all?
    pub fn hits(&self, k: KindId, foe: &Unit) -> bool {
        let air = self.kind(foe).flies;
        self.rules.kind(k).weapons.iter().any(|w| if air { w.air } else { w.ground })
    }
    /// The longest reach on the ground, in parts.
    pub fn reach(&self, u: &Unit, when: impl Fn(When) -> bool) -> i32 {
        let me = self.w.player(self.me);
        self.kind(u).weapons.iter().filter(|w| w.ground && when(w.when)).map(|w| self.rules.reach_of(u, me, w)).max().unwrap_or(0)
    }

    fn known(&self) -> Option<&'a Known> {
        self.w.known.get(usize::from(self.me.0))
    }
    /// Has it ever seen this tile?
    pub fn knows(&self, t: Tile) -> bool {
        self.w.map.holds(t) && self.known().and_then(|k| k.tiles.get(self.w.map.nr(t))).is_some_and(|n| *n > 0)
    }
    pub fn sees(&self, t: Tile) -> bool {
        self.known().is_some_and(|k| k.sees(&self.w.map, t))
    }
    /// Fields it has found and that are not empty, as far as it knows.
    pub fn fields(&self) -> impl Iterator<Item = (FieldId, &'a Field)> + '_ {
        self.w.fields.iter().filter(|(_, f)| self.knows(f.at) && f.left > 0)
    }
    pub fn old_buildings(&self) -> impl Iterator<Item = &'a Remembered> + '_ {
        self.known().into_iter().flat_map(|k| &k.remembered).filter(|r| self.w.enemies(self.me, r.player))
    }
    /// Buildings of enemies, seen or remembered: place and kind.
    pub fn foe_buildings(&self) -> Vec<(Pos, KindId)> {
        let mut all: Vec<(UnitId, Pos, KindId)> = self.old_buildings().map(|r| (r.unit, r.at, r.kind)).collect();
        for (id, u) in &self.foes {
            if self.kind(u).size.is_some() && !all.iter().any(|a| a.0 == *id) {
                all.push((*id, u.at, u.kind));
            }
        }
        all.into_iter().map(|a| (a.1, a.2)).collect()
    }
    /// The nearest place where an enemy may have begun, or his nearest known main building.
    pub fn foe_home(&self) -> Pos {
        let mains = self.foe_buildings().into_iter().filter(|b| self.rules.kind(b.1).main).map(|b| b.0);
        let starts = self.w.map.starts.iter().map(|t| t.middle()).filter(|p| !near(*p, self.home, 10));
        let middle = Pos { x: i32::from(self.w.map.wide) * ONE / 2, y: i32::from(self.w.map.high) * ONE / 2 };
        mains.min_by_key(|p| p.dist2(self.home)).or_else(|| starts.min_by_key(|p| p.dist2(self.home))).unwrap_or(middle)
    }

    pub fn remember(&self, mind: &mut Mind) {
        // Whoever fell before its eyes, or is no longer where it was, is struck off; one that is only out of sight stays.
        mind.seen.retain(|s| {
            let fell = self.w.units.get(s.unit).is_none_or(|u| u.gone.is_some());
            s.tick + MEMORY > self.now && !(fell && self.sees(s.at.tile()))
        });
        for (id, u) in &self.foes {
            if self.kind(u).size.is_some() {
                continue;
            }
            let new = Sighting { unit: *id, kind: u.kind, player: u.player, at: u.at, tick: self.now };
            match mind.seen.iter().position(|s| s.unit == *id) {
                Some(nr) => mind.seen[nr] = new,
                None if mind.seen.len() < 250 => mind.seen.push(new),
                None => {}
            }
        }
    }
    /// Worth of the strongest army of an enemy that it has seen.
    pub fn seen_army(&self, mind: &Mind) -> i32 {
        let of = |p: PlayerId| mind.seen.iter().filter(|s| s.player == p && self.fights(s.kind)).map(|s| self.worth(s.kind)).sum::<i32>();
        self.w.player_ids().filter(|p| self.w.enemies(self.me, *p)).map(of).max().unwrap_or(0)
    }
    /// How well one of this kind does against what it has seen, in percent.
    pub fn fit(&self, k: KindId, mind: &Mind) -> i32 {
        let me = self.rules.kind(k);
        let (mut sum, mut all) = (0i64, 0i64);
        for s in mind.seen.iter().filter(|s| self.fights(s.kind)) {
            let foe = self.rules.kind(s.kind);
            let worth = i64::from(self.worth(s.kind).max(10));
            let mut best = 15;
            for w in me.weapons.iter().filter(|w| if foe.flies { w.air } else { w.ground }) {
                let more = w.bonus.filter(|b| b.0 == foe.body).map_or(0, |b| 100 * b.1 / w.damage.max(1));
                let wide = if (w.splash > 0 || w.line || w.jumps > 0) && foe.body == Body::Soft { 25 } else { 0 };
                best = best.max(100 + more.min(80) + wide);
            }
            if me.flies && !foe.weapons.iter().any(|w| w.air) {
                best += 30;
            }
            sum += i64::from(best) * worth;
            all += worth;
        }
        // Without knowing anything, or with little: as planned.
        ((sum + 300 * 100) / (all + 300)) as i32
    }
    pub fn kind_speed(&self, k: KindId) -> i32 {
        self.rules.kind(k).speed
    }
    pub fn high_tide(&self) -> bool {
        self.w.tide.high
    }
    /// Ticks until the tide is high; 0 when it is.
    pub fn to_high_tide(&self) -> u32 {
        if self.w.tide.high { 0 } else { self.w.tide.turns.saturating_sub(self.now) }
    }
}

pub fn near(a: Pos, b: Pos, tiles: i32) -> bool {
    let most = i64::from(tiles) * i64::from(ONE);
    a.dist2(b) <= most * most
}
/// The mean place.
pub fn centre<'a>(of: impl IntoIterator<Item = &'a Unit>) -> Option<Pos> {
    let (mut x, mut y, mut n) = (0i64, 0i64, 0i64);
    for u in of {
        (x, y, n) = (x + i64::from(u.at.x), y + i64::from(u.at.y), n + 1);
    }
    (n > 0).then(|| Pos { x: (x / n) as i32, y: (y / n) as i32 })
}
/// Does it stand idle, or do something that may be broken off for another place to go?
pub fn at_ease(u: &Unit) -> bool {
    let simple = matches!(
        u.order(),
        None | Some(Order::Move(_) | Order::AttackMove(_) | Order::Attack(_) | Order::AttackGround(_) | Order::Patrol(..) | Order::Hold | Order::Follow(_))
    );
    simple && !u.set && u.vit.fusing.is_none() && u.here()
}
/// Is it already on its way there, or there with nothing else to do?
pub fn bound_for(u: &Unit, to: Pos, slack: i32) -> bool {
    match u.order() {
        Some(Order::Move(p) | Order::AttackMove(p)) => near(*p, to, slack),
        None => near(u.at, to, slack),
        _ => false,
    }
}
