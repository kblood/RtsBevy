//! Measures every sound of the game, and writes them as WAV files when a folder is given: `listen [folder]`. For each: seconds, peak, how loud
//! it is to an ear (decibels), and which part of its power lies below 200, up to 1000, up to 4000 hertz and above. Needs neither Bevy
//! nor a sound device: `rustc --edition 2024 -O crates/sg-sound/examples/listen.rs`.
#![allow(dead_code)]

#[path = "../src/bank.rs"]
mod bank;
#[path = "../src/dsp.rs"]
mod dsp;
#[path = "../src/music.rs"]
mod music;
#[path = "../src/signals.rs"]
mod signals;
#[path = "../src/tape.rs"]
mod tape;
#[path = "../src/voices.rs"]
mod voices;
#[path = "../src/weapons.rs"]
mod weapons;
#[path = "../src/world.rs"]
mod world;

use dsp::{Filter, MUSIC, RATE, ear};
use std::{collections::HashMap, time::Instant};

fn main() {
    let folder = std::env::args().nth(1);
    if let Some(f) = &folder {
        std::fs::create_dir_all(f).expect("a folder to write to");
    }
    let mut takes = HashMap::new();
    let mut spent = 0.0;
    let mut bytes = 0;
    let mut last = Instant::now();
    println!("{:<28} {:>6} {:>6} {:>6} {:>6}  low  mid  high  air", "sound", "s", "peak", "ear", "ms");
    let mut show = |round: bool, cue: bank::Cue, file: Vec<u8>| {
        let took = last.elapsed().as_secs_f32();
        spent += took;
        bytes += file.len();
        let nr = takes.entry(cue).or_insert(0);
        *nr += 1;
        let channels = if round { 2 } else { 1 };
        let rate = if round { MUSIC } else { RATE };
        let one: Vec<f32> = file[44..].chunks_exact(2 * channels).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32_000.0).collect();
        let peak = file[44..].chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])).abs() / 32_000.0).fold(0.0, f32::max);
        let mut cuts = [Filter::new(rate), Filter::new(rate), Filter::new(rate)];
        let mut power = [0.0f32; 4];
        for x in &one {
            let a = cuts[0].step(*x, 200.0, 0.71);
            let b = cuts[1].step(a.high, 1000.0, 0.71);
            let c = cuts[2].step(b.high, 4000.0, 0.71);
            for (p, v) in power.iter_mut().zip([a.low, b.low, c.low, c.high]) {
                *p += v * v;
            }
        }
        let all = power.iter().sum::<f32>().max(1e-9);
        let [low, mid, high, air] = power.map(|p| (100.0 * p / all).round());
        let name = format!("{cue:?}-{nr}").replace(['(', ')', ','], "").replace(' ', "");
        println!(
            "{name:<28} {:>6.2} {peak:>6.2} {:>6.1} {:>6.0} {low:>4} {mid:>4} {high:>5} {air:>4}",
            one.len() as f32 / rate as f32,
            ear(&one, rate),
            took * 1000.0
        );
        if let Some(f) = &folder {
            std::fs::write(format!("{f}/{name}.wav"), file).expect("a file");
        }
        last = Instant::now();
        true
    };
    bank::make_sounds(|cue, file| show(false, cue, file));
    bank::make_rounds(|cue, file| show(true, cue, file));
    println!("{} sounds, {:.1} MB, in {spent:.1} s", takes.values().sum::<i32>(), bytes as f32 / 1e6);
}
