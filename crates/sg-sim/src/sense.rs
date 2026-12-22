//! What an order means for one unit: a right click says "that there", and everybody does with it what makes sense for them.

use sg_contract::*;

/// Those without a weapon stay this far behind when the others attack.
const BEHIND: i32 = 5 * ONE;

/// Points outside the map are taken to its edge.
pub fn on_map(map: &Map, order: Order) -> Order {
    let most = |n: u8| (i32::from(n) * ONE - ONE / 2).max(ONE / 2);
    let p = |p: Pos| Pos { x: p.x.clamp(ONE / 2, most(map.wide)), y: p.y.clamp(ONE / 2, most(map.high)) };
    match order {
        Order::Move(a) => Order::Move(p(a)),
        Order::AttackMove(a) => Order::AttackMove(p(a)),
        Order::AttackGround(a) => Order::AttackGround(p(a)),
        Order::Patrol(a, b) => Order::Patrol(p(a), p(b)),
        Order::Unload(a) => Order::Unload(p(a)),
        Order::Cast(what, Target::Place(a)) => Order::Cast(what, Target::Place(p(a))),
        o => o,
    }
}
/// These go on until somebody says otherwise.
pub fn endless(o: &Order) -> bool {
    matches!(o, Order::Harvest(_) | Order::Hold | Order::Follow(_) | Order::Patrol(..))
}
pub fn builds(rules: &Rules, u: &Unit, kind: KindId) -> bool {
    if usize::from(kind.0) >= rules.kinds.len() {
        return false;
    }
    let mine = rules.kind(kind);
    (mine.size.is_some() && mine.made_by == Some(u.kind)) || (kind == u.kind && sg_rig::packs(mine))
}
pub fn has_ability(rules: &Rules, u: &Unit, a: Ability) -> bool {
    let k = rules.kind(u.kind);
    // Mirrors are open to all of glass that walk.
    u.image_until.is_none()
        && (k.abilities.contains(&a)
            || (a == Ability::Pack && sg_rig::packs(k))
            || (a == Ability::MirrorStep && k.people == People::Vit && k.size.is_none()))
}
/// Will it be set up when all orders it has are carried out? Whoever is sent away gets up by itself.
fn set_after(u: &Unit, queue: bool) -> bool {
    u.orders.iter().filter(|_| queue).fold(u.set, |set, o| match o {
        Order::Cast(Ability::Set, _) => !set,
        Order::Move(_) | Order::AttackMove(_) | Order::Patrol(..) | Order::Follow(_) | Order::Board(_) => false,
        _ => set,
    })
}

