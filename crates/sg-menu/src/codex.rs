//! The codex: how to play, the rule of each people, and every unit and building with its picture, numbers and words.

use crate::{
    book::{Act, Book, Leaf},
    look::{self, State},
    lore,
    pages::{Paper, back, board, button, label_on, paragraph},
    table::people_name,
    words::word,
};
use sg_canvas::{Area, Tip, cut, width, wrap};
use sg_contract::{Body, Gain, HZ, Kind, KindId, Moves, ONE, People, Rules, When, speed};

pub fn draw(s: &mut Paper, b: &Book, rules: &Rules) {
    let da = b.da();
    let a = board(s, 626, 352, word(da, "codex"));
    let large = a.w > 540;
    // Four tabs.
    let wide = (a.w - 12) / 4;
    let shown = match b.leaf {
        Leaf::Basics | Leaf::Keys => None,
        Leaf::People(p) => Some(p),
        Leaf::Kind(k) => rules.kinds.get(usize::from(k.0)).map(|k| k.people),
    };
    let of = |p| (Leaf::People(p), people_name(Some(p), da), look::people_sign(p));
    let tabs = [(Leaf::Basics, word(da, "basics"), "book"), of(People::Rig), of(People::Brine), of(People::Vit)];
    for (i, (leaf, label, sign)) in tabs.into_iter().enumerate() {
        let tab = Area::new(a.x + i as i32 * (wide + 4), a.y, wide, 18);
        let lit = s.hit(tab, Some(Act::Leaf(leaf)), None, Tip::default());
        let on = match leaf {
            Leaf::People(p) => shown == Some(p),
            _ => shown.is_none(),
        };
        let state = if on {
            State::On
        } else if lit {
            State::Lit
        } else {
            State::Idle
        };
        look::plate(&mut s.canvas, tab, state);
        label_on(&mut s.canvas, tab, label, sign, 1, state);
    }
    let body = Area::new(a.x, a.y + 23, a.w, a.h - 23 - 24);
    match shown {
        None if large => {
            let left = Area { w: body.w * 56 / 100, ..body };
            basics(s, b, left);
            keys(s, b, Area::new(left.x + left.w + 10, body.y, body.w - left.w - 10, body.h));
        }
        None if b.leaf == Leaf::Keys => keys(s, b, body),
        None => basics(s, b, body),
        // Without much room an entry takes the whole page; the tab leads back to the pictures.
        Some(_) if !large && matches!(b.leaf, Leaf::Kind(_)) => {
            look::pool(&mut s.canvas, body);
            s.canvas.within = Some(body);
            if let Leaf::Kind(id) = b.leaf {
                entry(s, b, rules, id, Area::new(body.x + 7, body.y + 6, body.w - 14, body.h - 10));
            }
            s.canvas.within = None;
        }
        Some(people) => {
            let tile = if large { 35 } else { 26 };
            let left = Area::new(body.x, body.y, 7 * tile, body.h);
            wall(s, b, rules, people, left, tile);
            let right = Area::new(left.x + left.w + 8, body.y, body.w - left.w - 8, body.h);
            look::pool(&mut s.canvas, right);
            let inner = Area::new(right.x + 7, right.y + 7, right.w - 14, right.h - 12);
            s.canvas.within = Some(right);
            match b.leaf {
                Leaf::Kind(id) => entry(s, b, rules, id, inner),
                _ => rule_page(s, b, people, inner),
            }
            s.canvas.within = None;
        }
    }
    back(s, b, a);
    if shown.is_none() && !large {
        let (leaf, label) = if b.leaf == Leaf::Keys { (Leaf::Basics, "basics") } else { (Leaf::Keys, "keys") };
        button(s, Area::new(a.x + 98, a.y + a.h - 20, 90, 20), Some(Act::Leaf(leaf)), word(da, label), "book", 1);
    }
    if b.has("showcase") {
        let label = word(da, if b.asked == Some(Act::Parade) { "sure" } else { "parade" });
        let wide = width(label) + 36;
        button(s, Area::new(a.x + a.w - wide, a.y + a.h - 20, wide, 20), Some(Act::Parade), label, "eye", 1);
    }
}

