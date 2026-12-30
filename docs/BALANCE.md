# Balance

The numbers live in `crates/sg-rules/src/rig.rs`, `brine.rs`, `vit.rs`, `upgrades.rs`, `abilities.rs`; this page says why. The tables below are printed by

    cargo test -p sg-rules --offline table -- --ignored --nocapture

Copy them here when you have changed something that matters. The tests hold the promises: who comes when (`tests/opening.rs`), who beats whom (`tests/duel.rs`).

## Rules of thumb
- 1 room is about 50 to 60 salt of army. A fight of equal price lasts 10 to 20 seconds: time enough to do something clever.
- **Bodies.** The Rigfolk are mostly Hard, with four Soft crew. The Brine are mostly Soft. The Vitrine have Soft shards and Hard pairs. Giants are Huge.
  A weapon has at most one bonus, so what somebody is good against can be said in one sentence, and the tooltip says it.
- **Armour** is taken off each hit, so it stops many small hits (Rivet, Nipper) and hardly notices one large one (Lookout, Sunlance, Angler).
  Every hit does at least 1.
- **Glow** is not worth the same to all. One vent brings the Rigfolk about 200 a minute with three Mules, the Vitrine 92 with one Gleaner, the
  Brine 74 with nobody. So the same sort of thing costs the Brine and the Vitrine about half as much Glow. Whoever changes `sg-harvest` changes this.
- **The Vitrine** pay for shards only. A pair is worth its two shards and a bit more, because the health is in one body and it leaves a shard behind.
  An Aurora is the cheapest giant and the weakest, and needs the dearest building.
- **The Brine** look a little weak in the tables: the tables know no wet ground, no healing at high tide and no Elders (+80 % health, +45 % damage).
  Their buildings cost 50 less because each one uses up a Siphon.
- **The Rigfolk** look a little dear: the tables know neither the crew that climbs out nor the wreck that starts again.
- **Flyers** are weak for their price against whoever can shoot up, and nobody can shoot up with everything.
- **Siege** (Piledriver 12 tiles, Nautilus 10, Sunlance 8.5) stands at least 2 tiles further off than any tower shoots (6 to 6.5). The Piledriver is nothing
  without legs down, and nothing nearer than 3 tiles.

## Who comes when
Straight for it, without any other fighter, from 5 workers and 50 salt; with a real army beside it, one to two minutes later.

| | Rigfolk | Brine | Vitrine |
|---|---|---|---|
| First fighter | Rivet 1:18 | Nipper 1:00, if nothing goes wrong; the next tide is at 1:50 | Flint 1:13 |
| Siege | Piledriver 4:29 | Nautilus 4:00 | Sunlance 3:02 |
| Flyer | Gull 4:10 | Puffer 4:00 | Flare 3:02 |
| Giant | Old Bertha 7:09 | Leviathan 6:25 | Aurora 4:26, Rose Window 5:51 |

## Tech
```
Rigfolk   Yard - Crew Hall (Rivet, Torcher) -+- Garage (Skipjack, Dozer, Boxcar) -+- Slipway (Piledriver, Kettle; Old Bertha: Foundry + Signal Wagon)
                                             |                                    +- Air Mast (Gull; Dredger: Foundry)
                                             +- Foundry (upgrades; Lookout, Hoist) +- Signal Wagon (Bosun) +- Nailpost
Brine     Wellspring - Brood Pool (Nipper, Snapper, Urchin) -+- Grotto (Volteel, Courser, Bulwark; Angler: Altar) -+- Abyss (Nautilus; Inkweaver: Altar)
                                                             |                                                     +- Drift Nest (Puffer, Manta, Lantern)
                                                             +- Moon Altar (upgrades)  +- Stinger                  Leviathan: Abyss + Altar + Drift Nest
Vitrine   Great Lens - Kiln (Flint, Glint, Gloss) -+- Crucible (Pyre, Bastion, Viridian, Amaranth; upgrades) - Atelier (Facet, Kaleido; Sunlance, Flare)
                                                   +- Oculus                                                 - Basilica (Rose Window, Aurora)
```
Hidden ones never come before an answer to them can stand: Signal Wagon, Stinger and Oculus need only the first army building.

## The net of counters
| | Beats | Fears |
|---|---|---|
| **Rivet** | Glint, Volteel, Puffer: cheap and shoots at everything | Nipper swarms, Urchin, Bulwark, Pyre |
| **Torcher** | everything Soft and near: Nipper, Snapper, Flint | Bulwark, Pyre, flyers |
| **Lookout** | everything Hard: Bulwark, Courser, Bastion, Sunlance | whoever reaches her: Nipper, Urchin, Flint |
| **Skipjack** | workers, Volteel, Glint | Bulwark, Gloss, Snapper |
| **Dozer** | Nipper, Courser, Gloss; stands in front of the others | Snapper, Glint, flyers |
| **Hoist** | one dear unit in the back row, once a minute | an honest fight |
| **Piledriver** | buildings, groups that stand still | Courser, Amaranth, everything near |
| **Kettle** | every flyer | everything on the ground |
| **Gull** | lonely siege, whoever cannot shoot up | Snapper, Volteel, Glint |
| **Dredger** | buildings, crowds, whoever cannot shoot up | every flyer that fights, Snapper, Glint |
| **Old Bertha** | Leviathan, groups | Angler, Sunlance, flyers |
| **Nipper** | Rivet, Lookout, Glint, Gloss | Torcher, Pyre, Dozer |
| **Snapper** | everything Hard and slow: Dozer, Gloss, Sunlance; flyers | Torcher, Flint, Lookout |
| **Urchin** | crowds of Soft ones: Rivet, Flint, Glint | Pyre, Bastion, a single brave Rivet in front |
| **Volteel** | groups, Gull, Kettle | Torcher, Skipjack, Flint |
| **Courser** | archers, siege, casters: it leaps to the back row | Dozer, Lookout, Pyre |
| **Bulwark** | Rivet, Torcher, Skipjack, Flint | Lookout, flyers, being walked past |
| **Angler** | Old Bertha, Aurora, anything dear, once | detectors, Pyre, flyers |
| **Inkweaver** | makes long arms short: Lookout, Glint, Piledriver | an honest fight |
| **Nautilus** | towers, buildings, Rivets that stand still | Dozer, Flint, flyers |
| **Puffer** | those who cannot shoot up; the cloud also flyers | Rivet, Kettle, Glint |
| **Manta** | those who cannot shoot up, other Soft flyers | Kettle, Gull, Aurora |
| **Leviathan** | groups; swallows one dear enemy that is not Huge | Sunlance, Old Bertha, flyers |
| **Flint** | Rivet, Lookout, Snapper, Volteel: Soft shooters once it is near | Torcher, Urchin, Bulwark |
| **Glint** | Hard ones and flyers: Dozer, Gull, Dredger | Nipper, Skipjack, Rivet |
| **Gloss** | Skipjack, Courser; whoever is slowed cannot flee | Torcher, Snapper, Lookout |
| **Pyre** | swarms: Nipper, Rivet, Urchin, Courser | flyers, distance; the Bulwark holds it up |
| **Sunlance** | giants, whole columns in a line | Lookout, Snapper, everything quick |
| **Bastion** | Rivet, Torcher, Nipper; and all shots while open | Lookout, Dozer, Snapper: walk in and hit |
| **Flare** | workers, whoever cannot shoot up | Kettle, Manta, Volteel, Rivet, towers |
| **Viridian** | nobody, but its friends beat everybody | everybody |
| **Amaranth** | lonely siege, workers, casters | detectors, Rivet groups, Angler |
| **Aurora** | swarms, Rivets, flyers; the first Sweep comes 50 seconds after it is made | Leviathan, the bite of an Angler, siege |
| **Rose Window** | the ground, small flyers | Kettle, Volteel, Lookout, Rivet, Snapper |

