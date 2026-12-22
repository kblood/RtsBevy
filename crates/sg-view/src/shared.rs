//! Resources, markers and messages between the picture crates. Behind each: who writes it.

use crate::*;
use bevy::{
    camera::RenderTarget, core_pipeline::tonemapping::Tonemapping, platform::collections::HashMap, prelude::*,
    render::render_resource::TextureFormat,
};
use serde::{Deserialize, Serialize};
use sg_contract::{Ability, FieldId, KindId, PlayerId, Pos, Tile, UnitId, WreckId};

/// The order of a frame, in `Update`. Every system of a lane is in one of these.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Show {
    /// `sg-view`: new games, ticks. After it `Game::events` holds what is new.
    Sim,
    /// `sg-hud` and `sg-menu` see whether the mouse is on a panel, and take their clicks.
    Panels,
    /// `sg-control`: camera, what is under the mouse, orders.
    Control,
    /// Terrain, props, figures, light.
    World,
    /// Shots, particles, shaking.
    Effects,
    /// Drawing HUD and menu.
    Hud,
    Sound,
}

/// Where the picture goes: the window, or an image in runs without one. The program sets it before all plugins.
#[derive(Resource, Clone, Debug)]
pub struct Screen {
    pub size: UVec2,
    /// Runs that play by themselves: no window, no sound.
    pub automatic: bool,
    pub image: Option<Handle<Image>>,
}

/// The camera of the world. Spawned here; `sg-control` moves it, `sg-terrain` sets haze, glow and tones on it.
#[derive(Component)]
pub struct Eye;
/// Draws flat things over the world: 2D, one unit is one dot, middle of the screen is 0, 0. HUD at z 10, menu at z 20.
#[derive(Component)]
pub struct Glass;

/// Dots from the top left. Written here from the window, or by a script.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Mouse(pub Option<Vec2>);

/// What the mouse is on.
#[derive(Resource, Clone, Debug, Default)]
pub struct Pointer {
    /// `sg-hud` and `sg-menu` in [`Show::Panels`]: on a panel, the world must not take the click. Set back to false before it.
    pub on_panel: bool,
    /// The rest: `sg-control`.
    pub ground: Option<Vec3>,
    pub tile: Option<Tile>,
    pub unit: Option<UnitId>,
    pub field: Option<FieldId>,
    pub wreck: Option<WreckId>,
    /// Corner where a selection box began, in dots, while the button is down.
    pub from: Option<Vec2>,
}

/// What the next left click does. `sg-hud` sets it from its buttons, `sg-control` from keys and back to `Select` on right click or Esc.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Select,
    Build(KindId),
    Move,
    Attack,
    Patrol,
    Harvest,
    Mend,
    Unload,
    Rally,
    Cast(Ability),
}

/// Whom the player has chosen, dead ones already taken out; own units, or one stranger. `sg-control` writes it, and `sg-hud` when a
/// portrait is clicked.
#[derive(Resource, Clone, Debug, Default)]
pub struct Chosen {
    pub units: Vec<UnitId>,
    /// The kind whose buttons are shown (Tab goes on to the next).
    pub lead: Option<KindId>,
    /// Ctrl + 0 to 9.
    pub groups: [Vec<UnitId>; 10],
    /// For the ghost of a building: where it would stand, and whether it may.
    pub ghost: Option<(KindId, Tile, bool)>,
}
/// A key of the command card was pressed; `sg-hud` finds the button. Letters as in the rules, big.
#[derive(Message, Clone, Copy, Debug)]
pub struct CardKey(pub char);
/// An order was given there: a short mark on the ground. `sg-control` sends, `sg-effects` draws.
#[derive(Message, Clone, Copy, Debug)]
pub struct Marked {
    pub at: Pos,
    pub hostile: bool,
}

/// Colours of the players, for team parts of models, minimap, HUD. Linear is up to you: these are sRGB.
/// Blue, red, plum, lime: chosen by measuring how far apart they are for usual and for colour-blind eyes, and from sand, water, grass
/// and the gold of the Vitrine. Copies without an engine: `sg_sight::TEAM` and `PLAYERS` in `sg-menu` (lighter, for letters on slate).
pub const COLOURS: [Color; 4] =
    [Color::srgb(0.08, 0.35, 1.0), Color::srgb(0.9, 0.12, 0.16), Color::srgb(0.48, 0.08, 0.54), Color::srgb(0.67, 1.0, 0.16)];
pub fn colour(p: PlayerId) -> Color {
    COLOURS[usize::from(p.0) % COLOURS.len()]
}

/// Where the camera looks. `sg-control`; others send [`LookAt`]. `sg-effects` adds to `shake`, control lets it die down.
#[derive(Resource, Clone, Debug)]
pub struct Rig {
    pub focus: Vec3,
    /// Radians round y, 0 looks north; and down from level.
    pub yaw: f32,
    pub pitch: f32,
    /// Metres from the focus.
    pub far: f32,
    pub shake: f32,
}
impl Default for Rig {
    fn default() -> Self {
        Rig { focus: Vec3::ZERO, yaw: 0.0, pitch: 0.95, far: 34.0, shake: 0.0 }
    }
}
/// Minimap and messages: move the camera there.
#[derive(Message, Clone, Copy, Debug)]
pub struct LookAt(pub Vec3);

/// Entities of the units on the screen, at their feet. `sg-figures`.
#[derive(Resource, Default)]
pub struct Bodies(pub HashMap<UnitId, Entity>);
#[derive(Component, Clone, Copy, Debug)]
pub struct Body(pub UnitId);

