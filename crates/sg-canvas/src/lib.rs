//! Drawing panels and letters into a picture on the CPU, for HUD and menus. Engine-free.
//! Owner: lane `hud`. Read by `menu`.

#![forbid(unsafe_code)]

mod canvas;
mod pen;
mod sheet;

pub use canvas::*;
pub use pen::Pen;
pub use sheet::*;

/// A small picture; `dots` is RGBA from the top left. What is see-through shows the panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    pub wide: usize,
    pub high: usize,
    pub dots: Vec<u8>,
}
impl Picture {
    pub fn new(wide: usize, high: usize) -> Picture {
        Picture { wide, high, dots: vec![0; wide * high * 4] }
    }
    pub fn set(&mut self, x: i32, y: i32, ink: Ink) {
        if x >= 0 && y >= 0 && (x as usize) < self.wide && (y as usize) < self.high {
            let at = (y as usize * self.wide + x as usize) * 4;
            self.dots[at..at + 4].copy_from_slice(&ink);
        }
    }
}
