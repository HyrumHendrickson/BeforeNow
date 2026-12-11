# Before Now

A 2D pixel-art game written in Rust with [macroquad](https://macroquad.rs), about walking and sailing through a
world built from humanity's old places, art and culture. The aim is simple: let the player experience the beauty of
the world, one screen at a time. Stone circles, longhouses, forums, pyramids, monasteries, palaces, shrines, reefs,
jungle temples and island statues each get a room of their own, joined by paths, gaps in the tree walls and boats.

It plays like the classic top-down adventure games (one screen per room, a hero with a weapon, exits at the edges)
but is rendered at a high pixel resolution (1920x1080 render target). Every name in the game is invented, and all art
is generated procedurally at startup; the repository contains no image assets.

**Status:** an exploration game. The world is large (56 rooms in 13 clusters) and alive with small animations, but
there are no enemies, items or goals yet; see the [roadmap](#roadmap).

[![CI](https://github.com/HyrumHendrickson/BeforeNow/actions/workflows/ci.yml/badge.svg)](https://github.com/HyrumHendrickson/BeforeNow/actions/workflows/ci.yml)
![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust: 2024 edition](https://img.shields.io/badge/rust-2024%20edition-orange.svg)

![Title screen](docs/images/title.png)

## Features

- Five playable heroes from five fictional realms, built as a posed 3D skeleton that is rendered into
  pixel art at any angle, with a walk cycle, crouch, jump and weapon swings, and each with a weapon of their own: Leif (horned raider, axe), Gaius
  (legionary, short sword), Thutmose (sun priest, curved sword), Vercingetorix (forest druid, staff) and
  Alexander (hoplite, spear).
- A world of 56 one-screen rooms grouped in 13 clusters (Celtic, Viking, Roman, Greek, Egyptian, Tibetan and Indian, Chinese, Japanese, Australian, Mesopotamian, North American, Maya and Pacific-inspired), joined by gaps in the tree walls and by boats. Some lands can only be reached by sea, and every boat leaves from the shore that faces its destination (a compass rule, so the oceans are consistent).
- Small living details everywhere: smoke and fire, wind, falling blossom and snow, a dawn over a stone circle, northern lights, dolphins, koi, reef fish, kangaroos, macaws, snow monkeys in a hot spring, fluttering prayer flags and a haka.
- Three save slots with character selection, play time and delete confirmation.
- An optional two-level world map (off by default; switch it on under **Settings**): an overview of the lands with their on-foot and boat links, and a detailed view of each cluster's rooms.
- Fully rebindable controls (two keys per action), persisted between sessions.
- Facing-relative movement with smooth turning, crouching, a jumping leap and a weapon attack.
- Title, pause, settings and slot screens, all usable with keyboard or mouse.
- Resolution independent: the game renders to a 1920x1080 target and scales to any window size
  (F11 toggles fullscreen).

![Heroes](docs/images/heroes.png)

![The rooms so far](docs/images/world.png)

The world map (switch it on under Settings, then press M):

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
| Jump           | Up      | Leaps forward                                |
| Attack         | Space   | Swings the hero's weapon                     |
| Use / Board    | E       | Boards a boat when standing on a pier        |
| Pause          | P       | Escape always pauses                         |
| World map      | M       | Only works if switched on under Settings     |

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

## Project layout

| Path                | Purpose                                              |
| ------------------- | ---------------------------------------------------- |
| `src/main.rs`       | Scenes, player, HUD, menus                           |
| `src/characters.rs` | Hero roster, palettes and the textures heroes draw to |
| `src/rig.rs`        | Skeleton, solid parts and the pixel-art renderer     |
| `src/heroes.rs`     | Parts of each hero and weapon                        |
| `src/anim.rs`       | Walk, jump, landing and swing animation              |
| `src/art.rs`        | Pixel canvas and colour tones                        |
| `src/combat.rs`     | Weapon kinds and their sizes                         |
| `src/controls.rs`   | Rebindable key map and persistence                   |
| `src/options.rs`    | Non-key options (the world map switch)               |
| `src/worldmap.rs`   | The two-level world map screen                           |
| `src/gfx.rs`        | Virtual screen, bitmap font, buttons and menus       |
| `src/save.rs`       | Save slot encoding and storage                       |
| `src/world.rs`      | Rooms, collision, exits and ground painting          |
| `src/rooms.rs`      | The room layouts, clusters and links                 |
| `src/voyage.rs`     | Boat journey timings and state                       |
| `src/ambient.rs`    | Smoke, fire, wind, birds, animals, dawn, aurora      |
| `src/props.rs`      | Sprites for trees, rocks and buildings               |
| `src/canvas.rs`     | Small pixel painter used for sprites and ground      |

See [AGENTS.md](AGENTS.md) for development conventions and [CONTRIBUTING.md](CONTRIBUTING.md) to get involved.

## Roadmap

- More regions (for example the Andes, West Africa, the steppe and Khmer temples).
- Day and night, weather and sound.
- Something to do: enemies and damage, items and artifacts to find, people to meet and quests, always in service of
  the exploration rather than replacing it.

## License

Released under the [MIT License](LICENSE).