/// Something that gives light, such as a brazier: put it on an entity with a `Transform`. `sg-terrain` lends its few real lights to
/// the nearest of them; so any number costs nothing.
#[derive(Component, Clone, Copy, Debug)]
pub struct Glow {
    pub colour: Color,
    /// Metres.
    pub reach: f32,
    /// 1 is a torch.
    pub power: f32,
    /// 0 to 1.
    pub flicker: f32,
}

/// The few materials of the game; all take vertex colours. `sg-terrain` looks after them (water moves, for instance).
#[derive(Resource, Clone)]
pub struct Paints {
    /// Dull: stone, earth, wood, cloth.
    pub solid: Handle<StandardMaterial>,
    /// Polished: gold, metal.
    pub metal: Handle<StandardMaterial>,
    /// Shines by itself, more than white: the bloom takes it up.
    pub glow: Handle<StandardMaterial>,
    pub water: Handle<StandardMaterial>,
    /// Half see-through, without light: previews, marks, circles on the floor. The colour's alpha counts.
    pub ghost: Handle<StandardMaterial>,
    /// The same, added to what is behind: particles, beams.
    pub spark: Handle<StandardMaterial>,
}

/// The player's choices. `sg-menu` reads, writes and saves them.
#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub danish: bool,
    /// 0 to 10.
    pub sound: u8,
    pub music: u8,
    /// 0 low, 1 middle, 2 high: lights, shadows, particles, glow.
    pub quality: u8,
    /// Dots of the screen for a dot of the HUD; 0 chooses by the size of the window.
    pub hud: u8,
    pub edge_scroll: bool,
    pub full_screen: bool,
    pub calm: bool,
}
impl Default for Options {
    fn default() -> Self {
        Options { danish: false, sound: 7, music: 5, quality: 1, hud: 0, edge_scroll: true, full_screen: false, calm: false }
    }
}

/// Sounds that no [`sg_contract::Event`] stands for. `sg-sound` plays them.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    Click,
    Hover,
    Open,
    Close,
    Refused,
}

pub struct ViewPlugin;
impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Mode>()
            .init_resource::<Folder>()
            .init_resource::<Mouse>()
            .init_resource::<Pointer>()
            .init_resource::<Tool>()
            .init_resource::<Rig>()
            .init_resource::<Chosen>()
            .add_message::<CardKey>()
            .add_message::<Marked>()
            .init_resource::<Bodies>()
            .init_resource::<Options>()
            .add_message::<StartGame>()
            .add_message::<StartChapter>()
            .add_message::<SaveGame>()
            .add_message::<LoadGame>()
            .add_message::<PlayReplay>()
            .add_message::<QuitToTitle>()
            .add_message::<Notice>()
            .add_message::<LookAt>()
            .add_message::<Ring>()
            .configure_sets(Update, (Show::Sim, Show::Panels, Show::Control, Show::World, Show::Effects, Show::Hud, Show::Sound).chain())
            .add_systems(PreStartup, (paints, cameras))
            .add_systems(Update, (mouse, game::manage, game::tick).chain().in_set(Show::Sim));
    }
}

fn paints(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    let dull = StandardMaterial { perceptual_roughness: 0.92, reflectance: 0.2, ..default() };
    commands.insert_resource(Paints {
        solid: materials.add(dull.clone()),
        metal: materials.add(StandardMaterial { perceptual_roughness: 0.35, metallic: 0.7, ..default() }),
        glow: materials.add(StandardMaterial { unlit: true, base_color: Color::linear_rgb(3.0, 3.0, 3.0), ..default() }),
        water: materials.add(StandardMaterial {
            perceptual_roughness: 0.12,
            alpha_mode: AlphaMode::Blend,
            base_color: Color::linear_rgba(1.0, 1.0, 1.0, 0.75),
            ..default()
        }),
        ghost: materials.add(StandardMaterial { unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() }),
        spark: materials.add(StandardMaterial { unlit: true, alpha_mode: AlphaMode::Add, cull_mode: None, ..default() }),
    });
}

fn cameras(mut commands: Commands, mut screen: ResMut<Screen>, mut images: ResMut<Assets<Image>>) {
    if screen.automatic && screen.image.is_none() {
        screen.image = Some(images.add(Image::new_target_texture(screen.size.x, screen.size.y, TextureFormat::Rgba8UnormSrgb, None)));
    }
    let eye = commands
        .spawn((
            Camera3d::default(),
            // Bevy's own choice needs tables that are not built in.
            Tonemapping::AcesFitted,
            Projection::Perspective(PerspectiveProjection { fov: 0.75, near: 0.1, far: 400.0, ..default() }),
            Transform::from_xyz(0.0, 20.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
            Eye,
        ))
        .id();
    // Later cameras are laid over earlier ones where they are not see-through.
    let glass = commands
        .spawn((Camera2d, Camera { order: 1, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() }, Msaa::Off, Glass))
        .id();
    if let Some(image) = &screen.image {
        for camera in [eye, glass] {
            commands.entity(camera).insert(RenderTarget::Image(image.clone().into()));
        }
    }
}

fn mouse(window: Option<Single<&Window>>, mut mouse: ResMut<Mouse>, mut screen: ResMut<Screen>, mut pointer: ResMut<Pointer>) {
    if let Some(window) = window {
        mouse.0 = window.cursor_position();
        let size = window.physical_size();
        if size.min_element() > 0 && screen.size != size {
            screen.size = size;
        }
    }
    pointer.on_panel = false;
}
