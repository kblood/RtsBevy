//! In the middle below: whom one has chosen, one with everything about it or many as small pictures.

use super::Choice;
use crate::{Area, Ink, Sheet, Tip, cut, icon, skin, width};

/// Health, shield, energy, growth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bar {
    pub share: i32,
    pub text: String,
    pub ink: Ink,
    pub tip: Tip,
}
/// A weapon, armour, kills: a small picture with a few words; upgrades as gold dots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub icon: String,
    pub text: String,
    pub level: u8,
    pub tip: Tip,
}
/// What is in the making, with everything that waits behind it. A click on one gives it up.
#[derive(Clone, Debug, PartialEq)]
pub struct Making<A> {
    pub places: Vec<Choice<A>>,
    /// Empty places drawn behind them.
    pub room: usize,
    pub share: Option<i32>,
    pub text: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct One<A> {
    pub icon: String,
    /// The colour of its owner.
    pub team: Ink,
    pub name: String,
    /// Under the name: rank, what it does.
    pub below: String,
    pub bars: Vec<Bar>,
    pub facts: Vec<Fact>,
    /// Ailments.
    pub signs: Vec<(String, Tip)>,
    pub making: Option<Making<A>>,
    pub act: Option<A>,
    pub tip: Tip,
    /// At most so wide.
    pub wide: i32,
}
const M: i32 = skin::EDGE;

/// Portrait and health need no more than this; it is as wide as what there is to say.
const LOW: i32 = super::LOW;
/// Dots from one place in the queue to the next.
const STEP: i32 = 27;
const ROWS: usize = 5;

impl<A: Clone> One<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        let left = M + 53;
        // The name may make it wider; what somebody does changes too often for that.
        let words = width(&self.name).clamp(124, 146);
        let right = left + words + 9;
        let long = |f: &Fact| 14 + width(&f.text) + i32::from(f.level) * 5 + 6;
        let columns: Vec<i32> = self.facts.chunks(ROWS).map(|c| c.iter().map(long).max().unwrap_or(0)).collect();
        let more = self.making.as_ref().map_or_else(|| columns.iter().sum(), Making::wide);
        let all_wide = if more == 0 { right - 6 + M } else { right + more + M + 2 };
        s.begin(all_wide.min(self.wide), LOW);
        let (all, look) = (s.canvas.whole(), s.skin);
        let tones = look.tones();
        skin::board(&mut s.canvas, all, look);
        // Portrait with the ailments below.
        let face = Area::new(M + 1, M + 1, 46, 46);
        let c = &mut s.canvas;
        skin::well(c, face, look);
        c.frame(face, self.team);
        c.frame(Area::new(face.x + 1, face.y + 1, 44, 44), skin::shade(self.team, -60));
        c.picture(face.x + 3, face.y + 3, &skin::twice(&icon(&self.icon)));
        s.hit(face, self.act.clone(), None, self.tip.clone());
        for (i, (sign, tip)) in self.signs.iter().take(4).enumerate() {
            let x = M + 1 + i as i32 * 12;
            skin::put_small(&mut s.canvas, x, M + 49, sign);
            s.hit(Area::new(x, M + 48, 12, 12), None, None, tip.clone());
        }
        let c = &mut s.canvas;
        skin::carved(c, left, M + 3, &cut(&self.name, words), 1, tones.title);
        c.text(left, M + 14, &cut(&self.below, words), 1, tones.quiet);
        for (i, b) in self.bars.iter().take(3).enumerate() {
            let a = Area::new(left, M + 26 + i as i32 * 12, words.min(124), 11);
            let c = &mut s.canvas;
            skin::bar(c, a, b.share, b.ink);
            c.edged_mid(a.x + a.w / 2, a.y + 2, &b.text, 1, tones.text);
            s.hit(a, None, None, b.tip.clone());
        }
        let room = all.w - right - M;
        if room < 20 || more == 0 {
            return;
        }
        skin::well(&mut s.canvas, Area::new(right - 4, M + 1, room + 3, LOW - 2 * M - 2), look);
        if let Some(m) = &self.making {
            return m.draw(s, Area::new(right, M + 4, room - 3, LOW - 2 * M - 6));
        }
        let mut x = right;
        for (facts, wide) in self.facts.chunks(ROWS).zip(columns) {
            let wide = wide.min(all.w - M - 2 - x);
            for (i, f) in facts.iter().enumerate().filter(|_| wide > 20) {
                let a = Area::new(x, M + 3 + i as i32 * 11, wide, 11);
                let c = &mut s.canvas;
                skin::put_small(c, a.x, a.y, &f.icon);
                let text = cut(&f.text, a.w - 14 - i32::from(f.level) * 5);
                c.text(a.x + 13, a.y + 2, &text, 1, tones.text);
                for k in 0..i32::from(f.level) {
                    c.rect(Area::new(a.x + 15 + width(&text) + k * 5, a.y + 3, 4, 4), tones.trim);
                    c.dot(a.x + 15 + width(&text) + k * 5, a.y + 3, [255, 250, 220, 255]);
                }
                s.hit(a, None, None, f.tip.clone());
            }
            x += wide;
        }
    }
}
impl<A: Clone> Making<A> {
    /// The words count down: they must not move the edge.
    fn wide(&self) -> i32 {
        (self.places.len().max(self.room) as i32 * STEP + 2).max(5 * STEP + 24)
    }
    fn draw(&self, s: &mut Sheet<A>, a: Area) {
        let look = s.skin;
        for i in 0..self.places.len().max(self.room) {
            let b = Area::new(a.x + i as i32 * STEP, a.y, 26, 26);
            if b.x + b.w > a.x + a.w {
                break;
            }
            match self.places.get(i) {
                Some(p) => p.square(s, b),
                None => skin::plate(&mut s.canvas, b, look, skin::State::Off),
            }
        }
        let c = &mut s.canvas;
        if let Some(share) = self.share {
            skin::bar(c, Area::new(a.x, a.y + 30, a.w, 8), share, look.tones().title);
        }
        c.text(a.x, a.y + 42, &cut(&self.text, a.w), 1, look.tones().text);
    }
}

