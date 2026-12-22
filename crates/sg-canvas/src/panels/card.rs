//! Right below: the command card, five by three; and above it the levers that a people has for everybody at once.

use super::Choice;
use crate::{Area, Sheet, skin};

#[derive(Clone, Debug, PartialEq)]
pub struct Card<A> {
    /// Fifteen places from the upper left; `None` is an empty one.
    pub places: Vec<Option<Choice<A>>>,
}
const STEP: i32 = 28;
impl<A: Clone> Card<A> {
    pub const COLUMNS: usize = 5;
    pub const PLACES: usize = 15;
    pub const WIDE: i32 = 5 * STEP + 2 * skin::EDGE;

    pub fn draw(&self, s: &mut Sheet<A>) {
        s.begin(Self::WIDE, 3 * STEP + 2 * skin::EDGE);
        let (all, look) = (s.canvas.whole(), s.skin);
        skin::board(&mut s.canvas, all, look);
        for i in 0..Self::PLACES {
            let (x, y) = ((i % Self::COLUMNS) as i32, (i / Self::COLUMNS) as i32);
            let a = Area::new(skin::EDGE + x * STEP + 1, skin::EDGE + y * STEP + 1, STEP - 2, STEP - 2);
            match self.places.get(i) {
                Some(Some(b)) => b.square(s, a),
                _ => skin::well(&mut s.canvas, Area::new(a.x + 1, a.y + 1, a.w - 2, a.h - 2), look),
            }
        }
    }
}

/// A row of words of which one is on: the Focus; or counts, such as eggs that wait for the sea.
#[derive(Clone, Debug, PartialEq)]
pub struct Switch<A> {
    pub choices: Vec<Choice<A>>,
}
impl<A: Clone> Switch<A> {
    pub fn draw(&self, s: &mut Sheet<A>) {
        let wide: i32 = self.choices.iter().map(|c| c.wide_room() + 2).sum();
        s.begin(wide + 6, 22);
        let (all, look) = (s.canvas.whole(), s.skin);
        skin::well(&mut s.canvas, all, look);
        s.canvas.frame(Area::new(1, 1, all.w - 2, all.h - 2), look.tones().trim);
        let mut x = 4;
        for b in &self.choices {
            let wide = b.wide_room();
            b.wide(s, Area::new(x, 3, wide, 16));
            x += wide + 2;
        }
    }
}
