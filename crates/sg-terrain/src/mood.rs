//! The evening: sun, sky light, haze, glow of what is bright. Three of them, chosen by the map.

use bevy::{
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap, GlobalAmbientLight},
    post_process::bloom::Bloom,
    prelude::*,
    render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection},
};
use sg_view::{Eye, Game, Options, Rig};

/// Candela for a square metre that lies in no light at all. The exposure of the camera makes 1 of 1000.
const AIR: f32 = 1000.0;
/// Lux of a light from far away that makes 1 on a face that looks at it.
const FULL: f32 = 3140.0;

/// One evening. Colours are linear.
#[derive(Resource, Clone, Debug)]
pub struct Mood {
    sun: Color,
    /// How strong, 1 is a white sheet in full light; and from where, as a place in the sky over the middle of the map.
    strength: f32,
    from: Vec3,
    /// From the camera's side, so that nothing one looks at is black; and from behind, for outlines.
    fill: (Color, f32),
    rim: (Color, f32),
    /// The sky from above, along the horizon, and the light that comes back from the ground.
    sky: [Color; 3],
    /// What the distance fades into, and what lies beyond the land: as dark as its last metres, or the map would be a box on a table.
    haze: Color,
    /// A tint for the whole picture: warmer over 0.
    warmth: f32,
    pub sea: Color,
    pub glint: Color,
}
/// A low sun over the shore: gold, long blue shadows.
fn gold() -> Mood {
    Mood {
        sun: Color::linear_rgb(1.0, 0.78, 0.54),
        strength: 1.05,
        from: Vec3::new(-0.90, 0.72, -0.22),
        fill: (Color::linear_rgb(0.72, 0.82, 1.0), 0.20),
        rim: (Color::linear_rgb(1.0, 0.62, 0.42), 0.22),
        sky: [Color::linear_rgb(0.36, 0.44, 0.68), Color::linear_rgb(0.46, 0.38, 0.40), Color::linear_rgb(0.34, 0.25, 0.18)],
        haze: Color::linear_rgb(0.016, 0.018, 0.032),
        warmth: 0.01,
        sea: Color::linear_rgba(1.0, 1.0, 1.0, 1.0),
        glint: Color::linear_rgb(2.4, 2.0, 1.5),
    }
}
/// Thin cloud, pink and pearl: soft shadows, everything clear.
fn pearl() -> Mood {
    Mood {
        sun: Color::linear_rgb(1.0, 0.80, 0.70),
        strength: 0.95,
        from: Vec3::new(0.70, 0.95, -0.30),
        fill: (Color::linear_rgb(0.86, 0.82, 1.0), 0.24),
        rim: (Color::linear_rgb(1.0, 0.58, 0.66), 0.20),
        sky: [Color::linear_rgb(0.50, 0.46, 0.66), Color::linear_rgb(0.60, 0.44, 0.52), Color::linear_rgb(0.36, 0.28, 0.24)],
        haze: Color::linear_rgb(0.020, 0.018, 0.034),
        warmth: 0.0,
        sea: Color::linear_rgba(1.05, 0.98, 1.10, 1.0),
        glint: Color::linear_rgb(2.0, 1.7, 2.0),
    }
}
/// The sun has just gone; the big moon stands over the sea, and the horizon still burns.
fn blue() -> Mood {
    Mood {
        sun: Color::linear_rgb(0.62, 0.76, 1.0),
        strength: 0.72,
        from: Vec3::new(-0.60, 1.00, -0.62),
        fill: (Color::linear_rgb(0.80, 0.80, 1.0), 0.20),
        rim: (Color::linear_rgb(1.0, 0.48, 0.26), 0.36),
        sky: [Color::linear_rgb(0.30, 0.38, 0.72), Color::linear_rgb(0.50, 0.36, 0.44), Color::linear_rgb(0.24, 0.22, 0.30)],
        haze: Color::linear_rgb(0.011, 0.016, 0.036),
        warmth: -0.01,
        sea: Color::linear_rgba(0.85, 0.95, 1.15, 1.0),
        glint: Color::linear_rgb(1.7, 2.0, 2.6),
    }
}
impl Mood {
    fn of(level: &str) -> Mood {
        match level {
            "twinbay" | "showcase" | "m1rig" => gold(),
            "saltflats" | "arena" | "m3vit" => pearl(),
            "fourtides" | "m2brine" => blue(),
            _ => [gold, pearl, blue][level.bytes().map(usize::from).sum::<usize>() % 3](),
        }
    }
}
impl Default for Mood {
    fn default() -> Mood {
        gold()
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Sky {
    Sun,
    Fill,
    Rim,
}

pub fn rise(mut commands: Commands) {
    for sky in [Sky::Sun, Sky::Fill, Sky::Rim] {
        commands.spawn((
            sky,
            DirectionalLight { illuminance: 0.0, shadow_maps_enabled: false, ..default() },
            Transform::from_xyz(0.0, 1.0, 0.0).looking_at(Vec3::ZERO, Vec3::X),
        ));
    }
}

/// Another map, another evening.
pub fn choose(mut commands: Commands, game: Res<Game>, mut mood: ResMut<Mood>, mut round: Local<Option<u32>>) {
    if *round == Some(game.round) {
        return;
    }
    *round = Some(game.round);
    *mood = Mood::of(&game.level);
    commands.insert_resource(ClearColor(mood.haze));
    commands.insert_resource(GlobalAmbientLight { color: mood.sky[0], brightness: 0.10 * AIR, ..default() });
}

pub fn sky(
    rig: Res<Rig>,
    mood: Res<Mood>,
    options: Res<Options>,
    mut lights: Query<(&Sky, &mut DirectionalLight, &mut Transform, &mut CascadeShadowConfig)>,
    mut reach: Local<(f32, f32, u8)>,
) {
    // The picture ends a little behind the focus, further away the flatter one looks.
    let (near, far) = (rig.far * 0.40, rig.far * 1.75 + 14.0);
    let wider = (far - reach.1).abs() > far * 0.06 || (near - reach.0).abs() > far * 0.06 || reach.2 != options.quality;
    for (sky, mut light, mut at, mut cascade) in &mut lights {
        let back = |side: f32, up: f32, behind: f32| {
            let from = Quat::from_rotation_y(rig.yaw + side) * Vec3::new(0.0, up, behind);
            Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y)
        };
        let (color, strength, place) = match sky {
            Sky::Sun => (mood.sun, mood.strength, Transform::from_translation(mood.from).looking_at(Vec3::ZERO, Vec3::Y)),
            Sky::Fill => (mood.fill.0, mood.fill.1, back(0.45, 0.70, 1.0)),
            Sky::Rim => (mood.rim.0, mood.rim.1, back(-0.5, 0.45, -1.0)),
        };
        light.color = color;
        light.illuminance = strength * FULL;
        at.set_if_neq(place);
        if *sky == Sky::Sun {
            light.shadow_maps_enabled = options.quality >= 1;
            if wider {
                *reach = (near, far, options.quality);
                *cascade = CascadeShadowConfigBuilder {
                    num_cascades: if options.quality >= 2 { 2 } else { 1 },
                    minimum_distance: near,
                    maximum_distance: far,
                    first_cascade_far_bound: if options.quality >= 2 { rig.far * 1.05 } else { far },
                    ..default()
                }
                .build();
            }
        }
    }
}

/// What the camera does with the light, by quality and evening.
pub fn dress(
    mut commands: Commands,
    options: Res<Options>,
    mood: Res<Mood>,
    mut images: ResMut<Assets<Image>>,
    eye: Query<Entity, With<Eye>>,
    new: Query<(), Added<Eye>>,
) {
    if !options.is_changed() && !mood.is_changed() && new.is_empty() {
        return;
    }
    commands.insert_resource(DirectionalLightShadowMap { size: if options.quality >= 2 { 4096 } else { 2048 } });
    // Only what is truly bright gets a halo: the edges of everything else stay sharp.
    let bloom = Bloom {
        intensity: [0.05, 0.075, 0.09][usize::from(options.quality).min(2)],
        max_mip_dimension: if options.quality == 0 { 256 } else { 512 },
        ..Bloom::NATURAL
    };
    let grading = ColorGrading {
        global: ColorGradingGlobal { exposure: 0.1, temperature: mood.warmth, post_saturation: 1.08, ..default() },
        shadows: ColorGradingSection { saturation: 1.05, ..default() },
        midtones: ColorGradingSection { saturation: 1.05, contrast: 1.05, ..default() },
        highlights: ColorGradingSection::default(),
    };
    let mut air = EnvironmentMapLight::hemispherical_gradient(&mut images, mood.sky[0], mood.sky[1], mood.sky[2]);
    air.intensity = AIR;
    for entity in &eye {
        commands.entity(entity).insert((
            bloom.clone(),
            grading.clone(),
            // Keeps the hue of what is painted. The other good curves need tables that this program does not carry.
            Tonemapping::SomewhatBoringDisplayTransform,
            DebandDither::Enabled,
            if options.quality == 0 { Msaa::Off } else { Msaa::Sample4 },
            DistanceFog { color: mood.haze, falloff: FogFalloff::Linear { start: 60.0, end: 200.0 }, ..default() },
            air.clone(),
        ));
    }
}

/// The haze begins behind what the player looks at, however far away he is.
pub fn haze(rig: Res<Rig>, mood: Res<Mood>, mut fog: Query<&mut DistanceFog, With<Eye>>) {
    for mut fog in &mut fog {
        fog.color = mood.haze;
        fog.falloff = FogFalloff::Linear { start: rig.far * 1.5 + 10.0, end: rig.far * 4.5 + 60.0 };
    }
}
