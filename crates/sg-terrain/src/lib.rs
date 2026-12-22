//! Everything of the land: sand, chalk cliffs, basins, the sea and its tide, small things on the ground, salt and vents, the wet ground
//! of the Brine, fog of war, and the evening light over it all.
//!
//! Owner: lane `terrain`. `look`, `land`, `ground`, `decor`, `water`, `moss` and `grain` know no engine: they turn the map into shapes.
//! `chunks`, `fields`, `paint`, `fog`, `light` and `mood` bring them to the screen.
//!
//! Fog needs nothing from other lanes: it is painted on the ground itself. Whoever wants to dim something of his own asks [`Fog::at`].

#![forbid(unsafe_code)]

mod chunks;
mod decor;
mod fields;
mod fog;
mod grain;
mod ground;
mod land;
mod light;
mod look;
mod mood;
mod moss;
mod paint;
mod water;

use bevy::prelude::*;
use sg_view::Show;

pub use fields::GLOW;
pub use fog::Fog;
/// Height of the sea against the ground beside it, for a `World::tide.level`.
pub use water::height as water_height;

pub struct TerrainPlugin;
impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fog>()
            .init_resource::<chunks::Drawn>()
            .init_resource::<fields::Fields>()
            .init_resource::<mood::Mood>()
            .add_systems(Startup, (paint::mix_paints, fields::forge, light::hang, mood::rise))
            .add_systems(Update, (mood::choose, mood::dress, mood::sky, mood::haze).chain().in_set(Show::World))
            .add_systems(
                Update,
                (
                    fog::watch,
                    paint::hang_fog,
                    chunks::draw,
                    chunks::swell,
                    fields::tend,
                    fields::blow,
                    paint::flow,
                    light::lend,
                    light::shine,
                )
                    .chain()
                    .in_set(Show::World),
            );
    }
}
