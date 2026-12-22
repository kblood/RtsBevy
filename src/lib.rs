//! The program's parts: one line for each picture crate. The coordinator owns this file.

pub mod hands;
pub mod play;

use bevy::{app::PluginGroupBuilder, audio::AudioPlugin, audio::AudioSource, prelude::*};
use std::path::{Path, PathBuf};

pub const TITLE: &str = "Salt & Glow";

/// Next to the program, in the source tree, or in the working folder.
pub fn find_assets() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("assets")));
    let tree = std::env::var_os("CARGO_MANIFEST_DIR").map(|p| PathBuf::from(p).join("assets"));
    let here = std::env::current_dir().ok().map(|p| p.join("assets"));
    [exe, tree, here]
        .into_iter()
        .flatten()
        .find(|p| p.join("models").is_dir())
        .ok_or("cannot find the assets folder next to the program".into())
}

pub fn engine(assets: &Path) -> PluginGroupBuilder {
    DefaultPlugins
        .set(AssetPlugin { file_path: assets.to_string_lossy().into_owned(), ..default() })
        // Bevy's own opens the sound device at once; sg-sound adds it when this run may be heard.
        .disable::<AudioPlugin>()
}

/// The game itself, after Bevy's plugins and the resource `sg_view::Screen`.
pub fn add_game(app: &mut App, assets: &Path) {
    app.insert_resource(ClearColor(Color::BLACK)).insert_resource(sg_view::Game::new(assets));
    app.add_plugins(sg_view::ViewPlugin);
    app.add_plugins(sg_terrain::TerrainPlugin);
    app.add_plugins(sg_life::LifePlugin);
    app.add_plugins(sg_figures::FiguresPlugin);
    app.add_plugins(sg_effects::EffectsPlugin);
    app.add_plugins(sg_control::ControlPlugin);
    app.add_plugins(sg_hud::HudPlugin);
    app.add_plugins(sg_menu::MenuPlugin);
    app.add_plugins(sg_sound::SoundPlugin);
    if !app.is_plugin_added::<AudioPlugin>() {
        app.init_asset::<AudioSource>();
    }
}