fn basics(s: &mut Paper, b: &Book, left: Area) {
    let da = b.da();
    look::pool(&mut s.canvas, left);
    let large = left.h > 200;
    let (x, room) = (left.x + 32, left.w - 38);
    let count = lore::BASICS.len() as i32;
    let pace = (left.h - 6) / count;
    let lines: i32 = lore::BASICS.iter().map(|t| wrap(t.2[da], room).len() as i32).sum();
    let gap = (left.h - 8 - 11 * count - 10 * lines) / count;
    let mut next = left.y + 6;
    for (i, (sign, head, text)) in lore::BASICS.iter().enumerate() {
        let high = if large { 11 + 10 * wrap(text[da], room).len() as i32 } else { pace };
        let y = if large { next } else { left.y + 5 + i as i32 * pace };
        next += high + gap;
        look::sign(&mut s.canvas, left.x + 6, y + (high - 22) / 2, sign);
        if large {
            s.canvas.text(x, y, head[da], 1, look::GOLD);
            paragraph(&mut s.canvas, x, y + 11, text[da], room, look::CREAM);
        } else {
            for (k, line) in wrap(text[da], room).iter().take((pace / 10) as usize).enumerate() {
                s.canvas.text(x, y + 10 * k as i32, line, 1, look::CREAM);
            }
        }
    }
}
fn keys(s: &mut Paper, b: &Book, a: Area) {
    let (da, x, room) = (b.da(), a.x, a.w);
    let large = a.h > 200;
    if large {
        s.canvas.text(x, a.y + 4, word(da, "keys"), 1, look::GOLD);
    }
    let keys: [(&[&str], &str); 13] = [
        (&["key.left"], "key.choose"),
        (&["key.right"], "key.order"),
        (&["Shift"], "key.shift"),
        (&["Ctrl", "key.0-9"], "key.group"),
        (&["Tab"], "key.tab"),
        (&["A", "S", "…"], "key.card"),
        (&["key.arrows"], "key.move"),
        (&["key.wheel"], "key.zoom"),
        (&["key.space"], "key.alarm"),
        (&["F1", "F2"], "key.idle"),
        (&["F5", "…", "F9"], "key.speed"),
        (&["Ctrl", "S"], "key.save"),
        (&["Esc"], "key.menu"),
    ];
    let mut y = a.y + if large { 18 } else { 3 };
    for (caps, what) in keys {
        if y + 12 > a.y + a.h {
            break;
        }
        let mut at = x;
        for cap in caps {
            // A key as it lies on the desk.
            let name = if cap.starts_with("key.") { word(da, cap) } else { cap };
            let key = Area::new(at, y, width(name) + 7, 12);
            s.canvas.rect(Area::new(key.x, key.y + 1, key.w, 12), [9, 11, 19, 255]);
            s.canvas.rect(Area::new(key.x + 1, key.y, key.w - 2, 11), [78, 92, 120, 255]);
            s.canvas.rect(Area::new(key.x + 1, key.y, key.w - 2, 1), [150, 164, 190, 255]);
            s.canvas.text(at + 4, y + 2, name, 1, look::SAND_LIGHT);
            at += key.w + 2;
        }
        let indent = 84;
        let lines = wrap(word(da, what), room - indent);
        for (k, line) in lines.iter().take(if large { 3 } else { 1 }).enumerate() {
            s.canvas.text(x + indent, y + 2 + 10 * k as i32, line, 1, look::CREAM);
        }
        y += if large { (lines.len().min(3) as i32 * 10 + 5).max(17) } else { 13 };
    }
}