/// What `u` does with it, or why not.
pub fn sense(w: &World, rules: &Rules, (id, u): (UnitId, &Unit), order: Order, queue: bool) -> Result<Order, Refusal> {
    let k = rules.kind(u.kind);
    let by = u.player;
    // Houses of the Rigfolk pack up by themselves when they are sent away.
    let mobile = k.size.is_none() || sg_rig::packs(k);
    let walk = |p: Pos| if mobile { Ok(Order::Move(p)) } else { Err(Refusal::Target) };
    let target = |t: UnitId| w.units.get(t).filter(|x| t != id && x.here());
    let friend = |t: &Unit| !w.enemies(by, t.player);
    match order {
        Order::Move(_) | Order::Patrol(..) | Order::AttackMove(_) if !mobile => Err(Refusal::Target),
        Order::Move(_) | Order::Patrol(..) => Ok(order),
        // Workers and wagons don't look for trouble.
        Order::AttackMove(p) if k.weapons.is_empty() && !k.open_hatches && (k.worker || k.size.is_some()) => walk(p),
        Order::AttackMove(_) => Ok(order),
        Order::Attack(t) => {
            let Some(x) = target(t).filter(|x| w.sees(by, x)) else {
                // Out of sight, but one remembers where that house stood.
                let was = w.known.get(usize::from(by.0)).and_then(|n| n.remembered.iter().find(|r| r.unit == t));
                return match was {
                    Some(r) if mobile && !k.weapons.is_empty() => Ok(Order::AttackMove(r.at)),
                    _ => Err(Refusal::Target),
                };
            };
            if friend(x) {
                return with_friend(w, rules, (id, u), (t, x), mobile);
            }
            if sg_fight::can_hit(w, rules, id, t) {
                Ok(order)
            } else if k.worker || k.size.is_some() {
                Err(Refusal::Target)
            } else if !k.weapons.is_empty() || k.open_hatches {
                Ok(Order::AttackMove(x.at))
            } else if u.at.dist(x.at) > BEHIND {
                walk(x.at.toward(u.at, BEHIND))
            } else {
                Err(Refusal::Target)
            }
        }
        Order::AttackGround(p) => {
            if k.weapons.iter().any(|x| x.ground) {
                Ok(order)
            } else {
                walk(p)
            }
        }
        Order::Hold => Ok(order),
        Order::Follow(t) => match target(t) {
            Some(x) if mobile && w.sees(by, x) => Ok(order),
            _ => Err(Refusal::Target),
        },
        Order::Harvest(f) => {
            let field = w.fields.get(f).ok_or(Refusal::Target)?;
            if !k.worker {
                return walk(field.middle());
            }
            let mine = |id: UnitId| w.units.get(id).is_some_and(|b| b.player == by);
            match field.good {
                _ if field.left <= 0 => walk(field.middle()),
                Good::Glow if !field.used_by.is_some_and(mine) => Err(Refusal::Vent),
                _ => Ok(order),
            }
        }
        Order::Scrap(x) => {
            let at = w.wrecks.get(x).ok_or(Refusal::Target)?.at;
            if k.worker || k.key == "torcher" { Ok(order) } else { walk(at) }
        }
        Order::Man(x) => {
            let at = w.wrecks.get(x).ok_or(Refusal::Target)?.at;
            match () {
                () if k.crew => sg_rig::may_man(w, rules, id, x).map(|()| order),
                () if k.worker => Ok(Order::Scrap(x)),
                () => walk(at),
            }
        }
        Order::Return => {
            if k.worker && (u.harvest.load > 0 || queue) {
                Ok(order)
            } else {
                Err(Refusal::Target)
            }
        }
        Order::Build(kind, _) => {
            if builds(rules, u, kind) {
                Ok(order)
            } else {
                Err(Refusal::Target)
            }
        }
        Order::Help(t) => {
            let x = target(t).filter(|x| friend(x)).ok_or(Refusal::Target)?;
            let site = !x.finished() && rules.kind(x.kind).made_by == Some(u.kind) && k.people == People::Rig;
            if site { Ok(order) } else { with_friend(w, rules, (id, u), (t, x), mobile) }
        }
        Order::Mend(t) => {
            let x = target(t).filter(|x| friend(x)).ok_or(Refusal::Target)?;
            with_friend(w, rules, (id, u), (t, x), mobile)
        }
        Order::Board(t) => {
            let x = target(t).filter(|x| x.player == by).ok_or(Refusal::Target)?;
            if boards(rules, k, x) { Ok(order) } else { with_friend(w, rules, (id, u), (t, x), mobile) }
        }
        Order::Unload(p) => {
            if k.holds > 0 && (queue || !u.cargo.is_empty()) {
                Ok(order)
            } else {
                walk(p)
            }
        }
        Order::Cast(a, t) => cast(w, rules, u, a, t, queue).map(|()| order),
        Order::Fuse => {
            if u.image_until.is_none() && rules.kinds.iter().any(|x| x.fused_of.contains(&u.kind)) {
                Ok(order)
            } else {
                Err(Refusal::Target)
            }
        }
    }
}
fn boards(rules: &Rules, k: &Kind, into: &Unit) -> bool {
    let t = rules.kind(into.kind);
    into.finished() && t.holds >= k.bulk && k.bulk > 0 && k.size.is_none() && !k.flies && t.holds > 0
}
/// Right click on one of ours: build on, bring the salt, mend, get in, come along.
fn with_friend(w: &World, rules: &Rules, (id, u): (UnitId, &Unit), (t, x): (UnitId, &Unit), mobile: bool) -> Result<Order, Refusal> {
    let (k, other) = (rules.kind(u.kind), rules.kind(x.kind));
    let mine = x.player == u.player;
    if !mobile {
        return Err(Refusal::Target);
    }
    if k.people == People::Rig && mine && !x.finished() && other.made_by == Some(u.kind) {
        return Ok(Order::Help(t));
    }
    if k.worker && mine && other.main && u.harvest.load > 0 {
        return Ok(Order::Return);
    }
    if sg_rig::can_mend(w, rules, id, t) {
        return Ok(Order::Mend(t));
    }
    let full: i32 = x.cargo.iter().filter_map(|c| w.units.get(*c)).map(|c| i32::from(rules.kind(c.kind).bulk)).sum();
    if mine && boards(rules, k, x) && full + i32::from(k.bulk) <= i32::from(other.holds) {
        return Ok(Order::Board(t));
    }
    Ok(Order::Follow(t))
}
fn cast(w: &World, rules: &Rules, u: &Unit, a: Ability, t: Target, queue: bool) -> Result<(), Refusal> {
    if !has_ability(rules, u, a) {
        return Err(Refusal::Target);
    }
    let Some(rule) = rules.ability(a) else { return Ok(()) };
    if !queue && u.energy < rule.energy * 10 {
        return Err(Refusal::Energy);
    }
    let seen = |id: UnitId| w.units.get(id).filter(|x| x.here() && w.sees(u.player, x));
    match (a, t) {
        (Ability::Hook | Ability::Grab | Ability::Swallow, Target::Unit(id)) => match seen(id) {
            Some(x) if w.enemies(u.player, x.player) && rules.kind(x.kind).size.is_none() => {
                let huge = rules.kind(x.kind).body == Body::Huge;
                if a == Ability::Swallow && huge { Err(Refusal::Target) } else { Ok(()) }
            }
            _ => Err(Refusal::Target),
        },
        (_, Target::Unit(id)) => seen(id).map(|_| ()).ok_or(Refusal::Target),
        (_, Target::Place(_)) if rule.aim == Aim::Place => Ok(()),
        (Ability::MirrorStep, _) => Err(Refusal::Target),
        (_, Target::None) if rule.aim == Aim::None => Ok(()),
        _ => Err(Refusal::Target),
    }
}

