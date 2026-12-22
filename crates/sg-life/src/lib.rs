//! Small animals and landmarks: they make the moon alive and have no effect on the game.
//!
//! Owner: lane `life`. `lay` (where everything belongs, from the map alone; no engine), `files` (models), `puppet` (one model that moves),
//! `beasts` (who is there and where), `ways` (what each sort does), `marks` (landmarks).

#![forbid(unsafe_code)]

mod beasts;
mod files;
mod lay;
mod marks;
mod puppet;
mod ways;

use bevy::prelude::*;
use sg_view::Show;

pub struct LifePlugin;
impl Plugin for LifePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<beasts::Life>()
            .init_resource::<marks::Marks>()
            .add_systems(Startup, files::load)
            .add_observer(puppet::ready)
            .add_systems(Update, (files::arrive, marks::stand, beasts::roam).chain().in_set(Show::World));
    }
}
