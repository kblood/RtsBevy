//! Draws every page of the menu into picture files, without a window: `pages <folder> [name]`.
#![allow(dead_code)]

#[path = "../src/book.rs"]
mod book;
#[path = "../src/chapters.rs"]
mod chapters;
#[path = "../src/codex.rs"]
mod codex;
#[path = "../src/guests.rs"]
mod guests;
#[path = "../src/logo.rs"]
mod logo;
#[path = "../src/look.rs"]
mod look;
#[path = "../src/lore.rs"]
mod lore;
#[path = "../src/pages.rs"]
mod pages;
#[path = "../src/portraits.rs"]
mod portraits;
#[path = "../src/report.rs"]
mod report;
#[path = "../src/result.rs"]
mod result;
#[path = "../src/shore.rs"]
mod shore;
#[path = "../src/signs.rs"]
mod signs;
#[path = "../src/sketch.rs"]
mod sketch;
#[path = "../src/table.rs"]
mod table;
#[path = "../src/words.rs"]
mod words;

use book::{Act, Book, Land, Leaf, Page, Slot};
use report::{End, Report, Row};
use sg_canvas::Sheet;
use sg_contract::People;

fn curve(seed: u32, n: u32, top: u32) -> Vec<u32> {
    (0..n)
        .map(|i| {
            let wave = ((i * 7 + seed * 13) % 23 + (i / 9 * 31 + seed * 5) % 60) * top / 120;
            top * i / n * 6 / 10 + wave * i.min(20) / 20
        })
        .collect()
}

