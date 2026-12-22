//! The model files, loaded once, shared by all of a sort.

use bevy::{prelude::*, world_serialization::WorldAsset};

pub const BEASTS: usize = 5;
/// Animals first, by [`crate::beasts::Sort`]; then the landmarks.
const NAMES: [&str; 10] =
    ["life_flea", "life_snail", "life_ray", "life_moth", "life_wader", "life_ribs", "life_ship", "life_colossus", "life_arch", "life_bell"];
pub const LANDMARKS: usize = NAMES.len() - BEASTS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Idle,
    Walk,
    /// The snail draws in, the wader starts.
    Special,
    /// The wader's flight.
    Fly,
}
const CLIPS: [&str; 4] = ["idle", "walk", "special", "work"];

pub struct Ready {
    pub scene: Handle<WorldAsset>,
    pub graph: Handle<AnimationGraph>,
    /// By [`Act`]; a clip the file has not is `idle`.
    pub nodes: [AnimationNodeIndex; CLIPS.len()],
    pub seconds: [f32; CLIPS.len()],
}
pub enum File {
    Loading(Handle<Gltf>),
    Ready(Ready),
    /// None there: then there is no such animal.
    Missing,
}
#[derive(Resource)]
pub struct Files {
    list: Vec<File>,
    /// Landmarks in the fog of war.
    pub dim: Handle<StandardMaterial>,
}
impl Files {
    pub fn get(&self, nr: usize) -> Option<&Ready> {
        match self.list.get(nr) {
            Some(File::Ready(r)) => Some(r),
            _ => None,
        }
    }
}

pub fn load(mut commands: Commands, server: Res<AssetServer>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let list = NAMES.iter().map(|n| File::Loading(server.load(format!("models/{n}.glb")))).collect();
    // As dark as the ground there.
    let dim = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.34, 0.38, 0.48),
        perceptual_roughness: 0.9,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    commands.insert_resource(Files { list, dim });
}

pub fn arrive(
    mut files: ResMut<Files>,
    server: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    if !files.list.iter().any(|f| matches!(f, File::Loading(_))) {
        return;
    }
    for file in &mut files.list {
        let File::Loading(handle) = &*file else { continue };
        if let Some(gltf) = gltfs.get(handle) {
            *file = match (gltf.scenes.first(), gltf.named_animations.get("idle")) {
                (Some(scene), Some(idle)) => {
                    let mut graph = AnimationGraph::new();
                    let root = graph.root;
                    let of = CLIPS.map(|name| gltf.named_animations.get(name).unwrap_or(idle));
                    let nodes = of.map(|clip| graph.add_clip(clip.clone(), 1.0, root));
                    let seconds = of.map(|clip| clips.get(clip).map_or(1.0, |c| c.duration()).max(0.05));
                    File::Ready(Ready { scene: scene.clone(), graph: graphs.add(graph), nodes, seconds })
                }
                _ => File::Missing,
            };
        } else if server.load_state(handle).is_failed() {
            *file = File::Missing;
        }
    }
}
