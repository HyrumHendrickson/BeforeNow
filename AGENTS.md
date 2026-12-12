# AGENTS.md

Read this, `STYLE.md` (rules every cluster follows: light, shadows, perspective, doors, water, colour, animals) and
`TODO.md`, then start. The user has limited tokens: decide yourself, keep replies short, no emojis.

## The game

Before Now is a top-down exploration game: a hero walks and sails through one-screen rooms built from humanity's old
places and art. Looking is the point.

- Beautiful art, true to the real region (buildings, plants, animals, colours). Colour, life and animation come first.
- Buildings are solid 3D objects (second face, roof thickness, footing); look at enlarged sprites before delivering.
- Animals only. The hero is the one person (statues are fine). Every name the player sees is invented; real references
  live only here and in code comments.
- Everything is painted in code, no image assets. The world is 960x540 art pixels (2x2 on screen), light from the upper left.

## Commands

```sh
cargo run --release
cargo fmt --all
cargo clippy --release --all-targets -- -D warnings
BN_AUDIT=1 cargo test --release audit_report -- --nocapture   # layout audit, must stay at zero findings
cargo test --release                                          # only as a final check
```

Linux needs `libasound2-dev`, `libx11-dev`, `libxi-dev`. Dev switches: `BN_ROOM`, `BN_AT`, `BN_ROOMS=<path prefix>`,
`BN_SPRITES=<ppm> BN_KINDS=A,B BN_VS=0,1 BN_GRADE=1`, `BN_INTERIORS`, `BN_AUDIT`, `BN_TIMING`.

## Code map

- `main.rs`, `app/` (screens), `gfx.rs`; heroes: `rig.rs`, `heroes.rs`, `anim.rs`, `characters.rs` (roster order is
  saved: never reorder), `art.rs`, `combat.rs`; `save.rs` (room ids are saved: only append); `options.rs`, `controls.rs`.
- Painting: `canvas.rs` (pixels), `paint.rs` (six-tone ramps, lit volumes), `props/` (`Kind`, footprints, dispatch; shared
  trees, animals), `world/` (`Room`, `ground.rs` ground and marks, `bake.rs`), `rooms/` (ids, links, builder `B`, audit;
  one file per cluster), `shadows.rs` (the one shadow pass), `interior.rs` (rooms behind doors), `ambient.rs`,
  `creatures.rs`, `music.rs` (one `Track` per cluster), `voyage.rs`, `worldmap.rs`.
- Ground painters: `look.rs` is the one table of ten painters per theme. `kit.rs` has the shared sea, shore, jetty and
  crag. `regions.rs` + `regions/palettes.rs` stamp out the common ground painters per region from a palette (China, Egypt,
  Japan, Outback, Cay, Maya, Pacific, Mesopotamia, Prairie, Canyon, Tundra). Clusters with their own look keep a module:
  `hollows.rs`, `rimelands.rs`, `marble.rs`, `olive.rs`, `himalaya.rs`, `lotus.rs`.
- Props: one directory per cluster (`<name>_props/`), built on the solid-geometry painter `marble_props/solid.rs`.

## Clusters (real references; never shown in the game)

Green Hollows (Celtic Britain; 0-3), Rimelands (Vikings; 4-7), Marble Dominion (Rome; 8, 11-13), Olive Coast (Greece; 9,
14-16, 45, 46), Lotus Heights (Tibet, India; 10, 21-23), Golden River (Egypt; 17-20, 47), Celestial Court (China; 24-27),
Sunrise Isles (Japan; 28-31), Southern Reach (Aboriginal Australia, boat only; 32-35), Vine Kingdoms (Maya; 36-39), Long
Cloud Isles (Polynesia, Aotearoa; 40-44), Twin Rivers (Mesopotamia, Persia; 48-51), Broad Lands (North America; 52-55).

## Adding or redoing a cluster

A redo is total: new silhouettes and floor plans, never recolours.

1. Render first (`BN_ROOMS=<path>/room cargo test --release dump_rooms`, `convert x.ppm x.png`) and look.
2. Ground: a new `region!` palette in `regions/palettes.rs` plus a `shared!` line in `look.rs`, or a module of ten painters
   with its own look.
3. Props: append `Kind`s in `props/mod.rs` (`has_canopy`, `footprint`, dispatch, `ALL`), a `wide_reach` entry in
   `rooms/mod.rs` (from `BN_REACH=1 cargo test --release <name>_reach -- --nocapture`), `filler()` and the theme in
   `rooms/audit.rs`, interiors in `interior.rs`, the no-cast list in `shadows.rs`, a ground skirt in `regions.rs::skirt`.
4. Rooms: ids in `rooms/mod.rs`, builders, `LINKS` or docks, `worldmap::POS`, `overview_pos`, `PALETTE`, a `Track` and
   `track_for` arm, new `Theme` arms in `world/` and `ambient.rs`.
5. Check enlarged sprites (`dump_sprites`) and the real game under `xvfb-run` (`LIBGL_ALWAYS_SOFTWARE=1`,
   `BEFORE_NOW_SAVE_DIR=<tmp>`, `BN_ROOM`, `BN_AT`, `xdotool`, `import -window root`).

## Conventions

- Files stay near 1000 lines or fewer: split into a directory (`foo/mod.rs` with `use super::*;` submodules).
- Pixel look, no smoothing; no binary assets. Rust 1.85, edition 2024 (no let-chains). Save and control formats stay
  backward compatible.
- Startup paints room 0 first and the rest on worker threads; draw code must tolerate missing textures.
- Props are drawn sorted by base y with the hero in between.

## Definition of done

Release build, `cargo fmt`, clippy clean, audit at zero for the redone rooms, the result looked at, and `CHANGELOG.md`,
`TODO.md` and this file updated.
