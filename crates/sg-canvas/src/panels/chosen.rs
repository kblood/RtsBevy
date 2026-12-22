//! In the middle below: whom one has chosen, one with everything about it or many as small pictures.

use super::{Choice, HIGH};
use crate::{Area, Ink, LINE, Sheet, Tip, cut, icon, skin, width, wrap};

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
    pub wide: i32,
}
const M: i32 = skin::EDGE;

impl<A: Clone> One<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        s.begin(self.wide, HIGH);
        let (all, look) = (s.canvas.whole(), s.skin);
        let tones = look.tones();
        skin::board(&mut s.canvas, all, look);
        // Portrait with its bars below.
        let face = Area::new(M + 2, M + 2, 46, 46);
        let c = &mut s.canvas;
        skin::well(c, face, look);
        c.frame(face, self.team);
        c.frame(Area::new(face.x + 1, face.y + 1, 44, 44), skin::shade(self.team, -60));
        c.picture(face.x + 3, face.y + 3, &skin::twice(&icon(&self.icon)));
        s.hit(face, self.act.clone(), None, self.tip.clone());
        for (i, b) in self.bars.iter().take(4).enumerate() {
            let a = Area::new(M + 1, M + 51 + i as i32 * 11, 78, 10);
            let c = &mut s.canvas;
            skin::bar(c, a, b.share, b.ink);
            c.edged_mid(a.x + a.w / 2, a.y + 2, &b.text, 1, tones.text);
            s.hit(a, None, None, b.tip.clone());
        }
        let left = M + 54;
        let c = &mut s.canvas;
        skin::carved(c, left, M + 3, &cut(&self.name, self.wide - left - M), 1, tones.title);
        for (i, line) in wrap(&self.below, self.wide - left - M - 2).iter().take(2).enumerate() {
            c.text(left, M + 14 + i as i32 * LINE, line, 1, tones.quiet);
        }
        for (i, (sign, tip)) in self.signs.iter().take(10).enumerate() {
            let x = left + i as i32 * 13;
            skin::put_small(&mut s.canvas, x, M + 36, sign);
            s.hit(Area::new(x, M + 36, 12, 11), None, None, tip.clone());
        }
        let x = M + 84;
        if let Some(m) = &self.making {
            m.draw(s, Area::new(x, M + 50, self.wide - x - M - 2, 44));
        } else {
            let half = (self.wide - x - M) / 2;
            for (i, f) in self.facts.iter().take(8).enumerate() {
                let a = Area::new(x + (i as i32 / 4) * half, M + 50 + (i as i32 % 4) * 11, half - 2, 11);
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
        }
    }
}
impl<A: Clone> Making<A> {
    fn draw(&self, s: &mut Sheet<A>, a: Area) {
        let look = s.skin;
        let step = 27;
        for i in 0..self.places.len().max(self.room) {
            let b = Area::new(a.x + i as i32 * step, a.y, 26, 26);
            if b.x + b.w > a.x + a.w {
                break;
            }
            match self.places.get(i) {
                Some(p) => p.square(s, b),
                None => skin::well(&mut s.canvas, b, look),
            }
        }
        let c = &mut s.canvas;
        if let Some(share) = self.share {
            skin::bar(c, Area::new(a.x, a.y + 28, a.w.min(step * 5 - 1), 6), share, look.tones().title);
        }
        c.text(a.x, a.y + 36, &cut(&self.text, a.w), 1, look.tones().quiet);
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
    pub wide: i32,
}
const CELL: (i32, i32) = (23, 24);
impl<A: Clone> Crowd<A> {
    /// So many faces have room.
    pub fn room(wide: i32) -> usize {
        ((wide - 2 * M) / CELL.0).max(1) as usize * (96 / CELL.1) as usize
    }
    pub fn draw(&self, s: &mut Sheet<A>) {
        s.begin(self.wide, HIGH);
        let (all, look) = (s.canvas.whole(), s.skin);
        skin::board(&mut s.canvas, all, look);
        let columns = ((self.wide - 2 * M) / CELL.0).max(1);
        for (i, f) in self.faces.iter().take(Self::room(self.wide)).enumerate() {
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
