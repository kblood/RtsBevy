//! Units, buildings, wrecks and what is remembered of them: models with their clips, marks under them, signs over them.
//!
//! Owner: lane `figures`.
//! Without the engine: `clips` (which clip, and where in it), `marks` (rings and shadows on the ground), `signs` (what hangs over a head).
//! With it: `crowd` (who stands too close), `models` (loading), `coats` (the shared materials), `actor` (one model
//! that moves), `stage` (who is there; reuses the models), `follow` (where each is and what it does), `sheets` (one mesh each for all marks and all signs), `above` (which signs).

#![forbid(unsafe_code)]

mod above;
mod actor;
mod clips;
mod coats;
mod crowd;
mod follow;
mod marks;
mod models;
mod sheets;
mod signs;
mod stage;

use bevy::{app::AnimationSystems, prelude::*};
use sg_view::Show;

pub struct FiguresPlugin;
impl Plugin for FiguresPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<stage::Stage>()
            .add_systems(Startup, (models::load, coats::mix, sheets::spawn))
            .add_observer(actor::ready)
            .add_systems(
                Update,
                (models::arrive, stage::census, crowd::spread, follow::follow, actor::play, coats::wear, coats::shimmer, sheets::draw)
                    .chain()
                    .in_set(Show::World),
            )
            // What the game itself turns and scales, on top of the clips.
            .add_systems(PostUpdate, actor::bones.after(AnimationSystems).before(TransformSystems::Propagate));
    }
}
