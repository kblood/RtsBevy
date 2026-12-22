#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Without arguments it opens a window with the start screen. `--level <key> [--seed <n>]` goes straight into a game,
//! `--chapter <key>` into a lesson or chapter of the story, `--replay <file>` shows a recording.
//! `--smoke [--level <key>] [--seconds <n>] [--every <n>] [--size <w>x<h>] [--out <dir>]` plays without a window or sound and writes
//! pictures and `smoke.json`.

use bevy::{app::ScheduleRunnerPlugin, log::LogPlugin, prelude::*, window::ExitCondition, window::WindowResolution, winit::WinitPlugin};
use rts_bevy::{TITLE, add_game, engine, find_assets, play};
use sg_view::{Folder, PlayReplay, Screen, StartChapter, StartGame};
use std::{path::PathBuf, process::ExitCode, time::Duration};

#[cfg(windows)]
mod face;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let number = |name: &str, otherwise: f32| value(name).and_then(|s| s.parse().ok()).unwrap_or(otherwise);
    let smoke = args.iter().any(|a| a == "--smoke");
    let assets = match find_assets() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("{TITLE}: {e}");
            return ExitCode::from(2);
        }
    };
    let size = value("--size")
        .and_then(|s| s.split_once('x'))
        .and_then(|(w, h)| Some(UVec2::new(w.parse().ok()?, h.parse().ok()?)))
        .unwrap_or(if smoke { UVec2::new(1920, 1080) } else { UVec2::new(1600, 900) });
    let seed = number("--seed", 1.0) as u64;
    let chapter = value("--chapter").and_then(|key| sg_story::chapter(key));
    let start = StartGame(match chapter {
        Some(c) => c.setup(seed),
        None => sg_maps::usual(value("--level").map_or("twinbay", |s| s.as_str()), seed),
    });

    let mut app = App::new();
    app.insert_resource(Screen { size, automatic: smoke, image: None });
    if smoke {
        app.add_plugins((
            engine(&assets)
                .set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
                .set(LogPlugin { custom_layer: play::ear, ..default() })
                .disable::<WinitPlugin>(),
            ScheduleRunnerPlugin::run_loop(Duration::ZERO),
        ));
    } else {
        let window =
            Window { title: TITLE.into(), resolution: WindowResolution::new(size.x, size.y).with_scale_factor_override(1.0), ..default() };
        app.add_plugins(engine(&assets).set(WindowPlugin { primary_window: Some(window), ..default() }));
        let home = std::env::var_os("LOCALAPPDATA").or(std::env::var_os("XDG_DATA_HOME")).or(std::env::var_os("HOME"));
        #[cfg(windows)]
        app.add_systems(Update, face::face);
        app.insert_resource(Folder(home.map(|h| PathBuf::from(h).join("SaltAndGlow"))));
    }
    add_game(&mut app, &assets);
    if smoke {
        app.add_plugins(play::PlayPlugin {
            start,
            out: value("--out").map_or_else(|| PathBuf::from("test-results/smoke"), PathBuf::from),
            seconds: number("--seconds", 40.0),
            every: number("--every", 5.0),
        });
    } else if let Some(file) = value("--replay").map(PathBuf::from) {
        app.add_systems(PostStartup, move |mut to: MessageWriter<PlayReplay>| {
            to.write(PlayReplay(file.clone()));
        });
    } else if let Some(c) = chapter {
        app.add_systems(PostStartup, move |mut to: MessageWriter<StartChapter>| {
            to.write(StartChapter(c.key, seed));
        });
    } else if value("--level").is_some() {
        app.add_systems(PostStartup, move |mut to: MessageWriter<StartGame>| {
            to.write(start.clone());
        });
    }
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