## Upgrades
Seven for each people: damage (+17 % a level) and armour (+1 a level) for ground and air, three levels, each further level half as dear again; and three with
a character of their own.

| Rigfolk (Foundry) | Brine (Moon Altar) | Vitrine (Crucible) |
|---|---|---|
| Longer Cables: the Hook reaches 10 tiles instead of 7 | Deeper Tides: high tide 30 s instead of 20, for everybody | Thicker Lead Lines: a shard keeps 70 % instead of 40 % |
| Greased Hinges: buildings fold in half the time | Deeper Springs: wet ground 2 tiles further | Quick Shutters: Focus changes in 1 s instead of 4 |
| Taller Tower: Piledriver +1.5 tiles | Sideways Is Faster: Nipper +15 % speed | Wider Rings: Glint +1 tile |

## Tables
Damage a second is before armour; in brackets against the body named. Reach and speed in tiles (2 m). Price and room of fused ones are those of their shards.
The speed of a building is that of its wagon. An Urchin strikes only once.

### Rigfolk
| | Salt / Glow | Room | Time | Body | Health | Armour | Damage a second, reach | Speed | Needs |
|---|---|---|---|---|---|---|---|---|---|
| Mule | 50 / 0 | 1 | 12 s | Hard | 60 | 0 | 5.0, 0.3 tiles, ground | 2.8 |  |
| Rivet | 50 / 0 | 1 | 14 s | Soft | 55 | 0 | 8.5, 4.0 tiles, both | 2.3 |  |
| Torcher | 50 / 20 | 1 | 16 s | Soft | 75 | 1 | 10.0 (17.7 Soft), 1.7 tiles, ground splash | 2.4 |  |
| Lookout | 75 / 30 | 2 | 22 s | Soft | 60 | 0 | 13.6 (24.5 Hard), 8.0 tiles, both | 2.2 | Foundry |
| Skipjack | 75 / 0 | 2 | 18 s | Hard | 85 | 0 | 7.7 (14.4 Soft), 3.5 tiles, ground | 4.8 |  |
| Dozer | 150 / 25 | 3 | 28 s | Hard | 260 | 3 | 14.2 (22.8 Hard), 0.4 tiles, ground splash | 2.2 |  |
| Hoist | 100 / 60 | 2 | 24 s | Hard | 200 | 1 | 11.2, 0.8 tiles, ground splash | 2.6 | Foundry |
| Piledriver | 150 / 100 | 3 | 40 s | Hard | 150 | 1 | 14.6 (30.0 Building), 12.0 tiles, ground splash set | 2.1 |  |
| Boxcar | 100 / 25 | 2 | 24 s | Hard | 210 | 2 | - | 3.3 |  |
| Kettle | 125 / 50 | 3 | 28 s | Hard | 230 | 2 | 15.4, 6.5 tiles, air splash<br>6.8, 0.3 tiles, ground | 2.3 |  |
| Gull | 90 / 40 | 2 | 22 s | Hard | 105 | 0 | 10.0 (15.0 Soft), 3.5 tiles, both | 4.5 |  |
| Dredger | 200 / 125 | 4 | 38 s | Hard | 280 | 2 | 17.6 (32.9 Building), 0.3 tiles, ground splash | 2.0 | Foundry |
| Bosun | 100 / 75 | 2 | 28 s | Soft | 110 | 1 | 5.3, 2.5 tiles, ground | 2.4 | Signal Wagon |
| Old Bertha | 450 / 325 | 8 | 110 s | Huge | 760 | 4 | 17.8 (32.1 Huge), 8.0 tiles, ground splash<br>15.0, 5.0 tiles, ground<br>15.0, 5.0 tiles, ground | 1.6 | Foundry, Signal Wagon |
| Yard | 400 / 0 | 0 | 70 s | 4x4 | 1500 | 2 | - | 0.9 |  |
| Bunkhouse | 100 / 0 | 0 | 20 s | 2x2 | 400 | 1 | - | 1.5 |  |
| Crew Hall | 150 / 0 | 0 | 32 s | 3x3 | 900 | 1 | - | 1.3 |  |
| Garage | 175 / 50 | 0 | 48 s | 3x3 | 1000 | 1 | - | 1.3 | Crew Hall |
| Glow Pump | 75 / 0 | 0 | 20 s | 2x2 | 450 | 1 | - | 1.4 |  |
| Nailpost | 100 / 0 | 0 | 20 s | 1x1 | 300 | 1 | 16.0, 6.5 tiles, both | 1.8 | Crew Hall |
| Foundry | 150 / 25 | 0 | 40 s | 3x3 | 850 | 1 | - | 1.2 | Crew Hall |
| Slipway | 200 / 125 | 0 | 62 s | 3x4 | 1100 | 1 | - | 1.1 | Garage |
| Air Mast | 175 / 100 | 0 | 60 s | 3x3 | 850 | 1 | - | 1.2 | Garage |
| Signal Wagon | 125 / 50 | 0 | 32 s | 2x2 | 450 | 1 | - | 1.6 | Crew Hall |