/// The order and what must come before it: down with the legs before shooting. (Up again before driving: their own lanes do it.)
pub fn steps(w: &World, rules: &Rules, u: &Unit, order: Order, queue: bool) -> Vec<Order> {
    let k = rules.kind(u.kind);
    let turn = Order::Cast(Ability::Set, Target::None);
    let set = set_after(u, queue);
    match order {
        Order::Attack(t) if k.abilities.contains(&Ability::Set) => {
            let Some(x) = w.units.get(t) else { return vec![order] };
            let air = rules.kind(x.kind).flies;
            let fits = |g: &&Weapon| if air { g.air } else { g.ground };
            let guns: Vec<&Weapon> = k.weapons.iter().filter(fits).collect();
            if guns.is_empty() || guns.iter().any(|g| g.when != When::OnlySet) {
                return vec![order];
            }
            let reach = guns.iter().map(|g| rules.reach_of(u, w.player(u.player), g)).max().unwrap_or(0);
            if !queue && w.gap(rules, u, x) <= reach {
                return if set { vec![order] } else { vec![turn, order] };
            }
            // A tile nearer than need be, or the first shake of the target takes it out of reach again.
            let place = x.at.toward(u.at, (reach + u.radius + x.radius - ONE).max(ONE));
            vec![Order::Move(place), turn, order]
        }
        _ => vec![order],
    }
}
