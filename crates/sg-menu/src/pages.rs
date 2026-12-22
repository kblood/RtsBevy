//! Draws the open page and says where its buttons are. No engine in here, so pages can be looked at without one.

use crate::{
    book::{Act, Book, Opt, Page, Slot, clock},
    chapters, codex,
    logo::Logo,
    look::{self, State},
    result,
    shore::{self, Shore},
    table,
    words::word,
};
use sg_canvas::{Area, Canvas, Ink, Sheet, Tip, cut, width, wrap};
use sg_contract::Rules;

pub type Paper = Sheet<Act>;

/// What takes long to work out and is kept from one drawing to the next.
#[derive(Clone, Debug, Default)]
pub struct Art {
    logo: Logo,
    shore: Shore,
}

pub fn draw(s: &mut Paper, art: &mut Art, b: &Book, rules: &Rules, w: i32, h: i32) {
    s.begin(w, h);
    if b.ashore() {
        art.shore.draw(&mut s.canvas, b.now, b.choices.calm);
        if b.page != Page::Title {
            let whole = s.canvas.whole();
            s.canvas.rect(whole, [18, 14, 34, 110]);
        }
    } else if !matches!(b.page, Page::None | Page::Aside) {
        let whole = s.canvas.whole();
        s.canvas.rect(whole, [10, 12, 24, 140]);
    }
    match b.page {
        Page::None => {}
        Page::Title => title(s, &mut art.logo, b),
        Page::New => table::new_game(s, b),
        Page::Story => chapters::draw(s, b),
        Page::Missions => table::missions(s, b),
        Page::Codex => codex::draw(s, b, rules),
        Page::Load => saves(s, b, false),
        Page::Save => saves(s, b, true),
        Page::Options => options(s, b),
        Page::Pause => pause(s, b),
        Page::Result => result::draw(s, b),
        Page::Aside => {
            let label = word(b.da(), "show-result");
            let wide = width(label) + 40;
            button(s, Area::new(w / 2 - wide / 2, h - 60, wide, 20), Some(Act::Go(Page::Result)), label, "stars", 1);
        }
    }
}

/// A plate with a sign and letters; without `act` it can't be pushed.
pub fn button(s: &mut Paper, a: Area, act: Option<Act>, label: &str, sign: &str, scale: i32) -> bool {
    let lit = s.hit(a, act, None, Tip::default());
    let state = match act {
        None => State::Off,
        _ if lit => State::Lit,
        _ => State::Idle,
    };
    look::plate(&mut s.canvas, a, state);
    label_on(&mut s.canvas, a, label, sign, scale, state);
    lit
}
pub fn label_on(c: &mut Canvas, a: Area, label: &str, sign: &str, scale: i32, state: State) {
    let mut x = a.x + 6;
    if !sign.is_empty() {
        if a.h >= 23 {
            look::sign(c, a.x + 5, a.y + (a.h - 20) / 2, sign);
            x = a.x + 31;
        } else {
            look::sign_small(c, a.x + 5, a.y + (a.h - 10) / 2, sign);
            x = a.x + 19;
        }
    }
    if label.is_empty() {
        return;
    }
    let ink = match state {
        State::Off => look::QUIET,
        State::Lit | State::On => look::SAND_LIGHT,
        State::Idle => look::CREAM,
    };
    let room = a.x + a.w - 5 - x;
    // What does not fit in large letters is written in small ones.
    let scale = if width(label) * scale <= room && a.h >= 20 { scale } else { 1 };
    let label = cut(label, room / scale);
    let x = if sign.is_empty() { a.x + (a.w - width(&label) * scale) / 2 } else { x };
    look::carved(c, x, a.y + (a.h - 7 * scale) / 2, &label, scale, ink);
}
pub fn paragraph(c: &mut Canvas, x: i32, y: i32, text: &str, room: i32, ink: Ink) -> i32 {
    let lines = wrap(text, room);
    for (i, line) in lines.iter().enumerate() {
        c.text(x, y + i as i32 * 10, line, 1, ink);
    }
    y + lines.len() as i32 * 10
}
/// A board in the middle with a heading; returns the area inside.
pub fn board(s: &mut Paper, w: i32, h: i32, heading: &str) -> Area {
    let whole = s.canvas.whole();
    let (w, h) = (w.min(whole.w - 12), h.min(whole.h - 8));
    let a = Area::new((whole.w - w) / 2, (whole.h - h) / 2, w, h);
    let c = &mut s.canvas;
    c.rect(Area::new(a.x + 3, a.y + a.h, a.w - 2, 4), [0, 0, 0, 90]);
    look::board(c, a);
    look::text_mid(c, a.x + a.w / 2, a.y + 10, &cut(heading, (a.w - 30) / 2), 2, look::GOLD);
    // A line that thins out to both sides.
    for x in 0..a.w - 24 {
        let far = (x - (a.w - 24) / 2).abs() * 200 / a.w.max(1);
        c.rect(Area::new(a.x + 12 + x, a.y + 28, 1, 1), [look::SAND[0], look::SAND[1], look::SAND[2], (200 - 2 * far).clamp(0, 255) as u8]);
    }
    Area::new(a.x + 10, a.y + 34, a.w - 20, a.h - 43)
}
pub fn back(s: &mut Paper, b: &Book, a: Area) {
    let da = b.da();
    button(s, Area::new(a.x, a.y + a.h - 20, 92, 20), Some(Act::Back), word(da, "back"), "close", 1);
    if let Some(note) = b.note {
        s.canvas.text(a.x + 100, a.y + a.h - 13, word(da, note), 1, look::GOLD);
    }
}