### Brine
| | Salt / Glow | Room | Time | Body | Health | Armour | Damage a second, reach | Speed | Needs |
|---|---|---|---|---|---|---|---|---|---|
| Siphon | 50 / 0 | 1 | 12 s | Soft | 45 | 0 | 4.0, 2.0 tiles, ground | 2.6 |  |
| Nipper | 25 / 0 each | 1 | 10 s | Soft | 32 | 0 | 6.3, 0.2 tiles, ground | 3.5 |  |
| Snapper | 75 / 0 | 2 | 18 s | Soft | 88 | 0 | 9.0 (15.4 Hard), 4.5 tiles, both | 2.5 |  |
| Urchin | 50 / 15 | 1 | 14 s | Soft | 60 | 1 | 35.0 (55.0 Soft), 0.3 tiles, ground splash | 3.6 |  |
| Volteel | 100 / 25 | 2 | 22 s | Soft | 115 | 0 | 10.8, 4.2 tiles, both jumps | 3.2 |  |
| Courser | 100 / 15 | 2 | 22 s | Hard | 150 | 1 | 12.7 (20.9 Soft), 0.3 tiles, ground | 4.2 |  |
| Bulwark | 125 / 15 | 3 | 28 s | Hard | 310 | 2 | 11.4, 0.5 tiles, ground splash<br>6.2, 0.3 tiles, ground set | 2.0 |  |
| Angler | 75 / 35 | 2 | 24 s | Soft | 140 | 1 | 22.2 (38.8 Huge), 1.0 tiles, ground set<br>13.6, 0.3 tiles, ground | 2.6 | Moon Altar |
| Inkweaver | 100 / 65 | 3 | 30 s | Soft | 150 | 1 | 13.6, 1.4 tiles, ground | 2.3 | Moon Altar |
| Nautilus | 150 / 55 | 3 | 32 s | Hard | 145 | 1 | 10.0 (22.6 Building), 10.0 tiles, ground splash | 1.8 |  |
| Puffer | 75 / 25 | 2 | 22 s | Soft | 115 | 0 | 6.6, 3.0 tiles, ground | 2.9 |  |
| Manta | 125 / 30 | 3 | 26 s | Soft | 130 | 0 | 14.5 (20.9 Soft), 1.5 tiles, both splash | 4.5 |  |
| Lantern | 100 / 35 | 2 | 26 s | Soft | 155 | 0 | - | 3.0 |  |
| Leviathan | 400 / 240 | 8 | 110 s | Huge | 820 | 3 | 24.2, 0.9 tiles, ground splash | 1.8 | Moon Altar, Drift Nest |
| Wellspring | 350 / 0 | 0 | 70 s | 4x4 | 1400 | 1 | - | - |  |
| Kelp Bed | 75 / 0 | 0 | 18 s | 2x2 | 350 | 0 | - | - |  |
| Reef | 0 / 0 | 0 | 8 s | 1x1 | 180 | 0 | - | - |  |
| Brood Pool | 100 / 0 | 0 | 26 s | 3x3 | 750 | 0 | - | - |  |
| Grotto | 125 / 30 | 0 | 46 s | 3x3 | 900 | 1 | - | - | Brood Pool |
| Abyss | 150 / 75 | 0 | 60 s | 3x3 | 900 | 1 | - | - | Grotto |
| Drift Nest | 125 / 60 | 0 | 56 s | 3x3 | 700 | 0 | - | - | Grotto |
| Vent Bloom | 50 / 0 | 0 | 18 s | 2x2 | 400 | 0 | - | - |  |
| Tidespire | 40 / 0 | 0 | 16 s | 1x1 | 240 | 0 | - | - |  |
| Stinger | 60 / 0 | 0 | 20 s | 1x1 | 270 | 1 | 13.6, 6.0 tiles, both | - | Brood Pool |
| Moon Altar | 100 / 30 | 0 | 40 s | 3x3 | 700 | 0 | - | - | Brood Pool |

### Vitrine
| | Salt / Glow | Room | Time | Body | Health | Armour | Damage a second, reach | Speed | Needs |
|---|---|---|---|---|---|---|---|---|---|
| Gleaner | 50 / 0 | 1 | 12 s | Soft | 30 + 20 | 0 | 4.5, 2.2 tiles, ground | 2.8 |  |
| Flint | 75 / 0 | 2 | 20 s | Soft | 60 + 32 | 0 | 12.6 (16.8 Soft), 0.3 tiles, ground | 3.2 |  |
| Glint | 75 / 15 | 2 | 20 s | Soft | 42 + 32 | 0 | 10.0 (19.1 Hard), 5.5 tiles, both | 2.7 |  |
| Gloss | 75 / 15 | 2 | 20 s | Hard | 90 + 65 | 2 | 8.1, 0.4 tiles, ground | 2.5 |  |
| Pyre | 150 / 0 | 4 | fused | Hard | 160 + 72 | 1 | 11.2 (16.8 Soft), 0.5 tiles, ground splash | 2.6 | Crucible |
| Sunlance | 150 / 30 | 4 | fused | Hard | 95 + 65 | 0 | 12.8 (25.0 Huge), 8.5 tiles, ground line | 2.2 | Crucible, Atelier |
| Bastion | 150 / 30 | 4 | fused | Hard | 190 + 140 | 2 | 8.6, 0.9 tiles, ground splash<br>5.2, 1.2 tiles, ground splash set | 2.0 | Crucible |
| Flare | 150 / 15 | 4 | fused | Soft | 60 + 32 | 0 | 7.8 (12.1 Soft), 1.2 tiles, both splash | 4.5 | Crucible, Atelier |
| Viridian | 150 / 30 | 4 | fused | Soft | 120 + 65 | 0 | 10.9, 4.5 tiles, ground | 2.7 | Crucible |
| Amaranth | 150 / 15 | 4 | fused | Soft | 90 + 50 | 0 | 21.8 (36.3 Soft), 0.3 tiles, ground | 3.5 | Crucible |
| Aurora | 225 / 30 | 6 | fused | Huge | 200 + 110 | 2 | 11.5, 5.0 tiles, both line | 2.2 | Crucible, Basilica |
| Facet | 40 / 10 | 1 | 16 s | Soft | 28 + 22 | 0 | 5.4, 3.5 tiles, ground | 4.6 |  |
| Kaleido | 75 / 45 | 2 | 28 s | Soft | 70 + 60 | 0 | 10.8, 5.5 tiles, ground | 2.5 |  |
| Rose Window | 375 / 230 | 8 | 110 s | Huge | 310 + 180 | 2 | 15.0, 5.5 tiles, both splash jumps | 1.7 |  |
| Great Lens | 400 / 0 | 0 | 70 s | 4x4 | 850 + 550 | 1 | - | - |  |
| Heliostat | 100 / 0 | 0 | 18 s | 2x2 | 220 + 180 | 0 | - | - |  |
| Kiln | 150 / 0 | 0 | 40 s | 3x3 | 500 + 350 | 1 | - | - |  |
| Mirror | 75 / 0 | 0 | 14 s | 1x1 | 160 + 140 | 0 | - | - |  |
| Still | 75 / 0 | 0 | 20 s | 2x2 | 260 + 200 | 0 | - | - |  |
| Oculus | 125 / 0 | 0 | 22 s | 1x1 | 140 + 140 | 1 | 16.3, 6.5 tiles, both | - | Kiln |
| Crucible | 150 / 45 | 0 | 52 s | 3x3 | 550 + 350 | 1 | - | - | Kiln |
| Atelier | 150 / 60 | 0 | 56 s | 3x3 | 500 + 330 | 1 | - | - | Crucible |
| Basilica | 275 / 180 | 0 | 110 s | 4x4 | 750 + 550 | 1 | - | - | Crucible, Atelier |

## Paper fights
Two groups of the same price (900) meet on an open field: what the winner has left, in percent; negative when the column wins. No abilities, tide, wet ground,
shells, leaps, domes, retreats or wrecks. Whoever cannot shoot up loses to every flyer, so read those columns with that in mind.

