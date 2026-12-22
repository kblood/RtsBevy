//! The Brine: cheap, many, quick on wet ground, and tougher the longer they live. Reading a row: see `row.rs`.
//! Every building also uses up the Siphon that carries it, so prices are about 50 salt below those of the others.

use crate::row::*;
use sg_contract::{Ability::*, Affliction::*, Body::*, Moves::*, ShotKind::*, *};

fn u(key: &'static str, hotkey: char, name: Words, about: Words) -> Row {
    unit(People::Brine, key, hotkey, name, about)
}
fn b(key: &'static str, hotkey: char, wide: u8, name: Words, about: Words) -> Row {
    building(People::Brine, key, hotkey, wide, wide, name, about).with(|k| k.needs_wet = true)
}

#[rustfmt::skip]
pub fn units() -> Vec<Row> {
    vec![
        u("siphon", 'S', ["Siphon", "Sugesnegl"],
            ["Sits down beside salt and becomes a Reef, or grows into a building. A snail with plans.",
             "Sætter sig ved saltet og bliver til et Rev, eller vokser til en bygning. En snegl med planer."])
            .body(Soft, 45, 0, 0).cost(50, 0, 1, 12).pace(260, 45, 8).from("wellspring", &[])
            .arms([w(Bubble, 4, 200, 100, 43).fly(1200)])
            .with(|k| k.worker = true),
        u("nipper", 'N', ["Nipper", "Niver"],
            ["Two in every egg, each with one enormous claw and no patience. Good against whoever shoots slowly.",
             "To i hvert æg, hver med en kæmpe klo og ingen tålmodighed. Gode mod alle, der skyder langsomt."])
            .body(Soft, 32, 0, 0).cost(50, 0, 1, 10).pace(350, 42, 8).from("broodpool", &[])
            .arms([w(Blow, 6, 20, 95, 33)])
            .moves(Swims).with(|k| k.brood = 2),
        u("snapper", 'S', ["Snapper", "Pistolreje"],
            ["Snaps its claw so hard that the air breaks. Cracks shells, glass and engine hoods, and shoots at flyers.",
             "Smækker med kloen, så luften går i stykker. Knækker skaller, glas og kølerhjelme og skyder på flyvere."])
            .body(Soft, 88, 0, 0).cost(75, 0, 2, 18).pace(255, 55, 9).from("broodpool", &[])
            .arms([w(Bubble, 10, 450, 110, 36).plus(Hard, 7).air().fly(1300)]),
        u("urchin", 'U', ["Urchin", "Søpindsvin"],
            ["Rolls up to you, looks at you with both eyes, and bursts. It means it kindly. Aim it at crowds.",
             "Triller hen til dig, ser på dig med begge øjne og springer. Det er kærligt ment. Send det mod flokke."])
            .body(Soft, 60, 0, 1).cost(50, 15, 1, 14).pace(360, 48, 8).from("broodpool", &[])
            .arms([w(Spines, 42, 25, 120, 47).plus(Soft, 24).splash(130)]),
        u("volt", 'V', ["Volteel", "Strømål"],
            ["Its lightning likes company and jumps on to the next two, further on wet ground.",
             "Dens lyn kan lide selskab og springer videre til de næste to, længere på våd jord."])
            .body(Soft, 115, 0, 0).cost(100, 25, 2, 22).pace(325, 55, 9).from("grotto", &[])
            .arms([w(Lightning, 13, 420, 120, 51).air().jumps(2)])
            .moves(Swims).bulk(2),
        u("courser", 'C', ["Courser", "Søganger"],
            ["Bounds over the front row and kicks the archers in the back row. Quite rude, very quick.",
             "Springer over forreste række og sparker skytterne bagest. Temmelig uhøflig og meget hurtig."])
            .body(Hard, 150, 0, 1).cost(100, 15, 2, 22).pace(420, 80, 9).from("grotto", &[])
            .arms([w(Blow, 14, 35, 110, 43).plus(Soft, 9)])
            .moves(Swims).bulk(2),
        u("bulwark", 'B', ["Bulwark", "Bolværk"],
            ["Lives in an old lifeboat. Pulls everything in and shuts the door: then it takes a third of the damage.",
             "Bor i en gammel redningsbåd. Trækker alt ind og lukker døren: så tager det kun en tredjedel af skaden."])
            .body(Hard, 310, 0, 2).cost(125, 15, 3, 28).pace(200, 100, 8).from("grotto", &[])
            .arms([
                w(Blow, 16, 50, 140, 50).splash(60).when(When::NotSet),
                w(Blow, 10, 35, 160, 38).when(When::OnlySet),
            ])
            .can(0, [Set]).bulk(4),
        u("angler", 'N', ["Angler", "Havtaske"],
            ["Digs itself in until only a pretty little light is left. Do not touch the light. Its bite fells giants.",
             "Graver sig ned, til kun et kønt lille lys er tilbage. Rør ikke lyset. Dens bid fælder kæmper."])
            .body(Soft, 140, 0, 1).cost(75, 35, 2, 24).pace(260, 80, 8).from("grotto", &["moonaltar"])
            .arms([
                // `brine` takes the first row for the bite out of the ground and makes it three times as large.
                w(Blow, 40, 100, 180, 60).plus(Huge, 30).when(When::OnlySet),
                w(Blow, 15, 30, 110, 45).when(When::NotSet),
            ])
            .can(0, [Set]).bulk(2).with(|k| k.hides = true),
        u("inkweaver", 'I', ["Inkweaver", "Blækvæver"],
            ["Eight arms, three hearts, one bottomless ink pot. Blinds a whole army or hugs one of them. Climbs cliffs.",
             "Otte arme, tre hjerter og et bundløst blækhus. Blænder en hel hær eller krammer en enkelt. Klatrer på klipper."])
            .body(Soft, 150, 0, 1).cost(100, 65, 3, 30).pace(235, 80, 10).from("abyss", &["moonaltar"])
            .arms([w(Blow, 15, 140, 110, 48)])
            .can(150, [Ink, Grab]).moves(Climbs).bulk(3),
        u("nautilus", 'N', ["Nautilus", "Nautil"],
            ["Slings bursting pearls over walls. Outreaches every tower and needs somebody to stand in front.",
             "Slynger perler, der springer, hen over mure. Når længere end ethvert tårn, men skal have nogen foran sig."])
            .body(Hard, 145, 0, 1).cost(150, 55, 3, 32).pace(180, 100, 9).from("abyss", &[])
            .arms([w(Pearl, 30, 1000, 300, 52).plus(Building, 38).splash(110).least(200).fly(850)])
            .moves(Swims).bulk(4),
        u("puffer", 'P', ["Puffer", "Kuglefisk"],
            ["Takes a deep breath and leaves a cloud you will remember. Poison stays, armour or not.",
             "Tager en dyb indånding og efterlader en sky, du vil huske. Gift bliver hængende, panser eller ej."])
            .body(Soft, 115, 0, 0).cost(75, 25, 2, 22).pace(290, 80, 9).from("driftnest", &[])
            .arms([w(Poison, 8, 300, 120, 44).fly(1100).gives(Poisoned, 30)])
            .can(100, [Puff]).moves(Flies),
        u("manta", 'M', ["Manta", "Manta"],
            ["Glides in, turns once on the spot, is gone. The tail does the talking, on the ground and in the air.",
             "Glider ind, drejer én gang på stedet, er væk. Halen fører ordet, på jorden og i luften."])
            .body(Soft, 130, 0, 0).cost(125, 30, 3, 26).pace(450, 120, 10).from("driftnest", &[])
            .arms([w(Sting, 16, 150, 110, 50).plus(Soft, 7).air().splash(80)])
            .moves(Flies),
        u("lantern", 'L', ["Lantern", "Lygtegople"],
            ["Whoever stands in her light feels better and hides worse. Carries four in her arms, gently.",
             "Den, der står i hendes lys, får det bedre og gemmer sig dårligere. Bærer fire i sine arme, blidt."])
            .body(Soft, 155, 0, 0).cost(100, 35, 2, 26).pace(300, 92, 11).from("driftnest", &[])
            .moves(Flies).holds(4, false).with(|k| k.sees_hidden = true),
        u("leviathan", 'L', ["Leviathan", "Leviatan"],
            ["The sea came along with it. Lets everything fall, and swallows one enemy whole. It is not in a hurry.",
             "Den tog havet med. Lader alt falde og sluger én fjende hel. Den har ikke travlt."])
            .body(Huge, 820, 0, 3).cost(400, 240, 8, 110).pace(180, 225, 9).from("abyss", &["moonaltar", "driftnest"])
            .arms([w(Blow, 46, 90, 190, 69).splash(180)])
            .can(150, [Swallow]).moves(Swims).too_big().with(|k| k.wets = 4),
    ]
}