fn title(s: &mut Paper, logo: &mut Logo, b: &Book) {
    let da = b.da();
    let (w, h) = (s.canvas.width as i32, s.canvas.height as i32);
    let left = (w / 22).max(14);
    let wide = (w * 60 / 100).min(h * 122 / 100).clamp(200, 900);
    let top = h * 10 / 100;
    shore::veil(&mut s.canvas, w * 52 / 100, h * 34 / 100);
    logo.draw(&mut s.canvas, left, top, wide, 0.5 + 0.5 * (b.now * 0.9).sin());
    let y = top + logo.high + 12;
    s.canvas.edged(left + 3, y, word(da, "tag"), 1, look::CREAM);

    let newest = b.slots.first();
    let mut list: Vec<(Act, &str, &str)> = Vec::new();
    if newest.is_some() {
        list.push((Act::Continue, "continue", "play"));
    }
    list.extend([(Act::Go(Page::New), "new", "flag"), (Act::Go(Page::Story), "story", "stars"), (Act::Go(Page::Codex), "codex", "book")]);
    if newest.is_some() {
        list.push((Act::Go(Page::Load), "load", "chest"));
    }
    list.extend([(Act::Go(Page::Options), "options", "cog"), (Act::Quit, "quit", "door")]);
    let foot = 26;
    let n = list.len() as i32;
    let step = ((h - foot - y - 14) / n).clamp(19, 31);
    let mut at = (y + 14).max((h - foot - step * n + y + 14) / 2);
    for (act, label, sign) in list {
        let a = Area::new(left, at, 176, (step - 3).min(27));
        button(s, a, Some(act), word(da, label), sign, 2);
        if act == Act::Continue
            && let Some(slot) = newest
        {
            let c = &mut s.canvas;
            c.edged(a.x + a.w + 8, a.y + a.h / 2 - 9, level_name(b, &slot.level), 1, look::GOLD);
            c.edged(a.x + a.w + 8, a.y + a.h / 2 + 2, &story_of(da, slot), 1, look::CREAM);
        }
        at += step;
    }
    let other = word(da, "other-language");
    button(s, Area::new(left, h - 22, width(other) + 34, 16), Some(Act::Language), other, "tongue", 1);
    if let Some(note) = b.note {
        s.canvas.edged(left + 90, h - 18, word(da, note), 1, look::GOLD);
    }
}