```
           nipper snappe urchin   volt course bulwar angler inkwea nautil puffer  manta leviat   mean
     rivet    -39     37    -46     42     24    -61     42     92    -59     79    -22    -48      3
   torcher     89     64    -11     52     46    -40     36     94      6   -100   -100    -45      7
   lookout    -75    -57    -45    -22     49     42    -38     85     14     41    -21     -1     -2
  skipjack    -24    -41      0     51      8    -61     33     92     19   -100   -100    -56    -14
     dozer     60    -50     27      1     57    -18    -39     76     71   -100   -100      9      0
     hoist     13    -59      7    -47    -24    -61    -71     70     59   -100   -100    -41    -29
piledriver    -11     15     15     12    -60    -65    -16      0     49   -100   -100    -70    -27
    kettle    -86    -91     17    -78    -64    -83    -87     40     66     80     65    -61    -23
      gull    100    -78    100    -44    100    100    100    100    100    100     18    100     66
   dredger    100    -71    100    -28    100    100    100    100    100      0   -100    100     50
  landship     77     48     55     75     48     14    -79     82     48   -100   -100     61     19
      mean     18    -25     19      1     25    -12     -1     75     43    -27    -60     -4

            flint  glint  gloss   pyre sunlan bastio  flare viridi amaran aurora rosewi   mean
     rivet    -36     66     45    -74     41    -56     62     79     69      2     37     21
   torcher     69     68     58    -63     18    -27   -100     81     81    -32   -100      4
   lookout    -61      8     81    -46     65     49     51     48    -17     -6     61     21
  skipjack     26     49    -31    -71     25    -57   -100     84     85    -11   -100     -9
     dozer      6    -13     61     -2     39     44   -100     64     53     38   -100      8
     hoist    -40    -52    -21    -57     30    -22   -100     42     -9    -20   -100    -31
piledriver    -48     42    -41    -58     43    -64   -100     56    -48     28   -100    -26
    kettle    -83    -81    -73    -82    -38    -65     91    -21    -50    -48     65    -35
      gull    100    -58    100    100    100    100     57    100    100    -50     -6     58
   dredger    100    -84    100    100    100    100   -100    100    100     -7   -100     37
  landship     41     45     58     16    -68     56   -100     71     57     69   -100     13
      mean      6      0     30    -21     32      5    -39     64     38     -3    -49

            flint  glint  gloss   pyre sunlan bastio  flare viridi amaran aurora rosewi   mean
    nipper    -27     70     66    -91    -72    -68   -100     83     72    -54   -100    -20
   snapper    -49     61     70    -49     59     32     56     75     66     51     46     38
    urchin     37     36    -14    -34     -2    -40   -100     24     50    -28   -100    -15
      volt    -46     47      7    -53     37     -5     64     66     19     50      8     17
   courser    -31      8    -29    -64     22    -37   -100     70     64     13   -100    -16
   bulwark     41     30     56      8     64     48   -100     76     67     39   -100     20
    angler    -26     65     57    -39     55     17   -100     74     77     78   -100     14
 inkweaver    -89    -74    -79    -90    -69    -75   -100    -61    -78    -79   -100    -81
  nautilus    -64    -29    -61    -71     -6    -76   -100     -4    -65    -13   -100    -53
    puffer    100    -19    100    100    100    100   -100    100    100    -31   -100     40
     manta    100     46    100    100    100    100     69    100    100    -44     17     71
 leviathan     25     40     36     -8    -46     26   -100     35     12     25   -100     -5
      mean     -2     23     25    -24     20      1    -59     53     40      0    -69
```

## Real fights
The same question put to the real simulation (`match --net`: leaps, domes, sweeps and bites included): the three each one beats most clearly, and the
three it fears most. 100 is unhurt. Left out: Bosun and Piledriver as opponents, and everything above 90, which is mostly flyers over those who cannot
shoot up. "Nobody" therefore means: nobody but flyers, or nobody without friends beside it. Casters and siege are not meant to win alone.
Measured at 17:36 on 22 December, just before the Lookout got a little less (health 65 -> 60, harpoon 32 every 2.1 s -> 30 every 2.2 s)
and before all bodies were made wider (`pace`, second number). Wider bodies suffer less from splash: measure again before the next change.

| | Beats | Loses to |
|---|---|---|
| rivet | inkweaver +78, angler +60, puffer +57 | bastion -82, pyre -63, leviathan -42 |
| torcher | inkweaver +87, nipper +85, angler +82 | leviathan -64, pyre -58, sunlance -49 |
| lookout | bastion +75, inkweaver +71, bulwark +52 | amaranth -83, facet -58, flint -55 |
| skipjack | inkweaver +83, angler +72, viridian +63 | rosewindow -87, manta -82, puffer -79 |
| dozer | nautilus +88, inkweaver +71, courser +71 | leviathan -64, snapper -31, amaranth -22 |
| hoist | nautilus +49, inkweaver +46, nipper +29 | leviathan -82, pyre -66, snapper -65 |
| piledriver | nobody | inkweaver -89, snapper -59, glint -54 |
| kettle | puffer +80, manta +70, rosewindow +63 | bulwark -82, kaleido -82, snapper -79 |
| gull | puffer +72 | aurora -51, snapper -51, glint -48 |
| dredger | viridian +86, sunlance +79 | flare -89, glint -78, snapper -49 |
| bosun | nobody | facet -88, volt -88, angler -86 |
| landship | nipper +69, nautilus +67, inkweaver +56 | sunlance -76, amaranth -30, pyre -22 |
| nipper | kettle +66, glint +56, viridian +45 | pyre -88, torcher -85, bastion -82 |
| snapper | kettle +79, hoist +65, gloss +57 | torcher -58, amaranth -55, flint -48 |
| urchin | glint +61, flint +54, lookout +49 | landship -40, bastion -27, aurora -25 |
| volt | kettle +71, rosewindow +51, gull +47 | bastion -74, amaranth -61, pyre -49 |
| courser | kettle +64, viridian +55, facet +42 | dozer -71, pyre -68, bastion -54 |
| bulwark | kettle +82, hoist +63, skipjack +57 | glint -66, pyre -57, lookout -52 |
| angler | kettle +56 | torcher -82, pyre -76, sunlance -75 |
| inkweaver | nobody | torcher -87, pyre -86, sunlance -84 |
| nautilus | nobody | bastion -88, dozer -88, landship -67 |
| puffer | skipjack +79 | kettle -80, gull -72, flare -61 |
| manta | skipjack +82, flare +54, lookout +41 | kettle -70, aurora -45, rivet -21 |
| leviathan | hoist +82, kaleido +81, aurora +76 | sunlance -56, landship -50, rosewindow -33 |
| flint | inkweaver +82, kettle +75, angler +66 | leviathan -67, torcher -58, bulwark -56 |
| glint | dredger +78, kettle +76, bulwark +66 | torcher -61, urchin -61, leviathan -60 |
| gloss | kettle +78, inkweaver +67, angler +46 | leviathan -70, dozer -66, snapper -57 |
| pyre | nipper +88, inkweaver +86, kettle +78 | nobody |
| sunlance | inkweaver +84, landship +76, angler +75 | dredger -79, lookout -36, skipjack -32 |
| bastion | nautilus +88, rivet +82, nipper +82 | lookout -75, leviathan -63, dozer -44 |
| flare | dredger +89, skipjack +75, puffer +61 | manta -54, kettle -44, rivet -21 |
| viridian | kettle +56, angler +53, inkweaver +51 | dredger -86, torcher -64, skipjack -63 |
| amaranth | lookout +83, kettle +73, angler +71 | skipjack -36, urchin -33, bulwark -32 |
| aurora | kettle +61, inkweaver +60, nipper +53 | leviathan -76 |
| facet | inkweaver +70, kettle +67, lookout +58 | leviathan -71, torcher -63, dozer -60 |
| kaleido | kettle +82, inkweaver +70, angler +45 | leviathan -81, skipjack -61, torcher -54 |
| rosewindow | skipjack +87, leviathan +33 | kettle -63, volt -51, lookout -45 |

