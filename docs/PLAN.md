# Plan

## The game
A strategy game seen from above: gather Salt and Glow, build a base, make an army, destroy every building of the enemy. One person against
one to three computer players, later people against each other. What makes it ours is [ROSTER.md](ROSTER.md): three peoples whose rules differ, not only
their numbers. Look: warm painted low-poly toys on a moon shore: wet sand, tide pools, chalk cliffs, rust and coral, long evening light.
Readable first: at every moment one sees who is whose, who shoots whom, and how high the sea is.

**The first playable:** start screen; choose people, opponent, map; gather, build, all 42 units and 30 buildings with their own rules; a computer
player for each people that builds and attacks; fog of war; tide; upgrades; win, lose, result page; save; sound; English and Danish.
Maps: `twinbay` (2 players), `saltflats` (2, open), `fourtides` (4). For looking at: `showcase` (every unit and building of all three
peoples in rows, finished, nobody fights), `arena` (three large mixed armies meet at once; money for none).
After that: a mission for each people (`m1rig`, `m2brine`, `m3vit`), more maps, multiplayer (planned in [MULTIPLAYER.md](MULTIPLAYER.md)).

## Architecture
```
sg-contract   all types: places, rules, world, orders, events       no engine, no floats, no HashMap, no clock
sg-rules      our numbers, names and words (English, Danish); reads assets/models/*.json for the pictures
sg-maps walk fight base harvest rig brine vit sight mind            one lane each: pub fn step(&mut World, &Rules, &mut Vec<Event>)
sg-sim        the order of a tick; `obey` (commands -> orders); bin `match` (whole games without pictures)
sg-shape canvas                                                     engine-free helpers: meshes from pieces, panels and letters
sg-view       Game resource, clock, sets, cameras, paints, messages Bevy starts here
sg-terrain figures effects control hud menu sound                   one lane each: a plugin
src/          the program; play.rs plays without a window
```
Data goes one way: `Command` in (person, computer and replays alike) -> tick -> `Event`s out and `&World` to read. Pictures never write the
world; the simulation never reads events.

### A tick (20 a second), `sg-sim::step`
begin - mind - obey - base - harvest - rig - brine - vit - fight - rig/brine/vit `fallen` - walk - sight - maps (who is out) - end.

