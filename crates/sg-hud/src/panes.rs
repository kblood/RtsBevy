//! Each board has a canvas, an image and a sprite of its own. Where they lie, and when they are painted.

use crate::clicks::Do;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use sg_canvas::{Aims, Bubble, Card, Crowd, Goods, NewsList, One, Plot, Said, Sheet, Skin, Speech, Switch, TideClock};

/// From the back to the front; the numbers are places in [`Panes::all`].
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Board {
    Goods,
    Tide,
    News,
    Aims,
    Speech,
    Plot,
    Chosen,
    Card,
    Switch,
    Said,
    Tip,
}
pub(crate) const BOARDS: [Board; 11] = [
    Board::Goods,
    Board::Tide,
    Board::News,
    Board::Aims,
    Board::Speech,
    Board::Plot,
    Board::Chosen,
    Board::Card,
    Board::Switch,
    Board::Said,
    Board::Tip,
];
impl Board {
    /// The mouse goes through these.
    fn airy(self) -> bool {
        matches!(self, Board::Said | Board::Tip)
    }
}

#[derive(Clone, PartialEq)]
pub(crate) enum Model {
    Goods(Goods),
    Tide(TideClock),
    News(NewsList<Do>),
    Aims(Aims<Do>),
    Speech(Speech<Do>),
    Plot(Plot<Do>),
    One(Box<One<Do>>),
    Crowd(Crowd<Do>),
    Card(Card<Do>),
    Switch(Switch<Do>),
    Said(Said),
    Tip(Bubble),
}
impl Model {
    fn draw(&self, s: &mut Sheet<Do>) {
        match self {
            Model::Goods(m) => m.draw(s),
            Model::Tide(m) => m.draw(s),
            Model::News(m) => m.draw(s),
            Model::Aims(m) => m.draw(s),
            Model::Speech(m) => m.draw(s),
            Model::Plot(m) => m.draw(s),
            Model::One(m) => m.draw(s),
            Model::Crowd(m) => m.draw(s),
            Model::Card(m) => m.draw(s),
            Model::Switch(m) => m.draw(s),
            Model::Said(m) => m.draw(s),
            Model::Tip(m) => m.draw(s),
        }
    }
}

pub(crate) struct Pane {
    pub board: Board,
    entity: Entity,
    image: Handle<Image>,
    pub sheet: Sheet<Do>,
    /// `None` is hidden.
    model: Option<Model>,
    stale: bool,
    /// Size of the image as it is now.
    size: UVec2,
    /// Left upper corner, in dots of the HUD.
    pub at: IVec2,
}
impl Pane {
    pub fn seen(&self) -> bool {
        self.model.is_some()
    }
    pub fn set(&mut self, model: Option<Model>) {
        if self.model != model {
            if model.is_none() || self.model.is_none() {
                self.sheet.lit = None;
            }
            self.model = model;
            self.stale = true;
        }
    }
    pub fn card(&self) -> Option<&Card<Do>> {
        if let Some(Model::Card(card)) = &self.model { Some(card) } else { None }
    }
    pub fn light(&mut self, lit: Option<usize>) -> bool {
        let new = self.sheet.lit != lit;
        if new {
            self.sheet.lit = lit;
            self.stale = true;
        }
        new
    }
    fn wide(&self) -> i32 {
        if self.seen() { self.sheet.canvas.width as i32 } else { 0 }
    }
    fn high(&self) -> i32 {
        if self.seen() { self.sheet.canvas.height as i32 } else { 0 }
    }
    /// Paints it if it has to be, and says so.
    fn paint(&mut self) -> bool {
        let Some(model) = self.model.as_ref().filter(|_| self.stale) else { return false };
        model.draw(&mut self.sheet);
        self.stale = false;
        true
    }
}