## Whole games
Equal computer players (`even`), `twinbay`, both sides of the map, seeds 1 to 6 each way: 12 games a pairing, 30 minutes at most. 12 games are few: 8 to 4 can be
chance, 12 to 0 cannot.

| | 17:23 | 17:46 |
|---|---|---|
| Rigfolk : Brine (undecided) | 7 : 4 (1) | **0 : 12** |
| Rigfolk : Vitrine | 7 : 5 | 3 : 7 (2) |
| Brine : Vitrine | 9 : 3 | **10 : 1** (1) |
| Salt a minute: Rigfolk, Brine, Vitrine | 1336, 1257, 1092 | 1178, 2055, 1648 |
| Mean of Aurora, Flare, Rose Window in `--net` | +93, +76, +75 | +29, +59, +57 |

The Brine do not win by their units: in `--net` they are a little behind the Vitrine (-12) and a little ahead of the Rigfolk (+7), as before. They win by
**income**, +63 % between the two builds, while the Rigfolk lost 12 %. `sg-harvest` and `sg-mind`
both changed in between, and which of them did it is not known yet. Settle that first; dearer Brine units would only hide it.
Weak in `--net` in both builds: Kettle on the ground, Hoist, Angler, Inkweaver, Nautilus. The first two and the Inkweaver have other work; look at Angler and Nautilus.

### 17:59, after Reef income was cut by a sixth and the Gleaner's by a tenth
`match --level twinbay --games 10 --seed 1 --minutes 25 --skills even,even`: Rigfolk:Brine 5:5 (12:24 on average), Brine:Vitrine 5:5 (12:51),
Rigfolk:Vitrine 1:7 and two without a winner (14:09). No game with a fault. Open: the Rigfolk against the Vitrine; one side only, one map.

## Corners and pairs (30 December)
Counted by `trial/net` (`corner`: two equal peoples in both corners, 200 wars each) and by `match` (two different peoples, 40 wars a map and
order, so 80 for each pair and map, both corners). Seat 0 is the north-west corner on the maps with fixed corners. `dice` draws its coast by seed,
and `match` gives it four seats, so it is counted with four people, not as one against one. Shares count wins; a war with nobody winning is left out.

**Equal peoples, first corner against second.** Measured after the three fixes of this day (the main building faces the middle, new units leave
towards the middle, two computers think in turn). `trial/net/src/bin/turn.rs` names the first difference of a mirrored war.

| Map | Rigfolk | Brine |
|---|---|---|
| twinbay | 90 : 103 | 97 : 103 |
| saltflats | 115 : 85 | 71 : 127 |
| visiting | 94 : 106 | not counted |
| elbow | 95 : 105 | not counted |
| hightable | 114 : 84 | not counted |
| dice (coast by seed; the west side won) | 100 : 100 (west 118 : 82) | 95 : 104 (west 87 : 112) |

Before the fixes, 60 wars: Rigfolk on twinbay 39 : 19. Still open: the first corner wins about 58 % of Rigfolk wars on saltflats and hightable
(115 : 85 and 114 : 84, about 2 standard deviations each); the second corner wins 64 % of Brine wars on saltflats (71 : 127, about 4 standard deviations); the west side wins on dice (118 of 200, about 2.5 standard
deviations). Not explained yet. A second look on 30 December re-ran two seats of the fixed-corner maps and got the same numbers as before (saltflats
25 : 15 of 40 for the Rigfolk in the north-west; hightable 25 : 15 of 40 for the same).

**Pairs, both corners, 80 wars each** (first people : second people; north-west : south-east corner):

| Map | Pair (80 wars: both corners) | first people : second | north-west corner : south-east corner | nobody | games with a BROKEN line |
|---|---|---|---|---|---|
| twinbay | Rigfolk against Brine | 37 : 42 | 26 : 53 | 1 | 0 |
| twinbay | Rigfolk against Vitrine | 29 : 48 | 48 : 29 | 3 | 3 |
| twinbay | Brine against Vitrine | 24 : 52 | 44 : 32 | 4 | 2 |
| saltflats | Rigfolk against Brine | 44 : 36 | 36 : 44 | 0 | 1 |
| saltflats | Rigfolk against Vitrine | 46 : 32 | 35 : 43 | 2 | 1 |
| saltflats | Brine against Vitrine | 55 : 24 | 35 : 44 | 1 | 6 |
| visiting | Rigfolk against Brine | 33 : 47 | 37 : 43 | 0 | 1 |
| visiting | Rigfolk against Vitrine | 27 : 53 | 45 : 35 | 0 | 0 |
| visiting | Brine against Vitrine | 37 : 41 | 47 : 31 | 2 | 1 |
| elbow | Rigfolk against Brine | 43 : 36 | 42 : 37 | 1 | 0 |
| elbow | Rigfolk against Vitrine | 37 : 39 | 27 : 49 | 4 | 3 |
| elbow | Brine against Vitrine | 28 : 49 | 32 : 45 | 3 | 3 |
| hightable | Rigfolk against Brine | 32 : 48 | 58 : 22 | 0 | 0 |
| hightable | Rigfolk against Vitrine | 48 : 30 | 60 : 18 | 2 | 1 |
| hightable | Brine against Vitrine | 31 : 48 | 52 : 27 | 1 | 1 |

Dice with four seats (two of each people, 40 games per order): Rigfolk 25 : Brine 52, Rigfolk 41 : Vitrine 29, Brine 45 : Vitrine 26. Nobody won in 3, 10
and 9 of the 80 games.

Uneven pairs (20 or more wins apart in 80, about 3 standard deviations or more): Brine against Vitrine on saltflats (55 : 24 for the Brine) and on twinbay
(52 : 24 for the Vitrine); Rigfolk against Vitrine on visiting (53 : 27 for the Vitrine). Rigfolk against Vitrine on twinbay (48 : 29 for the Vitrine) and the
three hightable pairs are about 2 standard deviations apart at most, so they are not counted as uneven. Computers are not people: these show only the big
things, and the peoples are not tuned here.

