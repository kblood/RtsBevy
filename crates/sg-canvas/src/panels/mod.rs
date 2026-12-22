//! The boards of the HUD. Each is plain data that somebody fills in (`A` is whatever a click shall mean to him) and draws itself
//! on a [`crate::Sheet`]. Drawing it again is only needed when the data has changed.

mod card;
mod chosen;
mod goods;
mod news;
mod plot;
mod story;
mod tide;

pub use card::{Card, Switch};
pub use chosen::{Bar, Crowd, Face, Fact, Making, One};
pub use goods::{Gauge, Goods};
pub use news::{Bubble, NewsList, Report, Said};
pub use plot::Plot;
pub use story::{Aim, Aims, Speech};
pub use tide::TideClock;

use crate::{Area, Ink, Sheet, Tip, icon, skin};

/// The map below left, and the card below right.
pub const HIGH: i32 = 96 + 2 * skin::EDGE;
/// One who is chosen: between them, and lower, so that more of the world is seen.
pub const LOW: i32 = 61 + 2 * skin::EDGE;

/// A button.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice<A> {
    pub icon: String,
    /// Written beside the icon, for wide buttons; or small in the lower right corner of a square one: a number.
    pub label: String,
    pub label_ink: Ink,
    pub key: String,
    pub on: bool,
    /// Can't be used now, whatever the reason.
    pub off: bool,
    /// Thousandths that are still to wait: a dark curtain.
    pub rest: i32,
    pub act: Option<A>,
    pub alt: Option<A>,
    pub tip: Tip,
}
impl<A> Default for Choice<A> {
    fn default() -> Self {
        Choice {
            icon: String::new(),
            label: String::new(),
            label_ink: crate::WHITE,
            key: String::new(),
            on: false,
            off: false,
            rest: 0,
            act: None,
            alt: None,
            tip: Tip::default(),
        }
    }
}
impl<A: Clone> Choice<A> {
    /// Notes the area and says how to draw it.
    fn state(&self, s: &mut Sheet<A>, a: Area) -> skin::State {
        let lit = s.hit(a, self.act.clone(), self.alt.clone(), self.tip.clone());
        match () {
            _ if self.on => skin::State::On,
            _ if self.off => skin::State::Off,
            _ if lit => skin::State::Lit,
            _ => skin::State::Idle,
        }
    }
    /// A square with the icon, the key above left and a number below right.
    pub fn square(&self, s: &mut Sheet<A>, a: Area) {
        let state = self.state(s, a);
        let (c, look) = (&mut s.canvas, s.skin);
        skin::plate(c, a, look, state);
        let (x, y) = (a.x + (a.w - 20) / 2, a.y + (a.h - 20) / 2);
        if a.w < 22 {
            skin::put_small(c, a.x + (a.w - 10) / 2, a.y + (a.h - 10) / 2, &self.icon);
        } else if self.off {
            c.picture(x, y + 1, &skin::grey(&icon(&self.icon)));
        } else {
            c.picture(x, y + 1, &icon(&self.icon));
        }
        if self.rest > 0 {
            let high = (a.h - 4) * self.rest.min(1000) / 1000;
            c.rect(Area::new(a.x + 2, a.y + 2, a.w - 4, high), [10, 10, 20, 170]);
        }
        if !self.key.is_empty() {
            c.edged(a.x + 3, a.y + 3, &self.key, 1, if self.off { crate::FAINT } else { crate::WHITE });
        }
        c.edged_right(a.x + a.w - 3, a.y + a.h - 10, &self.label, 1, self.label_ink);
    }
    /// The icon small, the words beside it.
    pub fn wide(&self, s: &mut Sheet<A>, a: Area) {
        let state = self.state(s, a);
        let (c, look) = (&mut s.canvas, s.skin);
        skin::plate(c, a, look, state);
        if self.rest > 0 {
            let long = (a.w - 4) * self.rest.min(1000) / 1000;
            c.rect(Area::new(a.x + a.w - 2 - long, a.y + 2, long, a.h - 4), [10, 10, 20, 120]);
        }
        skin::put_small(c, a.x + 4, a.y + (a.h - 10) / 2, &self.icon);
        skin::carved(c, a.x + 17, a.y + (a.h - 7) / 2, &self.label, 1, self.label_ink);
    }
    pub fn wide_room(&self) -> i32 {
        crate::width(&self.label) + 23
    }
}