fn main() {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "test-results/pages".into());
    let only = std::env::args().nth(2).unwrap_or_default();
    std::fs::create_dir_all(&folder).expect("a folder to write to");
    let rules = sg_rules::rules();
    let lands: Vec<Land> =
        sg_maps::levels().iter().map(|l| Land { key: l.key.into(), name: l.name, about: l.about, seats: l.seats }).collect();
    let slot = |nr, level: &str, seconds, people, age| Slot { nr, level: level.into(), seconds, people: Some(people), age };
    let slots = vec![
        slot(9, "twinbay", 1475, People::Vit, 3),
        slot(0, "fourtides", 4210, People::Brine, 200),
        slot(2, "saltflats", 61, People::Rig, 9000),
    ];
    let kind = |key| Leaf::Kind(rules.named(key));
    let (big, small, wide) = ((640, 360), (480, 270), (960, 540));
    let shots: Vec<(&str, Page, bool, (i32, i32), Leaf, f32)> = vec![
        ("title-low", Page::Title, false, big, Leaf::Basics, 0.0),
        ("title-mid", Page::Title, false, big, Leaf::Basics, 7.0),
        ("title-high", Page::Title, true, big, Leaf::Basics, 13.0),
        ("title-small", Page::Title, true, small, Leaf::Basics, 5.0),
        ("title-wide", Page::Title, false, wide, Leaf::Basics, 4.0),
        ("new-en", Page::New, false, big, Leaf::Basics, 3.0),
        ("new-da", Page::New, true, big, Leaf::Basics, 3.0),
        ("new-small", Page::New, true, small, Leaf::Basics, 3.0),
        ("story-en", Page::Story, false, big, Leaf::Basics, 3.0),
        ("story-da", Page::Story, true, big, Leaf::Basics, 3.0),
        ("story-small", Page::Story, true, small, Leaf::Basics, 3.0),
        ("missions-en", Page::Missions, false, big, Leaf::Basics, 3.0),
        ("missions-da", Page::Missions, true, big, Leaf::Basics, 3.0),
        ("missions-small", Page::Missions, true, small, Leaf::Basics, 3.0),
        ("codex-basics-en", Page::Codex, false, big, Leaf::Basics, 3.0),
        ("codex-basics-da", Page::Codex, true, big, Leaf::Basics, 3.0),
        ("codex-basics-small", Page::Codex, true, small, Leaf::Basics, 3.0),
        ("codex-keys-small", Page::Codex, true, small, Leaf::Keys, 3.0),
        ("codex-rig-en", Page::Codex, false, big, Leaf::People(People::Rig), 3.0),
        ("codex-brine-da", Page::Codex, true, big, Leaf::People(People::Brine), 3.0),
        ("codex-vit-small", Page::Codex, true, small, Leaf::People(People::Vit), 3.0),
        ("codex-piledriver-en", Page::Codex, false, big, kind("piledriver"), 3.0),
        ("codex-leviathan-da", Page::Codex, true, big, kind("leviathan"), 3.0),
        ("codex-aurora-small", Page::Codex, true, small, kind("aurora"), 3.0),
        ("codex-foundry-en", Page::Codex, false, big, kind("foundry"), 3.0),
        ("codex-moonaltar-da", Page::Codex, true, big, kind("moonaltar"), 3.0),
        ("codex-gleaner-en", Page::Codex, false, big, kind("gleaner"), 3.0),
        ("load-en", Page::Load, false, big, Leaf::Basics, 3.0),
        ("save-da", Page::Save, true, big, Leaf::Basics, 3.0),
        ("options-en", Page::Options, false, big, Leaf::Basics, 3.0),
        ("options-small", Page::Options, true, small, Leaf::Basics, 3.0),
        ("pause-en", Page::Pause, false, big, Leaf::Basics, 3.0),
        ("pause-small", Page::Pause, true, small, Leaf::Basics, 3.0),
        ("result-en", Page::Result, false, big, Leaf::Basics, 3.0),
        ("result-da", Page::Result, true, big, Leaf::Basics, 3.0),
        ("result-told", Page::Result, false, big, Leaf::Basics, 3.0),
        ("result-told-small", Page::Result, false, small, Leaf::Basics, 3.0),
        ("result-small", Page::Result, true, small, Leaf::Basics, 3.0),
    ];
    let (mut art, mut sheet) = (pages::Art::default(), Sheet::<Act>::default());
    for (name, page, danish, (w, h), leaf, now) in shots.into_iter().filter(|s| s.0.contains(&only)) {
        let mut b = Book::new(lands.clone(), 420_815, true);
        (b.page, b.leaf, b.now) = (page, leaf, now);
        b.from = if page == Page::Save { Page::Pause } else { Page::Title };
        (b.choices.danish, b.choices.sound, b.choices.music, b.choices.quality, b.choices.edge) = (danish, 7, 5, 1, true);
        if name != "title-low" {
            b.slots.clone_from(&slots);
        }
        if danish {
            b.choose(b.maps().count() - 1);
            b.chairs[2].team = 1;
        }
        b.told = ["lesson-rig", "lesson-brine", "lesson-vit", "c1", "c2"].map(String::from).into();
        b.turn_page();
        b.stand = slot(0, "fourtides", 4210, People::Brine, 0);
        if page == Page::New
            && let Some(setup) = b.setup()
        {
            b.sketch = sketch::Sketch::of(&sg_maps::start(&setup, &rules));
        }
        let people = [People::Vit, People::Brine, People::Rig, People::Vit];
        let rows = (0..if danish { 4 } else { 2 })
            .map(|nr| Row {
                nr,
                me: nr == 0,
                people: people[nr],
                team: nr as u8,
                won: nr == usize::from(danish),
                counts: [87, 14, 63 - 9 * nr as u32, 41, 12 / (nr as u32 + 1), 12_480, 3_910 + nr as u32],
                army: curve(nr as u32, 130 - 40 * (nr as u32 / 2), 4000 - 700 * nr as u32),
                income: curve(nr as u32 + 9, 130 - 40 * (nr as u32 / 2), 1100),
            })
            .collect();
        let (end, note) = if danish { (End::Lost, "lost.brave") } else { (End::Won, "won.vit") };
        let told = sg_story::chapter("c6").filter(|_| name.starts_with("result-told"));
        let level = told.map_or("twinbay", |c| c.key).into();
        b.report = Report { end, note, level, ending: told.map(|c| c.ending), seconds: 1297, rows };
        pages::draw(&mut sheet, &mut art, &b, &rules, w, h);
        // As if the mouse were on the first button.
        sheet.lit = sheet.hits.iter().position(|h| h.act.is_some());
        let start = std::time::Instant::now();
        pages::draw(&mut sheet, &mut art, &b, &rules, w, h);
        println!("{name}: {:.1} ms", start.elapsed().as_secs_f32() * 1000.0);
        let mut file = format!("P6 {w} {h} 255\n").into_bytes();
        for (i, dot) in sheet.canvas.dots.chunks_exact(4).enumerate() {
            // Something of middle brightness behind it.
            let back = 84 + 24 * ((i % w as usize / 32 + i / w as usize / 32) % 2) as u32;
            let part = u32::from(dot[3]);
            file.extend([0, 1, 2].map(|k| ((u32::from(dot[k]) * part + back * (255 - part)) / 255) as u8));
        }
        std::fs::write(format!("{folder}/{name}.ppm"), file).expect("written");
    }
}
