//! Start screen, new game, missions, codex, options, saves, pause and the result.
//!
//! `book` is what the menu knows, `pages`, `table`, `codex` and `result` draw it and name the buttons, `words` and `lore` its texts,
//! `look`, `signs` and `portraits` its paint, `logo` and `shore` the picture behind it, `sketch` the small map: all without the engine.
//! `examples/pages.rs` draws them into files. Here: mouse, keys, what a button does, and the way to the screen. Owner: lane `menu`.

#![forbid(unsafe_code)]

mod book;
mod chapters;
mod codex;
mod files;
mod guests;
mod logo;
mod look;
mod lore;
mod pages;
mod portraits;
mod report;
mod result;
mod shore;
mod signs;
mod sketch;
mod table;
mod words;

use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    image::ImageSampler,
    input::{ButtonState, keyboard::KeyboardInput},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use book::{Act, Book, Choices, Land, Opt, Page, Slot};
use report::Report;
use sg_contract::{HZ, Setup, What};
use sg_view::{
    Folder, Game, LoadGame, Mode, Mouse, Notice, Options, Pointer, QuitToTitle, Ring, SaveGame, Screen, Show, StartChapter, StartGame,
};
use sketch::Sketch;

pub struct MenuPlugin;
impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        // Before anything starts, so that window, sound and pictures begin as the player left them.
        let folder = app.world().get_resource::<Folder>().cloned().unwrap_or_default();
        if let Some(options) = files::read_options(&folder) {
            app.insert_resource(options);
        }
        let land = |l: &sg_maps::Level| Land { key: l.key.to_owned(), name: l.name, about: l.about, seats: l.seats };
        let mut book = Book::new(sg_maps::levels().iter().map(land).collect(), 1 + chance() % 1_000_000, folder.0.is_some());
        if let Some(setup) = files::read_table(&folder) {
            book.sit_as(&setup);
        }
        book.told = files::read_told(&folder);
        book.turn_page();
        app.insert_resource(Menu {
            book,
            sheet: pages::Paper::default(),
            art: pages::Art::default(),
            image: Handle::default(),
            dot: 1.0,
            stale: true,
            drawn: 0.0,
            mode: None,
            mouse: None,
            sketched: None,
        })
        .add_systems(Startup, picture)
        .add_systems(Update, (follow, push).chain().in_set(Show::Panels))
        .add_systems(Update, draw.in_set(Show::Hud));
    }
}

/// For the number of a new game; nothing in the simulation asks the clock.
fn chance() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
    now.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20
}

#[derive(Resource)]
struct Menu {
    book: Book,
    sheet: pages::Paper,
    art: pages::Art,
    image: Handle<Image>,
    /// Dots of the screen for one of ours.
    dot: f32,
    /// Must be drawn anew.
    stale: bool,
    /// When the sea was painted last, in seconds.
    drawn: f32,
    mode: Option<Mode>,
    mouse: Option<Vec2>,
    /// The game that is on the sketch.
    sketched: Option<Setup>,
}
#[derive(Component)]
struct Leafed;

fn picture(mut commands: Commands, mut menu: ResMut<Menu>, mut images: ResMut<Assets<Image>>) {
    menu.image = images.add(blank(1, 1, vec![0; 4]));
    commands.spawn((Leafed, Sprite::from_image(menu.image.clone()), Transform::from_xyz(0.0, 0.0, 20.0), Visibility::Hidden));
}
fn blank(w: u32, h: u32, dots: Vec<u8>) -> Image {
    let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let usage = RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD;
    let mut image = Image::new(size, TextureDimension::D2, dots, TextureFormat::Rgba8UnormSrgb, usage);
    image.sampler = ImageSampler::nearest();
    image
}

fn choices(o: &Options) -> Choices {
    Choices {
        danish: o.danish,
        sound: o.sound,
        music: o.music,
        quality: o.quality,
        hud: o.hud,
        edge: o.edge_scroll,
        full: o.full_screen,
        calm: o.calm,
    }
}
/// Key of the level, or of the chapter that is told on it.
fn played(game: &Game) -> String {
    game.tale.as_ref().and_then(|t| t.chapter()).map_or_else(|| game.level.clone(), |c| c.key.to_owned())
}
fn stand(game: &Game) -> Slot {
    let people = (!game.all_seeing).then(|| game.mine().people);
    Slot { level: played(game), seconds: game.sim.tick / HZ, people, ..Slot::default() }
}