/// All pictures of a people. Above them the page of its rule.
fn wall(s: &mut Paper, b: &Book, rules: &Rules, people: People, a: Area, tile: i32) {
    let da = b.da();
    let ink = look::of_people(people);
    let head = Area::new(a.x, a.y, a.w - 2, 20);
    let act = Act::Leaf(Leaf::People(people));
    let lit = s.hit(head, Some(act), None, Tip::default());
    let state = if b.leaf == Leaf::People(people) {
        State::On
    } else if lit {
        State::Lit
    } else {
        State::Idle
    };
    look::plate(&mut s.canvas, head, state);
    label_on(&mut s.canvas, head, lore::rule(people).name[da], look::people_sign(people), 1, state);
    let mut y = a.y + 26;
    let mut under = None;
    for buildings in [false, true] {
        s.canvas.text(a.x + 1, y, word(da, if buildings { "buildings" } else { "units" }), 1, look::MIST);
        y += 10;
        let all = rules.ids().filter(|id| {
            let k = rules.kind(*id);
            k.people == people && k.size.is_some() == buildings
        });
        let mut n = 0;
        for id in all {
            let k = rules.kind(id);
            let spot = Area::new(a.x + n % 7 * tile, y + n / 7 * tile, tile - 2, tile - 2);
            let lit = s.hit(spot, Some(Act::Leaf(Leaf::Kind(id))), None, Tip::default());
            let on = b.leaf == Leaf::Kind(id);
            let edge = if on {
                look::GOLD
            } else if lit {
                look::SAND_LIGHT
            } else {
                look::shade(ink, -100)
            };
            look::portrait(&mut s.canvas, spot, k.key, people, edge);
            if on {
                s.canvas.frame(Area::new(spot.x + 1, spot.y + 1, spot.w - 2, spot.h - 2), look::GOLD);
            }
            if lit {
                under = Some(k.name[da]);
            }
            n += 1;
        }
        y += (n + 6) / 7 * tile + 5;
    }
    if let Some(name) = under
        && y + 8 < a.y + a.h
    {
        s.canvas.text(a.x + 1, y, name, 1, look::SAND_LIGHT);
    }
}

fn rule_page(s: &mut Paper, b: &Book, people: People, a: Area) {
    let da = b.da();
    let (rule, ink) = (lore::rule(people), look::of_people(people));
    let large = a.w > 270;
    let c = &mut s.canvas;
    let side = if large { 62 } else { 0 };
    let scale = if width(rule.name[da]) * 2 <= a.w { 2 } else { 1 };
    let mut y = a.y;
    // Where room is short, the tab and the button beside it say as much.
    if large {
        c.text(a.x, y, people_name(Some(people), da), 1, ink);
        look::carved(c, a.x, y + 12, rule.name[da], scale, look::GOLD);
        y += 12 + 10 * scale;
    }
    if side > 0 {
        for (i, key) in rule.shown_by.iter().enumerate() {
            let x = a.x + i as i32 * (side + 6);
            look::portrait(c, Area::new(x, y, side, side), key, people, look::shade(ink, -60));
        }
        y += side + 7;
    }
    for (i, text) in rule.text.iter().enumerate() {
        if large {
            c.rect(Area::new(a.x, y, 11, 11), look::shade(ink, -110));
            look::text_mid(c, a.x + 6, y + 2, &(i + 1).to_string(), 1, ink);
            y = paragraph(c, a.x + 18, y + 2, text[da], a.w - 18, look::CREAM) + 4;
        } else {
            y = paragraph(c, a.x, y, text[da], a.w, if i % 2 == 0 { look::CREAM } else { look::shade(look::CREAM, -36) }) + 2;
        }
    }
}

/// Up to two digits after the point, without what is not needed.
fn tenths(v: i64, of: i64) -> String {
    let n = (v * 10 + of / 2) / of.max(1);
    if n % 10 == 0 { (n / 10).to_string() } else { format!("{}.{}", n / 10, n % 10) }
}
fn seconds(ticks: u32) -> String {
    format!("{} s", tenths(i64::from(ticks), i64::from(HZ)))
}