### Who does what
| Lane | Owns in the world | Does |
|---|---|---|
| maps | `map` at the start, `fields` at the start, `over`, `Player::lost` | levels, start positions, `Setup` -> `World`, save, load, victory (a player is out when no building stands) |
| match | `Unit::orders` (new ones), `Tally` | `obey`: takes `What::Order/Stop` of `now`, checks owner and sense (a worker's right to harvest, a target it can hit), replaces or queues, spreads a group round the point in rows by radius; `check` (invariants); `player` (scripted person); bin `match` |
| walk | `at`, `face`, `walk`, `cargo`, `inside` of passengers | carries out `Go`: flow fields shared by everybody with the same goal and size, steering round each other, no overlap at rest, groups keep together, units give way to moving friends; flyers straight and apart; basins at high tide; `Flung`; orders Board, Unload |
| fight | `fight`, `aim`, `hp`, `shield`, `ails`, `shots`, `gone` by death | orders Move, AttackMove, Attack, AttackGround, Patrol, Hold, Follow; looking for enemies (nearest that can hit back first, never through fog), kiting not needed; blows, shots, splash, line, jumps; settles `Asks::hurt/heal/ail` at its end; what ailments do to health; shields come back after 5 s without a hit (Ward: at once, three times as fast); idle units answer a hit; clips idle, walk, attack |
| base | `base`, `salt`/`glow` paid, `room` | sites, queues, upgrades, rally, cancel, `may_build`/`may_make`/`may_learn`; how the three build: Rigfolk: a Mule must stay at work; Brine: the Siphon is used up; Vitrine: the Gleaner places it and goes, it assembles itself; Brine eggs go into `BrinePart::eggs` |
| harvest | `harvest`, `fields`, `Player::salt/glow` earned | the three ways to gather, scrap from wrecks (3 at a time for salt, 4 in a pump); idle fields; new workers find work by themselves; 8 salt a trip in about 6 s; saturation about 2 workers a crystal |
| rig | `rig`, `wrecks` | wreck and crew when a machine falls, Man, Mend (also by hand, torchers mend nearby machines when idle), Pack, driving bases, building Overtime, Set of the Piledriver, Hook, Overtime, Flare; sight zones |
| brine | `brine`, `tide`, `Cell::wet`, `age` | tide, wet ground, healing on it, hatching, moulting, Set of Bulwark and Angler (ambush: triple first bite), Urchin bursts, Courser leap, Ink, Grab, Puff, Lantern's light, Leviathan (own wet ground, Swallow), CallTide |
| vit | `vit`, `focus` | fusing (walk together 1.5 s, `Used` parts), shattering (two-part: one of its parts at 40 %; Aurora: two), Focus, Mirror steps, Blink, Images, Sweep, Bastion's dome, Viridian's light, Facet's bounce, Amaranth hides, energy; power: buildings need light: room given by Heliostats |
| sight | `known`, `seen_by`, `hidden` | fog, high ground (from below one does not see up), detectors, hiding, remembered buildings |
| mind | `minds`, `mind` | computer players: only through `Command`s, only what their player sees or remembers; economy, build order for each people, defence, attack waves, use of abilities and of the people's own rule |
| rules | `sg-rules` | all numbers, weapons, upgrades, abilities, names and words in English and Danish |

An order is carried out by the lane named behind it in `orders.rs`: it writes `Unit::go`, waits for `walk.there`, and calls `Unit::done()`. If you
don't own the current order of a unit, leave its `go` and `orders` alone. Exception: with NO order, `fight` drives it (looking round);
workers without orders stand.
Clips: whoever acts calls `Unit::play`; `fight` sets idle and walk for all who are not at something else.

## Pictures
Units are models from `assets/models/<key>.glb` with skeleton and clips, front +z in Bevy, true metres; a tile is 2 m. Material names: `body`,
`metal`, `team` (white: colour it for each player), `glow_*`. A bone `turret` is turned by the game to `Unit::aim`. Where a model is not there yet, draw a
simple stand-in (a coloured block of the right size), so nothing waits for art.
Heights come from `sg_view::height` and `spot`; levels are `STEP` apart. Team colours `sg_view::colour`. HUD and menu: our own letters and
panels on a sprite with `sg-canvas`; no bevy_ui, no bevy_text, no own shaders today. Up to 400 units must stay smooth: share
meshes and materials, animate only what the camera sees, no allocation each frame.
Read `../temp/research/dungeon/bevy-tech.md` section 3 (what is new in Bevy 0.20). The neighbour project `../DungeonBevy` is ours, too: it has working code for
the same engine version and the same frame (`crates/ug-figures`, `ug-effects`, `ug-terrain`, `ug-control`, `ug-hud`, `ug-menu`, `ug-sound`, `src/play.rs`,
`src/hands.rs`). Read its committed state, copy what fits, make it ours. Never write there.

## Rules for lanes
1. One shared checkout on `main`. Edit only what you own (below). No git commands that change anything. No subagents.
2. Clean room: nothing from other strategy games: no names, numbers, maps, texts, sounds. Don't look them up.
3. Write everything first, then check. Few tests: 3 to 8 for the rules of a simulation lane, none in pictures.
4. Never compile Bevy on this PC: no plain `cargo check/build/run`. Simulation lanes: `cargo check -p sg-<own> --offline -j 3`, `cargo test -p sg-<own> --offline -j 3`,
   with PATH including ~/.cargo/bin, `CARGO_HOME=E:/Devstuff/GameDev/RtsBevy-cargo` (the shared one is locked by other projects; ours is not) and `CARGO_TARGET_DIR=E:/Devstuff/GameDev/RtsBevy-target/<lane>`. If a neighbour's crate is broken for a moment, wait a minute.
   Picture lanes: `cargo check` is not possible; look every type up in the source of bevy 0.20.1 in `~/.cargo/registry/src/*/`, do not trust memory; format with
   `rustfmt --edition 2024 --check <file>`. The coordinator compiles on GitHub and sends the errors back.
5. The contract compiles from the first minute, so do not wait for neighbours; write for what it says. You may add fields to your own `part/<lane>.rs`.
   If anything else is missing: work round it and name it in your report.
6. An order, a dead id or a missing model never panics. No `unwrap` on ids, no plain indexing with numbers from orders. Files under 500 lines.
7. Simulation: no floats, no HashMap, no clock; chance only from `w.dice(Stream::Yours, id)`; slow thinking spread over ticks by id; numbers of units from
   `Rules`, others as constants at the top of a file with a comment. 400 units in under 3 ms a tick.
8. Pictures: no meshes or materials made each frame, none for each unit. At most 15 systems in one tuple.
9. No secrets, names of people, addresses or local paths in files. Comments in English, few, saying why. Text for players: `[English, Danish]`.
10. Clippy runs with `-D warnings` later: no unused things left lying about.

### Owners
| Lane | Paths |
|---|---|
| rules | crates/sg-rules |
| maps | crates/sg-maps |
| walk, fight, base, harvest, rig, brine, vit, sight, mind | crates/sg-<lane>, crates/sg-contract/src/part/<lane>.rs |
| match | crates/sg-sim |
| terrain, figures, effects, control, menu, sound | crates/sg-<lane> |
| hud | crates/sg-hud, crates/sg-canvas |
| shape | crates/sg-shape: whoever needs a new helper adds it to an own file there |
| life | crates/sg-life, art/models/life_*.py: small animals and landmarks without any effect on the game |
| story | crates/sg-story: chapters and lessons over the simulation |
| codex | viewer, docs/manual |
| play | src/play.rs, src/hands.rs, .github/workflows |
| coordinator | Cargo.toml, Cargo.lock, .cargo, src/lib.rs, src/main.rs, crates/sg-view, the rest of sg-contract, docs |

## Clock (2026-12-22)
| Time | |
|---|---|
| 16:35 | all lanes start |
| 17:05 | first whole version of every lane is written; the coordinator compiles and sends errors back |
| 17:30 | whole games run; first pictures |
| 17:50 | last merge of the day |
