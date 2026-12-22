//! Tries to break the simulation with orders: random ones, senseless ones, and those that go wrong in the same tick. Owner: lane `match`.
//!
//! `cargo run -p sg-sim --example breaker -- [--level twinbay] [--seed 1] [--games 8] [--ticks 3000] [--calm] [--trace unit]`
//! Without a level: all of them in turn, each game with the next seed. `--calm`: no lightning, no gifts, only orders. `--trace 12`: tells what
//! happens to one unit (`--trace all`: every command). Fails when anything is broken; the seed and the tick are enough to see it again.

use sg_contract::*;
use sg_sim::check::Watch;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// With more than this nobody gets presents any more.
const CROWD: usize = 70;
/// The same order this long on the same spot has no end.
const FOR_EVER: u32 = secs(75);
/// Told of each sort; the rest is only counted.
const TOLD: u32 = 3;

struct Args(Vec<String>);
impl Args {
    fn word(&self, name: &str) -> Option<&str> {
        let at = self.0.iter().position(|a| a == name)?;
        self.0.get(at + 1).map(String::as_str)
    }
    fn number(&self, name: &str, usual: u32) -> u32 {
        self.word(name).and_then(|w| w.parse().ok()).unwrap_or(usual)
    }
    fn flag(&self, name: &str) -> bool {
        self.0.iter().any(|a| a == name)
    }
}

fn main() {
    let args = Args(std::env::args().skip(1).collect());
    let rules = sg_rules::rules();
    let levels: Vec<&str> = match args.word("--level") {
        Some(l) => vec![l],
        None => sg_maps::levels().iter().map(|l| l.key).collect(),
    };
    let (first, games, ticks) = (args.number("--seed", 1), args.number("--games", levels.len() as u32), args.number("--ticks", 3000));
    let mut all = Sorts::default();
    let mut done = 0;
    for g in 0..games {
        let seed = first + g;
        // By the seed, not by the place in the series, so that one game alone can be seen again.
        let level = levels[seed as usize % levels.len()];
        let mut game = Game::new(&rules, level, seed, &args);
        let mut found = Sorts::default();
        let ran = catch_unwind(AssertUnwindSafe(|| game.play(ticks, &mut found)));
        if ran.is_err() {
            let last: Vec<String> = game.w.now.iter().chain(&game.w.queue).map(|c| format!("{c:?}")).collect();
            found.add(game.w.tick, "PANIC: see above".into());
            println!("  the commands of that tick: {last:#?}");
        }
        done += game.w.tick;
        println!(
            "{level} seed {seed}: {} ticks, {} commands, {} units left, out {:?}, over {:?}, {} faults",
            game.w.tick,
            game.said,
            game.w.units.len(),
            game.w.players.iter().map(|p| p.lost).collect::<Vec<_>>(),
            game.w.over,
            found.0.values().map(|s| s.0).sum::<u32>()
        );
        for (sort, (count, told)) in found.0 {
            println!("  {count:5} {sort}");
            told.iter().for_each(|t| println!("        {t}"));
            let row = all.0.entry(sort).or_default();
            row.0 += count;
        }
    }
    println!("{games} games, {done} ticks; {}", if all.0.is_empty() { "nothing broken" } else { "BROKEN:" });
    all.0.iter().for_each(|(sort, (count, _))| println!("  {count:5} {sort}"));
    std::process::exit(i32::from(!all.0.is_empty()));
}

/// How often, and the first few.
#[derive(Default)]
struct Sorts(BTreeMap<String, (u32, Vec<String>)>);
impl Sorts {
    fn add(&mut self, tick: u32, what: String) {
        let sort = what.split(':').next().unwrap_or_default().to_string();
        let row = self.0.entry(sort).or_default();
        row.0 += 1;
        if row.0 <= TOLD {
            row.1.push(format!("tick {tick}: {what}"));
        }
    }
}

