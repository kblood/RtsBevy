//! The computer players. They read what their player sees or remembers ([`eyes`]) and speak only through `Command`s for the next tick
//! ([`hand`]). What is remembered (`Mind`) always has a time limit or is worked out anew, so a lost worker or a refused order needs no care.
//!
//! Owner: lane `mind`. Rules in docs/PLAN.md.

#![forbid(unsafe_code)]

mod army;
mod build;
mod eyes;
mod hand;
mod land;
mod make;
mod plans;
mod raid;
mod skirmish;
mod tricks;
mod work;

use eyes::Eyes;
use hand::Hand;
use sg_contract::*;

/// Ticks from one thought to the next.
fn beat(skill: Skill) -> u32 {
    match skill {
        Skill::Calm => secs(3),
        Skill::Even => HZ,
        Skill::Sharp => HZ / 2,
    }
}

/// The skill of a side that is given to the computer when it had none.
const HANDED_OVER: Skill = Skill::Even;

/// Ticks after the start of a beat at which the thoughts of `me` begin. The players take turns: in every cycle each has a place
/// of its own among `players`, and the places move on by one each cycle, so nobody has the early place for ever and no two
/// players share one in the same cycle.
fn offset(me: PlayerId, tick: u32, skill: Skill, players: u32) -> u32 {
    let place = (u32::from(me.0) + tick / beat(skill)) % players.max(1);
    3 * place
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    step_turns(w, rules, out, true);
}

/// `turns` false: every computer thinks in the same ticks. Only the trial `turn` asks for it, to find the first place where
/// the two sides of a mirrored war differ in more than their thinking.
pub fn step_turns(w: &mut World, rules: &Rules, _out: &mut Vec<Event>, turns: bool) {
    if w.minds.len() < w.players.len() {
        w.minds.resize_with(w.players.len(), Mind::default);
    }
    hand_over(w);
    let players = u32::try_from(w.players.len()).unwrap_or(1);
    for me in w.player_ids() {
        let Some(skill) = w.player(me).computer else { continue };
        if w.player(me).lost {
            continue;
        }
        // A thought has four parts, each in a tick of its own.
        let shift = if turns { offset(me, w.tick, skill, players) } else { 0 };
        let part = (w.tick + shift) % beat(skill);
        if !matches!(part, 0 | 2 | 5 | 7) {
            continue;
        }
        let mut mind = std::mem::take(&mut w.minds[usize::from(me.0)]);
        let mut hand = Hand::default();
        if let Some(eyes) = Eyes::look(w, rules, me, skill) {
            hand.purse = eyes.purse;
            begin(&eyes, &mut mind);
            match part {
                0 => {
                    eyes.remember(&mut mind);
                    work::step(&eyes, &mut mind, &mut hand);
                }
                2 => build::step(&eyes, &mut mind, &mut hand),
                5 => {
                    eyes.remember(&mut mind);
                    army::step(&eyes, &mut mind, &mut hand);
                    raid::step(&eyes, &mut mind, &mut hand);
                    skirmish::step(&eyes, &mind, &mut hand);
                }
                _ => tricks::step(&eyes, &mut mind, &mut hand),
            }
        }
        w.minds[usize::from(me.0)] = mind;
        hand.speak(w, me);
    }
}

/// What this computer player has set out to do; for the story of a game and for looking for mistakes. `None` for a person.
pub fn plan_name(w: &World, player: PlayerId) -> Option<&'static str> {
    let nr = usize::from(player.0);
    let (p, mind) = (w.players.get(nr)?, w.minds.get(nr)?);
    let all = plans::of(p.people);
    p.computer.and(all.get(usize::from(mind.plan) % all.len().max(1))).map(|plan| plan.name)
}

/// Sides given to the computer or back in this tick. A change empties the old mind, so no thought of before is kept.
fn hand_over(w: &mut World) {
    let asked: Vec<(PlayerId, bool)> =
        w.now.iter().filter_map(|c| if let What::Computer { on } = c.what { Some((c.by, on)) } else { None }).collect();
    for (by, on) in asked {
        let i = usize::from(by.0);
        let Some(p) = w.players.get_mut(i) else { continue };
        if p.lost {
            continue;
        }
        match (on, p.computer) {
            (true, None) => p.computer = Some(HANDED_OVER),
            (false, Some(_)) => p.computer = None,
            _ => continue,
        }
        if let Some(m) = w.minds.get_mut(i) {
            *m = Mind::default();
        }
    }
}

fn begin(e: &Eyes, mind: &mut Mind) {
    if mind.begun {
        return;
    }
    mind.begun = true;
    let mut dice = e.w.dice(Stream::Mind, u32::from(e.me.0));
    mind.plan = dice.below(plans::of(e.people).len() as u32) as u8;
    // A few seconds more or less, so that no two games go the same way.
    let late = |s: u32, dice: &mut Dice| e.now + secs(s) + dice.below(secs(25));
    (mind.next, mind.harass_next, mind.scout_next) = match e.skill {
        Skill::Calm => (late(480, &mut dice), u32::MAX, late(100, &mut dice)),
        Skill::Even => (late(255, &mut dice), late(330, &mut dice), late(45, &mut dice)),
        Skill::Sharp => (late(180, &mut dice), late(225, &mut dice), late(25, &mut dice)),
    };
}

#[cfg(test)]
mod tests;
