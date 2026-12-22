//! The Rigfolk: solid machines, dear and slow to turn, that come back from the dead. Reading a row: see `row.rs`.

use crate::row::*;
use sg_contract::{Ability::*, Affliction::*, Body::*, Moves::*, ShotKind::*, *};

fn u(key: &'static str, hotkey: char, name: Words, about: Words) -> Row {
    unit(People::Rig, key, hotkey, name, about)
}
/// All are wagons: they fold up and drive, so they have a `pace` like units.
fn b(key: &'static str, hotkey: char, wide: u8, deep: u8, pace: i32, name: Words, about: Words) -> Row {
    building(People::Rig, key, hotkey, wide, deep, name, about).can(0, [Pack]).machine(0).with(|k| k.speed = speed(pace))
}

#[rustfmt::skip]
pub fn units() -> Vec<Row> {
    vec![
        u("mule", 'M', ["Mule", "Muldyr"],
            ["Carries salt, builds, never complains. Well, hardly ever.",
             "Bærer salt, bygger og brokker sig aldrig. Altså, næsten aldrig."])
            .body(Hard, 60, 0, 0).cost(50, 0, 1, 12).pace(280, 50, 8).from("yard", &[])
            .arms([w(Blow, 5, 25, 100, 40)])
            .machine(0).bulk(2).with(|k| k.worker = true),
        u("rivet", 'R', ["Rivet", "Nitte"],
            ["Her rivet gun is as large as she is, and louder. Good against everything, flyers too.",
             "Hendes nittepistol er lige så stor som hende selv og larmer mere. God mod alt, også flyvere."])
            .body(Soft, 55, 0, 0).cost(50, 0, 1, 14).pace(230, 48, 9).from("crewhall", &[])
            .arms([w(Nail, 6, 400, 70, 18).air().fly(2400)])
            .with(|k| k.crew = true),
        u("torcher", 'T', ["Torcher", "Svejser"],
            ["Mends machines, melts everybody else. Burns whole groups of soft folk, but must stand very near.",
             "Lapper maskiner og smelter alle andre. Brænder hele flokke af blødt folk, men skal helt tæt på."])
            .body(Soft, 75, 0, 1).cost(50, 20, 1, 16).pace(245, 48, 8).from("crewhall", &[])
            .arms([w(Flame, 9, 170, 90, 30).plus(Soft, 7).splash(70).gives(Burning, 20)])
            .with(|k| k.crew = true),
        u("lookout", 'L', ["Lookout", "Udkig"],
            ["Shoots harpoons through shells and steel from very far. Stand still for three seconds and nobody sees her.",
             "Skyder harpuner gennem skaller og stål på meget lang afstand. Står hun stille i tre sekunder, ser ingen hende."])
            .body(Soft, 60, 0, 0).cost(75, 30, 2, 22).pace(225, 48, 11).from("crewhall", &["foundry"])
            .arms([w(Harpoon, 30, 800, 220, 54).plus(Hard, 24).air().fly(3000)])
            .with(|k| (k.crew, k.hides) = (true, true)),
        u("skipjack", 'S', ["Skipjack", "Smutter"],
            ["Three wheels, two nail guns, no brakes. Hunts workers and soft folk; run from anything with a shovel.",
             "Tre hjul, to sømpistoler, ingen bremser. Jager arbejdere og blødt folk; stik af fra alt med skovl."])
            .body(Hard, 85, 0, 0).cost(75, 0, 2, 18).pace(480, 80, 10).from("garage", &[])
            .arms([w(Nail, 7, 350, 90, 12).plus(Soft, 6).fly(2400)])
            .machine(1).bulk(4),
        u("dozer", 'D', ["Dozer", "Skubber"],
            ["Goes first. Its shovel shrugs off small shots, and what it pushes stays pushed. Best against other machines and shells.",
             "Kører forrest. Skovlen ryster små skud af sig, og det den skubber til, bliver skubbet. Bedst mod maskiner og skaller."])
            .body(Hard, 260, 0, 3).cost(150, 25, 3, 28).pace(225, 100, 8).from("garage", &[])
            .arms([w(Blow, 20, 40, 140, 52).plus(Hard, 12).splash(60)])
            .machine(1).too_big(),
        u("hoist", 'H', ["Hoist", "Krogen"],
            ["Throws a hook and reels in whoever hides in the back row. Tows wrecks home, mends as it goes.",
             "Kaster en krog og haler den ind, der gemmer sig bagest. Slæber vrag hjem og lapper undervejs."])
            .body(Hard, 200, 0, 1).cost(100, 60, 2, 24).pace(265, 100, 9).from("garage", &["foundry"])
            .arms([w(Blow, 18, 80, 160, 52).splash(60)])
            .can(100, [Hook]).machine(1).too_big(),
        u("piledriver", 'P', ["Piledriver", "Rambuk"],
            ["Puts its legs down and throws iron piles across the bay. Helpless while it drives, and close up.",
             "Sætter benene i jorden og kaster jernpæle tværs over bugten. Hjælpeløs under kørsel og på nært hold."])
            .body(Hard, 150, 0, 1).cost(150, 100, 3, 40).pace(215, 100, 9).from("slip", &[])
            .arms([w(Pile, 44, 1200, 300, 64).plus(Building, 46).splash(120).least(300).fly(1100).when(When::OnlySet)])
            .can(0, [Set]).machine(1).too_big(),
        u("boxcar", 'B', ["Boxcar", "Kassevogn"],
            ["Eight friends, eight hatches, one very worn gearbox. Those inside shoot out.",
             "Otte venner, otte luger og en meget slidt gearkasse. De indenfor skyder ud."])
            .body(Hard, 210, 0, 2).cost(100, 25, 2, 24).pace(330, 100, 9).from("garage", &[])
            .holds(8, true).machine(1).too_big(),
        u("kettle", 'T', ["Kettle", "Kedel"],
            ["Walks up cliffs and fills the sky with hot scrap. On the ground it can only kick, and it kicks like a teapot.",
             "Går op ad klipper og fylder himlen med varmt skrot. På jorden kan den kun sparke, og den sparker som en tepotte."])
            .body(Hard, 230, 0, 2).cost(125, 50, 3, 28).pace(230, 92, 10).from("slip", &[])
            .arms([w(Flak, 17, 650, 110, 26).splash(90).only_air().fly(2200), w(Blow, 11, 30, 160, 26)])
            .moves(Climbs).machine(1).too_big(),
        u("gull", 'G', ["Gull", "Måge"],
            ["Pipes, canvas and one brave pilot. Quick, sees far, and chases other flyers home.",
             "Rør, sejldug og en modig pilot. Hurtig, ser langt og jager andre flyvere hjem."])
            .body(Hard, 105, 0, 0).cost(90, 40, 2, 22).pace(450, 80, 11).from("airmast", &[])
            .arms([w(Nail, 8, 350, 80, 18).plus(Soft, 4).air().fly(2600)])
            .moves(Flies).machine(1),
        u("dredger", 'D', ["Dredger", "Mudderpram"],
            ["A barge that forgot it cannot fly. Drops scrap on buildings and on crowds; no defence against flyers.",
             "En pram, der har glemt, at den ikke kan flyve. Smider skrot på huse og flokke; forsvarsløs mod flyvere."])
            .body(Hard, 280, 0, 2).cost(200, 125, 4, 38).pace(200, 140, 9).from("airmast", &["foundry"])
            .arms([w(Bomb, 30, 30, 170, 40).plus(Building, 26).splash(110).fly(900)])
            .moves(Flies).machine(2),
        u("bosun", 'B', ["Bosun", "Bådsmand"],
            ["Shouts until everybody works twice as fast, and lights up what would rather stay hidden.",
             "Råber, til alle arbejder dobbelt så hurtigt, og lyser op på dem, der helst ville være gemt."])
            .body(Soft, 110, 0, 1).cost(100, 75, 2, 28).pace(240, 48, 10).from("crewhall", &["signal"])
            .arms([w(Blow, 8, 250, 150, 40).gives(Slowed, 10)])
            .can(150, [Ability::Overtime, Ability::Flare]).with(|k| k.crew = true),
        u("landship", 'B', ["Old Bertha", "Gamle Bertha"],
            ["A house with three turrets and the washing still out. When she falls, four of the family climb out, cross.",
             "Et hus med tre tårne og vasketøjet hængt ud. Når hun falder, kravler fire af familien ud, og de er sure."])
            .body(Huge, 760, 0, 4).cost(450, 325, 8, 110).pace(160, 210, 10).from("slip", &["foundry", "signal"])
            .arms([
                // The attic, then the kitchen and the pantry.
                w(Pile, 50, 800, 280, 32).plus(Huge, 40).splash(90).fly(1500),
                w(Nail, 9, 500, 60, 10).fly(2400),
                w(Nail, 9, 500, 60, 10).fly(2400),
            ])
            .machine(4).too_big(),
    ]
}

