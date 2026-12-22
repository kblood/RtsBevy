# Seams

What the simulation says and what the pictures, sounds, buttons and keys make of it. Read by comparing the code on both sides;
no picture crate was compiled for it. `node tools/clips.mjs` checks the models again at any time.

## Who writes, who shows

| | Written by | Shown by | Gaps |
|---|---|---|---|
| Events | all 29 have a writer | effects, sound, HUD | `Ordered` is shown by nobody (`sg-control` marks orders itself); `Wrecked` has no sound of its own (`Fell` is heard) |
| Abilities (14) | rig, brine, vit | button and hotkey from the rules, effect, sound, icon | none |
| Orders | control, HUD, computer | text in HUD, marks in control | `Return` has no button: workers give it to themselves |
| Afflictions | brine, fight, rig, vit | figures, effects, icon | `Domed`: only the dome itself is drawn |
| Zones | rig, brine, vit | effects | only `Fire` has a sound that lasts |
| Clips | base, harvest, rig, brine, vit, fight | figures | no weapon has `attack_b`; the Bosun's flare and the Inkweaver's grip play it |
| Refusals | all systems | HUD, one sound | none |

Models: 72 kinds, no clip or bone missing. The Mirror and the Moon Altar have no `special`; they stand idle when they cast, and
only the effect shows it.

## Lessons and chapters

`Game::tale` and `Game::says` in `sg-view`; `StartChapter` starts one; the tale is saved as `save-<n>.tale.json` beside the world.
The HUD shows goals (right, below the goods), whoever speaks (below the tide clock; a click goes on) and rings on the small map.
The menu has the page and remembers what was won. `--chapter <key>` starts one, also with `--smoke`.

## Open, by crate

- **sg-effects**: a goal with a place has no mark in the world, only on the small map. Sizes of effects do not grow with
  the age of a unit of the Brine.
- **sg-sound**: no voice or chime when somebody in a chapter begins to speak, a goal is reached or a step opens
  (`Say::Line`, `Say::Reached`, `Say::Step` in `Game::says`).
- **sg-hud**: `Say::Reached`, `Say::Won` and `Say::Lost` show only through the list and the result page.
- **sg-figures**: `START = 120` in `above.rs` is a copy of `sg_rig`'s `START`; change both.
- **models**: `special` for the Mirror and the Moon Altar; `work` for the crew. Until then the Torcher shows `special`, the
  others `attack_a`, while they mend or start a wreck.
- **replays**: `sg_story::Replay` holds the beginning (map or chapter) and the person's orders; the chapter gives its own anew. Written as
  `save-<n>.replay.json` beside a save and as `last.replay.json` when a game ends; `--replay <file>` or `PlayReplay` shows one. The menu
  has no button for it yet.
