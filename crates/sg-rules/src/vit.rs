//! The Vitrine: three cheap shards, everything else is fused of them and falls apart into them. Reading a row: see `row.rs`.
//! What is fused costs no more than its shards, so its value is theirs.

use crate::row::*;
use sg_contract::{Ability::*, Affliction::*, Body::*, Moves::*, ShotKind::*, *};

fn u(key: &'static str, hotkey: char, name: Words, about: Words) -> Row {
    unit(People::Vit, key, hotkey, name, about).can(0, [MirrorStep])
}
/// Flyers are no good at doors, nor at mirrors.
fn flyer(key: &'static str, hotkey: char, name: Words, about: Words) -> Row {
    unit(People::Vit, key, hotkey, name, about).moves(Flies)
}
fn b(key: &'static str, hotkey: char, wide: u8, name: Words, about: Words) -> Row {
    building(People::Vit, key, hotkey, wide, wide, name, about)
}

#[rustfmt::skip]
pub fn units() -> Vec<Row> {
    vec![
        u("gleaner", 'G', ["Gleaner", "Sanker"],
            ["Burns salt off with a beam and sends it home as light. Never carried a box in its life.",
             "Brænder salt løs med en stråle og sender det hjem som lys. Har aldrig båret en kasse i sit liv."])
            .body(Soft, 30, 20, 0).cost(50, 0, 1, 12).pace(280, 40, 8).from("greatlens", &[])
            .arms([w(Ray, 5, 220, 110, 44)])
            .with(|k| k.worker = true),
        u("flint", 'F', ["Flint", "Flint"],
            ["Red. Two blades, one foot, perfect manners. Cuts soft folk to ribbons once it is near.",
             "Rød. To klinger, én fod, perfekte manerer. Skærer blødt folk i strimler, når den først er tæt på."])
            .body(Soft, 60, 32, 0).cost(75, 0, 2, 20).pace(325, 48, 8).from("kiln", &[])
            .arms([w(Blow, 12, 30, 95, 42).plus(Soft, 4)]),
        u("glint", 'G', ["Glint", "Glimt"],
            ["Yellow. Draws a ray through a ring of light. Goes through steel and shell, and reaches flyers.",
             "Gul. Spænder en stråle gennem en ring af lys. Går gennem stål og skal og når flyvere."])
            .body(Soft, 42, 32, 0).cost(75, 15, 2, 20).pace(275, 48, 9).from("kiln", &[])
            .arms([w(Ray, 12, 550, 120, 56).plus(Hard, 11).air()]),
        u("gloss", 'L', ["Gloss", "Glans"],
            ["Blue. Hides behind a pane larger than itself, then shoves. Whoever is shoved walks slowly for a while.",
             "Blå. Gemmer sig bag en rude, der er større end den selv, og skubber så. Den skubbede går langsomt lidt."])
            .body(Hard, 90, 65, 2).cost(75, 15, 2, 20).pace(255, 55, 8).from("kiln", &[])
            .arms([w(Blow, 9, 40, 110, 45).gives(Slowed, 12)]),
        u("pyre", 'Y', ["Pyre", "Bål"],
            ["Red and red. Swings a censer of fire all around. The more come, the warmer it gets.",
             "Rød og rød. Svinger et røgelseskar af ild hele vejen rundt. Jo flere der kommer, jo varmere bliver det."])
            .body(Hard, 160, 72, 1).cost(0, 0, 4, 0).pace(265, 92, 8).fused(&["flint", "flint"], &["crucible"])
            .arms([w(Fire, 14, 50, 125, 52).plus(Soft, 7).splash(110).gives(Burning, 10)]).bulk(3),
        u("sunlance", 'L', ["Sunlance", "Solspyd"],
            ["Yellow and yellow. One beam, very long, straight through everybody in the way. Fells giants, breaks if touched.",
             "Gul og gul. Én stråle, meget lang, lige igennem alle på vejen. Fælder kæmper, går i stykker ved berøring."])
            .body(Hard, 95, 65, 0).cost(0, 0, 4, 0).pace(220, 92, 10).fused(&["glint", "glint"], &["crucible", "atelier"])
            .arms([w(Beam, 36, 850, 280, 64).plus(Huge, 34).line()]).bulk(3),
        u("bastion", 'O', ["Bastion", "Bastion"],
            ["Blue and blue. A church window that walks. Opens its wings, and no shot reaches those inside.",
             "Blå og blå. Et kirkevindue på gåben. Folder vingerne ud, og intet skud når dem indenfor."])
            .body(Hard, 190, 140, 2).cost(0, 0, 4, 0).pace(205, 100, 8).fused(&["gloss", "gloss"], &["crucible"])
            .arms([
                w(Blow, 13, 90, 150, 56).splash(120).when(When::NotSet),
                w(Blow, 9, 120, 170, 54).splash(170).when(When::OnlySet),
            ])
            .can(0, [Set]).bulk(4),
        flyer("flare", 'F', ["Flare", "Ildfugl"],
            ["Red and yellow. A bird of hot panes that dives and leaves the ground on fire. Workers hate it.",
             "Rød og gul. En fugl af varme ruder, der dykker og sætter ild til jorden. Arbejdere hader den."])
            .body(Soft, 60, 32, 0).cost(0, 0, 4, 0).pace(450, 92, 10).fused(&["flint", "glint"], &["crucible", "atelier"])
            .arms([w(Fire, 11, 120, 140, 56).plus(Soft, 6).splash(50).air().gives(Burning, 10)]),
        u("viridian", 'V', ["Viridian", "Viridian"],
            ["Yellow and blue. Waters friends with light until they are whole. Enemies in the same light walk as if in honey.",
             "Gul og blå. Vander venner med lys, til de er hele igen. Fjender i samme lys går som i honning."])
            .body(Soft, 120, 65, 0).cost(0, 0, 4, 0).pace(270, 55, 9).fused(&["glint", "gloss"], &["crucible"])
            .arms([w(Ray, 12, 450, 110, 50).gives(Slowed, 15)]).bulk(2),
        u("amaranth", 'T', ["Amaranth", "Amarant"],
            ["Red and blue. You do not see her until you do. Steps through space and visits those in the back.",
             "Rød og blå. Du ser hende ikke, før du gør. Træder gennem rummet og besøger dem bagest."])
            .body(Soft, 90, 50, 0).cost(0, 0, 4, 0).pace(355, 48, 9).fused(&["flint", "gloss"], &["crucible"])
            .arms([w(Blow, 24, 30, 110, 30).plus(Soft, 16)])
            .can(100, [Blink]).bulk(2).with(|k| k.hides = true),
        u("aurora", 'R', ["Aurora", "Aurora"],
            ["All three make white. Six wings, one beam, and a sweep that tidies half a battlefield.",
             "Alle tre bliver til hvid. Seks vinger, én stråle og et fejende sving, der rydder op på den halve slagmark."])
            .body(Huge, 200, 110, 2).cost(0, 0, 6, 0).pace(220, 165, 10).fused(&["flint", "glint", "gloss"], &["crucible", "basilica"])
            .arms([w(Beam, 15, 500, 130, 50).line().air()])
            .can(150, [Sweep]).too_big(),
        u("facet", 'F', ["Facet", "Facet"],
            ["A mirror the size of a plate. Climbs, spies, finds hidden ones, and your rays bounce off it on to a second enemy.",
             "Et spejl så stort som en tallerken. Klatrer, spejder, finder skjulte, og dine stråler springer videre fra det."])
            .body(Soft, 28, 22, 0).cost(40, 10, 1, 16).pace(460, 30, 11).from("atelier", &[])
            .arms([w(Ray, 6, 350, 110, 32)])
            .moves(Climbs).with(|k| k.sees_hidden = true),
        u("kaleido", 'K', ["Kaleido", "Kalejdo"],
            ["Look into it and count your friends again. Two of them are not there, but the enemy does not know that.",
             "Kig ind i det og tæl dine venner igen. To af dem er der ikke, men det ved fjenden ikke."])
            .body(Soft, 70, 60, 0).cost(75, 45, 2, 28).pace(255, 55, 10).from("atelier", &[])
            .arms([w(Ray, 13, 550, 120, 50)])
            .can(150, [Images]).bulk(2),
        flyer("rosewindow", 'R', ["Rose Window", "Rosevindue"],
            ["A church window that left the church. Turns slowly and rains shards on everything, near and high.",
             "Et kirkevindue, der gik ud af kirken. Drejer langsomt og lader det regne med skår på alt, lavt og højt."])
            .body(Huge, 310, 180, 2).cost(375, 230, 8, 110).pace(170, 225, 10).from("basilica", &[])
            .arms([w(Shard, 18, 550, 120, 52).air().fly(2000).splash(70).jumps(1)]),
    ]
}