/// One of many.
#[derive(Clone, Debug, PartialEq)]
pub struct Face<A> {
    pub icon: String,
    pub health: i32,
    /// More than one stands behind it when there is no room for all.
    pub count: u32,
    /// Its buttons are on the card.
    pub lead: bool,
    pub act: Option<A>,
    pub alt: Option<A>,
    pub tip: Tip,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Crowd<A> {
    pub faces: Vec<Face<A>>,
    /// At most so wide.
    pub wide: i32,
}
const CELL: (i32, i32) = (23, 24);
const HIGHEST: usize = 4;
impl<A: Clone> Crowd<A> {
    /// So many faces have room.
    pub fn room(wide: i32) -> usize {
        ((wide - 2 * M) / CELL.0).max(1) as usize * HIGHEST
    }
    /// No larger than those who are chosen need: a second row from the eleventh on.
    pub fn draw(&self, s: &mut Sheet<A>) {
        let many = self.faces.len().clamp(1, Self::room(self.wide));
        let most = ((self.wide - 2 * M) / CELL.0).max(1) as usize;
        let columns = many.min(10).max(many.div_ceil(HIGHEST)).min(most);
        s.begin(columns as i32 * CELL.0 + 2 * M + 1, many.div_ceil(columns) as i32 * CELL.1 + 2 * M);
        let (all, look) = (s.canvas.whole(), s.skin);
        skin::board(&mut s.canvas, all, look);
        let columns = columns as i32;
        for (i, f) in self.faces.iter().take(many).enumerate() {
            let i = i as i32;
            let a = Area::new(M + 1 + i % columns * CELL.0, M + i / columns * CELL.1, CELL.0 - 1, CELL.1 - 1);
            let lit = s.hit(a, f.act.clone(), f.alt.clone(), f.tip.clone());
            let c = &mut s.canvas;
            skin::well(c, a, look);
            // The colour of the ground already says how it is; the line below says it exactly.
            let ink = skin::health_ink(f.health);
            c.rect(Area::new(a.x + 1, a.y + 1, a.w - 2, a.h - 2), [ink[0], ink[1], ink[2], if lit { 110 } else { 52 }]);
            if f.lead || lit {
                c.frame(a, look.tones().title);
            }
            skin::put(c, a.x + 1, a.y, &f.icon);
            c.rect(Area::new(a.x + 1, a.y + a.h - 3, a.w - 2, 2), [10, 10, 16, 255]);
            c.rect(Area::new(a.x + 1, a.y + a.h - 3, ((a.w - 2) * f.health.clamp(0, 1000) / 1000).max(1), 2), ink);
            if f.count > 1 {
                c.edged_right(a.x + a.w - 1, a.y + a.h - 11, &f.count.to_string(), 1, look.tones().text);
            }
        }
    }
}
