//! Chapters 1 to 3: everybody hears the moon hum, and everybody is sure what it means.

use crate::{Face::*, *};

pub static CHAPTERS: [Chapter; 3] = [
    Chapter {
        key: "c1",
        lesson: false,
        people: People::Rig,
        name: ["1. A Perfectly Good Moon", "1. En ganske udmærket måne"],
        about: [
            "Something under the sea has been humming for nine hundred years. Captain Gerda knows an engine when she hears one.",
            "Noget under havet har nynnet i ni hundrede år. Kaptajn Gerda kender en motor, når hun hører den.",
        ],
        minutes: 12,
        opening: [
            "The moon Low Ebb hums. Not loudly, but always, and always the same note. Captain Gerda Bolt has put her ear to the sand, and now she is smiling. An engine that has run for nine hundred years without a mechanic! With that aboard, she would never have to mend anything again.",
            "Månen Lavvande nynner. Ikke højt, men altid, og altid den samme tone. Kaptajn Gerda Bolt har lagt øret mod sandet, og nu smiler hun. En motor, der har kørt i ni hundrede år uden mekaniker! Med sådan en om bord skulle hun aldrig lappe noget igen.",
        ],
        ending: [
            "The hatch does not open. But there is a brass plate on it, polished by the sea. It says: EBB. DECK 4. Gerda reads it three times. Deck four of what?",
            "Lugen vil ikke op. Men der sidder et messingskilt på den, pudset af havet. Der står: EBBE. DÆK 4. Gerda læser det tre gange. Dæk fire på hvad?",
        ],
        level: "twinbay",
        seats: &[seat(People::Rig, 0, None), seat(People::Brine, 1, Some(Skill::Calm))],
        goals: &[
            goal(0, Want::Restart(2), ["Start the 2 old machines below the ramp", "Start de 2 gamle maskiner neden for rampen"]),
            goal(0, Want::Stand("gluepump", 1), ["Put a Glow Pump on a vent", "Sæt en Glødepumpe på en kilde"]),
            goal(
                1,
                Want::Bring { who: Who::Named("gerda"), much: 1, at: (47, 48), near: 4 },
                ["Bring Gerda to the hatch on the ridge in the middle", "Bring Gerda til lugen på højderyggen i midten"],
            ),
            goal(
                2,
                Want::Hold { who: Who::Any, at: (47, 48), near: 6, secs: 60 },
                ["Hold the hatch while she reads", "Hold lugen, mens hun læser"],
            ),
            goal(
                3,
                Want::Tides(1),
                ["Hold out until the sea has gone out once more", "Hold ud, til havet er trukket sig tilbage én gang til"],
            ),
            extra(3, Want::Raze(&["broodpool"], 1), ["Extra: bring down a Brood Pool", "Ekstra: riv en Yngledam ned"]),
        ],
        cues: &[
            cue(
                When::Start,
                Gerda,
                [
                    "Hear it? Hmmmm. That's an engine, people, a big one. And nobody has a sticker on it yet.",
                    "Kan I høre det? Hmmmm. Det er en motor, folkens, en stor en. Og ingen har sat klistermærke på den endnu.",
                ],
            ),
            cue(
                When::Time(14),
                Gerda,
                [
                    "Two of our old machines lie below the ramp. Wake them. And we need Glow, so a pump, please.",
                    "To af vores gamle maskiner ligger neden for rampen. Væk dem. Og vi mangler Glød, så en pumpe, tak.",
                ],
            ),
            cue(
                When::Step(1),
                Gerda,
                [
                    "My compass points straight down out there, on the ridge between the pans. I'm going myself. Somebody carry my megaphone.",
                    "Mit kompas peger lige ned derude på ryggen mellem sandbankerne. Jeg går selv. Er der en, der bærer min råber?",
                ],
            ),
            cue(
                When::Tide(2),
                Murmur,
                [
                    "Somebody is walking on our ceiling. Hello? You are walking on our ceiling.",
                    "Der er nogen, der går på vores loft. Hallo? I går på vores loft.",
                ],
            ),
            cue(
                When::Step(2),
                Gerda,
                [
                    "A hatch! With a brass plate! Give me a minute, there is nine hundred years of seaweed on it.",
                    "En luge! Med messingskilt! Giv mig et minut, der sidder ni hundrede års tang på den.",
                ],
            ),
            cue(
                When::Still(2, 8),
                Murmur,
                [
                    "That hum is our lullaby. We were all hatched to it. Please stop scratching the lullaby.",
                    "Den nynnen er vores vuggevise. Vi er alle sammen klækket til den. Hold venligst op med at kradse i vuggevisen.",
                ],
            ),
            cue(
                When::Step(3),
                Gerda,
                [
                    "Got it written down! And now they are cross. Hold on until the sea goes out, then even crabs calm down.",
                    "Jeg har skrevet det af! Og nu er de sure. Hold ud, til havet trækker sig tilbage, så falder selv krabber til ro.",
                ],
            ),
            cue(
                When::FirstLoss,
                Gerda,
                [
                    "Anybody hurt? No? Then it's only metal. Start it again.",
                    "Er nogen kommet til skade? Nej? Så er det bare metal. Start det igen.",
                ],
            ),
            cue(
                When::Won,
                Murmur,
                [
                    "They are only reading. Do we know anybody who reads? We should have offered them something. Kelp, perhaps.",
                    "De læser jo bare. Kender vi nogen, der læser? Vi skulle have budt dem på noget. Tang måske.",
                ],
            ),
            cue(
                When::Lost,
                Gerda,
                [
                    "All right, all right, we're leaving! We'll be back with a thicker boat.",
                    "Ja ja, vi går nu! Vi kommer igen med en tykkere båd.",
                ],
            ),
        ],
        waves: &[
            wave(When::Step(2), attack(47, 48)),
            wave(When::Still(2, 35), Deed::Attack { at: (47, 48), flyers: false }),
            wave(When::Still(3, 5), attack(47, 48)),
        ],
        hero: Some("gerda"),
        stage: |s| {
            s.goods(ME, 200, 0);
            s.building(ME, "crewhall", (24, 24));
            s.building(ME, "bunkhouse", (12, 24));
            s.hero("gerda", ME, "bosun", (22, 28));
            s.troop(ME, &[("rivet", 5), ("torcher", 1)], (22, 30));
            s.wreck("dozer", (23, 43));
            s.wreck("kettle", (27, 45));
            s.building(FOE, "broodpool", (70, 72));
            s.building(FOE, "kelpbed", (84, 72));
            s.troop(FOE, &[("nipper", 6), ("snapper", 2)], (74, 54));
        },
    },
    Chapter {
        key: "c2",
        lesson: false,
        people: People::Brine,
        name: ["2. Somebody Is Knocking", "2. Der er nogen, der banker"],
        about: [
            "Gerda's cousin Halvor has heard about the hum, too. He does not want to listen to it. He wants to sell it by the kilo.",
            "Gerdas fætter Halvor har også hørt om den nynnen. Han vil ikke lytte til den. Han vil sælge den efter vægt.",
        ],
        minutes: 11,
        opening: [
            "Bang. Bang. Bang. Murmur, voice of the Brine, has not slept for two tides. It is not the nice loud woman with the megaphone. It is her cousin Halvor, dealer in scrap, who is hammering on the sea floor to find out what it would fetch.",
            "Bank. Bank. Bank. Mumlen, Havfolkets stemme, har ikke sovet i to tidevand. Det er ikke den flinke, højrøstede dame med råberen. Det er hendes fætter Halvor, skrothandler, som hamrer på havbunden for at finde ud af, hvad den kan indbringe.",
        ],
        ending: [
            "It is quiet again. In the old wreck on the beach Murmur finds a sign behind the kelp. DO NOT TAP ON THE GLASS, it says. The reef discusses it all night. Which glass? And who, exactly, is supposed to be behind it?",
            "Der er stille igen. I det gamle vrag på stranden finder Mumlen et skilt bag tangen. BANK IKKE PÅ RUDEN, står der. Revet taler om det hele natten. Hvilken rude? Og hvem er det egentlig, der skulle være bag den?",
        ],
        level: "m2brine",
        seats: &[seat(People::Brine, 0, None), seat(People::Rig, 1, Some(Skill::Calm))],
        goals: &[
            goal(0, Want::Stand("reef", 4), ["Let 4 Reefs grow beside the salt", "Lad 4 Rev vokse ved saltet"]),
            goal(0, Want::Hatch(12), ["Let 12 young hatch", "Lad 12 unger blive klækket"]),
            goal(
                1,
                Want::Slay { much: 8, wet: true },
                [
                    "Fell 8 of Halvor's people on wet ground, or in the pan at high tide",
                    "Fæld 8 af Halvors folk på våd jord eller på sandbanken ved højvande",
                ],
            ),
            goal(
                2,
                Want::Bring { who: Who::Named("murmur"), much: 1, at: (62, 14), near: 4 },
                ["Bring Murmur to the old wreck on the beach in the north-east", "Bring Mumlen til det gamle vrag på stranden mod nordøst"],
            ),
            goal(
                3,
                Want::Raze(&["signal"], 1),
                ["Bring down the Signal Wagon that does the knocking", "Riv den Signalvogn ned, der banker"],
            ),
            extra(3, Want::Raze(&["nailpost"], 2), ["Extra: bring down 2 Nailposts", "Ekstra: riv 2 Sømtårne ned"]),
        ],
        cues: &[
            cue(
                When::Start,
                Murmur,
                [
                    "We are tired. Half of us want to sing to him, half of us want to bite him. We voted. It is biting.",
                    "Vi er trætte. Halvdelen af os vil synge for ham, halvdelen vil bide ham. Vi har stemt. Det blev bid.",
                ],
            ),
            cue(
                When::Time(16),
                Halvor,
                [
                    "Nothing personal, little fish! One moon, slightly used, sold as seen. I have a receipt. Well, I have a pen.",
                    "Det er ikke personligt, småfisk! Én måne, let brugt, sælges som beset. Jeg har en kvittering. Altså, jeg har en kuglepen.",
                ],
            ),
            cue(
                When::Step(1),
                Murmur,
                [
                    "They come across the pan. Boots are heavy when they are full of sea. Wait for the tide, then all at once.",
                    "De kommer over sandbanken. Støvler er tunge, når de er fulde af hav. Vent på tidevandet, og så alle på én gang.",
                ],
            ),
            cue(
                When::Step(2),
                Murmur,
                [
                    "There is an old wreck on the beach in the north. It hums on the same note as our cradle. We want to go and look. All of us, please.",
                    "Der ligger et gammelt vrag på stranden mod nord. Det nynner den samme tone som vores vugge. Vi vil hen og se. Alle sammen, tak.",
                ],
            ),
            cue(
                When::Reached(3),
                Murmur,
                [
                    "A sign. We cannot all read at once. Move over. It says: DO NOT TAP ON THE GLASS. Somebody should have told Halvor.",
                    "Et skilt. Vi kan ikke læse alle på én gang. Ryk lidt. Der står: BANK IKKE PÅ RUDEN. Det skulle nogen have sagt til Halvor.",
                ],
            ),
            cue(
                When::Step(3),
                Murmur,
                [
                    "And now the knocking. It is the wagon with the dish, behind his gate. Come from the beach, he looks the other way.",
                    "Og nu den banken. Det er vognen med parabolen bag hans port. Kom fra stranden, han kigger den anden vej.",
                ],
            ),
            cue(
                When::Still(3, 60),
                Halvor,
                ["That dish is rented! Do you know what they charge per day?", "Den parabol er lejet! Ved I, hvad de tager om dagen?"],
            ),
            cue(
                When::FirstLoss,
                Murmur,
                ["A gap in the choir. Fill it, quickly, before it gets cold.", "Et hul i koret. Fyld det hurtigt, før det bliver koldt."],
            ),
            cue(
                When::Won,
                Halvor,
                ["Fine! Keep your moon! I'll be back for it on Thursday.", "Fint! Behold jeres måne! Jeg henter den på torsdag."],
            ),
            cue(
                When::Lost,
                Murmur,
                [
                    "We need a softer reef, further down. Wake us when he has gone.",
                    "Vi må have et blødere rev længere nede. Væk os, når han er gået.",
                ],
            ),
        ],
        waves: &[
            wave(When::Step(1), attack(24, 33)),
            wave(When::Still(1, 60), attack(24, 33)),
            wave(When::Still(1, 130), attack(24, 33)),
            wave(When::Still(1, 200), attack(24, 33)),
            wave(When::Still(1, 280), attack(24, 33)),
            wave(When::Still(1, 360), attack(24, 33)),
            wave(When::Still(1, 440), attack(24, 33)),
        ],
        hero: Some("murmur"),
        stage: |s| {
            s.bare();
            s.building(ME, "broodpool", (19, 35));
            s.building(ME, "kelpbed", (20, 29));
            s.troop(ME, &[("nipper", 6), ("volt", 1)], (25, 32));
            s.building(FOE, "crewhall", (65, 45));
            s.building(FOE, "bunkhouse", (70, 31));
            s.building(FOE, "bunkhouse", (76, 44));
            s.building(FOE, "nailpost", (63, 36));
            s.building(FOE, "nailpost", (63, 41));
            s.goods(ME, 250, 0);
            s.hero("murmur", ME, "lantern", (18, 30));
            s.building(ME, "kelpbed", (10, 26));
            s.building(FOE, "signal", (76, 30));
            s.troop(FOE, &[("rivet", 5), ("skipjack", 1)], (54, 38));
            s.guard(FOE, &[("rivet", 2)], (75, 34));
        },
    },
    Chapter {
        key: "c3",
        lesson: false,
        people: People::Vit,
        name: ["3. The Empty Socket", "3. Den tomme fatning"],
        about: [
            "Every Vitrine has a thread at the foot, as if made to be screwed into something. Keeper Wick would like to know what.",
            "Alle Vitriner har et gevind i foden, som om de skulle skrues i noget. Vogter Væge vil gerne vide hvad.",
        ],
        minutes: 12,
        opening: [
            "It is not a thing one speaks about. But every Vitrine has a screw thread at the foot, and none of them knows why. Keeper Wick, who is afraid of nothing except the dark, has followed the hum to this shore. If there is a thread, he thinks, there must be a socket.",
            "Det er ikke noget, man taler om. Men alle Vitriner har et skruegevind i foden, og ingen af dem ved hvorfor. Vogter Væge, der ikke er bange for andet end mørket, har fulgt den nynnen til denne kyst. Når der er et gevind, tænker han, må der også være en fatning.",
        ],
        ending: [
            "He fits. Half a turn to the right, a small click, and for one second there is light under the whole sea: corridors, stairs, round windows. Then it goes out. On the rim is written: CHANGE BULBS EVERY HUNDRED YEARS. Wick sits down for a while.",
            "Han passer. En halv omgang til højre, et lille klik, og i ét sekund er der lys under hele havet: gange, trapper, runde vinduer. Så går det ud. På kanten står der: PÆRER SKIFTES HVERT HUNDREDE ÅR. Væge må lige sidde lidt.",
        ],
        level: "m3vit",
        seats: &[seat(People::Vit, 0, None), seat(People::Brine, 1, Some(Skill::Calm))],
        goals: &[
            goal(0, Want::Fuse(&["pyre", "bastion", "viridian", "amaranth"], 3), ["Fuse 3 times", "Smelt sammen 3 gange"]),
            goal(0, Want::Stand("heliostat", 3), ["Have 3 Heliostats", "Hav 3 Solfangere"]),
            goal(
                1,
                Want::Bring { who: Who::Named("wick"), much: 1, at: (20, 20), near: 8 },
                ["Send Wick through the Mirror to the shelf, for the view", "Send Væge gennem Spejlet op på hylden, for udsigtens skyld"],
            ),
            goal(
                2,
                Want::Slay { much: 10, wet: false },
                ["Fell 10 who want to keep the pan for themselves", "Fæld 10, der vil have sandbanken for sig selv"],
            ),
            goal(
                3,
                Want::Hold { who: Who::Named("wick"), at: (44, 38), near: 5, secs: 40 },
                [
                    "Bring Wick to the socket in the pan, and keep it free for 40 seconds",
                    "Bring Væge til fatningen i sandbanken, og hold den fri i 40 sekunder",
                ],
            ),
            extra(3, Want::Raze(&["stinger"], 1), ["Extra: bring down a Stinger", "Ekstra: riv en Brænder ned"]),
        ],
        cues: &[
            cue(
                When::Start,
                Wick,
                [
                    "Please line up by colour. Yes, I know we are being invaded by a beach. One can still line up.",
                    "Stil jer venligst op efter farve. Ja, jeg ved godt, at vi er ved at blive invaderet af en strand. Man kan stadig stille sig op.",
                ],
            ),
            cue(
                When::Time(14),
                Wick,
                [
                    "It hums here as well. A flat. In our songs, that is the note of being switched on.",
                    "Her nynner det også. Et as. I vores sange er det tonen for at blive tændt.",
                ],
            ),
            cue(
                When::Step(1),
                Wick,
                [
                    "I should like to look at that pan from above. Through the Mirror, then. I shall keep my eyes closed.",
                    "Jeg vil gerne se den sandbanke oppefra. Gennem Spejlet altså. Jeg lukker øjnene så længe.",
                ],
            ),
            cue(
                When::Reached(2),
                Wick,
                [
                    "There. In the middle of the pan. Round, brass, with a thread. Oh my. It is a socket. It is a very large socket.",
                    "Der. Midt i sandbanken. Rund, af messing, med gevind. Du milde. Det er en fatning. Det er en meget stor fatning.",
                ],
            ),
            cue(
                When::Step(2),
                Murmur,
                [
                    "The lamps want our pan. First the knocking, now the lamps. We only just got everybody back to sleep.",
                    "Lamperne vil have vores sandbanke. Først den banken, og nu lamperne. Vi har lige fået alle til at sove igen.",
                ],
            ),
            cue(
                When::Still(2, 60),
                Wick,
                [
                    "They are many and we are fragile. Let them come to the ramp, and turn the light to the Ward.",
                    "De er mange, og vi er skrøbelige. Lad dem komme til rampen, og drej lyset hen på Værnet.",
                ],
            ),
            cue(
                When::Step(3),
                Wick,
                [
                    "Now, before I think about it too long. Take me to the socket, and please keep everybody else away. It is private.",
                    "Nu, før jeg når at tænke for længe over det. Før mig til fatningen, og hold venligst alle andre væk. Det er privat.",
                ],
            ),
            cue(
                When::Still(3, 50),
                Murmur,
                [
                    "He is screwing himself into the floor. Should we be worried? We are a little worried.",
                    "Han er ved at skrue sig selv ned i gulvet. Bør vi være bekymrede? Vi er lidt bekymrede.",
                ],
            ),
            cue(
                When::FirstLoss,
                Wick,
                [
                    "Careful! That was seventh century. Collect the pieces, please.",
                    "Forsigtig! Den var fra det syvende århundrede. Saml venligst skårene op.",
                ],
            ),
            cue(When::Won, Wick, ["Click. Oh! Oh, there are STAIRS down there.", "Klik. Åh! Åh, der er TRAPPER dernede."]),
            cue(
                When::Lost,
                Wick,
                [
                    "It has gone dark. I would like somebody to hold my hand now.",
                    "Det er blevet mørkt. Jeg vil gerne have, at nogen holder mig i hånden nu.",
                ],
            ),
        ],
        waves: &[
            wave(When::Step(2), attack(26, 55)),
            wave(When::Still(2, 70), attack(26, 55)),
            wave(When::Still(2, 150), attack(26, 55)),
            wave(When::Still(3, 40), attack(44, 38)),
        ],
        hero: Some("wick"),
        stage: |s| {
            s.bare();
            s.vitrine_home();
            s.building(FOE, "broodpool", (52, 20));
            s.building(FOE, "kelpbed", (61, 20));
            s.building(FOE, "kelpbed", (57, 21));
            s.building(FOE, "stinger", (48, 18));
            s.goods(ME, 300, 50);
            s.hero("wick", ME, "kaleido", (20, 56));
            s.troop(ME, &[("gloss", 3), ("flint", 4), ("glint", 3)], (26, 55));
            s.troop(FOE, &[("nipper", 6), ("snapper", 3)], (54, 30));
        },
    },
];