#[rustfmt::skip]
pub fn buildings() -> Vec<Row> {
    vec![
        b("greatlens", 'G', 4, ["Great Lens", "Den Store Linse"],
            ["Catches the sun, melts the sand, makes Gleaners. Please don't look straight into it.",
             "Fanger solen, smelter sandet, laver Sankere. Se venligst ikke direkte ind i den."])
            .walls(850, 550, 1).cost(400, 0, 0, 70).from("gleaner", &[]).with(|k| (k.main, k.gives_room) = (true, 12)),
        b("heliostat", 'L', 2, ["Heliostat", "Solfanger"],
            ["A mirror flower. Lights ten of yours and every building near it; without it the ovens go cold.",
             "En spejlblomst. Giver lys til ti af dine og til bygningerne; uden den bliver ovnene kolde."])
            .walls(220, 180, 0).cost(100, 0, 0, 18).from("gleaner", &[]).with(|k| k.gives_room = 10),
        b("kiln", 'K', 3, ["Kiln", "Glasovn"],
            ["Three doors, three colours: red Flint, yellow Glint, blue Gloss. The rest you make yourself.",
             "Tre døre, tre farver: rød Flint, gul Glimt, blå Glans. Resten laver du selv."])
            .walls(500, 350, 1).cost(150, 0, 0, 40).from("gleaner", &[]),
        b("mirror", 'R', 1, ["Mirror", "Spejl"],
            ["Sends salt home from far away. And whoever steps in here comes out of another one.",
             "Sender salt hjem langvejsfra. Og den, der går ind her, kommer ud af et andet."])
            .walls(160, 140, 0).cost(75, 0, 0, 14).from("gleaner", &[]).can(0, [MirrorStep]).with(|k| k.relay = true),
        b("still", 'T', 2, ["Still", "Destillator"],
            ["Glass coils over a vent. What drips out at the end is Glow. Do not drink it.",
             "Glasspiraler over en kilde. Det, der drypper ud til sidst, er Glød. Drik det ikke."])
            .walls(260, 200, 0).cost(75, 0, 0, 20).from("gleaner", &[]).with(|k| k.on_vent = true),
        b("oculus", 'O', 1, ["Oculus", "Glasøje"],
            ["Never blinks. Sees hidden ones and burns whoever it looks at, on the ground and above.",
             "Blinker aldrig. Ser skjulte og brænder den, den kigger på, på jorden og i luften."])
            .walls(140, 140, 1).cost(125, 0, 0, 22).from("gleaner", &["kiln"])
            .arms([w(Beam, 18, 650, 110, 42).air()]).with(|k| k.sees_hidden = true),
        b("crucible", 'C', 3, ["Crucible", "Smeltedigel"],
            ["Where colours meet. Opens fusing in pairs, and all upgrades of the Vitrine.",
             "Her mødes farverne. Åbner for sammensmeltning i par og alle Vitrinernes forbedringer."])
            .walls(550, 350, 1).cost(150, 45, 0, 52).from("gleaner", &["kiln"]),
        b("atelier", 'I', 3, ["Atelier", "Atelier"],
            ["Fine work, steady hands. Facets and Kaleidos, and the pattern for Sunlance and Flare.",
             "Fint arbejde og rolige hænder. Facetter og Kalejdoer og mønstret til Solspyd og Ildfugl."])
            .walls(500, 330, 1).cost(150, 60, 0, 56).from("gleaner", &["crucible"]),
        b("basilica", 'D', 4, ["Basilica", "Basilika"],
            ["So much light that all colours become white. Aurora and the Rose Window.",
             "Så meget lys, at alle farver bliver hvide. Aurora og Rosevinduet."])
            .walls(750, 550, 1).cost(275, 180, 0, 110).from("gleaner", &["crucible", "atelier"]),
    ]
}
