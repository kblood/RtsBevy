//! Which signs hang over whom: only over the chosen, the hurt, those under the mouse, or over all while a key is held.

use crate::{
    clips::built,
    marks::owner,
    signs::{self, Health, Pen},
};
use sg_shape::ink;
use sg_view::{
    Game,
    c::{Affliction, HZ, Kind, Making, Unit},
};

/// Seconds a wreck must be worked on, in ticks: as in `sg-rig`.
const START: f32 = 120.0;

/// Why somebody has signs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    pub chosen: bool,
    pub hover: bool,
    /// The key for all bars is held.
    pub all: bool,
}
impl Look {
    fn any(self) -> bool {
        self.chosen || self.hover || self.all
    }
}

/// `wide` in metres, `t` in seconds.
pub fn unit(pen: &mut Pen, game: &Game, u: &Unit, kind: &Kind, look: Look, wide: f32, t: f32) {
    let sim = &game.sim;
    let now = sim.tick;
    let friend = game.all_seeing || sim.players.get(usize::from(u.player.0)).is_some_and(|p| p.team == game.mine().team);
    let half = (wide * 0.85 / pen.one).clamp(0.42, 2.4);
    let most = game.rules.most_hp(u).max(1);
    let (hp, shield) = (u.hp as f32 / most as f32, u.shield as f32 / kind.shield.max(1) as f32);
    let struck = u.fight.last_hurt > 0 && u.fight.last_hurt + 4 * HZ > now;
    // One that grows out of the ground has little health by itself: only blows count.
    let hurt = if u.finished() { hp < 0.995 || (kind.shield > 0 && shield < 0.98) } else { struck };

    let mut y = 0.0;
    if look.any() || hurt {
        y = signs::health(
            pen,
            half,
            &Health {
                hp,
                parts: (most / 50).clamp(1, 16) as u32,
                shield: (kind.shield > 0).then_some(shield),
                energy: (kind.energy > 0 && friend && look.any()).then(|| u.energy as f32 / (kind.energy * 10) as f32),
                owner: owner(u.player.0),
            },
        ) + 0.03;
        if u.age > 0 && kind.size.is_none() {
            signs::age(pen, half, u.age);
        }
    }
    // What others make is their business.
    if friend {
        let tick = now as f32 + game.part;
        if let Some(share) = built(u, kind, tick) {
            y = signs::work(pen, y, half, share, ink(0xFFD27A));
        } else if let Some(first) = u.base.queue.first() {
            let time = match first {
                Making::Unit(k) => game.rules.kinds.get(usize::from(k.0)).map_or(1, |k| k.time),
                Making::Upgrade(up) => game.rules.upgrades.get(usize::from(up.0)).map_or(1, |u| u.time),
            };
            y = signs::work(pen, y, half, u.base.done as f32 / time.max(1) as f32, ink(0x8FD8FF));
        }
        if !u.brine.eggs.is_empty() {
            let mut ripe = [0.0; 8];
            let much = u.brine.eggs.len().min(8);
            for (to, (kind, at)) in ripe.iter_mut().zip(&u.brine.eggs) {
                let time = game.rules.kinds.get(usize::from(kind.0)).map_or(1, |k| k.time).max(1) as f32;
                *to = 1.0 - (*at as f32 - tick).max(0.0) / time;
            }
            y = signs::eggs(pen, y, &ripe[..much], t);
        }
        if kind.holds > 0 && (look.any() || !u.cargo.is_empty()) {
            y = signs::seats(pen, y, bulk(game, u), u32::from(kind.holds));
        }
    }
    let mut which = [Affliction::Slowed; 4];
    let mut much = 0;
    for a in &u.ails {
        if a.until > now && much < which.len() && !which[..much].contains(&a.what) {
            which[much] = a.what;
            much += 1;
        }
    }
    if much > 0 {
        signs::ailments(pen, y, &which[..much], t);
    }
}
fn bulk(game: &Game, u: &Unit) -> u32 {
    let one = |id| game.sim.units.get(id).and_then(|c| game.rules.kinds.get(usize::from(c.kind.0))).map_or(1, |k| u32::from(k.bulk));
    u.cargo.iter().map(|id| one(*id)).sum()
}

/// Over a wreck, while somebody starts it again.
pub fn wreck(pen: &mut Pen, started: u32, t: f32) {
    signs::restart(pen, started as f32 / START, t);
}