Hightable is a corner map in pairs, not a people map. The north-west corner won 58 of 80 Rigfolk against Brine games, 60 of 78 Rigfolk against Vitrine and
52 of 79 Brine against Vitrine. Counted again with `match --level hightable --seed 1 --minutes 30 --skills even,even --games 40 --brief` in both seat orders
(`--peoples rig,brine`, then `brine,rig`): Rigfolk won 25 of 40 in the north-west and 7 of 40 in the south-east, and the Brine won 33 of 40 in the north-west
and 15 of 40 in the south-east. So the Brine's edge on hightable is the corner. Not explained yet.

A BROKEN line (a unit stands still with an order for 40 s) came in some games, in every pair. The untouched code of 71ce31c gives the same kind of line
for `saltflats seed 17` (Brine against Rigfolk), so it is not new.

## Corners: the steady lead and its first cause (30 December, lane `mp-corner2`)
Two equal computers of one people, 200 wars a line (`trial/net` `corner`; seat 0 is the north-west corner on the fixed-corner maps, and the
first number is seat 0's wins). Binomial p values are two-sided at 50 % and rounded. Baseline is `main` at `7c0fda5`.

| Line | Baseline | Way out tried (M1, dropped) | M1 and idle look (M2, dropped too) |
|---|---|---|---|
| saltflats, Rigfolk | 115 : 85 (p 0.03) | 112 : 88 (p 0.09) | 107 : 93 (p 0.32) |
| hightable, Rigfolk | 114 : 84 (p 0.03) | 120 : 79 (p 0.004) | 130 : 70 (p < 0.001) |
| saltflats, Brine | 71 : 127 (p < 0.001) | 71 : 127 (p < 0.001) | 87 : 113 (p 0.07) |
| dice, Rigfolk (west won) | 100 : 100 (west 118, p 0.01) | 98 : 102 (west 108) | 104 : 96 (west 102) |
| dice, Brine (west won) | 95 : 104 (west 87) | 95 : 104 (west 87) | 107 : 91 (west 87) |

Not counted: Vitrine on saltflats (the baseline run was stopped by the time limit of the background job before it finished). The counts
are deterministic: the same binary gives the same war for the same seed, checked on seeds 1 to 3.

*The counts of seeds 1 to 200 did not hold on fresh seeds; the way-out fix was dropped. See the review at the end of this section.*

**What was found.**
- `turn` now has a switch (trial only, `sg_sim::step_together`, `sg_mind::step_turns`) that lets both computers think in the same ticks, and
  `turn grow` runs 100 seeds with it: every 30 s the north-west player minus its turned twin in income (salt and glow gathered), army,
  buildings and stock, the mean over the seeds and its t value. The mirror is checked at every tick.
- With the switch, the first difference is the same in all 100 seeds of saltflats Rigfolk: at tick 242 (12 s) a new worker of the north-west
  player leaves the way out on another tile than its twin. Cause: `sg-base/src/exit.rs` sorts the ways out by (score, tile); a tile and its
  twin tie by construction (both are the same distance from the middle), so the lower tile wins. Tried (M1, dropped in the review): ties were broken by the side of
  the line from the building to the aim, which a half turn keeps. After it the first difference is at tick 259 (13 s) in all 100 seeds: a
  walker's side step, which `sg-walk` takes from the unit id (`steer.rs:210`, `plan.rs:330`). Not mended here (another lane's files).
- **The first quantity with a steady lead is income, and it is the north-west player's.** Before the mend it was behind until about 5 min
  (t -8 at 2 min, -4 at 3 min; at 30 s t -73) and ahead from 330 s (t 8.3); by 24 min +2965 salt and glow (t 4.5). With M1 and M2 it is
  ahead from about 6 to 7 min (420 s: +673, t 9.8) and at 21 min +3295 (t 5.1). Army follows from about 9.5 min (t 2.8 at 570 s), buildings
  from about 11 min (t 3.6 at 660 s).
- **The player number does not decide it** (checked, `turn grow saltflats 100 30 rig swap`): the north-west start is given to player 1
  instead of 0. The lead stays: +550 at 7 min (t 7.4), +2536 at 21 min (t 3.8). Unit ids are not swapped, so the lower ids still belong to the
  north-west start. Whether the lower ids decide it is not tested: that needs the ids renumbered.
- Rigfolk on saltflats is the line that was measured; Brine and the other maps were not run through `turn grow`.
- The map itself is a half turn: `mirror` now compares the middles of the starts (a start is the middle of its building, in tiles) and the
  build test `every_map_for_two_or_four_is_a_half_turn_of_itself` checks it for all 2 and 4 seat maps. Before, one start was one tile off in
  both axes only because it was compared as an anchor. No start, field or tile was moved.

**Tried and dropped:** the way out only changes the first difference; the first difference then moves to the walker and the look of
idle workers. Looking by the birth tick (`sg-harvest/src/idle.rs:33`, M2) was kept on the lane and taken out at the merge (see the review): it is the same for both twins, and the lines it moves
were closer to even on seeds 1 to 200 (saltflats Brine 71 : 127 to 87 : 113; not so on fresh seeds, see the review), except hightable (120 : 79 to 130 : 70, which is not beyond chance by a two
sample test, z about 1.0, but it moved the wrong way). Hightable is the line to watch.

**Tie table** (engine-free crates; "favours" is which corner a tie or rounding leans to, "NW" meaning low tile coordinates or the lower unit
id, which is player 0 on the fixed-corner maps; "per unit" means the choice is 50/50 per unit, so it breaks the mirror but not the balance on
average). Status: mended, open, or checked.