struct Game<'a> {
    w: World,
    rules: &'a Rules,
    dice: Dice,
    watch: Watch,
    said: u32,
    calm: bool,
    trace: Option<String>,
    /// First order and place of each, and since when.
    same: BTreeMap<UnitId, (Order, Pos, u32)>,
    /// Ids that were alive once.
    dead: Vec<UnitId>,
    last: String,
}
impl<'a> Game<'a> {
    fn new(rules: &'a Rules, level: &str, seed: u32, args: &Args) -> Game<'a> {
        let mut dice = Dice::new(u64::from(seed) * 7919);
        let mut setup = sg_maps::usual(level, u64::from(seed));
        if !matches!(level, "arena" | "showcase") {
            for s in &mut setup.seats {
                s.people = People::ALL[dice.below(3) as usize];
                s.computer = if dice.chance(300) { Some(Skill::Sharp) } else { None };
            }
        }
        let w = sg_maps::start(&setup, rules);
        let mut game = Game {
            w,
            rules,
            dice,
            watch: Watch::default(),
            said: 0,
            calm: args.flag("--calm"),
            trace: args.word("--trace").map(str::to_string),
            same: BTreeMap::new(),
            dead: Vec::new(),
            last: String::new(),
        };
        if !game.calm {
            game.presents();
        }
        game
    }

    fn play(&mut self, ticks: u32, found: &mut Sorts) {
        let mut twin: Option<World> = None;
        for t in 1..=ticks {
            if !self.calm {
                self.fate(t);
            }
            self.commands();
            if t % 1000 == 700 {
                match sg_maps::load(&sg_maps::save(&self.w)) {
                    Ok(w) => twin = Some(w),
                    Err(why) => found.add(t, format!("save: can't be loaded: {why}")),
                }
            }
            // A loaded game goes on like the one that was saved, for as long as this one lasts.
            if let Some(b) = &mut twin {
                b.queue = self.w.queue.clone();
                b.asks = self.w.asks.clone();
                b.tide = self.w.tide.clone();
                for ((_, a), (_, b)) in self.w.units.iter().zip(b.units.iter_mut()) {
                    b.energy = a.energy;
                }
                for (a, b) in self.w.players.iter().zip(&mut b.players) {
                    (b.salt, b.glow) = (a.salt, a.glow);
                }
                sg_sim::step(b, self.rules);
            }
            let before = Ledger::of(&self.w);
            self.watch.before(&self.w, self.rules);
            let ids = self.w.units.ids();
            sg_sim::step(&mut self.w, self.rules);
            self.dead.extend(ids.iter().filter(|id| self.w.units.get(**id).is_none()));
            for bad in self.watch.look(&self.w, self.rules) {
                found.add(self.w.tick, bad);
            }
            self.own_checks(&before, found);
            if t % 1000 == 790
                && let Some(b) = twin.take()
                && sg_sim::print_of(&b) != sg_sim::print_of(&self.w)
            {
                found.add(self.w.tick, format!("save: the loaded game went another way: {}", differs(&self.w, &b)));
            }
            self.tell();
            if self.w.over.is_some() {
                return;
            }
        }
        // Nobody can live without houses.
        for p in self.w.player_ids() {
            let units = self.w.units.ids();
            self.w.queue.push(Command { tick: 0, by: p, units, what: What::TearDown });
        }
        for _ in 0..3 {
            sg_sim::step(&mut self.w, self.rules);
        }
        if self.w.over.is_none() && self.w.level != "showcase" && self.w.level != "arena" && self.w.players.len() > 1 {
            found.add(
                self.w.tick,
                format!("no end: all is torn down, lost {:?}", self.w.players.iter().map(|p| p.lost).collect::<Vec<_>>()),
            );
        }
    }

    // ---- what is thrown at it

    fn person(&mut self) -> PlayerId {
        PlayerId(self.dice.below(self.w.players.len().max(1) as u32) as u8)
    }
    fn place(&mut self) -> Pos {
        let (wide, high) = (i32::from(self.w.map.wide) * ONE, i32::from(self.w.map.high) * ONE);
        match self.dice.below(20) {
            0 => Pos { x: i32::MAX, y: i32::MIN },
            1 => Pos { x: -1, y: high },
            2 => Pos { x: self.dice.between(-90_000, 900_000), y: self.dice.between(-90_000, 900_000) },
            // Mostly near somebody: there things happen.
            3..15 => match self.anybody().and_then(|id| self.w.units.get(id)).map(|u| u.at) {
                Some(at) => Pos { x: at.x + self.dice.between(-6 * ONE, 6 * ONE), y: at.y + self.dice.between(-6 * ONE, 6 * ONE) },
                None => Pos::default(),
            },
            _ => Pos { x: self.dice.between(0, wide - 1), y: self.dice.between(0, high - 1) },
        }
    }
    fn anybody(&mut self) -> Option<UnitId> {
        if self.dice.chance(40) {
            return self.dice.pick(&self.dead).copied().or(Some(UnitId(u32::MAX)));
        }
        let ids = self.w.units.ids();
        self.dice.pick(&ids).copied()
    }
    /// Of this player and like that.
    fn some(&self, by: PlayerId, like: impl Fn(&Unit, &Kind) -> bool) -> Vec<UnitId> {
        let rules = self.rules;
        self.w.units.iter().filter(|(_, u)| u.player == by && like(u, rules.kind(u.kind))).map(|r| r.0).collect()
    }
    fn group(&mut self, by: PlayerId) -> Vec<UnitId> {
        let mine = self.some(by, |_, _| true);
        let mut ids = Vec::new();
        let most = if self.dice.chance(200) { 30 } else { 4 };
        for _ in 0..1 + self.dice.below(most) {
            ids.extend(if self.dice.chance(950) { self.dice.pick(&mine).copied() } else { self.anybody() });
        }
        ids
    }
    fn say(&mut self, by: PlayerId, units: Vec<UnitId>, what: What) {
        self.said += 1;
        let tick = if self.dice.chance(100) { self.w.tick + self.dice.below(30) } else { 0 };
        self.w.queue.push(Command { tick, by, units, what });
    }
    fn order(&mut self, by: PlayerId, units: Vec<UnitId>, order: Order) {
        let queue = self.dice.chance(250);
        self.say(by, units, What::Order { order, queue });
    }
    fn target(&mut self) -> Target {
        match self.dice.below(5) {
            0 => Target::None,
            1 | 2 => Target::Place(self.place()),
            _ => self.anybody().map_or(Target::None, Target::Unit),
        }
    }
    fn kind(&mut self, like: impl Fn(&Kind) -> bool) -> KindId {
        if self.dice.chance(30) {
            return KindId(u16::MAX);
        }
        let all: Vec<KindId> = self.rules.ids().filter(|k| like(self.rules.kind(*k))).collect();
        self.dice.pick(&all).copied().unwrap_or_default()
    }
    fn wreck(&mut self) -> WreckId {
        let ids = self.w.wrecks.ids();
        self.dice.pick(&ids).copied().unwrap_or(WreckId(77))
    }
    fn field(&mut self) -> FieldId {
        let ids = self.w.fields.ids();
        if self.dice.chance(50) { FieldId(9999) } else { self.dice.pick(&ids).copied().unwrap_or_default() }
    }

    fn commands(&mut self) {
        // At the turn of the tide everything at once.
        let much = self.w.tide.turns.abs_diff(self.w.tick) < 4;
        for p in self.w.player_ids() {
            for _ in 0..if much { 6 } else { self.dice.below(3) / 2 } {
                self.one(p);
            }
        }
        if self.dice.chance(5) {
            let units = self.w.units.ids();
            let to = self.place();
            self.say(PlayerId(9), units, What::Order { order: Order::Move(to), queue: false });
        }
    }
    fn one(&mut self, by: PlayerId) {
        let people = self.w.player(by).people;
        match self.dice.below(100) {
            0..45 => self.any_order(by),
            45..60 => self.ability(by),
            60..63 => {
                let ids = self.group(by);
                self.say(by, ids, What::Stop);
            }
            63..72 => {
                let kind = self.kind(|k| k.size.is_none() && k.people == people);
                let ids = self.some(by, |_, k| k.size.is_some());
                let one = self.dice.chance(500);
                self.say(by, ids, What::Make { kind, one });
            }
            72..75 => {
                let ids = self.some(by, |_, k| k.size.is_some());
                let up = UpgradeId(self.dice.below(self.rules.upgrades.len() as u32 + 1) as u16);
                self.say(by, ids, What::Learn(up));
            }
            75..78 => {
                // Twice in the same tick.
                let ids = self.some(by, |u, _| !u.base.queue.is_empty() || !u.brine.eggs.is_empty());
                let ids: Vec<UnitId> = self.dice.pick(&ids).copied().into_iter().collect();
                let place = if self.dice.chance(700) { self.dice.below(3) as u8 } else { 255 };
                self.say(by, ids.clone(), What::Unmake { place });
                self.say(by, ids, What::Unmake { place });
            }
            78..81 => {
                let (ids, to) = (self.group(by), self.target());
                self.say(by, ids, What::Rally(to));
            }
            81 => {
                let (ids, f) = (self.some(by, |_, k| k.size.is_some()), self.field());
                self.say(by, ids, What::RallyField(f));
            }
            82 => {
                let sites = self.some(by, |u, k| k.size.is_some() && !k.main && (u.base.site.is_some() || u.hp % 7 == 0));
                let id: Vec<UnitId> = self.dice.pick(&sites).copied().into_iter().collect();
                self.say(by, id.clone(), What::TearDown);
                self.say(by, id, What::TearDown);
            }
            83..88 => {
                let ids = self.some(by, |_, k| k.size.is_none());
                let kind = self.kind(|k| !k.fused_of.is_empty());
                let n = self.dice.below(12) as usize + 2;
                self.say(by, ids.iter().copied().take(n).collect(), What::Fuse(kind));
                if self.dice.chance(300) {
                    self.strike(|u, _| u.vit.fusing.is_some());
                }
            }
            88 => {
                let f = [Focus::Kiln, Focus::Ward, Focus::Edge][self.dice.below(3) as usize];
                self.say(by, Vec::new(), What::Focus(f));
            }
            89..91 => {
                let ids = self.group(by);
                self.say(by, ids, What::Overtime);
            }
            91..94 => self.pack_full(by),
            94..99 => self.load(by),
            _ => {
                if self.dice.chance(15) {
                    self.say(by, Vec::new(), What::Surrender);
                }
            }
        }
    }
    fn any_order(&mut self, by: PlayerId) {
        let people = self.w.player(by).people;
        let mut ids = self.group(by);
        let who = self.anybody().unwrap_or_default();
        let order = match self.dice.below(20) {
            0 | 1 => Order::Move(self.place()),
            2 | 3 => Order::AttackMove(self.place()),
            4 => Order::Attack(who),
            5 => Order::AttackGround(self.place()),
            6 => Order::Patrol(self.place(), self.place()),
            7 => Order::Hold,
            8 => Order::Follow(who),
            9..12 => {
                ids = self.some(by, |_, k| k.worker);
                Order::Harvest(self.field())
            }
            12 => Order::Scrap(self.wreck()),
            13 => Order::Return,
            14 | 15 => {
                ids = self.some(by, |_, k| k.worker);
                let kind = self.kind(|k| k.size.is_some() && k.people == people);
                Order::Build(kind, self.spot(by, kind))
            }
            16 => Order::Help(self.some(by, |u, _| u.base.site.is_some()).first().copied().unwrap_or(who)),
            17 => Order::Mend(who),
            18 => {
                ids = self.some(by, |_, k| k.crew);
                Order::Man(self.wreck())
            }
            _ => Order::Fuse,
        };
        if matches!(order, Order::Harvest(_) | Order::Build(..) | Order::Man(_)) && self.dice.chance(800) {
            let n = 1 + self.dice.below(3) as usize;
            ids = (0..n).filter_map(|_| self.dice.pick(&ids).copied()).collect();
        }
        self.order(by, ids, order);
    }
    /// Mostly where it can stand.
    fn spot(&mut self, by: PlayerId, kind: KindId) -> Tile {
        if self.dice.chance(100) {
            return self.place().tile();
        }
        for _ in 0..40 {
            let t = self.place().tile();
            let t = sg_base::snap(&self.w, self.rules, kind, t);
            if sg_base::may_build(&self.w, self.rules, by, kind, t).is_ok() {
                return t;
            }
        }
        Tile::new(255, 255)
    }
    fn ability(&mut self, by: PlayerId) {
        let able = self.some(by, |_, k| !k.abilities.is_empty());
        let Some(first) = self.dice.pick(&able).copied() else { return };
        let Some(kind) = self.w.units.get(first).map(|u| u.kind) else { return };
        let a = self.dice.pick(&self.rules.kind(kind).abilities).copied().unwrap_or(Ability::Set);
        let same = self.some(by, |u, _| u.kind == kind);
        let ids = if self.dice.chance(600) { vec![first] } else { same };
        let to = self.target();
        if !self.calm && self.dice.chance(500) {
            for id in &ids {
                if let Some(u) = self.w.units.get_mut(*id) {
                    u.energy = self.rules.kind(u.kind).energy * 10;
                }
            }
        }
        self.order(by, ids.clone(), Order::Cast(a, to));
        if self.dice.chance(300) {
            self.order(by, ids, Order::Cast(a, to));
        }
    }
    /// A full queue, and folded up in the same tick or a little later.
    fn pack_full(&mut self, by: PlayerId) {
        let ids = self.some(by, |_, k| k.size.is_some() && k.abilities.contains(&Ability::Pack));
        let Some(id) = self.dice.pick(&ids).copied() else { return };
        let Some(kind) = self.w.units.get(id).map(|u| u.kind) else { return };
        let made: Vec<KindId> = self.rules.made_by(kind).filter(|k| self.rules.kind(*k).size.is_none()).collect();
        if let Some(k) = self.dice.pick(&made).copied() {
            for _ in 0..6 {
                self.say(by, vec![id], What::Make { kind: k, one: false });
            }
        }
        self.order(by, vec![id], Order::Cast(Ability::Pack, Target::None));
        if self.dice.chance(500) {
            self.say(by, vec![id], What::Unmake { place: 0 });
        }
        let to = self.place();
        self.order(by, vec![id], Order::Move(to));
        if self.dice.chance(700) {
            let at = self.spot(by, kind);
            self.say(by, vec![id], What::Order { order: Order::Build(kind, at), queue: true });
        }
    }
    fn load(&mut self, by: PlayerId) {
        let ids = self.some(by, |_, k| k.holds > 0);
        let Some(id) = self.dice.pick(&ids).copied() else { return };
        if self.dice.chance(300) {
            let to = self.place();
            return self.order(by, vec![id], Order::Unload(to));
        }
        let group = self.some(by, |_, k| k.size.is_none());
        self.order(by, group.into_iter().take(12).collect(), Order::Board(id));
        if self.dice.chance(300) {
            self.strike(|u, _| !u.cargo.is_empty());
        }
    }

    // ---- what befalls it

    /// Somebody of this sort falls in this tick.
    fn strike(&mut self, like: impl Fn(&Unit, &Kind) -> bool) {
        if self.calm {
            return;
        }
        let rules = self.rules;
        let ids: Vec<UnitId> =
            self.w.units.iter().filter(|(_, u)| u.inside.is_none() && like(u, rules.kind(u.kind))).map(|r| r.0).collect();
        let by = self.person();
        if let Some(who) = self.dice.pick(&ids).copied() {
            let damage = if self.dice.chance(700) { 99_999 } else { 200 };
            self.w.asks.hurt.push(Hurt { who, by, by_unit: None, damage, pure: true });
        }
    }
    fn fate(&mut self, t: u32) {
        if self.dice.chance(20) {
            match self.dice.below(9) {
                0 => self.strike(|u, _| !u.cargo.is_empty()),
                1 => self.strike(|u, _| u.brine.swallowed.is_some()),
                2 => self.strike(|u, _| u.vit.fusing.is_some()),
                3 => self.strike(|_, k| !k.fused_of.is_empty()),
                4 => self.strike(|_, k| k.machine && k.size.is_none()),
                5 => self.strike(|_, k| k.on_vent),
                6 => self.strike(|u, k| k.size.is_some() && !k.main && (!u.base.queue.is_empty() || u.rig.packed)),
                7 => self.strike(|u, _| u.rig.hook.is_some() || u.rig.drag.is_some() || u.brine.grab.is_some()),
                _ => self.strike(|_, k| k.size.is_none()),
            }
        }
        if self.dice.chance(2) {
            self.w.tide.turns = self.w.tick + 2;
        }
        if t.is_multiple_of(secs(20)) {
            self.presents();
        }
    }
    /// Some of everything beside the starts, and goods.
    fn presents(&mut self) {
        for by in self.w.player_ids() {
            if self.w.player(by).lost {
                continue;
            }
            // Nobody is put where there is no way out.
            let open = sg_maps::on_foot(&self.w.map, self.w.map.starts.get(usize::from(by.0)).copied());
            let p = self.w.player_mut(by);
            (p.salt, p.glow) = (p.salt.max(1500), p.glow.max(800));
            let people = p.people;
            let have = self.some(by, |_, _| true).len();
            let at = self.w.map.starts.get(usize::from(by.0)).map_or(Pos::default(), |t| t.middle());
            for kind in self.rules.ids().filter(|k| self.rules.kind(*k).people == people) {
                if self.rules.kind(kind).size.is_some() {
                    if self.w.level != "arena" && !self.w.has(by, kind) && self.rules.kind(kind).made_by.is_some() {
                        for _ in 0..60 {
                            let near =
                                Pos { x: at.x + self.dice.between(-14 * ONE, 14 * ONE), y: at.y + self.dice.between(-14 * ONE, 14 * ONE) };
                            let t = sg_base::snap(&self.w, self.rules, kind, near.tile());
                            if sg_base::may_build(&self.w, self.rules, by, kind, t).is_ok() {
                                let middle = middle_of(t, self.rules.kind(kind).size.unwrap_or((1, 1)));
                                self.w.put(self.rules, NewUnit::of(kind, by, middle));
                                break;
                            }
                        }
                    }
                } else if have < CROWD {
                    let near = Pos { x: at.x + self.dice.between(-9 * ONE, 9 * ONE), y: at.y + self.dice.between(-9 * ONE, 9 * ONE) };
                    let t = near.tile();
                    if self.w.map.walkable(t) && open.get(self.w.map.nr(t)) == Some(&true) {
                        self.w.put(self.rules, NewUnit::of(kind, by, near));
                    }
                }
            }
        }
        self.w.sort_grid();
    }

    // ---- what `check` doesn't look at

    fn own_checks(&mut self, before: &Ledger, found: &mut Sorts) {
        let (w, now) = (&self.w, self.w.tick);
        before.compare(w, self.rules, found);
        for (nr, p) in w.players.iter().enumerate() {
            if p.room_used < 0 || p.room < 0 {
                found.add(now, format!("room below 0: player {nr} {} of {}", p.room_used, p.room));
            }
            let stands =
                w.units.iter().any(|(_, u)| usize::from(u.player.0) == nr && self.rules.kind(u.kind).size.is_some_and(|s| s.0 * s.1 >= 4));
            if !p.lost && !stands && !matches!(w.level.as_str(), "arena" | "showcase") {
                found.add(now, format!("lives on: player {nr} has no house"));
            }
        }
        for (id, u) in w.units.iter() {
            let name = self.rules.kind(u.kind).key;
            if let Some(host) = u.inside {
                if w.units.get(host).is_some_and(|h| h.inside.is_some()) {
                    found.add(now, format!("inside of inside: {name} {} in {}", id.0, host.0));
                }
                if host == id {
                    found.add(now, format!("inside itself: {name} {}", id.0));
                }
            }
            let ends = match u.order() {
                None | Some(Order::Hold | Order::Patrol(..) | Order::Follow(_) | Order::Harvest(_)) => None,
                // Goes on shooting at the ground until something is queued behind it.
                Some(Order::AttackGround(_)) if u.orders.len() == 1 => None,
                Some(o) => Some(*o),
            };
            let Some(order) = ends.filter(|_| u.inside.is_none()) else {
                self.same.remove(&id);
                continue;
            };
            let row = self.same.entry(id).or_insert((order, u.at, now));
            if row.0 != order || row.1.dist(u.at) > ONE {
                *row = (order, u.at, now);
            } else if now - row.2 == FOR_EVER {
                found.add(
                    now,
                    format!(
                        "no end of {}: {name} {} of player {} at {:?} {:?}, go {:?}, set {}, hp {}, fights {:?}",
                        format!("{order:?}").split('(').next().unwrap_or_default(),
                        id.0,
                        u.player.0,
                        u.at.tile(),
                        order,
                        u.go,
                        u.set,
                        u.hp,
                        u.fight.target
                    ),
                );
            }
        }
        self.same.retain(|id, _| w.units.get(*id).is_some());
    }
    fn tell(&mut self) {
        let Some(who) = &self.trace else { return };
        let id = who.parse().ok().map(UnitId);
        for c in &self.w.now {
            if id.is_none_or(|id| c.units.contains(&id)) {
                let units: Vec<u32> = c.units.iter().map(|u| u.0).take(8).collect();
                println!("{:5}  player {} {:?} to {units:?}", self.w.tick, c.by.0, c.what);
            }
        }
        let Some(id) = id else { return };
        let line = self.w.units.get(id).map_or_else(
            || "not there".to_string(),
            |u| {
                format!(
                    "{} at {:?} orders {:?} go {:?} inside {:?} cargo {:?} packed {} folding {:?} clip {:?} set {} target {:?} fusing {:?}",
                    self.rules.kind(u.kind).key,
                    u.at.tile(),
                    u.orders,
                    u.go,
                    u.inside,
                    u.cargo,
                    u.rig.packed,
                    u.rig.folding,
                    u.clip,
                    u.set,
                    u.fight.target,
                    u.vit.fusing
                )
            },
        );
        if line != self.last {
            println!("{:5}  {line}", self.w.tick);
            self.last = line;
        }
    }
}

/// Goods before a tick: nothing may come out of nothing.
struct Ledger {
    salt: Vec<(i32, i32)>,
    /// What each player could get back: everything in the making, and three quarters of the sites.
    queues: BTreeMap<UnitId, (PlayerId, Vec<Making>, bool, KindId)>,
    out: (i64, i64),
}
fn lying(w: &World) -> (i64, i64) {
    let mut sum = (0, 0);
    let mut add = |good: Good, n: i32| if good == Good::Salt { sum.0 += i64::from(n) } else { sum.1 += i64::from(n) };
    w.fields.iter().for_each(|(_, f)| add(f.good, f.left));
    w.units.iter().for_each(|(_, u)| add(u.harvest.good.unwrap_or(Good::Salt), u.harvest.load));
    w.wrecks.iter().for_each(|(_, x)| add(Good::Salt, x.salt));
    sum
}
fn making(u: &Unit) -> Vec<Making> {
    u.brine.eggs.iter().map(|e| Making::Unit(e.0)).chain(u.base.queue.iter().cloned()).collect()
}
impl Ledger {
    fn of(w: &World) -> Ledger {
        let rows = w.units.iter().map(|(id, u)| (id, (u.player, making(u), u.base.site.is_some(), u.kind)));
        Ledger { salt: w.players.iter().map(|p| (p.salt, p.glow)).collect(), queues: rows.collect(), out: lying(w) }
    }
    fn compare(&self, w: &World, rules: &Rules, found: &mut Sorts) {
        let came = |p: usize, good: u8| -> i32 {
            w.income.get(p).map_or(0, |i| i.recent.iter().filter(|r| r.0 == w.tick && r.1 == good).map(|r| r.2).sum())
        };
        let mut back = vec![(0, 0); w.players.len()];
        for (id, (by, queue, site, kind)) in &self.queues {
            let mut left = w.units.get(*id).map(making).unwrap_or_default();
            for m in queue {
                if let Some(i) = left.iter().position(|l| l == m) {
                    left.swap_remove(i);
                } else {
                    let price = sg_base::price_of(w, rules, *by, m);
                    back[usize::from(by.0)].0 += price.0;
                    back[usize::from(by.0)].1 += price.1;
                }
            }
            if *site && w.units.get(*id).is_none() {
                back[usize::from(by.0)].0 += rules.kind(*kind).salt * 3 / 4;
                back[usize::from(by.0)].1 += rules.kind(*kind).glow * 3 / 4;
            }
        }
        for (nr, p) in w.players.iter().enumerate() {
            // Two orders of one tick, the second taken back: only what is still there counts, so make room for the price of one.
            let (salt, glow) = (p.salt - self.salt[nr].0, p.glow - self.salt[nr].1);
            if salt > came(nr, 0) + back[nr].0 || glow > came(nr, 1) + back[nr].1 {
                found.add(
                    w.tick,
                    format!(
                        "goods: player {nr} has {salt} salt and {glow} glow more, came {} and {}, back {:?}",
                        came(nr, 0),
                        came(nr, 1),
                        back[nr]
                    ),
                );
            }
        }
        let out = lying(w);
        let all = |good| (0..w.players.len()).map(|p| i64::from(came(p, good))).sum::<i64>();
        let fell = w.units.iter().count() < self.queues.len() || w.wrecks.iter().any(|(_, x)| x.since + 1 >= w.tick);
        if !fell && (all(0) > self.out.0 - out.0 || all(1) > self.out.1 - out.1) {
            found.add(w.tick, format!("income: {} and {} came, but {:?} was there and {out:?} is", all(0), all(1), self.out));
        }
    }
}

/// Where the first difference is.
fn differs(a: &World, b: &World) -> String {
    for ((id, x), (_, y)) in a.units.iter().zip(b.units.iter()) {
        let (x, y) = (format!("{x:?}"), format!("{y:?}"));
        if x != y {
            let at = x.bytes().zip(y.bytes()).position(|(p, q)| p != q).unwrap_or(0).saturating_sub(60);
            let cut = |s: &str| s.chars().skip(at).take(120).collect::<String>();
            return format!("unit {}: {} | {}", id.0, cut(&x), cut(&y));
        }
    }
    format!("units {} {}, shots {} {}, tide {:?} {:?}", a.units.len(), b.units.len(), a.shots.len(), b.shots.len(), a.tide, b.tide)
}