/// Of a map, a mission or a chapter.
pub fn level_name(b: &Book, key: &str) -> &'static str {
    let story = || sg_story::chapter(key).map(|c| c.name);
    b.lands.iter().find(|l| l.key == key).map(|l| l.name).or_else(story).map_or(word(b.da(), "load"), |n| n[b.da()])
}
/// Whose game it is, how far it has come and how old the save is.
fn story_of(da: usize, slot: &Slot) -> String {
    let age = match slot.age {
        0 => word(da, "just-now").to_owned(),
        1..60 => format!("{} {}", slot.age, word(da, "minutes-ago")),
        60..2880 => format!("{} {}", slot.age / 60, word(da, "hours-ago")),
        _ => format!("{} {}", slot.age / 1440, word(da, "days-ago")),
    };
    if slot.level.is_empty() { age } else { format!("{} · {age}", stand_of(da, slot)) }
}
fn stand_of(da: usize, slot: &Slot) -> String {
    let time = clock(slot.seconds);
    slot.people.map_or(time.clone(), |p| format!("{} · {time}", table::people_name(Some(p), da)))
}

fn saves(s: &mut Paper, b: &Book, write: bool) {
    let da = b.da();
    let list: &[u8] = if write { &[1, 2, 3] } else { &[0, 9, 1, 2, 3] };
    let a = board(s, 400, 76 + 29 * list.len() as i32, word(da, if write { "save" } else { "load" }));
    for (i, nr) in list.iter().enumerate() {
        let slot = b.slot(*nr);
        let act = if write { Act::Save(*nr) } else { Act::Load(*nr) };
        let row = Area::new(a.x, a.y + i as i32 * 29, a.w, 26);
        let can = write || slot.is_some();
        let lit = s.hit(row, can.then_some(act), None, Tip::default());
        let c = &mut s.canvas;
        look::plate(
            c,
            row,
            if !can {
                State::Off
            } else if lit {
                State::Lit
            } else {
                State::Idle
            },
        );
        match slot.and_then(|s| s.people) {
            Some(p) => look::sign(c, row.x + 5, row.y + 3, look::people_sign(p)),
            None if slot.is_some() => look::sign(c, row.x + 5, row.y + 3, "chest"),
            None => {}
        }
        let name = match nr {
            0 => word(da, "slot.0").to_owned(),
            9 => word(da, "slot.9").to_owned(),
            _ => format!("{} {nr}", word(da, "slot")),
        };
        c.text(row.x + 31, row.y + 9, &name, 1, if can { look::CREAM } else { look::QUIET });
        let (x, room) = (row.x + 122, row.w - 128);
        if b.asked == Some(act) {
            c.text(x, row.y + 9, word(da, "sure"), 1, look::BAD);
        } else if let Some(slot) = slot {
            c.text(x, row.y + 4, &cut(level_name(b, &slot.level), room), 1, look::GOLD);
            c.text(x, row.y + 15, &cut(&story_of(da, slot), room), 1, look::MIST);
        } else {
            c.text(x, row.y + 9, word(da, "empty"), 1, look::QUIET);
        }
    }
    back(s, b, a);
}

