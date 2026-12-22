//! Draws icons and boards into picture files for looking at: `SG_LOOK=<folder> cargo test -p sg-canvas`.

use sg_canvas::*;

fn keep(name: &str, c: &Canvas) {
    let Some(dir) = std::env::var_os("SG_LOOK") else { return };
    let mut out = format!("P6\n{} {}\n255\n", c.width, c.height).into_bytes();
    for d in c.dots.chunks_exact(4) {
        let a = u32::from(d[3]);
        out.extend([0, 1, 2].map(|k| ((u32::from(d[k]) * a + [128, 112, 92][k] * (255 - a)) / 255) as u8));
    }
    std::fs::write(std::path::Path::new(&dir).join(format!("{name}.ppm")), out).unwrap();
}

const ICONS: &str = "kind.mule kind.rivet kind.torcher kind.lookout kind.skipjack kind.dozer kind.hoist kind.piledriver kind.boxcar kind.kettle \
 kind.gull kind.dredger kind.bosun kind.landship \
 kind.siphon kind.nipper kind.snapper kind.urchin kind.volt kind.courser kind.bulwark kind.angler kind.inkweaver kind.nautilus kind.puffer \
 kind.manta kind.lantern kind.leviathan \
 kind.gleaner kind.flint kind.glint kind.gloss kind.pyre kind.sunlance kind.bastion kind.flare kind.viridian kind.amaranth kind.aurora \
 kind.facet kind.kaleido kind.rosewindow \
 kind.yard kind.bunkhouse kind.crewhall kind.garage kind.gluepump kind.nailpost kind.foundry kind.slip kind.airmast kind.signal \
 kind.wellspring kind.kelpbed kind.reef kind.broodpool \
 kind.grotto kind.abyss kind.driftnest kind.ventbloom kind.tidespire kind.stinger kind.moonaltar \
 kind.greatlens kind.heliostat kind.kiln kind.mirror kind.still kind.oculus kind.crucible \
 kind.atelier kind.basilica \
 order.move order.stop order.hold order.patrol order.attack order.gather order.mend order.unload order.build order.back order.rally \
 order.teardown order.cancel order.unfold \
 can.Set can.Hook can.Overtime can.Flare can.Pack can.Ink can.Grab can.Puff can.Swallow can.CallTide can.Blink can.MirrorStep can.Images \
 can.Sweep ail.Slowed ail.Held ail.Stunned ail.Burning ail.Poisoned ail.Blinded ail.Domed ail.Revealed ail.Mending \
 shot.Blow shot.Nail shot.Harpoon shot.Flame shot.Pile shot.Flak shot.Bomb shot.Bubble shot.Spines shot.Lightning shot.Pearl shot.Sting \
 shot.Ray shot.Beam shot.Shard \
 ui.salt ui.glow ui.room.Rig ui.room.Brine ui.room.Vit ui.idle ui.tide ui.egg ui.Kiln ui.Ward ui.Edge ui.armour ui.kills ui.speed ui.sight \
 ui.wreck ui.alarm ui.done ui.crown ui.pause \
 up.longer_nails up.spare_plates up.heavier_scrap up.double_canvas up.long_cables up.greased_hinges up.taller_tower up.sharp_claws \
 up.thick_shells up.long_barbs up.slick_skin up.deep_tide up.deep_springs up.quick_claws up.keen_edges up.tempered_glass up.hot_panes \
 up.double_glazing up.thick_lead up.quick_shutters up.wide_rings";

#[test]
fn every_icon_is_drawn_and_no_two_are_alike() {
    let unknown = icon("no.such");
    let mut c = Canvas::new(14 * 24 + 4, 12 * 24 + 4);
    let all = c.whole();
    c.rect(all, [62, 70, 88, 255]);
    let mut seen: Vec<std::sync::Arc<Picture>> = Vec::new();
    for (i, name) in ICONS.split_whitespace().enumerate() {
        let m = icon(name);
        assert_ne!(m, unknown, "{name}");
        assert!(!seen.contains(&m), "{name} is there twice");
        seen.push(m);
        skin::put(&mut c, 4 + (i % 14) as i32 * 24, 4 + (i / 14) as i32 * 24, name);
    }
    keep("icons", &c);
}

