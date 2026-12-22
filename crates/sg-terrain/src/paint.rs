//! Materials of the land, what moves in them, and how shapes become meshes.

use crate::{fog::Fog, grain, mood::Mood};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    mesh::UvChannel,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use sg_shape::Shape;
use sg_view::{Game, Options, Paints};

/// Metres for one turn of the small pictures.
const SAND: f32 = 4.0;
pub const WAVES: f32 = 9.0;

#[derive(Resource)]
pub struct Stuff {
    /// These take the fog as their picture: ground, moss, its lights, foam at low and at high tide.
    pub ground: Handle<StandardMaterial>,
    pub moss: Handle<StandardMaterial>,
    pub buds: Handle<StandardMaterial>,
    pub foam: [Handle<StandardMaterial>; 2],
    /// These have the fog in their corners.
    pub sea: Handle<StandardMaterial>,
    pub glint: Handle<StandardMaterial>,
    /// Salt that is seen, and salt that is only known.
    pub salt: [Handle<StandardMaterial>; 2],
    pub stone: [Handle<StandardMaterial>; 2],
    /// Puffs of vents.
    pub puff: Handle<StandardMaterial>,
}

fn picture(of: impl Fn(f32, f32) -> [f32; 3]) -> Image {
    let (bytes, levels) = grain::picture(of);
    let size = Extent3d { width: grain::SIZE as u32, height: grain::SIZE as u32, depth_or_array_layers: 1 };
    let mut image = Image::new_uninit(size, TextureDimension::D2, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    image.data = Some(bytes);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 4,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

pub fn mix_paints(
    mut commands: Commands,
    paints: Res<Paints>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let sand = images.add(picture(grain::sand_skin));
    let waves = images.add(picture(grain::water_skin));
    let foam =
        StandardMaterial { alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.95, reflectance: 0.1, depth_bias: 2.0, ..default() };
    let salt = StandardMaterial { perceptual_roughness: 0.22, reflectance: 0.6, ..default() };
    let stone = StandardMaterial { perceptual_roughness: 0.9, reflectance: 0.2, ..default() };
    let dim = |m: &StandardMaterial| StandardMaterial { base_color: Color::linear_rgb(0.36, 0.40, 0.54), reflectance: 0.1, ..m.clone() };
    if let Some(mut m) = materials.get_mut(&paints.water) {
        m.perceptual_roughness = 0.16;
    }
    commands.insert_resource(Stuff {
        ground: materials.add(StandardMaterial {
            normal_map_texture: Some(sand.clone()),
            normal_map_channel: UvChannel::Uv1,
            perceptual_roughness: 0.86,
            reflectance: 0.25,
            ..default()
        }),
        moss: materials.add(StandardMaterial {
            normal_map_texture: Some(sand),
            normal_map_channel: UvChannel::Uv1,
            perceptual_roughness: 0.27,
            reflectance: 0.55,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        buds: materials.add(StandardMaterial { unlit: true, ..default() }),
        foam: [materials.add(foam.clone()), materials.add(foam)],
        sea: materials.add(StandardMaterial {
            normal_map_texture: Some(waves),
            perceptual_roughness: 0.22,
            reflectance: 0.40,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 1.0,
            ..default()
        }),
        glint: materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Add,
            base_color_texture: Some(images.add(picture(grain::glint))),
            depth_bias: 3.0,
            ..default()
        }),
        salt: [materials.add(dim(&salt)), materials.add(StandardMaterial { emissive: LinearRgba::rgb(0.09, 0.05, 0.065), ..salt })],
        stone: [materials.add(dim(&stone)), materials.add(stone)],
        puff: paints.ghost.clone(),
    });
}

/// A new game has a new picture of the fog, and its own evening.
pub fn hang_fog(
    fog: Res<Fog>,
    game: Res<Game>,
    stuff: Res<Stuff>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut round: Local<Option<u32>>,
) {
    if *round == Some(game.round) || fog.turn == 0 {
        return;
    }
    *round = Some(game.round);
    for handle in [&stuff.ground, &stuff.moss, &stuff.buds, &stuff.foam[0], &stuff.foam[1]] {
        if let Some(mut m) = materials.get_mut(handle) {
            m.base_color_texture = Some(fog.image.clone());
        }
    }
}

/// Waves run, their light runs the other way, foam breathes and moves from the low shore to the high one, buds glow and fade.
pub fn flow(
    time: Res<Time>,
    options: Res<Options>,
    game: Res<Game>,
    mood: Res<Mood>,
    stuff: Res<Stuff>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let t = time.elapsed_secs_wrapped();
    let calm = if options.calm { 0.4 } else { 1.0 };
    let tide = game.sim.tide.level as f32 / 1000.0;
    // Steady turns instead of straight ways: they have no end and no jump.
    let ring = |speed: f32, wide: f32| Affine2::from_translation(Vec2::new((t * speed).sin(), (t * speed * 0.8).cos()) * wide);
    if let Some(mut m) = materials.get_mut(&stuff.sea) {
        m.uv_transform = ring(0.13 * calm, 0.55);
        m.base_color = mood.sea;
    }
    if let Some(mut m) = materials.get_mut(&stuff.glint) {
        let turn =
            Affine2::from_angle_translation((t * 0.07).sin() * 0.25, Vec2::new((t * 0.13 * calm).cos(), (t * 0.17 * calm).sin()) * 0.45);
        m.uv_transform = turn;
        // Over full basins people fight: there the light is quiet.
        let v = mood.glint.to_linear() * (0.85 - 0.45 * tide);
        m.base_color = Color::linear_rgb(v.red, v.green, v.blue);
    }
    let beat = 0.80 + 0.20 * (t * 1.3 * calm).sin();
    for (nr, handle) in stuff.foam.iter().enumerate() {
        let near = (if nr == 0 { 1.0 - tide * 3.0 } else { tide * 3.0 - 2.0 }).clamp(0.0, 1.0);
        if let Some(mut m) = materials.get_mut(handle) {
            m.base_color = Color::linear_rgba(1.0, 1.0, 1.0, near * beat);
        }
    }
    if let Some(mut m) = materials.get_mut(&stuff.buds) {
        let glow = 2.1 + 0.7 * (t * 1.1 * calm).sin();
        m.base_color = Color::linear_rgb(glow, glow, glow);
    }
}

/// A mesh whose places count from `at`, so that see-through ones are sorted rightly, with what the materials need: where it lies in the
/// picture of the fog, and in the grain.
pub fn ground_mesh(shape: &Shape, at: Vec3, size: Vec2) -> Mesh {
    let fog: Vec<[f32; 2]> = shape.places.iter().map(|p| [p[0] / size.x, p[2] / size.y]).collect();
    let mut grain = Vec::with_capacity(shape.places.len());
    let mut along = Vec::with_capacity(shape.places.len());
    for (p, n) in shape.places.iter().zip(&shape.normals) {
        let (x, y, z) = (n[0].abs(), n[1].abs(), n[2].abs());
        let (uv, t) = if y >= x && y >= z {
            ([p[0], p[2]], [1.0, 0.0, 0.0, -1.0])
        } else if x > z {
            ([p[2], -p[1]], [0.0, 0.0, 1.0, if n[0] > 0.0 { 1.0 } else { -1.0 }])
        } else {
            ([p[0], -p[1]], [1.0, 0.0, 0.0, if n[2] > 0.0 { -1.0 } else { 1.0 }])
        };
        grain.push(uv.map(|v| v / SAND));
        along.push(t);
    }
    moved(shape, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, fog)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, grain)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, along)
}
/// Water: level, the waves lie on it; `veil` is the fog for each corner.
pub fn water_mesh(shape: &Shape, at: Vec3, veil: impl Fn(&[f32; 3]) -> [f32; 4]) -> Mesh {
    let waves: Vec<[f32; 2]> = shape.places.iter().map(|p| [p[0] / WAVES, p[2] / WAVES]).collect();
    let mut m = shape.clone();
    for (p, c) in shape.places.iter().zip(&mut m.colours) {
        let v = veil(p);
        *c = [c[0] * v[0], c[1] * v[1], c[2] * v[2], c[3] * v[3]];
    }
    moved(&m, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, waves)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, vec![[1.0, 0.0, 0.0, -1.0_f32]; shape.places.len()])
}
fn moved(shape: &Shape, at: Vec3) -> Mesh {
    let mut s = shape.clone();
    for p in &mut s.places {
        *p = [p[0] - at.x, p[1] - at.y, p[2] - at.z];
    }
    sg_view::mesh(s)
}