#[rustfmt::skip]
pub fn buildings() -> Vec<Row> {
    vec![
        b("yard", 'Y', 4, 4, 90, ["Yard", "Skrotplads"],
            ["Home, if home has tracks. Makes Mules and weighs the salt they bring.",
             "Hjem, hvis et hjem kan have larvefødder. Laver Muldyr og vejer saltet."])
            .walls(1500, 0, 2).cost(400, 0, 0, 70).from("mule", &[]).with(|k| (k.main, k.gives_room) = (true, 12)),
        b("bunkhouse", 'K', 2, 2, 150, ["Bunkhouse", "Sovevogn"],
            ["Ten bunks, two storeys, one snorer. Somebody has to sleep before somebody can fight.",
             "Ti køjer, to etager, en der snorker. Nogen skal sove, før nogen kan slås."])
            .walls(400, 0, 1).cost(100, 0, 0, 20).from("mule", &[]).with(|k| k.gives_room = 10),
        b("crewhall", 'C', 3, 3, 130, ["Crew Hall", "Messen"],
            ["Hot soup and dry boots. Rivets, Torchers, Lookouts and, with a Signal Wagon, the Bosun.",
             "Varm suppe og tørre støvler. Nitter, Svejsere, Udkig og, med en Signalvogn, Bådsmanden."])
            .walls(900, 0, 1).cost(150, 0, 0, 32).from("mule", &[]),
        b("garage", 'G', 3, 3, 130, ["Garage", "Garage"],
            ["Smells of rubber and pride. Skipjacks, Dozers, Boxcars and Hoists.",
             "Lugter af gummi og stolthed. Smuttere, Skubbere, Kassevogne og Kroge."])
            .walls(1000, 0, 1).cost(175, 50, 0, 48).from("mule", &["crewhall"]),
        b("gluepump", 'W', 2, 2, 140, ["Glow Pump", "Glødepumpe"],
            ["Sits on a vent and nods. It agrees with everything and brings up Glow.",
             "Sidder på en kilde og nikker. Den er enig i alt og henter Glød op."])
            .walls(450, 0, 1).cost(75, 0, 0, 20).from("mule", &[]).with(|k| k.on_vent = true),
        b("nailpost", 'N', 1, 1, 180, ["Nailpost", "Sømtårn"],
            ["A tower that knows only one trick. Two nails at a time, at ground and sky.",
             "Et tårn, der kun kan ét kunststykke. To søm ad gangen, mod jord og himmel."])
            .walls(300, 0, 1).cost(100, 0, 0, 20).from("mule", &["crewhall"])
            .arms([w(Nail, 12, 650, 75, 13).air().fly(2600)]),
        b("foundry", 'F', 3, 3, 120, ["Foundry", "Støberi"],
            ["Makes yesterday's wreck into tomorrow's armour. All upgrades of the Rigfolk.",
             "Gør vraget fra i går til pansret i morgen. Alle Rigfolkets forbedringer."])
            .walls(850, 0, 1).cost(150, 25, 0, 40).from("mule", &["crewhall"]),
        b("slip", 'L', 3, 4, 110, ["Slipway", "Bedding"],
            ["For everything too big for the Garage: Piledrivers, Kettles and, one day, Old Bertha.",
             "Til alt, der er for stort til Garagen: Rambukke, Kedler og en dag Gamle Bertha."])
            .walls(1100, 0, 1).cost(200, 125, 0, 62).from("mule", &["garage"]),
        b("airmast", 'R', 3, 3, 120, ["Air Mast", "Luftmast"],
            ["Tie your ship up well. Gulls and, with a Foundry, Dredgers.",
             "Bind skibet ordentligt fast. Måger og, med et Støberi, Mudderpramme."])
            .walls(850, 0, 1).cost(175, 100, 0, 60).from("mule", &["garage"]),
        b("signal", 'I', 2, 2, 160, ["Signal Wagon", "Signalvogn"],
            ["Sees far and sees through every hiding place. The Bosun won't come without one.",
             "Ser langt og gennemskuer ethvert skjulested. Bådsmanden kommer ikke uden."])
            .walls(450, 0, 1).cost(125, 50, 0, 32).from("mule", &["crewhall"]).with(|k| (k.sees_hidden, k.sight) = (true, 13)),
    ]
}