fn options(s: &mut Paper, b: &Book) {
    let da = b.da();
    let a = board(s, 404, 252, word(da, "options"));
    let half = a.w * 52 / 100;
    let step = ((a.h - 26) / Opt::ALL.len() as i32).clamp(18, 22);
    let mut about = "opt.about";
    for (i, opt) in Opt::ALL.into_iter().enumerate() {
        let row = Area::new(a.x, a.y + i as i32 * step, a.w, step - 2);
        let lit = s.hit(row, Some(Act::Turn(opt)), Some(Act::Nudge(opt, -1)), Tip::default());
        let (name, more) = match opt {
            Opt::Language => ("opt.language", "opt.about"),
            Opt::Sound => ("opt.sound", "opt.about"),
            Opt::Music => ("opt.music", "opt.about"),
            Opt::Quality => ("opt.quality", "opt.quality.about"),
            Opt::Hud => ("opt.hud", "opt.hud.about"),
            Opt::Edge => ("opt.edge", "opt.edge.about"),
            Opt::Full => ("opt.full", "opt.full.about"),
            Opt::Calm => ("opt.calm", "opt.calm.about"),
        };
        if lit {
            s.canvas.rect(row, [255, 214, 150, 30]);
            about = more;
        }
        let ink = if lit { look::SAND_LIGHT } else { look::CREAM };
        look::carved(&mut s.canvas, row.x + 6, row.y + (row.h - 7) / 2, &cut(word(da, name), half - 10), 1, ink);
        let field = Area::new(row.x + half, row.y + (row.h - 16) / 2, row.w - half - 2, 16);
        let (now, most) = b.choices.of(opt);
        for (x, by) in [(field.x, -1), (field.x + field.w - 14, 1)] {
            let arrow = Area::new(x, field.y, 14, 16);
            let lit = s.hit(arrow, Some(Act::Nudge(opt, by)), None, Tip::default());
            look::plate(&mut s.canvas, arrow, if lit { State::Lit } else { State::Idle });
            s.canvas.text(arrow.x + 5, arrow.y + 5, if by < 0 { "<" } else { ">" }, 1, look::CREAM);
        }
        let inner = Area::new(field.x + 16, field.y, field.w - 32, 16);
        look::pool(&mut s.canvas, inner);
        if most == 10 {
            let (step, left) = ((inner.w - 6) / 11, inner.x + 3);
            for k in 0..=most {
                // A place for silence, then ten bars that grow.
                let pip = Area::new(left + i32::from(k) * step, inner.y, step, 16);
                s.hit(pip, Some(Act::Set(opt, k)), None, Tip::default());
                let high = 3 + i32::from(k);
                let ink = match k {
                    0 => look::SAND_DARK,
                    _ if k <= now => look::mix([40, 160, 160, 255], look::GLOW, i32::from(k), 10),
                    _ => [48, 56, 76, 255],
                };
                s.canvas.rect(Area::new(pip.x + 1, inner.y + 14 - high, step - 2, high), ink);
            }
        } else {
            let text = match opt {
                Opt::Language => ["English", "Dansk"][da].to_owned(),
                Opt::Quality => word(da, ["quality.0", "quality.1", "quality.2"][usize::from(now.min(2))]).to_owned(),
                Opt::Hud if now == 0 => word(da, "auto").to_owned(),
                Opt::Hud => format!("x {now}"),
                _ => word(da, if now > 0 { "yes" } else { "no" }).to_owned(),
            };
            look::text_mid(&mut s.canvas, inner.x + inner.w / 2, inner.y + 5, &cut(&text, inner.w - 4), 1, look::GOLD);
        }
    }
    back(s, b, a);
    for (i, line) in wrap(word(da, about), a.w - 104).iter().take(2).enumerate() {
        s.canvas.text(a.x + 102, a.y + a.h - 19 + 10 * i as i32, line, 1, look::MIST);
    }
}

fn pause(s: &mut Paper, b: &Book) {
    let da = b.da();
    let mut list: Vec<(Act, &str, &str)> = vec![(Act::Resume, "resume", "play")];
    if b.keeps {
        list.extend([(Act::Go(Page::Save), "save", "chest"), (Act::Go(Page::Load), "load", "clock")]);
    }
    list.extend([
        (Act::Go(Page::Codex), "codex", "book"),
        (Act::Go(Page::Options), "options", "cog"),
        (Act::Again, "restart", "again"),
        (Act::Surrender, "surrender", "white"),
        (Act::Leave, if b.keeps { "to-title" } else { "leave" }, "door"),
    ]);
    let a = board(s, 236, 62 + 27 * list.len() as i32, word(da, "paused"));
    // Where one is, so that nobody saves the wrong game over the right one.
    let stand = format!("{} · {}", level_name(b, &b.stand.level), stand_of(da, &b.stand));
    look::text_mid(&mut s.canvas, a.x + a.w / 2, a.y, &cut(&stand, a.w), 1, look::MIST);
    let a = Area::new(a.x, a.y + 12, a.w, a.h - 12);
    let step = ((a.h + 4) / list.len() as i32).min(27);
    for (i, (act, label, sign)) in list.into_iter().enumerate() {
        // The label, or "sure?" while it waits for the second push.
        let label = word(da, if b.asked == Some(act) { "sure" } else { label });
        button(s, Area::new(a.x + 4, a.y + 1 + i as i32 * step, a.w - 8, step - 3), Some(act), label, sign, 2);
    }
    if let Some(note) = b.note {
        s.canvas.edged_mid(a.x + a.w / 2, a.y + a.h + 14, word(da, note), 1, look::GOLD);
    }
}
