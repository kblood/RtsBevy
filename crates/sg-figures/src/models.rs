//! The model files: one entry for each kind, loaded once, shared by all of that kind.

use crate::clips::{CLIPS, Gait, NAMES};
use bevy::{prelude::*, world_serialization::WorldAsset};
use sg_shape::Shape;
use sg_view::{Game, c::KindId, metres};

pub struct Ready {
    pub scene: Handle<WorldAsset>,
    pub graph: Handle<AnimationGraph>,
    /// By `Clip`; a clip the file has not is `idle`.
    pub nodes: [AnimationNodeIndex; CLIPS],
}
pub enum File {
    Loading(Handle<Gltf>),
    Ready(Ready),
    /// None there, or a broken one: a block stands in for it.
    Missing,
}
pub struct Model {
    pub file: File,
    pub gait: Gait,
    /// Metres; `wide` is half of it.
    pub tall: f32,
    pub wide: f32,
    /// Half the width one sees, and how large it is drawn: from [`crate::crowd`].
    pub room: f32,
    pub scale: f32,
}
#[derive(Resource)]
pub struct Models {
    pub list: Vec<Model>,
    /// The stand-in: one metre high, wide and long.
    pub plain: Handle<Mesh>,
}
impl Models {
    pub fn get(&self, kind: KindId) -> Option<&Model> {
        self.list.get(usize::from(kind.0))
    }
}

pub fn load(mut commands: Commands, game: Res<Game>, server: Res<AssetServer>, mut meshes: ResMut<Assets<Mesh>>) {
    let one = |(i, kind): (usize, &sg_view::c::Kind)| {
        let sheet = game.sheets.get(i).and_then(|s| s.as_ref());
        let mut gait = Gait::default();
        if let Some(sheet) = sheet {
            for (nr, name) in NAMES.iter().enumerate() {
                let clip = sheet.clips.get(*name);
                gait.has[nr] = clip.is_some();
                gait.seconds[nr] = clip.map_or(1.0, |c| c.seconds);
                gait.hit[nr] = sheet.attacks.get(*name).and_then(|a| a.hit_at.first()).copied().unwrap_or(gait.seconds[nr] * 0.4);
            }
            gait.walk = sheet.clips.get("walk").and_then(|c| c.speed).unwrap_or(1.0);
        }
        let wide = metres(kind.radius).max(0.25);
        let (room, scale) = crate::crowd::room(kind.key, wide);
        Model {
            room,
            scale,
            file: match sheet {
                Some(_) => File::Loading(server.load(format!("models/{}.glb", kind.key))),
                None => File::Missing,
            },
            gait,
            tall: sheet.map_or(if kind.size.is_some() { 2.4 } else { 1.6 }, |s| s.height),
            wide,
        }
    };
    let list = game.rules.kinds.iter().enumerate().map(one).collect();
    let mut block = Shape::default();
    block.block(Vec3::new(0.0, 0.42, 0.0), Vec3::new(0.42, 0.42, 0.42), 0.08, Quat::IDENTITY, [0.75, 0.75, 0.75, 1.0]);
    // A nose: which way it looks.
    block.block(Vec3::new(0.0, 0.7, 0.3), Vec3::new(0.18, 0.18, 0.2), 0.05, Quat::IDENTITY, [1.0; 4]);
    commands.insert_resource(Models { list, plain: meshes.add(sg_view::mesh(block)) });
}

/// Files that have come in: takes the scene and the clips out of them.
pub fn arrive(mut models: ResMut<Models>, server: Res<AssetServer>, gltfs: Res<Assets<Gltf>>, mut graphs: ResMut<Assets<AnimationGraph>>) {
    if !models.list.iter().any(|m| matches!(m.file, File::Loading(_))) {
        return;
    }
    for model in &mut models.list {
        let File::Loading(handle) = &model.file else { continue };
        if let Some(gltf) = gltfs.get(handle) {
            let file = match (gltf.scenes.first(), gltf.named_animations.get("idle")) {
                (Some(scene), Some(idle)) => {
                    let mut graph = AnimationGraph::new();
                    let root = graph.root;
                    let nodes = NAMES.map(|name| {
                        let clip = gltf.named_animations.get(name).unwrap_or(idle);
                        graph.add_clip(clip.clone(), 1.0, root)
                    });
                    File::Ready(Ready { scene: scene.clone(), graph: graphs.add(graph), nodes })
                }
                _ => File::Missing,
            };
            model.file = file;
        } else if server.load_state(handle).is_failed() {
            model.file = File::Missing;
        }
    }
}