fn numbers(k: &Kind, da: usize) -> Vec<(&'static str, &'static str, String)> {
    let mut out: Vec<(&str, &str, String)> = Vec::new();
    let mut add = |sign: &'static str, key: &str, value: String| out.push((sign, word(da, key), value));
    add("heart", "hp", k.hp.to_string());
    if k.shield > 0 {
        add("shield", "shield", k.shield.to_string());
    }
    add("plate", "armour", k.armour.to_string());
    if k.salt > 0 || k.fused_of.is_empty() {
        add("salt", "salt", k.salt.to_string());
    }
    if k.glow > 0 {
        add("glow", "glow", k.glow.to_string());
    }
    if k.room > 0 {
        add("crowd", "room", k.room.to_string());
    }
    if k.gives_room > 0 {
        add("crowd", "gives-room", k.gives_room.to_string());
    }
    if k.time > 0 {
        add("clock", "time", seconds(k.time));
    }
    if k.speed > 0 {
        // Tiles a second.
        add("legs", "speed", tenths(i64::from(k.speed) * 100, i64::from(speed(100)) * 100));
    }
    add("eye", "sight", k.sight.to_string());
    if let Some((w, h)) = k.size {
        add("hammer", "size", format!("{w} x {h}"));
    }
    if k.holds > 0 {
        add("chest", "holds", k.holds.to_string());
    }
    if k.energy > 0 {
        add("stars", "energy", k.energy.to_string());
    }
    out
}
fn body_nr(b: Body) -> usize {
    match b {
        Body::Soft => 0,
        Body::Hard => 1,
        Body::Huge => 2,
        Body::Building => 3,
    }
}
/// What else is to be said, in a few words each.
fn marks(k: &Kind, da: usize) -> String {
    let mut out: Vec<String> = Vec::new();
    if k.size.is_none() {
        out.push(word(da, ["body.0", "body.1", "body.2", "body.3"][body_nr(k.body)]).to_owned());
    }
    if k.brood > 1 {
        out.push(format!("{} {}", k.brood, word(da, "is.brood")));
    }
    let of = [
        (k.worker, "is.worker"),
        (k.moves == Moves::Swims, "is.swims"),
        (k.moves == Moves::Climbs, "is.climbs"),
        (k.flies, "is.flies"),
        (k.hides, "is.hides"),
        (k.sees_hidden, "is.detects"),
        (k.crew, "is.crew"),
        (k.machine && k.size.is_none(), "is.machine"),
        (k.open_hatches, "is.hatches"),
        (k.on_vent, "on-vent"),
        (k.needs_wet, "needs-wet"),
        (k.wets > 0, "wets"),
    ];
    out.extend(of.iter().filter(|m| m.0).map(|m| word(da, m.1).to_owned()));
    out.join(" · ")
}
fn weapons(k: &Kind, da: usize) -> Vec<String> {
    k.weapons
        .iter()
        .map(|w| {
            let name = word(da, &format!("shot.{:?}", w.shot));
            let mut line = format!("{name}: {} {}", w.damage, word(da, "damage"));
            if let Some((body, more)) = w.bonus {
                line += &format!(
                    " (+{more} {} {})",
                    word(da, "more-to"),
                    word(da, ["to.0", "to.1", "to.2", "to.3"][body_nr(body)]).trim_start()
                );
            }
            line += &format!(" {} {}", word(da, "every"), seconds(w.pause));
            if w.reach > ONE / 2 {
                line += &format!(", {} {}", word(da, "reach"), tenths(i64::from(w.reach), i64::from(ONE)));
            }
            let at = match (w.ground, w.air) {
                (true, true) => "hits.both",
                (false, true) => "hits.air",
                _ => "hits.ground",
            };
            line += &format!(", {}", word(da, at));
            if w.splash > 0 {
                line += &format!(", {}", word(da, "burst"));
            }
            if w.line {
                line += &format!(", {}", word(da, "in-line"));
            }
            if w.when == When::OnlySet {
                line += &format!(", {}", word(da, "only-set"));
            }
            line
        })
        .collect()
}

