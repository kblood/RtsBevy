//! Chapters 4 to 6: the small print, the plumbing, and what the moon really is.

use crate::{Face::*, *};

pub static CHAPTERS: [Chapter; 3] = [
    Chapter {
        key: "c4",
        lesson: false,
        people: People::Rig,
        name: ["4. The Small Print", "4. Det med småt"],
        about: [
            "There is a second hatch on the Salt Flats, with a great deal of text on it. Gerda brings the whole house and a crane.",
            "Der er en luge mere på Saltsletten med rigtig meget tekst på. Gerda tager hele huset med og en kran.",
        ],
        minutes: 14,
        opening: [
            "Deck four needs a deck three. On the Salt Flats, beside the great pan, Gerda has found it: a hatch as large as a barn, covered with very small letters. To lift it she needs a Hoist. To read it she needs her good glasses, and they are in the Yard. So the Yard comes too.",
            "Når der er et dæk fire, må der være et dæk tre. På Saltsletten ved den store sandbanke har Gerda fundet det: en luge så stor som en lade, dækket af meget små bogstaver. For at løfte den skal hun bruge en Krog. For at læse den skal hun bruge sine gode briller, og de ligger på Skrotpladsen. Så Skrotpladsen kommer med.",
        ],
        ending: [
            "Under the hatch hangs a list. CREW, it says. Cook: Bolt. Stoker: Bolt. Captain: G. Bolt. Gerda's great-great-great-grandmother, with the same nose. The old fleet never crashed here. It went to work here. And at the bottom, very small: in case of delay, please wake the ship.",
            "Under lugen hænger en liste. MANDSKAB, står der. Kok: Bolt. Fyrbøder: Bolt. Kaptajn: G. Bolt. Gerdas tipoldemors mor, med den samme næse. Den gamle flåde styrtede aldrig ned her. Den mødte på arbejde her. Og nederst, med meget småt: Ved forsinkelse bedes man vække skibet.",
        ],
        level: "saltflats",
        seats: &[seat(People::Rig, 0, None), seat(People::Vit, 1, Some(Skill::Calm))],
        goals: &[
            goal(
                0,
                Want::Bring { who: Who::Kind("yard"), much: 1, at: (66, 13), near: 7 },
                ["Drive the Yard to the salt in the north and unfold it", "Kør Skrotpladsen til saltet mod nord, og fold den ud"],
            ),
            goal(1, Want::Stand("foundry", 1), ["Build a Foundry", "Byg et Støberi"]),
            goal(1, Want::Make(&["hoist"], 1), ["Make a Hoist in the Garage", "Lav en Krog i Garagen"]),
            goal(
                2,
                Want::Hold { who: Who::Kind("hoist"), at: (60, 33), near: 5, secs: 60 },
                ["Let a Hoist lift the hatch, and keep everybody else away", "Lad en Krog løfte lugen, og hold alle andre væk"],
            ),
            goal(
                3,
                Want::Bring { who: Who::Named("gerda"), much: 1, at: (60, 33), near: 3 },
                ["Bring Gerda to the hatch, with her glasses", "Bring Gerda hen til lugen, med brillerne på"],
            ),
            extra(3, Want::Restart(3), ["Extra: start 3 wrecks", "Ekstra: start 3 vrag"]),
        ],
        cues: &[
            cue(
                When::Start,
                Gerda,
                [
                    "Pack up the house! No, Mother, you can stay in bed. We'll drive around the bumps.",
                    "Pak huset sammen! Nej, mor, du kan godt blive liggende. Vi kører uden om bumpene.",
                ],
            ),
            cue(
                When::Time(15),
                Gerda,
                [
                    "Everything on wheels can come along, or stay and guard the soup. But I need the Yard up north.",
                    "Alt på hjul kan komme med eller blive og passe på suppen. Men Skrotpladsen skal jeg bruge mod nord.",
                ],
            ),
            cue(
                When::Step(1),
                Gerda,
                [
                    "Parked! Now a Foundry, and then a Hoist. That hatch weighs as much as my cousin's conscience ought to.",
                    "Parkeret! Nu et Støberi og så en Krog. Den luge vejer lige så meget, som min fætters samvittighed burde gøre.",
                ],
            ),
            cue(
                When::Tide(4),
                Wick,
                [
                    "Good evening. I am told you own a crane. I have recently been a lamp, for one second. May I look under your hatch?",
                    "Godaften. Jeg hører, at I ejer en kran. Jeg har for nylig været en lampe i ét sekund. Må jeg kigge under jeres luge?",
                ],
            ),
            cue(
                When::Step(2),
                Gerda,
                [
                    "Hook it on and pull! And you, glass people, no pushing. There is a queue.",
                    "Sæt krogen i, og træk! Og I dér, glasfolk, ingen skubben. Der er kø.",
                ],
            ),
            cue(
                When::Still(2, 25),
                Wick,
                [
                    "My colleagues are less patient than I am. I have told them it is rude. They said it is urgent and rude.",
                    "Mine kolleger er mindre tålmodige end jeg. Jeg har sagt, at det er uhøfligt. De sagde, at det er både uhøfligt og vigtigt.",
                ],
            ),
            cue(
                When::Step(3),
                Gerda,
                [
                    "It's open! There is a list in there. Where are my glasses? Wait, I'm wearing them. I'm coming!",
                    "Den er åben! Der hænger en liste derinde. Hvor er mine briller? Vent, jeg har dem på. Jeg kommer!",
                ],
            ),
            cue(
                When::FirstLoss,
                Gerda,
                [
                    "Out you get, and round again. That one still had half a tank!",
                    "Ud med jer, og så en tur til. Der var stadig en halv tank på den!",
                ],
            ),
            cue(
                When::Won,
                Gerda,
                [
                    "Wick? Come and read this. Tell me I'm reading it wrong. We are not the thieves here. We are LATE FOR WORK.",
                    "Væge? Kom og læs det her. Sig, at jeg læser forkert. Vi er slet ikke tyvene her. Vi er FOR SENT PÅ ARBEJDE.",
                ],
            ),
            cue(
                When::Lost,
                Gerda,
                [
                    "Back to the soup, everybody. Nobody can read on an empty stomach.",
                    "Tilbage til suppen, alle sammen. Ingen kan læse på tom mave.",
                ],
            ),
        ],
        waves: &[wave(When::Step(2), attack(60, 33)), wave(When::Still(2, 40), attack(60, 33)), wave(When::Still(2, 90), attack(60, 33))],
        hero: Some("gerda"),
        stage: |s| {
            s.goods(ME, 500, 160);
            s.building(ME, "crewhall", (22, 42));
            s.building(ME, "garage", (22, 53));
            s.building(ME, "bunkhouse", (14, 58));
            s.building(ME, "bunkhouse", (18, 58));
            s.hero("gerda", ME, "bosun", (26, 45));
            s.troop(ME, &[("rivet", 6), ("torcher", 2), ("dozer", 1), ("skipjack", 1)], (26, 48));
            s.wreck("dozer", (52, 34));
            s.wreck("kettle", (64, 26));
            s.wreck("piledriver", (47, 14));
            s.building(FOE, "kiln", (88, 44));
            s.building(FOE, "heliostat", (88, 54));
            s.troop(FOE, &[("flint", 3), ("glint", 2), ("gloss", 2)], (84, 38));
        },
    },
    Chapter {
        key: "c5",
        lesson: false,
        people: People::Brine,
        name: ["5. Who Took the Plug?", "5. Hvem tog proppen?"],
        about: [
            "Halvor is melting the pipes under the sea into teaspoons. The Brine ask the moon for help, and the moon answers.",
            "Halvor smelter rørene under havet om til teskeer. Havfolket beder månen om hjælp, og månen svarer.",
        ],
        minutes: 14,
        opening: [
            "It is Thursday, and Halvor is back. This time he has not come for the hum, but for what is under it: pipes, miles of them, finest copper. Every pipe he pulls out makes the tide a little shorter. Teaspoons, he says. The market is crying out for teaspoons.",
            "Det er torsdag, og Halvor er tilbage. Denne gang er han ikke kommet efter den nynnen, men efter det, der er under den: rør, kilometervis af rør, det fineste kobber. For hvert rør han trækker op, bliver tidevandet lidt kortere. Teskeer, siger han. Markedet skriger på teskeer.",
        ],
        ending: [
            "When the moon was called, it did not only send the sea. It said something. It said: ballast tanks full, thank you. Good morning. Murmur has been quiet ever since, all four hundred of them. The sea is a tank. The tide is a pump. And there is that sign about the glass.",
            "Da månen blev kaldt, sendte den ikke bare havet. Den sagde noget. Den sagde: Ballasttankene er fyldt, tak. Godmorgen. Mumlen har været stille lige siden, alle fire hundrede. Havet er en tank. Tidevandet er en pumpe. Og så er der det skilt om ruden.",
        ],
        level: "twinbay",
        seats: &[seat(People::Brine, 0, None), seat(People::Rig, 1, Some(Skill::Calm))],
        goals: &[
            goal(0, Want::Stand("moonaltar", 1), ["Grow a Moon Altar", "Lad et Månealter vokse"]),
            goal(0, Want::Hatch(14), ["Let 14 young hatch", "Lad 14 unger blive klækket"]),
            goal(
                1,
                Want::Raze(&["foundry"], 1),
                ["Bring down the teaspoon Foundry on the north shore", "Riv teskestøberiet på nordkysten ned"],
            ),
            goal(2, Want::CallTide, ["Call the tide at the Moon Altar", "Kald på tidevandet ved Månealteret"]),
            goal(
                3,
                Want::Raze(&["foundry"], 2),
                ["Bring down Halvor's second Foundry, below his ramp", "Riv Halvors andet Støberi neden for hans rampe ned"],
            ),
            extra(3, Want::Raze(&["garage"], 1), ["Extra: bring down his Garage", "Ekstra: riv hans Garage ned"]),
        ],
        cues: &[
            cue(
                When::Start,
                Murmur,
                [
                    "The bath is getting smaller. Everybody has noticed. Everybody blames the leviathan, and it is not even here.",
                    "Badet bliver mindre. Alle har lagt mærke til det. Alle giver leviatanen skylden, og den er her ikke engang.",
                ],
            ),
            cue(
                When::Time(15),
                Halvor,
                [
                    "Genuine moon copper! A set of six, with a small box! Don't look at me like that, all four hundred of you.",
                    "Ægte månekobber! Seks stk. i sæt med en lille æske! Lad være med at se sådan på mig, alle fire hundrede.",
                ],
            ),
            cue(
                When::Time(50),
                Murmur,
                [
                    "We will build an altar and ask the moon. We have never asked it anything. We only ever said goodnight.",
                    "Vi bygger et alter og spørger månen. Vi har aldrig spurgt den om noget. Vi har kun sagt godnat.",
                ],
            ),
            cue(
                When::Step(1),
                Murmur,
                [
                    "One of his Foundries stands on the north shore, east of us. The sea goes almost to its door. How convenient.",
                    "Et af hans Støberier står på nordkysten øst for os. Havet når næsten til døren. Hvor praktisk.",
                ],
            ),
            cue(
                When::Reached(2),
                Gerda,
                [
                    "Murmur? This is Gerda. The loud one. That's my cousin you're flooding. Carry on. And come to tea, I have found a list.",
                    "Mumlen? Det er Gerda. Hende den højrøstede. Det er min fætter, I oversvømmer. Bliv endelig ved. Og kom til te, jeg har fundet en liste.",
                ],
            ),
            cue(
                When::Step(2),
                Murmur,
                [
                    "The altar is awake. When it has gathered its strength, ask nicely. All together now: please.",
                    "Alteret er vågent. Når det har samlet kræfter, så spørg pænt. Alle sammen nu: vær så venlig.",
                ],
            ),
            cue(When::Reached(3), Moon, ["Ballast tanks full, thank you. Good morning.", "Ballasttankene er fyldt, tak. Godmorgen."]),
            cue(
                When::Step(3),
                Murmur,
                [
                    "It TALKED. Did you hear? Four hundred of us and nobody knows what to say. Let us go and be angry at Halvor first.",
                    "Den TALTE. Hørte I det? Fire hundrede af os, og ingen ved, hvad vi skal sige. Lad os gå hen og være sure på Halvor først.",
                ],
            ),
            cue(
                When::Still(3, 60),
                Halvor,
                [
                    "All right, all right! What if you get ten percent of the teaspoons? Fifteen? Do you even have hands?",
                    "Okay, okay! Hvad hvis I får ti procent af teskeerne? Femten? Har I overhovedet hænder?",
                ],
            ),
            cue(
                When::FirstLoss,
                Murmur,
                ["Sing louder on the left. There is room there now.", "Syng højere til venstre. Der er blevet plads."],
            ),
            cue(When::Won, Halvor, ["This moon has terrible customer service!", "Den her måne har en elendig kundeservice!"]),
            cue(
                When::Lost,
                Murmur,
                ["Down to a puddle. We have been a puddle before. Again.", "Nede på en vandpyt. Vi har været en vandpyt før. En gang til."],
            ),
        ],
        waves: &[
            wave(When::Reached(2), Deed::Make(&[("rivet", 4), ("torcher", 1)])),
            wave(When::Step(2), attack(20, 30)),
            wave(When::Still(2, 80), attack(20, 30)),
        ],
        hero: None,
        stage: |s| {
            s.goods(ME, 350, 70);
            s.building(ME, "broodpool", (24, 22));
            s.building(ME, "kelpbed", (12, 24));
            s.building(ME, "kelpbed", (16, 25));
            s.troop(ME, &[("nipper", 4), ("snapper", 2), ("volt", 1)], (26, 27));
            s.building(FOE, "foundry", (47, 26));
            s.building(FOE, "nailpost", (43, 24));
            s.guard(FOE, &[("rivet", 3)], (45, 29));
            s.building(FOE, "foundry", (74, 52));
            s.building(FOE, "nailpost", (70, 49));
            s.guard(FOE, &[("rivet", 3), ("dozer", 1)], (71, 54));
            s.building(FOE, "crewhall", (72, 73));
            s.building(FOE, "garage", (72, 80));
            s.building(FOE, "bunkhouse", (84, 71));
            s.troop(FOE, &[("rivet", 4), ("skipjack", 2)], (74, 68));
        },
    },
    Chapter {
        key: "c6",
        lesson: false,
        people: People::Vit,
        name: ["6. All Aboard", "6. Alle mand om bord"],
        about: [
            "A list, a tank and a socket. Three peoples sit down to tea and finally ask each other what they have found.",
            "En liste, en tank og en fatning. Tre folk sætter sig til te og spørger endelig hinanden, hvad de har fundet.",
        ],
        minutes: 15,
        opening: [
            "Gerda put the list on the table. Murmur put the sign beside it. Wick turned pale, which is not easy for glass. A crew. An aquarium. The lamps. Low Ebb is not a moon at all. It is a ferry, the good ship Ebb, and it has been waiting nine hundred years for everybody to stop fighting and take their places. Only Halvor has other plans. He has sold it, twice.",
            "Gerda lagde listen på bordet. Mumlen lagde skiltet ved siden af. Væge blev bleg, og det er ikke let for glas. Et mandskab. Et akvarium. Lamperne. Lavvande er slet ikke en måne. Det er en færge, den gode færge Ebbe, og den har ventet i ni hundrede år på, at alle holder op med at slås og finder deres pladser. Kun Halvor har andre planer. Han har solgt den. To gange.",
        ],
        ending: [
            "The hum rises by one note, and the stars begin to move. Then the ship asks, politely, where to. Nobody had thought of that. They vote, and it takes three tides, because Murmur has four hundred votes. In the end it is decided: once around the sun, and home in time for soup. Halvor checks the tickets. He has never been so happy.",
            "Den nynnen stiger en tone, og stjernerne begynder at flytte sig. Så spørger skibet høfligt, hvor man skal hen. Det havde ingen tænkt på. De stemmer om det, og det tager tre tidevand, for Mumlen har fire hundrede stemmer. Til sidst bliver det afgjort: én gang rundt om solen, og hjem igen til suppen. Halvor kontrollerer billetterne. Han har aldrig været så glad.",
        ],
        level: "fourtides",
        // The first two begin opposite each other; Halvor is the far one, friends are the neighbours.
        seats: &[
            seat(People::Vit, 0, None),
            seat(People::Rig, 1, Some(Skill::Calm)),
            seat(People::Brine, 0, Some(Skill::Even)),
            seat(People::Rig, 0, Some(Skill::Even)),
        ],
        goals: &[
            goal(
                0,
                Want::Fuse(&["pyre", "bastion", "viridian", "amaranth", "flare", "sunlance"], 3),
                ["Fuse 3 times", "Smelt sammen 3 gange"],
            ),
            goal(0, Want::Make(&["flint", "glint", "gloss"], 4), ["Make 4 new shards", "Lav 4 nye skår"]),
            goal(
                1,
                Want::Bring { who: Who::Named("wick"), much: 1, at: (64, 64), near: 6 },
                ["Send Wick through the Mirror to the bridge, the island in the lake", "Send Væge gennem Spejlet til broen, øen i søen"],
            ),
            goal(
                1,
                Want::Bring { who: Who::Kind("flint"), much: 1, at: (64, 64), near: 6 },
                ["A red lamp to the bridge: a Flint", "En rød lampe til broen: en Flint"],
            ),
            goal(
                1,
                Want::Bring { who: Who::Kind("glint"), much: 1, at: (64, 64), near: 6 },
                ["A yellow lamp to the bridge: a Glint", "En gul lampe til broen: et Glimt"],
            ),
            goal(
                1,
                Want::Bring { who: Who::Kind("gloss"), much: 1, at: (64, 64), near: 6 },
                ["A blue lamp to the bridge: a Gloss", "En blå lampe til broen: en Glans"],
            ),
            goal(
                2,
                Want::Hold { who: Who::Named("wick"), at: (64, 64), near: 8, secs: 75 },
                ["Hold the bridge while the ship wakes", "Hold broen, mens skibet vågner"],
            ),
            extra(2, Want::Slay { much: 12, wet: false }, ["Extra: fell 12 of Halvor's buyers", "Ekstra: fæld 12 af Halvors kunder"]),
        ],
        cues: &[
            cue(
                When::Start,
                Gerda,
                [
                    "Right! Bolts to the engine, Brine to the tanks, lamps to the bridge. I have waited all my life to say that. Since yesterday.",
                    "Så! Folk til maskinen, Havfolket til tankene, lamperne til broen. Det har jeg ventet hele livet på at sige. Siden i går.",
                ],
            ),
            cue(
                When::Time(14),
                Murmur,
                [
                    "We are an aquarium. We have thought about it. We are a very GOOD aquarium.",
                    "Vi er et akvarium. Vi har tænkt over det. Vi er et virkelig GODT akvarium.",
                ],
            ),
            cue(
                When::Time(28),
                Halvor,
                [
                    "Nobody moves this moon! It is sold, to a gentleman with two moons already. And also to his brother.",
                    "Ingen flytter den måne! Den er solgt til en herre, der har to måner i forvejen. Og også til hans bror.",
                ],
            ),
            cue(
                When::Step(1),
                Wick,
                [
                    "The bridge is the island in the lake. I have put a Mirror there. One of each colour, please. And me. I shall try not to scream.",
                    "Broen er øen i søen. Jeg har stillet et Spejl der. En af hver farve, tak. Og mig. Jeg skal prøve ikke at skrige.",
                ],
            ),
            cue(
                When::Reached(2),
                Wick,
                [
                    "Three sockets, and a small one in the middle. It has my name on it. Not the word lamp. My NAME.",
                    "Tre fatninger og en lille i midten. Mit navn står på den. Ikke ordet lampe. Mit NAVN.",
                ],
            ),
            cue(
                When::Step(2),
                Moon,
                [
                    "Good morning. This is your ferry, the Ebb. We apologise for a delay of nine hundred years.",
                    "Godmorgen. Det er jeres færge, Ebbe. Vi beklager en forsinkelse på ni hundrede år.",
                ],
            ),
            cue(
                When::Still(2, 9),
                Halvor,
                [
                    "It TALKS? I could have charged double! Gulls, stop that ship!",
                    "TALER den? Jeg kunne have taget det dobbelte! Måger, stands det skib!",
                ],
            ),
            cue(
                When::Still(2, 30),
                Moon,
                [
                    "Engine: present. Ballast: present. Lamps: warming up. Please do not tap on the glass.",
                    "Maskine: til stede. Ballast: til stede. Lamper: varmer op. Bank venligst ikke på ruden.",
                ],
            ),
            cue(
                When::Still(2, 55),
                Gerda,
                [
                    "She's turning over! Hold on, Wick! Hum along, everybody, it helps! It has always helped!",
                    "Hun tager fat! Hold ud, Væge! Nyn med, alle sammen, det hjælper! Det har altid hjulpet!",
                ],
            ),
            cue(
                When::FirstLoss,
                Wick,
                [
                    "Keep the pieces. We shall make something out of them. We always do.",
                    "Gem skårene. Vi laver noget af dem. Det gør vi altid.",
                ],
            ),
            cue(
                When::Won,
                Moon,
                [
                    "All lamps lit. All tanks full. All crew aboard, nine hundred years late. Halvor Bolt, please report as ticket inspector.",
                    "Alle lamper tændt. Alle tanke fulde. Alt mandskab om bord, ni hundrede år for sent. Halvor Bolt bedes melde sig som billetkontrollør.",
                ],
            ),
            cue(When::Won, Halvor, ["Me? With a stamp? My OWN stamp?", "Mig? Med et stempel? Mit EGET stempel?"]),
            cue(
                When::Lost,
                Moon,
                ["Departure postponed. We are used to it. Please try again.", "Afgangen er udsat. Det er vi vant til. Prøv venligst igen."],
            ),
        ],
        waves: &[
            wave(When::Time(60), Deed::Make(&[("gull", 2)])),
            wave(When::Still(2, 10), Deed::Attack { at: (64, 64), flyers: true }),
            wave(When::Still(2, 12), Deed::Make(&[("gull", 2)])),
            wave(When::Still(2, 45), Deed::Attack { at: (64, 64), flyers: true }),
        ],
        hero: Some("wick"),
        stage: |s| {
            s.goods(ME, 500, 200);
            s.building(ME, "kiln", (26, 14));
            s.building(ME, "crucible", (28, 24));
            s.building(ME, "heliostat", (16, 26));
            s.building(ME, "heliostat", (20, 27));
            s.building(ME, "mirror", (26, 20));
            s.island((64, 64), 5);
            s.building(ME, "mirror", (64, 64));
            // A spare one: if gulls broke the only Mirror, nobody could ever get there again.
            s.building(ME, "mirror", (66, 66));
            s.building(ME, "oculus", (62, 62));
            s.hero("wick", ME, "kaleido", (24, 20));
            s.troop(ME, &[("flint", 3), ("glint", 3), ("gloss", 3)], (30, 19));
            s.goods(FOE, 600, 300);
            s.building(FOE, "crewhall", (98, 104));
            s.building(FOE, "garage", (98, 112));
            s.building(FOE, "airmast", (102, 118));
            s.building(FOE, "bunkhouse", (106, 98));
            s.building(FOE, "bunkhouse", (110, 98));
            s.troop(FOE, &[("gull", 4)], (90, 90));
            s.troop(FOE, &[("rivet", 4), ("dozer", 1)], (96, 108));
        },
    },
];
