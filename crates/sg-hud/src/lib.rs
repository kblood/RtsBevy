//! Panels, minimap, tooltips, messages.
//!
//! The boards themselves are drawn by `sg_canvas::panels`, which knows neither the engine nor the game. Here: `make` fills them with
//! what the game says, `panes` turns them into sprites and lays them out, `log` keeps messages, `chart` draws the map, `clicks` says
//! what a button does, `story` shows lessons and chapters. A board is drawn again only when what it shows has changed.
//!
//! Owner: lane `hud`. Letters come from `sg-control` as `CardKey`; the button with that letter is pressed.

#![forbid(unsafe_code)]

mod chart;
mod clicks;
mod desk;
mod log;
mod make;
mod panes;
mod story;
mod words;

use bevy::prelude::*;
use sg_view::Show;

pub struct HudPlugin;
impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<desk::Desk>()
            .init_resource::<panes::Panes>()
            .add_systems(Startup, panes::hang)
            .add_systems(Update, clicks::hands.in_set(Show::Panels))
            .add_systems(Update, desk::show.in_set(Show::Hud));
    }
}
