# Before Now

A top-down pixel-art adventure written in Rust with [macroquad](https://macroquad.rs). Arthur wakes with nothing in a
world built from humanity's old places, art and culture: stone circles, longhouses, forums, pyramids, monasteries,
palaces, shrines, reefs, jungle temples and island statues. He learns from the wise people of each land, fights when he
must, works out what each place hides, and is crowned only when he has become worthy.

The game is built on four things: beautiful art and music, moral lessons, fun combat and many puzzles. It plays like the
classic top-down adventures (one screen per room, exits at the edges) at a high pixel resolution. Every place is based on
a real region, every name is invented, and all art and music are generated in code: the repository holds no image or
sound assets.

**Status:** playable from waking to the crowning, across more than sixty rooms in 13 lands. The art is being raised to full quality
room by room, and most rooms are gaining a puzzle and a fight.

[![CI](https://github.com/HyrumHendrickson/BeforeNow/actions/workflows/ci.yml/badge.svg)](https://github.com/HyrumHendrickson/BeforeNow/actions/workflows/ci.yml)
![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust: 2024 edition](https://img.shields.io/badge/rust-2024%20edition-orange.svg)

![Title screen](docs/images/title.png)

## Features

- One hero, Arthur, built as a posed 3D skeleton rendered into pixel art at any angle: walk, crouch, jump, roll, swing,
  carry, kneel, fall and rise.
- A world of one-screen rooms in 13 lands (Celtic, Viking, Roman, Greek, Tibetan and Indian, Egyptian, Chinese,
  Japanese, Australian, Maya, Pacific, Mesopotamian and North American), joined by paths and by boats that follow a
  compass rule.
- Teachers in every land, each with a task before the lesson: the club and the sword in the stone, hunting and
  butchering, fire, the flute, sailing, riding, a haka, law, philosophy, fighting, destiny and religion.
- Combat with animals, raiders, guards, a tyrant king, sharks and a dragon. Every person fights back when struck, and
  a fallen foe can be spared.
- Living rooms: wandering animals, smoke and fire, wind, blossom and snow, water in twelve frames, northern lights.
- One tune per land, three save slots, a world map that fills in as you travel, fully rebindable controls, and a
  resolution-independent 1920x1080 render target (F11 toggles fullscreen).

![The rooms so far](docs/images/world.png)

The world map (M):

![World map](docs/images/map.png)

Click a land to open it:

![A cluster on the map](docs/images/map_cluster.png)

## Download

Prebuilt builds for Windows, macOS (Apple silicon) and Linux are attached to each
[release](https://github.com/HyrumHendrickson/BeforeNow/releases). Unzip and run `before_now`; nothing else needs to be
installed. The builds are not code-signed, so Windows SmartScreen or macOS Gatekeeper may warn on first launch.

## Build and run

Requirements: a stable Rust toolchain with edition 2024 support (Rust 1.85 or newer). On Linux, macroquad
needs the X11 and ALSA development packages to link windowing and audio; no GL development libraries are
required. On Debian or Ubuntu: `sudo apt install libasound2-dev libx11-dev libxi-dev`. A machine with no
sound device still runs the game, just without music.

```sh
cargo run --release
```

## Controls

Defaults; every gameplay action can be changed under **Settings**.

| Action         | Default | Notes                                        |
| -------------- | ------- | -------------------------------------------- |
| Move forward   | W       | Relative to the direction you are facing     |
| Move backward  | S       |                                              |
| Strafe left    | A       |                                              |
| Strafe right   | D       |                                              |
| Turn left      | Left    | Hold to turn smoothly                        |
| Turn right     | Right   |                                              |
| Crouch         | Down    | Hold; slows movement                         |
| Jump           | Up      | Straight up; with W a leap, with A or D a roll |
| Attack         | Space   | Swings the hero's weapon                     |
| Use / Board    | E       | Talk, board a boat, mount a horse            |
| Grab / Drop    | R       | Lift a body or branch; hold to butcher or light a fire |
| Play flute     | F       | Once learned                                 |
| Dance          | G       | Once learned                                 |
| Pause          | P       | Escape always pauses                         |
| World map      | M       | Shows the places you have been               |

Reserved keys that cannot be rebound: Escape, Enter, Backspace, Delete, F11. Menus are navigated with the
arrow keys (or W/S), Enter or Space, and the mouse.

![Settings](docs/images/settings.png)

## Saves and configuration

Saves (`slot1.sav` to `slot3.sav`), `controls.cfg` and `options.cfg` are plain text `key=value` files stored in:

| Platform | Directory                                        |
| -------- | ------------------------------------------------ |
| Windows  | `%APPDATA%\before_now`                           |
| macOS    | `~/Library/Application Support/before_now`       |
| Linux    | `$XDG_DATA_HOME/before_now` or `~/.local/share/before_now` |

Set `BEFORE_NOW_SAVE_DIR` to override the location. The game was first called Pixel Quest; on first run, saves and
settings found in the old `pixel_quest` folder are copied into the new one (the old folder is left untouched).

## Development

See [AGENTS.md](AGENTS.md) for the vision, principles and code map, [STYLE.md](STYLE.md) for the art rules, and
[TODO.md](TODO.md) for what comes next. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to get involved.

## License

Released under the [MIT License](LICENSE).
