# Shadow of Doubt

A ragebait puzzle-platformer where the floor lies, the checkpoints explode and the narrator is not on your side.

Built from scratch in Rust with [macroquad](https://github.com/not-fl3/macroquad). All the graphics are drawn in code.

![Running into the same spike](docs/gameplay.gif)

## Play it

**Windows:** download the zip from the [latest release](../../releases/latest), unzip it and double-click `shadow-of-doubt.exe`. No install needed.

**Mac / Linux:** see [Run it](#run-it) to build from source.

## Features

- 45 levels across 7 difficulties, ending with a boss fight against the Narrator himself
- Traps that learn from how you beat them, and reshuffle when you keep dying
- Checkpoints (most of them are real)
- A sarcastic narrator who knows your name
- Level select to replay anything you have beaten
- Autosave, manual save/load, best times, 20 achievements
- Shareable result card at the end of a run

## Run it

You need [Rust](https://rustup.rs).

```sh
git clone <this-repo-url>
cd shadow-of-doubt
cargo run --release
```

On Linux you may also need the ALSA dev package (`libasound2-dev` on Ubuntu/Debian).

## Controls

| Action | Keys |
|---|---|
| Move | `A` `D` or arrow keys |
| Jump | `Space`, `W` or `Up` |
| Restart from checkpoint | `R` |
| Pause | `Esc` |
| Mute | `M` |
| Level select (on the difficulty screen) | `L` |

## How it works

- **Deterministic simulation.** The game runs on a fixed 60 Hz step, so a save file is just the recorded inputs. Loading replays them to rebuild the exact world state, traps included.
- **Data-driven traps.** Levels are geometry plus trigger zones (`src/triggers.rs`) that fire actions like dropping a platform, popping spikes or moving the door.
- **Procedural visuals.** Fog, silhouettes, the character and the UI are all drawn at runtime, with no sprite sheets.

## Author

Made by [BenedictRP](https://github.com/BenedictRP).

## Copyright

Copyright (c) 2026 Benedict Stephen C. Elevazo. All rights reserved. The game is free to play, but the code is not open source: see [LICENSE](LICENSE).