#[derive(Resource, Default)]
pub(crate) struct Panes {
    /// Empty until [`hang`], then in the order of [`BOARDS`].
    pub all: Vec<Pane>,
    /// Dots of the screen for one of the HUD.
    pub dot: i32,
    /// Whose button the words of [`Board::Tip`] are about.
    pub tip_of: Option<usize>,
}
impl Panes {
    pub fn pane(&self, board: Board) -> Option<&Pane> {
        self.all.get(board as usize)
    }
    pub fn set(&mut self, board: Board, model: Option<Model>) {
        if let Some(pane) = self.all.get_mut(board as usize) {
            pane.set(model);
        }
    }
    pub fn dots(&self, mouse: Vec2) -> IVec2 {
        (mouse / self.dot.max(1) as f32).as_ivec2()
    }
    /// The board under the mouse, and its button there.
    pub fn at(&self, p: IVec2) -> Option<(usize, Option<usize>)> {
        self.all.iter().enumerate().rev().find_map(|(i, pane)| {
            let q = p - pane.at;
            let there = pane.seen() && !pane.board.airy() && pane.sheet.solid(q.x, q.y);
            there.then(|| (i, pane.sheet.at(q.x, q.y)))
        })
    }
    /// Whose HUD it is.
    pub fn dress(&mut self, skin: Skin) {
        for pane in self.all.iter_mut().filter(|p| p.sheet.skin != skin) {
            pane.sheet.skin = skin;
            pane.stale = true;
        }
    }
    /// Lays them out on a screen of `w` by `h` dots.
    fn lay(&mut self, w: i32, h: i32) {
        let size = |b: Board| self.pane(b).map_or((0, 0), |p| (p.wide(), p.high()));
        let (goods, tide, plot, chosen, card) =
            (size(Board::Goods), size(Board::Tide), size(Board::Plot), size(Board::Chosen), size(Board::Card));
        let (switch, said, tip) = (size(Board::Switch), size(Board::Said), size(Board::Tip));
        let (aims, speech) = (size(Board::Aims), size(Board::Speech));
        // Between the map and the card, whether that one is there or not.
        let middle = (plot.0 + w - Card::<Do>::WIDE) / 2;
        let tip_of = self.tip_of;
        // Corner and size of that board; the tip comes last in the list.
        let mut by = (IVec2::new(w / 2, h / 2), IVec2::ZERO);
        for (i, pane) in self.all.iter_mut().enumerate() {
            pane.at = match pane.board {
                Board::Goods => IVec2::new(w - goods.0 - 2, 2),
                Board::Tide => IVec2::new((w - tide.0) / 2, 2),
                Board::News => IVec2::new(2, 2),
                Board::Aims => IVec2::new(w - aims.0 - 2, goods.1 + 4),
                Board::Speech => IVec2::new((w - speech.0) / 2, tide.1 + 4),
                Board::Plot => IVec2::new(2, h - plot.1 - 2),
                Board::Chosen => IVec2::new(middle - chosen.0 / 2, h - chosen.1 - 2),
                Board::Card => IVec2::new(w - card.0 - 2, h - card.1 - 2),
                Board::Switch => IVec2::new(w - switch.0 - 2, h - card.1 - switch.1 - 4),
                Board::Said => IVec2::new(middle - said.0 / 2, h - chosen.1.max(sg_canvas::LOW) - said.1 - 6),
                // Beside the whole board, so that it hides none of its buttons, and stays there while the mouse goes from one to the next.
                Board::Tip => {
                    let (at, size) = by;
                    let y = if at.y + size.y / 2 > h / 2 { at.y - tip.1 - 3 } else { at.y + size.y + 3 };
                    IVec2::new((at.x + (size.x - tip.0) / 2).min(w - tip.0 - 2).max(2), y.min(h - tip.1 - 2).max(2))
                }
            };
            if tip_of == Some(i) {
                by = (pane.at, IVec2::new(pane.wide(), pane.high()));
            }
        }
    }
}

/// Whole dots, so that letters stay sharp, and always room for 640 by 360 of them.
pub(crate) fn dot_of(size: UVec2, wanted: u8) -> i32 {
    let most = (size.x / 640).min(size.y / 360).max(1);
    let by_itself = match size.y {
        0..600 => 1,
        600..1250 => 2,
        1250..1800 => 3,
        _ => 4,
    };
    (if wanted == 0 { by_itself } else { u32::from(wanted) }).min(most) as i32
}

fn blank(size: UVec2, dots: Vec<u8>) -> Image {
    let size = Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 };
    let usage = RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD;
    let mut image = Image::new(size, TextureDimension::D2, dots, TextureFormat::Rgba8UnormSrgb, usage);
    image.sampler = ImageSampler::nearest();
    image
}

pub(crate) fn hang(mut commands: Commands, mut panes: ResMut<Panes>, mut images: ResMut<Assets<Image>>) {
    panes.dot = 1;
    panes.all = BOARDS
        .into_iter()
        .map(|board| {
            let image = images.add(blank(UVec2::ONE, vec![0; 4]));
            let z = 10.0 + board as u8 as f32 * 0.1;
            let entity =
                commands.spawn((board, Sprite::from_image(image.clone()), Transform::from_xyz(0.0, 0.0, z), Visibility::Hidden)).id();
            Pane { board, entity, image, sheet: Sheet::default(), model: None, stale: false, size: UVec2::ONE, at: IVec2::ZERO }
        })
        .collect();
}

type Sprites<'w, 's> = Query<'w, 's, (&'static mut Transform, &'static mut Sprite, &'static mut Visibility), With<Board>>;

/// Paints what is stale and puts everything in its place.
pub(crate) fn hang_up(panes: &mut Panes, screen: UVec2, images: &mut Assets<Image>, sprites: &mut Sprites) {
    let dot = panes.dot.max(1);
    let mut painted = [false; BOARDS.len()];
    for (pane, new) in panes.all.iter_mut().zip(&mut painted) {
        *new = pane.paint();
    }
    panes.lay(screen.x as i32 / dot, screen.y as i32 / dot);
    for (pane, new) in panes.all.iter_mut().zip(painted) {
        let Ok((mut place, mut sprite, mut visible)) = sprites.get_mut(pane.entity) else { continue };
        visible.set_if_neq(if pane.seen() { Visibility::Visible } else { Visibility::Hidden });
        if !pane.seen() {
            continue;
        }
        let canvas = &pane.sheet.canvas;
        let size = UVec2::new(canvas.width as u32, canvas.height as u32);
        let wide = (size * dot as u32).as_vec2();
        if new {
            if size == pane.size
                && let Some(mut image) = images.get_mut(&pane.image)
            {
                image.data = Some(canvas.dots.clone());
            } else {
                let _ = images.insert(pane.image.id(), blank(size, canvas.dots.clone()));
                pane.size = size;
            }
        }
        if sprite.custom_size != Some(wide) {
            sprite.custom_size = Some(wide);
        }
        let corner = pane.at * dot;
        // Sprites are held in the middle, and y goes up.
        let at = corner.as_vec2() + (wide - screen.as_vec2()) / 2.0;
        let to = Vec3::new(at.x, -at.y, place.translation.z);
        if place.translation != to {
            place.translation = to;
        }
    }
}