| Where | Tie or rounding | Favours | Status |
|---|---|---|---|
| `sg-base/src/exit.rs:52` | ways out sorted by (score, tile); twins tie | the lower tile of the pair | tried in M1, dropped in the review (fresh seeds) |
| `sg-harvest/src/idle.rs:33` | look every LOOK ticks by `tick + id` | phase per unit, not a side | M2 (by birth tick) tried, not kept: no measured effect |
| `sg-walk/src/steer.rs:210, 213, 365, 370, 386`; `plan.rs:240, 330` | side of a step by id parity or `id % 5`; think phase by id | per unit | open (walk lane); first difference after M1 |
| `sg-fight/src/aim.rs:180` | aim shift from a hash of both ids | per pair | open, neutral on average |
| `sg-fight/src/think.rs:86`, `orders.rs:128`, `settle.rs:300, 302`, `blow.rs:43`; `sg-rig/src/mend.rs:56, 63, 150`, `wagon.rs:76, 231`, `wreck.rs:95`; `sg-brine/src/clouds.rs:26, 42`, `hunt.rs:97`, `life.rs:28, 37, 54`, `set.rs:97`; `sg-base/src/build.rs:108`; `sg-harvest/src/beam.rs:125` | schedules `(tick + id) % N` | phase per unit | open, same kind as idle.rs |
| `sg-sim/src/obey.rs:88`, `obey.rs:156` | `min_by_key((jobs, dist2, id))`: ties to the lower id | NW (player 0's units are older) | open |
| `sg-sim/src/tricks.rs:94, 132, 139, 145, 147` | `max_by_key((price, Reverse(id)))`: ties to the lower id | NW | open |
| `sg-sim/src/tricks.rs:104` | `max_by_key(|g| g.1)`: Rust gives the LAST of equal maxima | the higher id, SE | open |
| `sg-fight/src/land.rs:65, 105` | `min_by_key((dist, id))` | NW | open |
| `sg-fight/src/blow.rs:35, 41`; `sg-mind/src/raid.rs:26` | `max_by_key` on ties: the last one | the higher id, SE | open (small) |
| `sg-harvest/src/beam.rs:168` | round tiles round a crystal: `min_by_key((dist2, x, y))` | low x, then low y: the north-west side of a crystal | open |
| `sg-mind/src/tricks/mod.rs:58` | `max_by_key((round, x, y))` | high x, then high y: the south-east side | open |
| `sg-mind/src/army.rs:219` | foe buildings: `min_by_key((tried, score, x, y))` | lower x, then y, for whoever looks | open |
| `sg-maps/src/lib.rs:165` | start clearing: `min_by_key(far)` over tiles in y-major order | the lowest y, then x (north) | open, minor; the mirror of the tiles is exact |
| `sg-harvest/src/reef.rs:81`; `sg-harvest/src/board.rs:108` | ties by tile, or by field id (ids come from the map's scan order) | north first | open, minor |
| `sg-harvest/src/board.rs:95`; `need.rs:35`; `sg-base/src/build.rs:220`; `ask.rs:109`; `sg-sim/src/player.rs:249`; `sg-mind/src/work.rs:71, 141` | `min_by_key(dist)` with no further key: the first of equal ones | list order (creation or scan order) | open, minor |
| `sg-sim/src/rows.rs:86, 101` | `sort_by_key((rank, nr))`, `((side, nr))` | list order | open, minor |
| `sg-contract/src/base.rs:111` `Table::iter`, used by every lane | units are visited in id order: the lower ids first in every system within a tick (claims on a shared field, shots) | NW (see the swap check above) | open: needs renumbered ids to test |
| `sg-mind/src/lib.rs:56` | computers speak in player order; their commands queue in that order | player 0 | the swap check shows it is not the cause |
| `sg-contract/src/world.rs:205`; `sg-base/src/build.rs:215` | `(v - n*ONE/2)/ONE` truncates toward zero | a building on the centre line only | checked: only the centre line |
| `sg-fight/src/land.rs:41` | `(v + 1) / 2` on damage | none: damage is not negative | checked |
| `/` on signed values elsewhere (e.g. `sg-fight/src/settle.rs:155`, `sg-walk/src/steer.rs:386`) | truncation toward zero is odd, so a mirrored value gives the mirrored result | none | checked |

**Open.** Income leads for the north-west player on saltflats from about 6 min, with the player number ruled out. The first causes to test
next: the lower unit ids (renumber the ids of one side in a trial and run `turn grow` again), the id ties of `obey.rs`, `tricks.rs` and `land.rs`
(make them turn by tick, or break them by the side of the own start), and the `(tick + id)` schedules. The walker's side step is the first
difference after the mends and sits in another lane's files.


## Corners: review on fresh seeds (30 December, lane `corner2-review`)
The counts above used seeds 1 to 200, the seeds the mends were chosen on, so they cannot show a mend chosen by luck. This review counts
again on seeds 201 to 600: 400 wars a line (`corner <people> 400 6 <level> 201`; the program takes the first seed as its fifth argument now).
Seat 0 is the north-west corner. Two-sided binomial p values against 50 : 50 (`<` 0.001 where rounded to zero).

| Line, seeds 201 to 600 | Baseline `7c0fda5` | Way out only (M1, `3833b36`) | M1 and idle look (M2, `b2ddf44`) | M2 only (this branch) |
|---|---|---|---|---|
| saltflats, Rigfolk | 212 : 188 (53 %, p 0.23) | 246 : 153 (62 %, p < 0.001) | 245 : 155 (61 %, p < 0.001) | 209 : 191 (52 %, p 0.37) |
| hightable, Rigfolk | 254 : 144 (64 %, p < 0.001) | 250 : 146 (63 %, p < 0.001) | 256 : 141 (65 %, p < 0.001) | 254 : 143 (64 %, p < 0.001) |
| saltflats, Brine | 177 : 220 (45 %, p 0.03) | not run | 182 : 218 (46 %, p 0.07) | 182 : 218 (46 %, p 0.07) |

- **The 200-seed counts were chance.** Saltflats Rigfolk went from 115 : 85 to 107 : 93 on seeds 1 to 200, but on fresh seeds the way-out
  fix gives 246 : 153 against 212 : 188 at baseline (two-sample p 0.01). Hightable Rigfolk is 63 to 65 % for the north-west corner in every
  build, the baseline included, so no mend moved it; the 120 : 79 and 130 : 70 of seeds 1 to 200 were chance too.
- **Decision by the lane's own rule** (keep a mend only if no line is made worse beyond chance): the way-out fix (M1) is dropped, and
  `sg-base/src/exit.rs` is back at `7c0fda5`. It removes a real asymmetry of the mirror, so the owner may still want it back; the cost
  is a line that is 9 points more lopsided on fresh seeds. Without it the first difference of the mirror is the way-out tie again
  (`turn saltflats 1 3 together`: tick 242). A tie-break by the reach along the aim line, on top of M1, gave the same counts on both lines
  and is not kept.
- **The idle look by birth tick (M2) has no measured effect** (saltflats 209 : 191 without M1 and 212 : 188 at baseline; hightable 254 : 143
  against 254 : 144). It was taken out at the merge to main: units made at the start all have birth tick 0 (`sg-contract/src/world.rs:85`), so
  they would all look on the same ticks, where the unit id spreads them.
- **The lines that stay lopsided:** hightable with Rigfolk (north-west 64 %, p < 0.001 in every build) and saltflats with Brine (south-east
  55 %, p 0.03 at baseline and 0.07 with M1 and M2). No mend reached them. Their causes are still open (the list under "Open" above).
- **Mirror on the maps:** `mirror` gives 0 differences on the nine maps for two or four seats (twinbay, saltflats, fourtides, visiting, elbow,
  hightable, dice, neighbours, buffet). The maps `arena` and `showcase` (no seats, computers only) and `chairs` (three seats) show tile
  differences; they cannot be a half turn of themselves with two sides, and the build test leaves them out.
- Not run on fresh seeds: dice (Rigfolk and Brine), Vitrine, and the `turn grow` lead (still measured on seeds 1 to 100 only).

## Hightable: the ties of the building place (30 December, lane `mp-hightable`, review on `hightable-review`)
The question: the north-west corner wins Rigfolk on hightable about 60 % (base), while saltflats and twinbay are even for the same computers. The map is an exact half turn of itself (`maps_are_symmetric` in `sg-maps`). Trial programs in `trial/net`: `corner` (with `swap` and `together` after the seed), `turn grow`, and `layout` (where each side builds, the turned twin next to it, and `trace <from> <to>` of some ticks).

**The result in short.** The tie order of the search for a free place is a cause: with the ties reversed the corner falls from 61 % to 37 % (screens below). A tie order seen from each own start (`own_view`, commit 93d9e7e) looked like a clear gain on seeds 601 to 1000, but on seeds 1001 to 1800 it gives 59.7 % to 56.5 % (p 0.19), and it changes every saltflats game. It did not hold, so it is out of `sg-mind` (`land.rs` is back at the base in the next commit). With the symmetric tie order the corner still wins 56 % to 60 % on hightable, so the tie order is not the whole cause. The trial switches and the layout tool stay.

**Switches tested (trial only, not kept; the code is in no commit).** All for both players, computers in turns as in the game, Rigfolk. Screens on seeds 201 to 400 (200 wars each), base 122 : 77 (61 %).

| Switch | What it turns | North-west : south-east, 200 wars |
|---|---|---|
| base | none | 122 : 77 (61 %) |
| `tie_place` | ties of `land::place` (the search for a free place) by the tile reversed | **74 : 126 (37 %)** |
| `tie_home` | ties of `land::new_home` (a second Yard) by the tile reversed | 113 : 85 (57 %) |
| `tie_rev` (both above) | same as the two together | 80 : 120 (40 %) |
| `obey_rev` | commands of the players in reverse order in a tick | 113 : 86 (57 %) |
| `mind_rev` | computers in reverse order (`step_turns`) | 122 : 77, the same as the base |
| `id_rev` | `Table::iter` in reverse id order (all systems) | 0 : 0, nobody won in 200 wars: the game stalls, so the switch says nothing |

*What the switch shows:* turning the tile order of the place search turns the corner. The north-west player won 61 % with the order as it is and 37 % with it reversed, so the lower tile (north-west side) wins the ties for both players.

**Basic facts** (`corner rig 400 … 201`, seeds 201 to 600, 400 wars):
- base (north-west = player 0): 254 : 144 (64 %), as before.
- `swap` (north-west given to player 1; team and seat stay): 323 : 77 (81 %). With turns the north-west team wins more as player 1 than as player 0, so the player number changes the size of the edge. `swap` moves the units and the players, but the dice streams are keyed by player number, so the draws change too: it is not a pure relabel.
- `together` (both computers think in the same ticks): 258 : 138 (65 %). `swap` and `together`: 257 : 140 (65 %). With the same ticks the edge is about 65 % whichever player number has it.

**What is ahead first** (`turn grow hightable 100 30 rig`, base, 100 seeds, both computers in the same ticks): the first quantity with |t| >= 2 is income at 30 s (t 3.4), then buildings at 120 s, army at 150 s; at 30 min the north-west player has +2802 salt and glow more than its turned twin (t 3.2).

**The first mirror difference** (seed 1, base, `layout_base hightable 1 1 rig together trace 254 258`, run again in the review): unit 14 gets `Harvest(FieldId(11))` on tick 256, unit 13 gets its order on tick 257. The idle look in `sg-harvest/src/idle.rs` runs when `(tick + id) % LOOK == 0`, which fits the trace: a phase per unit, not per side. It is the first difference in that trace. Whether the idle look moves the corner is not known, and it is not mended.

**Where the computers build** (`layout hightable 1 8 rig`, seed 1, base build): the north-west player's second Yard stands at (5,53) at tick 4092, the south-east player's second Yard at (53,69) at tick 4094 (printed turned as (75,43)). The same run with the own-view ties moves them to (5,52) at tick 4594 and (53,69) at tick 4056. One seed only.

**The mend, tried and taken out.** The ties of `land::place` were sorted by the tile as the own start sees it (the south-east start sees the map turned half round, `own_view`); `new_home` kept its order. Judged first on seeds 601 to 1000 (400 wars each, base and mend on the same seeds; those numbers are from the first report and were not re-run in the review). Then replicated on fresh seeds (400 wars each, base and mend on the same seeds, `corner <people> 400 8 <level> <first seed>`). Two-sided p between base and mend, two-sample test on the seat 0 wins; seat 0 is the north-west corner on the fixed-corner maps, and on `dice` the lot draws the corner:

| Line (Rigfolk) | Seeds | Base seat 0 : seat 1 | Mend seat 0 : seat 1 | Base against mend (two-sided p) |
|---|---|---|---|---|
| hightable | 601 to 1000 (judgement, first report, not re-run) | 234 : 163 (58.9 %) | 197 : 201 (49.5 %) | 0.008 |
| hightable | 1001 to 1400 | 247 : 150 (62.2 %) | 228 : 168 (57.6 %) | 0.18 |
| hightable | 1401 to 1800 | 226 : 169 (57.2 %) | 220 : 177 (55.4 %) | 0.61 |
| hightable | 1001 to 1800 together (not used to find the mend) | 473 : 319 (59.7 %) | 448 : 345 (56.5 %) | 0.19 |
| saltflats | 1001 to 1400 | 235 : 165 (58.8 %) | 235 : 165 (58.8 %) | 1.00, but see below |
| visiting | 1001 to 1400 | 191 : 209 (47.8 %) | 199 : 200 (49.9 %) | 0.55 |
| elbow | 1001 to 1400 | 183 : 217 (45.8 %) | 174 : 226 (43.5 %; against 50 : 50 p 0.011) | 0.52 |
| dice (lot draws the corner) | 1001 to 1400 | 209 : 190 (52.4 %) | 205 : 194 (51.4 %) | 0.78 |

- **Saltflats is not unchanged.** On seeds 1001 to 1040 (`match`, same seeds, the state hash of each game) the base and the mend play different games in 40 of 40 cases, and 15 winners change, 8 one way and 7 the other. The equal totals are a net zero.
- The other lines of the 601 to 1000 judgement (twinbay Rigfolk, hightable and saltflats Brine, hightable Vitrine) were not repeated on fresh seeds and are not taken as evidence.
- The lane's rule was: keep the mend only if hightable gets clearly better and nothing else worse beyond chance. The fresh seeds fail the first part, and the mend changes every saltflats game with no measured gain. So it is out.

**Open:**
- The corner on hightable with the symmetric tie order is still 56 % to 60 % for Rigfolk. Not explained.
- The idle look by `tick + id` (first mirror difference at tick 256, see above). Not mended.
- Hightable Vitrine (66 % to 73 % for the north-west corner) and saltflats Brine (35 % to 41 %): not explained.
- Not tried: the ties of `obey.rs`, `tricks.rs`, `fight/land.rs` (keys by id); the `dice` order of the place search (one stream per player, drawn in the scan order of the map).
- In `corner`, the `west` and `north` counts are by player number, so under `swap` they do not mean what their labels say. The team counts (north-west team won) are right.

**Checks:** `cargo test -p sg-mind` passes (8 and 1 tests); `cargo clippy` is clean on `sg-mind` and `sg-maps`; `trial/net` builds `corner`, `layout` and `turn` without warnings (CI does not build `trial/net`). CI run 52710473851 on 93d9e7e: rules and whole success (the `own_view` commit, now taken out).
