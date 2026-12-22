//! What the HUD remembers, and the system that shows it.

use crate::{
    chart,
    log::Log,
    make::Make,
    panes::{Board, Model, Panes, dot_of, hang_up},
    story::{Talk, aims},
};
use bevy::{ecs::system::SystemParam, prelude::*};
use sg_canvas::{Bubble, Picture, Skin};
use sg_contract::{KindId, People, UnitId};
use sg_view::{Chosen, Game, Mode, Notice, Options, Rig, Screen, Tool};

#[derive(Resource, Default)]
pub(crate) struct Desk {
    /// The page with the buildings of a worker.
    pub page: bool,
    pub log: Log,
    pub talk: Talk,
    /// The small map, and when it is drawn again.
    pub map: Picture,
    map_at: f32,
    /// Fill in all boards anew in this frame; else ten times a second.
    pub stale: bool,
    next: f32,
    /// The game was running at the end of the last frame.
    pub awake: bool,
    /// The mouse is held down on the map.
    pub scrolls: bool,
    /// The idle worker, building or wreck looked at last.
    pub last: usize,
    /// Board and button under the mouse, and since when.
    over: (Option<(usize, usize)>, f32),
    tool: Tool,
    was: (Vec<UnitId>, Option<KindId>),
    pub round: Option<u32>,
    size: IVec2,
}
impl Desk {
    pub fn point(&mut self, over: Option<(usize, usize)>, now: f32) {
        if self.over.0 != over {
            self.over = (over, now);
        }
    }
}

/// Seconds the mouse must rest on a button until words appear.
const TIP: f32 = 0.35;

#[derive(SystemParam)]
pub(crate) struct Seen<'w> {
    game: Res<'w, Game>,
    mode: Res<'w, Mode>,
    options: Res<'w, Options>,
    tool: Res<'w, Tool>,
    chosen: Res<'w, Chosen>,
    screen: Res<'w, Screen>,
    rig: Res<'w, Rig>,
    time: Res<'w, Time>,
}

pub(crate) fn show(
    seen: Seen,
    mut notices: MessageReader<Notice>,
    mut desk: ResMut<Desk>,
    mut panes: ResMut<Panes>,
    mut images: ResMut<Assets<Image>>,
    mut sprites: Query<(&'static mut Transform, &'static mut Sprite, &'static mut Visibility), With<Board>>,
) {
    let (desk, panes, game) = (&mut *desk, &mut *panes, &*seen.game);
    let now = seen.time.elapsed_secs();
    let lang = usize::from(seen.options.danish);
    if desk.round != Some(game.round) {
        *desk = Desk { round: Some(game.round), stale: true, ..Desk::default() };
    }
    desk.awake = *seen.mode == Mode::Play;
    panes.dot = dot_of(seen.screen.size, seen.options.hud);
    let Some(me) = game.sim.players.get(usize::from(game.me.0)) else { return };
    if matches!(*seen.mode, Mode::Title | Mode::Over) {
        notices.clear();
        for pane in &mut panes.all {
            pane.set(None);
        }
        return hang_up(panes, seen.screen.size, &mut images, &mut sprites);
    }
    panes.dress(match me.people {
        People::Rig => Skin::Rig,
        People::Brine => Skin::Brine,
        People::Vit => Skin::Vit,
    });

    desk.stale |= desk.log.hear(game, lang, now);
    desk.stale |= desk.talk.hear(game, if desk.awake { seen.time.delta_secs() } else { 0.0 });
    for Notice(key) in notices.read() {
        desk.log.notice(now, key, lang);
        desk.stale = true;
    }
    desk.stale |= desk.log.age(now) || seen.options.is_changed();
    if desk.tool != *seen.tool {
        // The building stands, or nothing came of it: back to the orders.
        if matches!(desk.tool, Tool::Build(_)) && *seen.tool == Tool::Select {
            desk.page = false;
        }
        desk.tool = *seen.tool;
        desk.stale = true;
    }
    if desk.was.1 != seen.chosen.lead || desk.was.0 != seen.chosen.units {
        desk.was = (seen.chosen.units.clone(), seen.chosen.lead);
        desk.page = false;
        desk.stale = true;
    }
    let size = seen.screen.size.as_ivec2() / panes.dot.max(1);
    if desk.size != size {
        desk.size = size;
        desk.stale = true;
    }

    if now >= desk.map_at {
        // Quicker while the frame on it moves with the mouse.
        desk.map_at = now + if desk.scrolls { 0.05 } else { 0.2 };
        desk.map = chart::draw(game, &desk.log, &seen.rig, size.x as f32 / size.y.max(1) as f32, now);
    }
    if desk.stale || now >= desk.next {
        desk.stale = false;
        desk.next = now + 0.1;
        let beat = seen.options.calm || (now * 4.0) as i32 % 2 == 0;
        let make = Make { game, desk, chosen: &seen.chosen, tool: *seen.tool, lang, now, beat, wide: size.x };
        panes.set(Board::Goods, Some(Model::Goods(make.goods(me))));
        panes.set(Board::Tide, Some(Model::Tide(make.tide())));
        panes.set(Board::News, make.news().map(Model::News));
        panes.set(Board::Aims, aims(game, lang).map(Model::Aims));
        panes.set(Board::Speech, make.desk.talk.speech(lang).map(Model::Speech));
        panes.set(Board::Plot, Some(Model::Plot(make.plot())));
        panes.set(Board::Chosen, make.chosen());
        panes.set(Board::Card, make.card().map(Model::Card));
        panes.set(Board::Switch, make.switch(me).map(Model::Switch));
        panes.set(Board::Said, make.said().map(Model::Said));
    }

    let tip = if let (Some((pane, hit)), since) = desk.over {
        let hit = panes.all.get(pane).filter(|p| p.seen()).and_then(|p| p.sheet.hits.get(hit));
        hit.filter(|h| now - since > TIP && !h.tip.is_empty()).map(|h| h.tip.clone())
    } else {
        None
    };
    if tip.is_some() {
        panes.tip_of = desk.over.0.map(|o| o.0);
    }
    panes.set(Board::Tip, tip.map(|t| Model::Tip(Bubble(t))));
    hang_up(panes, seen.screen.size, &mut images, &mut sprites);
}
