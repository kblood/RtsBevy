//! The buttons of the mouse: choosing, boxes, orders.

use crate::{
    Input, Live,
    beam::Lens,
    choose,
    point::Under,
    sense::{self, Deed},
    tools::{self, Did},
};
use bevy::prelude::*;
use sg_contract::{Aim, Event, KindId, Order, Target, UnitId, What};
use sg_view::{Chosen, Game, Marked, Pointer, Ring, Tool};

/// Dots the mouse must move before a click becomes a box.
const BOX: f32 = 7.0;
/// Seconds between the clicks of a double click.
const DOUBLE: f32 = 0.35;

/// What the left button is about.
#[derive(Resource, Default)]
pub(crate) struct Hand {
    /// A box or a click has begun there, in the world: the corner stays where it is while the camera moves.
    from: Option<Vec3>,
    /// It is a box by now.
    wide: bool,
    /// Whom the button went down on: he may run on before it comes up.
    on: Option<UnitId>,
    /// The last click: when, on what kind, where.
    last: Option<(f32, KindId, Vec2)>,
}
impl Hand {
    pub fn boxing(&self) -> bool {
        self.from.is_some() && self.wide
    }
    /// Lets go of a box; says whether there was one.
    pub fn let_go(&mut self) -> bool {
        let was = self.boxing();
        (self.from, self.wide, self.on) = (None, false, None);
        was
    }
}

pub(crate) fn mouse(
    time: Res<Time>,
    input: Input,
    live: Res<Live>,
    lens: Res<Lens>,
    under: Res<Under>,
    mut game: ResMut<Game>,
    mut pointer: ResMut<Pointer>,
    mut tool: ResMut<Tool>,
    mut chosen: ResMut<Chosen>,
    mut hand: ResMut<Hand>,
    mut ring: MessageWriter<Ring>,
    mut marked: MessageWriter<Marked>,
) {
    if !live.on {
        hand.let_go();
        pointer.from = None;
        return;
    }
    // Needs no aim: at once.
    if let Tool::Cast(ability) = *tool
        && tools::aim(&game, ability) == Aim::None
    {
        let units = choose::own(&game, &chosen);
        if !units.is_empty() {
            game.command(units, What::Order { order: Order::Cast(ability, Target::None), queue: input.shift() });
        }
        *tool = Tool::Select;
        return;
    }
    let left = input.buttons.just_pressed(MouseButton::Left);
    let right = input.buttons.just_pressed(MouseButton::Right);

    if let Some(from) = hand.from {
        let corner = lens.dot(from).or(pointer.from);
        pointer.from = corner;
        if right || *tool != Tool::Select {
            hand.let_go();
            pointer.from = None;
            return;
        }
        if let (Some(a), Some(b)) = (corner, input.mouse.0) {
            hand.wide |= (a - b).abs().max_element() > BOX;
        }
        if !input.buttons.pressed(MouseButton::Left) {
            let (wide, on) = (hand.wide, hand.on);
            hand.let_go();
            pointer.from = None;
            match (corner, input.mouse.0, on) {
                (Some(a), Some(b), _) if wide => choose::boxed(&game, &lens, &mut chosen, a, b, input.shift()),
                (_, dot, Some(on)) => {
                    let kind = game.sim.units.get(on).map(|u| u.kind);
                    let (now, dot) = (time.elapsed_secs(), dot.unwrap_or_default());
                    let twice = hand.last.is_some_and(|(t, k, d)| now - t < DOUBLE && Some(k) == kind && d.distance(dot) < 24.0);
                    hand.last = kind.filter(|_| !twice).map(|k| (now, k, dot));
                    choose::click(&game, &lens, &mut chosen, on, input.shift(), twice || input.ctrl());
                }
                _ => {}
            }
        }
        return;
    }
    // Wherever the mouse is: a panel does nothing with it while there is a tool in the hand.
    if right && *tool != Tool::Select {
        *tool = Tool::Select;
        ring.write(Ring::Close);
        return;
    }
    if pointer.on_panel || !(left || right) {
        return;
    }
    if right {
        if let Some(deed) = sense::right(&game, &chosen, &pointer, &under, input.shift()) {
            send(&mut game, &mut marked, deed);
        }
        return;
    }
    if *tool == Tool::Select {
        if let Some(at) = pointer.ground {
            (hand.from, hand.wide, hand.on) = (Some(at), false, pointer.unit);
            pointer.from = input.mouse.0;
        }
        return;
    }
    match tools::left(&game, &chosen, *tool, &pointer, &under, &lens, &input) {
        Did::Order(deed) => {
            send(&mut game, &mut marked, deed);
            // With Shift one goes on: a row of houses, a way with corners.
            if !input.shift() {
                *tool = Tool::Select;
            }
        }
        // The HUD writes it down and the sound buzzes, as when the simulation refuses.
        Did::No(why) => {
            let player = game.me;
            game.events.push(Event::Refused { player, why });
        }
    }
}

fn send(game: &mut Game, marked: &mut MessageWriter<Marked>, deed: Deed) {
    marked.write(Marked { at: deed.at, hostile: deed.hostile });
    game.command(deed.units, deed.what);
}