#[rustfmt::skip]
pub fn buildings() -> Vec<Row> {
    vec![
        b("wellspring", 'W', 4, ["Wellspring", "Kildevæld"],
            ["A giant clam round a spring that never dries. Siphons come out of it, and wet ground.",
             "En kæmpemusling om en kilde, der aldrig tørrer ud. Herfra kommer Sugesnegle og våd jord."])
            .walls(1400, 0, 1).cost(350, 0, 0, 70).from("siphon", &[])
            .with(|k| (k.main, k.gives_room, k.wets, k.needs_wet) = (true, 12, 7, false)),
        b("kelpbed", 'K', 2, ["Kelp Bed", "Tangskov"],
            ["Dinner for ten. It sways, it rustles, it tastes of green.",
             "Aftensmad til ti. Den svajer, den rasler, den smager af grønt."])
            .walls(350, 0, 0).cost(75, 0, 0, 18).from("siphon", &[]).with(|k| k.gives_room = 10),
        // A Siphon turns into it at salt; nobody orders it from a list of buildings.
        b("reef", 'R', 1, ["Reef", "Rev"],
            ["Was a Siphon, is a home for salt now. Pays all by itself as long as the crystal lasts.",
             "Var en Sugesnegl, er nu et hjem for salt. Betaler helt af sig selv, så længe krystallen varer."])
            .walls(180, 0, 0).cost(0, 0, 0, 8).with(|k| (k.needs_wet, k.sight) = (false, 6)),
        b("broodpool", 'O', 3, ["Brood Pool", "Yngledam"],
            ["Warm water, soft light, no running. Nippers, Snappers, Urchins; all hatch when the tide is in.",
             "Varmt vand, dæmpet lys og ingen løben ved bassinet. Nivere, Pistolrejer, Søpindsvin; alle klækkes ved højvande."])
            .walls(750, 0, 0).cost(100, 0, 0, 26).from("siphon", &[]),
        b("grotto", 'G', 3, ["Grotto", "Grotte"],
            ["Whatever grew too big for the pool: Volteels, Coursers, Bulwarks, Anglers.",
             "Alt det, der blev for stort til dammen: Strømål, Søgangere, Bolværker, Havtasker."])
            .walls(900, 0, 1).cost(125, 30, 0, 46).from("siphon", &["broodpool"]),
        b("abyss", 'Y', 3, ["Abyss", "Afgrund"],
            ["Drop a stone and never hear it land. Nautilus, Inkweaver and the big one.",
             "Smid en sten i, og hør den aldrig lande. Nautil, Blækvæver og den helt store."])
            .walls(900, 0, 1).cost(150, 75, 0, 60).from("siphon", &["grotto"]),
        b("driftnest", 'D', 3, ["Drift Nest", "Boblerede"],
            ["Bubbles on stalks, each with somebody dreaming of flying. Puffers, Mantas, Lanterns.",
             "Bobler på stilke, hver med en, der drømmer om at flyve. Kuglefisk, Mantaer, Lygtegopler."])
            .walls(700, 0, 0).cost(125, 60, 0, 56).from("siphon", &["grotto"]),
        b("ventbloom", 'V', 2, ["Vent Bloom", "Kildeblomst"],
            ["Tube worms with excellent taste in Glow. Sits on a vent.",
             "Rørorme med udsøgt smag for Glød. Sidder på en kilde."])
            .walls(400, 0, 0).cost(50, 0, 0, 18).from("siphon", &[]).with(|k| (k.on_vent, k.needs_wet) = (true, false)),
        b("tidespire", 'T', 1, ["Tidespire", "Tidespir"],
            ["Carries the sea a little further inland. Neighbours complain; build another one.",
             "Bærer havet lidt længere ind i landet. Naboerne klager; byg en til."])
            .walls(240, 0, 0).cost(40, 0, 0, 16).from("siphon", &[]).with(|k| k.wets = 5),
        b("stinger", 'I', 1, ["Stinger", "Brænderen"],
            ["An anemone with long arms and a long memory. Ground, air and hidden ones; the poison goes on.",
             "En søanemone med lange arme og lang hukommelse. Jord, luft og skjulte; giften virker videre."])
            .walls(270, 0, 1).cost(60, 0, 0, 20).from("siphon", &["broodpool"])
            .arms([w(Sting, 15, 600, 110, 44).air().gives(Poisoned, 30)]).with(|k| k.sees_hidden = true),
        b("moonaltar", 'L', 3, ["Moon Altar", "Månealter"],
            ["Ask the moon nicely and the sea comes early. All upgrades of the Brine.",
             "Spørg månen pænt, og havet kommer før tid. Alle Havfolkets forbedringer."])
            .walls(700, 0, 0).cost(100, 30, 0, 40).from("siphon", &["broodpool"]).can(200, [CallTide]),
    ]
}
