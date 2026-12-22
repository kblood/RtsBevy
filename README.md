# Salt & Glow

A strategy game about three very different peoples on a moon whose sea comes and goes, written in Rust with [Bevy](https://bevy.org) 0.20.

![Eleven scenes from the game: the three armies meeting, bases, workers, maps and the codex](docs/first-pictures.jpg)

When the sea goes out, it leaves two things worth fighting for: **Salt**, which lies about in crystals, and **Glow**, which rises from vents.
You gather both, build a base, make an army and knock down every building of the other side, preferably while the tide is on yours.
There are 42 units, 30 buildings, ten maps for two to four, lessons and a story in six chapters, and computer players for all three peoples.
Everything on the screen is in English or Danish.

This is an early version. You play against the computer; there is no multiplayer yet, and the balance is still moving.

## The three peoples

**The Rigfolk** are travelling salvage crews with trucks, cranes and washing lines. Every building folds up, drives away and unfolds somewhere
better. Nothing is thrown away: a machine that falls leaves a wreck, its crew climbs out, and any crew can start it again, even the enemy's.

**The Brine** are reef animals that carry their sea with them. They grow their base on wet ground and lay eggs whenever they like, but their
fighters all hatch together when the tide comes in. Whoever lives long enough grows larger and stronger, so an old crab is worth bringing home.

**The Vitrine** are living stained glass. Their ovens make only three shards, red, yellow and blue, and they fuse them in the field into what they need
just then. What is fused breaks into a smaller shard and can be fused again. One light serves them all: for making, for shields or for weapons.

First steps for each of them: [docs/HOW-TO-PLAY.md](docs/HOW-TO-PLAY.md).

## Start it

**Windows, without building:** open the newest finished run of [build](https://github.com/kblood/RtsBevy/actions/workflows/build.yml) and download
`SaltAndGlow-windows` at the bottom. A run may be marked red because some check failed; if the download is there, the program was built.
GitHub wants you to be signed in for this. Unpack it and start `RtsBevy.exe`; keep the `assets` folder beside it.

**From the source:** install [Rust](https://rustup.rs) and run

    cargo run --release

The first build takes a while, for Bevy is large. On Linux you need `libasound2-dev libudev-dev libx11-dev libxkbcommon-dev` or their like first.
`cargo run --release -- --level twinbay` goes straight into a game.

## Controls

| | |
|---|---|
| Left button | select; draw a box for many; double click or Ctrl: all of that kind on the screen; Shift adds |
| Right button | go, attack, gather, mend, board; for a building: where new units gather |
| Shift with an order | add it to the queue |
| A, M, P, S, H | attack, move, patrol, stop, hold |
| Other letters | the buttons at the lower right; each shows its letter |
| Ctrl + 0 to 9 | make a group; the number alone selects it, twice looks at it; Shift + number adds to it |
| Tab | next kind among the selected |
| Arrows, screen edge, middle button | move the view |
| Wheel, Page Up, Page Down | zoom |
| Space or Home | go to the last alarm |
| F1, F2, F3, F4 | an idle worker; the whole army; the army on the screen; a main building |
| F5 to F8, F9 or Pause | slow, normal, double and triple speed; stop the clock |
| F11 | full screen |
| Ctrl + S | quick save |
| Esc, F10 | cancel, again for the menu; the menu at once |

## How the code is laid out

- `crates/sg-contract`, `sg-rules`: all types; all numbers, names and words.
- `crates/sg-sim` and one crate for each part of it (`sg-walk`, `sg-fight`, `sg-harvest`, `sg-mind` ...): the game itself, 20 ticks a second.
  Whole numbers only and no engine, so the same orders give the same game.
- `crates/sg-view` and one crate for each part of the picture (`sg-terrain`, `sg-figures`, `sg-hud`, `sg-sound` ...): Bevy begins here.
  It reads the world and never writes to it.
- `src`: the program. `art`: the scripts that make the models. `assets`: the finished models.

More: [the peoples and their units](docs/ROSTER.md), [the plan](docs/PLAN.md), [the balance](docs/BALANCE.md), [the story](docs/STORY.md),
[making models](docs/ART.md).

## How it was made

The code, models, texts and sounds were made by a group of AI agents (Claude) working side by side on one checkout, for a person who decided what
the game should be. It began on 22 December 2026, and the pictures above are from that same day. There are no bought or borrowed models: each
is a Python script that Blender turns into a GLB file. Sounds and music are worked out from numbers when the program starts.
The peoples, names and rules are our own.

## Licences

The code is under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as you like. The models are CC0: do with them what you want.