/// Keeps the book in step with the game, the options and the disk.
fn follow(
    mut menu: ResMut<Menu>,
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    folder: Res<Folder>,
    time: Res<Time<Real>>,
    mut saved: MessageReader<SaveGame>,
    mut notices: MessageReader<Notice>,
) {
    let menu = &mut *menu;
    if options.is_changed() {
        // Also when somebody else changed them, such as F11.
        if menu.mode.is_some() && menu.book.choices != choices(&options) {
            files::write_options(&folder, &options);
        }
        menu.book.choices = choices(&options);
        menu.stale = true;
    }
    let mut look = false;
    for SaveGame(nr) in saved.read() {
        let Slot { level, seconds, people, .. } = stand(&game);
        files::note(&folder, *nr, files::Line { level, seconds, people });
        look = true;
    }
    for Notice(key) in notices.read() {
        menu.book.note = match key.as_str() {
            "notice.saved" => Some("saved"),
            "notice.save-failed" => Some("save-failed"),
            "notice.load-failed" => Some("load-failed"),
            "notice.replay-failed" => Some("replay-failed"),
            "notice.replay-older" => Some("replay-older"),
            _ => continue,
        };
        menu.stale = true;
    }
    if menu.mode != Some(*mode) {
        menu.mode = Some(*mode);
        menu.book.page = Page::None;
        menu.book.go(match *mode {
            Mode::Title => Page::Title,
            Mode::Play => Page::None,
            Mode::Paused => Page::Pause,
            Mode::Over => Page::Result,
        });
        match *mode {
            Mode::Over => {
                let book = &mut menu.book;
                book.report = Report::of(&game.sim, game.me, game.all_seeing);
                book.report.level = played(&game);
                if let Some(chapter) = game.tale.as_ref().filter(|t| t.won()).and_then(|t| t.chapter()) {
                    book.report.ending = Some(chapter.ending);
                    if !book.told.iter().any(|t| t == chapter.key) {
                        book.told.push(chapter.key.to_owned());
                        files::write_told(&folder, &book.told);
                    }
                    book.turn_page();
                }
            }
            Mode::Paused => menu.book.stand = stand(&game),
            _ => {}
        }
        menu.sheet.lit = None;
        look |= *mode != Mode::Play;
        menu.stale = true;
    }
    if look {
        menu.book.slots = files::slots(&folder);
        menu.stale = true;
    }
    // A map is made only for the page that shows it.
    if menu.book.page == Page::New {
        let setup = menu.book.setup();
        if setup.is_some() && setup != menu.sketched {
            if let Some(setup) = &setup {
                menu.book.sketch = Sketch::of(&sg_maps::start(setup, &game.rules));
            }
            menu.sketched = setup;
            menu.stale = true;
        }
    }
    // The sea moves; behind other pages it needn't be smooth.
    let now = time.elapsed_secs();
    if menu.book.ashore() {
        let pause = match () {
            _ if menu.book.choices.calm => 1.0,
            _ if menu.book.page == Page::Title => 0.07,
            _ => 0.16,
        };
        if now - menu.drawn >= pause {
            (menu.drawn, menu.book.now) = (now, now);
            menu.stale = true;
        }
    }
}

#[derive(SystemParam)]
struct Hands<'w, 's> {
    mouse: Res<'w, Mouse>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    typed: MessageReader<'w, 's, KeyboardInput>,
}
#[derive(SystemParam)]
struct Wishes<'w> {
    start: MessageWriter<'w, StartGame>,
    chapter: MessageWriter<'w, StartChapter>,
    save: MessageWriter<'w, SaveGame>,
    load: MessageWriter<'w, LoadGame>,
    quit: MessageWriter<'w, QuitToTitle>,
    exit: MessageWriter<'w, AppExit>,
    ring: MessageWriter<'w, Ring>,
    folder: Res<'w, Folder>,
}