fn entry(s: &mut Paper, b: &Book, rules: &Rules, id: KindId, a: Area) {
    let da = b.da();
    let Some(k) = rules.kinds.get(usize::from(id.0)) else { return };
    let ink = look::of_people(k.people);
    let large = a.h > 200;
    let side = if a.h > 200 { 98 } else { 46 };
    let c = &mut s.canvas;
    look::portrait(c, Area::new(a.x, a.y, side, side), k.key, k.people, ink);
    let (x, room) = (a.x + side + 8, a.w - side - 8);
    let scale = if width(k.name[da]) * 2 <= room { 2 } else { 1 };
    look::carved(c, x, a.y + 1, &cut(k.name[da], room / scale), scale, look::GOLD);
    let mut y = a.y + 6 + 9 * scale;
    y = paragraph(c, x, y, k.about[da], room, look::CREAM) + 3;
    let marks = marks(k, da);
    if !marks.is_empty() {
        y = paragraph(c, x, y, &marks, room, ink);
    }
    y = y.max(a.y + side) + 6;

    // Numbers in two or three columns.
    let numbers = numbers(k, da);
    let columns = (a.w / 105).clamp(2, 4);
    let wide = a.w / columns;
    let rows = (numbers.len() as i32 + columns - 1) / columns;
    for (i, (sign, label, value)) in numbers.iter().enumerate() {
        let (i, n) = (i as i32 / rows.max(1), i as i32 % rows.max(1));
        let (x, y) = (a.x + i * wide, y + n * 13);
        look::sign_small(c, x, y - 1, sign);
        c.text(x + 13, y + 1, label, 1, look::MIST);
        look::text_right(c, x + wide - 9, y + 1, &cut(value, wide - 26 - width(label)), 1, look::CREAM);
    }
    y += rows * 13 + 4;

    // Those it has to do with: a push leads there.
    let mut kin: Vec<(&str, Vec<KindId>)> = Vec::new();
    if let Some(by) = k.made_by {
        kin.push((if k.size.is_some() { "built-by" } else { "made-by" }, vec![by]));
    }
    if !k.fused_of.is_empty() {
        kin.push(("fused-of", k.fused_of.clone()));
    }
    if !k.needs.is_empty() {
        kin.push(("needs", k.needs.clone()));
    }
    if k.size.is_some() {
        let makes: Vec<KindId> = rules.made_by(id).collect();
        if !makes.is_empty() {
            kin.push(("makes", makes));
        }
    }
    let mut x = a.x;
    for (label, who) in kin {
        let wide = width(word(da, label)) + 5 + who.len() as i32 * 24 + 8;
        if x + wide > a.x + a.w + 8 && x > a.x {
            (x, y) = (a.x, y + 25);
        }
        s.canvas.text(x, y + 8, word(da, label), 1, look::MIST);
        x += width(word(da, label)) + 5;
        for other in who {
            let Some(o) = rules.kinds.get(usize::from(other.0)) else { continue };
            let spot = Area::new(x, y, 22, 22);
            let lit = s.hit(spot, Some(Act::Leaf(Leaf::Kind(other))), None, Tip::default());
            look::portrait(&mut s.canvas, spot, o.key, o.people, if lit { look::SAND_LIGHT } else { look::shade(ink, -90) });
            x += 24;
        }
        x += 8;
    }
    if x > a.x {
        y += 27;
    }
    let c = &mut s.canvas;
    for line in weapons(k, da) {
        look::sign_small(c, a.x, y - 1, "blow");
        y = paragraph(c, a.x + 13, y + 1, &line, a.w - 13, look::SAND_LIGHT) + 2;
    }
    for ability in k.abilities.iter().filter_map(|x| rules.ability(*x)) {
        look::sign_small(c, a.x, y - 1, "stars");
        c.text(a.x + 13, y + 1, ability.name[da], 1, look::GLOW);
        y = paragraph(c, a.x + 13, y + 11, ability.about[da], a.w - 13, look::CREAM) + 2;
    }
    let upgrades: Vec<_> = rules.upgrades.iter().filter(|u| u.at == id).collect();
    if !upgrades.is_empty() {
        c.text(a.x, y + 1, word(da, "upgrades"), 1, look::MIST);
        y += 12;
        for u in upgrades {
            // The common ones explain themselves; what is special gets its sentence.
            let line = if u.gain == Gain::Special || large { format!("{}: {}", u.name[da], u.about[da]) } else { u.name[da].to_owned() };
            c.rect(Area::new(a.x + 2, y + 3, 3, 3), look::GLOW);
            y = paragraph(c, a.x + 9, y + 1, &line, a.w - 9, look::CREAM) + 1;
        }
    }
}