type S = Sheet<u8>;
fn tip() -> Tip {
    Tip::default()
}
fn button(icon: &str, key: &str) -> Choice<u8> {
    Choice { icon: icon.into(), key: key.into(), act: Some(1), ..Choice::default() }
}
fn lay(screen: &mut Canvas, s: &S, x: i32, y: i32) -> Area {
    let a = Area::new(x, y, s.canvas.width as i32, s.canvas.height as i32);
    assert!(a.inside(&screen.whole()), "{a:?}");
    screen.picture(x, y, &Picture { wide: s.canvas.width, high: s.canvas.height, dots: s.canvas.dots.clone() });
    a
}

/// All boards on a screen of 640 by 360 dots (1280 by 720 at two dots each), in the look of each people, with long Danish words.
#[test]
fn the_boards_fit_a_small_screen() {
    for (nr, look) in Skin::ALL.into_iter().enumerate() {
        let mut s = S { skin: look, ..S::default() };
        let mut screen = Canvas::new(640, 360);
        let mut places = Vec::new();
        let (units, room) = [
            (["mule", "rivet", "dozer", "kettle", "landship"], "ui.room.Rig"),
            (["siphon", "nipper", "bulwark", "nautilus", "leviathan"], "ui.room.Brine"),
            (["gleaner", "flint", "gloss", "bastion", "aurora"], "ui.room.Vit"),
        ][nr];
        let kind = |i: usize| format!("kind.{}", units[i % 5]);

        let mut map = Picture::new(96, 96);
        map.dots.chunks_exact_mut(4).enumerate().for_each(|(i, d)| d.copy_from_slice(&[150 + (i % 96) as u8 / 2, 140, 110, 255]));
        Plot {
            picture: map,
            act: Some(1),
            alt: Some(2),
            tip: tip(),
            clock: "12:07".into(),
            clock_tip: tip(),
            buttons: vec![Choice { label: "3".into(), ..button("ui.idle", "") }],
        }
        .draw(&mut s);
        let left = lay(&mut screen, &s, 2, 358 - s.canvas.height as i32);
        places.push(left);

        let mut card: Vec<Option<Choice<u8>>> = ["move", "stop", "hold", "patrol", "attack"]
            .iter()
            .zip(["M", "S", "H", "P", "A"])
            .map(|(o, k)| Some(button(&format!("order.{o}"), k)))
            .collect();
        card.extend((0..5).map(|i| {
            Some(Choice {
                label: (50 * i).to_string(),
                off: i == 3,
                on: i == 1,
                rest: if i == 4 { 600 } else { 0 },
                ..button(&kind(i), "Q")
            })
        }));
        card.extend([None, Some(button("can.Set", "D")), Some(button("up.keen_edges", "D")), None, Some(button("order.teardown", "X"))]);
        Card { places: card }.draw(&mut s);
        let right = lay(&mut screen, &s, 638 - s.canvas.width as i32, 358 - s.canvas.height as i32);
        places.push(right);

        let wide = right.x - left.x - left.w - 4;
        let bar = |share, text: &str, ink| Bar { share, text: text.into(), ink, tip: tip() };
        let fact = |icon: &str, text: &str, level| Fact { icon: icon.into(), text: text.into(), level, tip: tip() };
        let mut one = One {
            icon: kind(3),
            team: [60, 130, 255, 255],
            name: "Gammel Bertha den Uforfærdede".into(),
            below: "Voksen. Angriber på vej derhen".into(),
            bars: vec![bar(740, "214/290", skin::health_ink(740)), bar(400, "40/100", skin::SHIELD), bar(620, "93/150", skin::ENERGY)],
            facts: vec![
                fact("shot.Nail", "12 (+4 hårdt)", 2),
                fact("shot.Flak", "8 pr. 1,2 s", 1),
                fact("ui.armour", "3", 1),
                fact("ui.kills", "14 nedlagt", 0),
                fact("ui.sight", "9 felter", 0),
                fact("ui.speed", "2,3 felter/s", 0),
            ],
            signs: vec![("ail.Burning".into(), tip()), ("ail.Slowed".into(), tip())],
            making: None,
            act: Some(1),
            tip: tip(),
            wide,
        };
        one.draw(&mut s);
        places.push(lay(&mut screen, &s, left.x + left.w + 2, 358 - s.canvas.height as i32));

        let gauge =
            |icon: &str, text: &str, below: &str, ink| Gauge { icon: icon.into(), text: text.into(), below: below.into(), ink, tip: tip() };
        Goods {
            gauges: vec![
                gauge("ui.salt", "12500", "+1240", skin::SALT),
                gauge("ui.glow", "480", "+312", skin::GLOW),
                gauge(room, "122/160", "Køjer", look.tones().text),
            ],
        }
        .draw(&mut s);
        places.push(lay(&mut screen, &s, 638 - s.canvas.width as i32, 2));
        let mut clock =
            TideClock { high: false, level: 0, share: 300, seconds: 31, word: "Lavvande".into(), alarm: false, beat: false, tip: tip() };
        clock.draw(&mut s);
        places.push(lay(&mut screen, &s, (640 - s.canvas.width as i32) / 2, 2));
        clock = TideClock { level: 0, share: 930, seconds: 3, alarm: true, beat: true, ..clock };
        clock.draw(&mut s);
        lay(&mut screen, &s, 245, 60);
        clock = TideClock { level: 1000, share: 200, seconds: 16, alarm: false, high: true, word: "Højvande".into(), ..clock };
        clock.draw(&mut s);
        lay(&mut screen, &s, 245, 100);

        let news = |icon: &str, text: &str, urgent| Report {
            icon: icon.into(),
            text: text.into(),
            urgent,
            beat: false,
            act: Some(1),
            alt: None,
            tip: tip(),
        };
        NewsList {
            rows: vec![
                news("ui.alarm", "Vi bliver angrebet!", true),
                news(&kind(4), "Færdig: Gammel Bertha", false),
                news("up.long_cables", "Lært: Længere kabler, og endnu en linje", false),
            ],
        }
        .draw(&mut s);
        places.push(lay(&mut screen, &s, 2, 2));
        let word = |icon: &str, label: &str, on| Choice { label: label.into(), on, ..button(icon, "") };
        Switch { choices: vec![word("ui.Kiln", "Ovnen", true), word("ui.Ward", "Værnet", false), word("ui.Edge", "Æggen", false)] }
            .draw(&mut s);
        places.push(lay(&mut screen, &s, 638 - s.canvas.width as i32, right.y - 24));
        Said { text: "Der mangler salt.".into(), bad: true }.draw(&mut s);
        lay(&mut screen, &s, 280, right.y - 18);
        Bubble(Tip {
            title: "Bolværk (B)".into(),
            body: "Bor i en gammel redningsbåd. Trækker alt ind og lukker døren: så tager det kun en tredjedel af skaden.".into(),
            foot: "125 salt, 25 glød, 3 føde, 28 s".into(),
            warn: "Kræver: Grotte".into(),
        })
        .draw(&mut s);
        lay(&mut screen, &s, 410, 60);
        for (i, a) in places.iter().enumerate() {
            for b in &places[..i] {
                assert!(!a.meets(b), "{a:?} lies on {b:?}");
            }
        }
        one.making = Some(Making {
            places: vec![button(&kind(0), ""), button(&kind(1), ""), button("up.keen_edges", "")],
            room: 5,
            share: Some(430),
            text: "Laver: Bolværk, 12 s".into(),
        });
        one.draw(&mut s);
        lay(&mut screen, &s, left.x + left.w + 2, 180);
        let few =
            (0..5).map(|i| Face { icon: kind(i), health: 900, count: 1, lead: i == 0, act: Some(1), alt: None, tip: tip() }).collect();
        Crowd { faces: few, wide }.draw(&mut s);
        lay(&mut screen, &s, left.x + left.w + 2, 138);
        let face = |i: usize| Face {
            icon: kind(i),
            health: 1000 - (i as i32 * 137) % 960,
            count: if i == 3 { 12 } else { 1 },
            lead: i.is_multiple_of(5),
            act: Some(1),
            alt: None,
            tip: tip(),
        };
        keep(&format!("screen{nr}"), &screen);
        Crowd { faces: (0..40).map(face).collect(), wide }.draw(&mut s);
        keep(&format!("crowd{nr}"), &s.canvas);
        assert!(Crowd::<u8>::room(wide) >= 48);
    }
}