/// Mouse and keys while a page is open; the world gets neither.
fn push(
    mut menu: ResMut<Menu>,
    mut hands: Hands,
    mut wishes: Wishes,
    mut game: ResMut<Game>,
    mut mode: ResMut<Mode>,
    mut options: ResMut<Options>,
    mut pointer: ResMut<Pointer>,
) {
    let menu = &mut *menu;
    let page = menu.book.page;
    if page == Page::None {
        hands.typed.clear();
        menu.mouse = hands.mouse.0;
        return;
    }
    let spot = hands.mouse.0.map(|m| (m / menu.dot).as_ivec2());
    if page != Page::Aside || spot.is_some_and(|p| menu.sheet.solid(p.x, p.y)) {
        pointer.on_panel = true;
    }

    // What is lit: the mouse says it when it moves, else the keys.
    let mut lit = menu.sheet.lit;
    let hovered = spot.and_then(|p| menu.sheet.at(p.x, p.y));
    let left = hands.buttons.just_pressed(MouseButton::Left);
    let right = hands.buttons.just_pressed(MouseButton::Right);
    if menu.mouse != hands.mouse.0 || left || right {
        menu.mouse = hands.mouse.0;
        lit = hovered;
    }
    use KeyCode::*;
    let keys = &hands.keys;
    let under = lit.and_then(|i| menu.sheet.hits.get(i)?.act);
    let seeding = under == Some(Act::Seed);
    for (key, way) in [(ArrowUp, (0, -1)), (ArrowDown, (0, 1)), (ArrowLeft, (-1, 0)), (ArrowRight, (1, 0))] {
        if keys.just_pressed(key) {
            match under.and_then(|a| a.sideways(way.0 as i8)) {
                Some(act) if way.0 != 0 => carry_out(act, menu, &mut wishes, &mut game, &mut mode, &mut options),
                _ => lit = neighbour(&menu.sheet, lit, way).or(lit),
            }
        }
    }
    for key in hands.typed.read() {
        if !seeding || key.state != ButtonState::Pressed {
            continue;
        }
        if let Some(digit) = key.text.as_ref().and_then(|t| t.chars().next()).and_then(|c| c.to_digit(10)) {
            menu.book.type_digit(u64::from(digit));
        } else if key.key_code == Backspace {
            menu.book.seed /= 10;
        }
        menu.stale = true;
    }
    if lit != menu.sheet.lit {
        menu.sheet.lit = lit;
        menu.stale = true;
        if lit.and_then(|i| menu.sheet.hits.get(i)?.act).is_some_and(Act::by_keys) {
            wishes.ring.write(Ring::Hover);
        }
    }

    let hit = lit.and_then(|i| menu.sheet.hits.get(i));
    let enter = keys.any_just_pressed([Enter, NumpadEnter]) || keys.just_pressed(Space) && !seeding;
    let act = if keys.just_pressed(Escape) {
        match menu.book.back() {
            Some(_) => Some(Act::Back),
            None if page == Page::Pause => Some(Act::Resume),
            None if page == Page::Result => Some(Act::Go(Page::Aside)),
            None => None,
        }
    } else if right {
        hit.and_then(|h| h.alt)
    } else if left || enter {
        hit.and_then(|h| h.act)
    } else {
        None
    };
    if let Some(act) = act {
        carry_out(act, menu, &mut wishes, &mut game, &mut mode, &mut options);
    }
}

/// The nearest button that way; without one to start from, the first.
fn neighbour(sheet: &pages::Paper, from: Option<usize>, way: (i32, i32)) -> Option<usize> {
    let can = |act: &Option<Act>| act.is_some_and(Act::by_keys);
    let mid = |a: sg_canvas::Area| (a.x + a.w / 2, a.y + a.h / 2);
    let Some(start) = from.and_then(|i| sheet.hits.get(i)).map(|h| mid(h.area)) else {
        return sheet.hits.iter().position(|h| can(&h.act));
    };
    let cost = |a: sg_canvas::Area| {
        let (dx, dy) = (mid(a).0 - start.0, mid(a).1 - start.1);
        let ahead = dx * way.0 + dy * way.1;
        let aside = (dx * way.1).abs() + (dy * way.0).abs();
        (ahead > 3 && (way.0 == 0 || aside <= ahead * 2)).then_some(ahead + aside / 2)
    };
    sheet.hits.iter().enumerate().filter(|(_, h)| can(&h.act)).filter_map(|(i, h)| Some((cost(h.area)?, i))).min().map(|n| n.1)
}

fn carry_out(act: Act, menu: &mut Menu, wishes: &mut Wishes, game: &mut Game, mode: &mut Mode, options: &mut ResMut<Options>) {
    menu.stale = true;
    if menu.book.asks(act) {
        wishes.ring.write(Ring::Refused);
        return;
    }
    let book = &mut menu.book;
    let mut ring = Ring::Click;
    let before = (book.page, book.leaf);
    match act {
        Act::Go(page) => {
            ring = Ring::Open;
            book.go(page);
        }
        Act::Back => {
            ring = Ring::Close;
            if let Some(page) = book.back() {
                book.go(page);
            }
        }
        Act::Leaf(leaf) => book.leaf = leaf,
        Act::Continue => {
            if let Some(slot) = book.slots.first() {
                wishes.load.write(LoadGame(slot.nr));
            }
        }
        Act::Load(nr) => {
            wishes.load.write(LoadGame(nr));
        }
        Act::Save(nr) => {
            wishes.save.write(SaveGame(nr));
        }
        Act::Level(nr) => book.choose(nr),
        Act::Who(chair, by) => book.turn_who(chair, by),
        Act::People(chair, by) => book.turn_people(chair, by),
        Act::Team(chair, by) => book.turn_team(chair, by),
        Act::Skill(by) => book.turn_skill(by),
        Act::Another => book.seed = 1 + chance() % 1_000_000,
        Act::Seed => {}
        Act::Begin => match book.setup() {
            Some(setup) => {
                files::write_table(&wishes.folder, &setup);
                wishes.start.write(StartGame(setup));
            }
            None => ring = Ring::Refused,
        },
        Act::Mission(nr) => match book.mission(nr) {
            Some(setup) => {
                wishes.start.write(StartGame(setup));
            }
            None => ring = Ring::Refused,
        },
        Act::Chapter(nr) => book.chapter = nr,
        Act::Tell => match sg_story::chapters().get(book.chapter) {
            Some(chapter) => {
                wishes.chapter.write(StartChapter(chapter.key, book.seed));
            }
            None => ring = Ring::Refused,
        },
        Act::Parade => {
            wishes.start.write(StartGame(sg_maps::usual("showcase", 1)));
        }
        Act::Again => match game.tale.as_ref().and_then(|t| t.chapter()) {
            Some(chapter) => {
                wishes.chapter.write(StartChapter(chapter.key, game.sim.seed));
            }
            None => {
                wishes.start.write(StartGame(book::setup_of(&game.sim)));
            }
        },
        Act::Turn(_) | Act::Nudge(..) | Act::Set(..) | Act::Language => {
            let mut c = book.choices;
            match act {
                Act::Turn(opt) => c.turn(opt),
                Act::Nudge(opt, by) => c.nudge(opt, by),
                Act::Set(opt, to) => c.set(opt, to),
                _ => c.turn(Opt::Language),
            }
            // `follow` sees the change, takes it into the book and writes it down.
            (options.danish, options.sound, options.music, options.quality) = (c.danish, c.sound, c.music, c.quality);
            (options.hud, options.edge_scroll, options.full_screen, options.calm) = (c.hud, c.edge, c.full, c.calm);
        }
        Act::Resume => {
            ring = Ring::Close;
            *mode = Mode::Play;
        }
        Act::Surrender => {
            // The order is carried out in the next tick, so time must go on.
            game.command(Vec::new(), What::Surrender);
            game.speed = game.speed.max(100);
            *mode = Mode::Play;
        }
        Act::Leave => {
            ring = Ring::Close;
            // Nobody comes back to a finished game or to the parade.
            if book.keeps && game.sim.over.is_none() && !game.all_seeing {
                wishes.save.write(SaveGame(files::LEFT));
            }
            wishes.quit.write(QuitToTitle);
        }
        Act::Quit => {
            wishes.exit.write(AppExit::Success);
        }
    }
    if (book.page, book.leaf) != before {
        menu.sheet.lit = None;
    }
    wishes.ring.write(ring);
}

/// Whole dots of the screen for each of ours, so that letters stay sharp: 640 by 360 of them or more.
fn dot_of(size: UVec2, wanted: u8) -> u32 {
    let fits = |w: u32, h: u32| (size.x / w).min(size.y / h).max(1);
    if wanted == 0 { fits(640, 360) } else { u32::from(wanted).min(fits(480, 270)) }
}

fn draw(
    mut menu: ResMut<Menu>,
    screen: Res<Screen>,
    game: Res<Game>,
    mut images: ResMut<Assets<Image>>,
    mut paper: Query<(&mut Sprite, &mut Transform, &mut Visibility), With<Leafed>>,
) {
    let menu = &mut *menu;
    let Ok((mut sprite, mut at, mut seen)) = paper.single_mut() else { return };
    let open = menu.book.page != Page::None;
    seen.set_if_neq(if open { Visibility::Visible } else { Visibility::Hidden });
    if !open {
        return;
    }
    let dot = dot_of(screen.size, menu.book.choices.hud);
    let (w, h) = (screen.size.x.div_ceil(dot).max(1), screen.size.y.div_ceil(dot).max(1));
    let size = Vec2::new((w * dot) as f32, (h * dot) as f32);
    let resized = sprite.custom_size != Some(size) || (menu.sheet.canvas.width, menu.sheet.canvas.height) != (w as usize, h as usize);
    if !resized && !menu.stale {
        return;
    }
    menu.stale = false;
    menu.dot = dot as f32;
    pages::draw(&mut menu.sheet, &mut menu.art, &menu.book, &game.rules, w as i32, h as i32);
    let dots = menu.sheet.canvas.dots.clone();
    if resized {
        // Our corner lies on the corner of the screen; what is too much hangs over on the right and below.
        let screen = screen.size.as_vec2();
        sprite.custom_size = Some(size);
        at.translation = Vec3::new((size.x - screen.x) / 2.0, (screen.y - size.y) / 2.0, 20.0);
        let _ = images.insert(menu.image.id(), blank(w, h, dots));
    } else if let Some(mut image) = images.get_mut(&menu.image) {
        image.data = Some(dots);
    }
}
