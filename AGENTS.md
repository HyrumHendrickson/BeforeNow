# AGENTS.md

Read this, `STYLE.md` (rules every cluster follows: light, shadows, perspective, doors, water, colour, animals) and
`TODO.md`, then start. The user has limited tokens: decide yourself, keep replies short, no emojis.

## The game

Before Now is a top-down exploration game: a hero walks and sails through one-screen rooms built from humanity's old
places and art. Looking is the point.

## Purpose and design philosophy

Before Now is a game about experiencing the beauty of the world: a hero walks and sails through rooms built from humanity's
old places and art. It plays like the classic top-down adventure games (one screen per room, exits at the edges) at a high
pixel resolution. Exploration and looking are the point.

- **Graphics quality is the top priority.** This game lives or dies by its art, and it will probably end up with more sprite code than any other kind of code. Many updates and features will need new sprites (animals, figures, poses, props, effects): agents must not skip steps or be lazy with them. Paint every sprite with care, look at it enlarged, redo it until it is high quality, and make sure it matches the rest of the game in style, lighting and palette. A feature with weak art is not done.
- **Beauty first, history true.** All art is pretty and based on the real historical region (its real buildings, plants,
  animals, colours). Colour, life and small animation come before systems.
- **Solid, finished art.** Every building and monument must look like a real 3D object (a second face, roof thickness, a
  footing) with no gaps, floating parts or misaligned sections. Look at sprites enlarged before sending anything.
- **Almost no people.** The hero is Arthur (`characters::ARTHUR`, the only playable figure). Four folk (`folk.rs`, `Room::folk`, one to a room) stand and watch him; E makes them say their name (`app/hunt.rs`; names are never drawn over heads), and Leif the Viking also duels and gives the hunting knife (`butcher.rs`, `bones.rs`). The only talking NPC so far is the old druid of the Mistletoe Grove (`Room::npcs`, drawn with the druid hero rig; `druid.rs` holds his poses, flute lesson and fireball fight, `app/quest.rs` the talking, hearts and hits). The hero is the only other human. Statues are fine.
- **Every NPC fights back.** Anyone who stands in the world as a person (the druid, the folk, the raiders, any new NPC) takes up their weapon when the hero strikes them, and uses it: melee figures close in and swing (`Folk::strike`, `Folk::duel`), Black Elk keeps his distance and shoots arrows (`Folk::archer`). A new NPC is not done until it hits back, with the weapon and the art that fit them.
- **Invented names.** Every name the player sees is invented; real references live only in this file and in code comments.
- **Procedural art.** No image assets; everything is painted in code.
- **A consistent world.** Places lie where their real counterparts lie; boats follow a compass rule.
- **Step by step.** One reviewable patch per cluster, then stop for the user's review.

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
- Game systems: `folk.rs`, `druid.rs`, `dragon.rs`, `sharks.rs`, `sticks.rs`, `bears.rs`, `bones.rs`, `butcher.rs`, `carcass.rs`, `flower.rs`, `fall.rs`, `dance.rs`; story and tasks in `app/` (`hunt.rs`, `quest.rs`, `trials.rs`, `tombs.rs`, `keep.rs`, `dragon.rs`, `sea.rs`, `camp.rs`); Broad Lands extras in `broad_props/mvp.rs`, `rooms/broad_lands.rs`.

## Clusters (real references; never shown in the game)

Green Hollows (Celtic Britain; 0-3), Rimelands (Vikings; 4-7), Marble Dominion (Rome; 8, 11-13), Olive Coast (Greece; 9,
14-16, 45, 46), Lotus Heights (Tibet, India; 10, 21-23), Golden River (Egypt; 17-20, 47), Celestial Court (China; 24-27),
Sunrise Isles (Japan; 28-31), Southern Reach (Aboriginal Australia, boat only; 32-35), Vine Kingdoms (Maya; 36-39), Long
Cloud Isles (Polynesia, Aotearoa; 40-44), Twin Rivers (Mesopotamia, Persia; 48-51), Broad Lands (North America; 52-55).

## Adding or redoing a cluster

A redo is total: new silhouettes and floor plans, never recolours.

## World guide (real references; never shown in the game)

Rooms by cluster, in id order.

- **Green Hollows** (Celtic and Neolithic Britain; 0-3; Merlin crowns Arthur in the first clearing once he has learned from all the teachers, `app/trials.rs`): sacred forest, druid grove, hillfort with a chalk horse, stone circle.
- **Rimelands** (Viking Scandinavia; 4-7): longship harbour, feast hall, rune ridge with ship burial, forge.
- **Marble Dominion** (Imperial Rome; 8, 11-13; a senator on the Triumphal Way teaches law): forum, triumphal way, baths and tombs on a cypress road, lighthouse harbour.
- **Olive Coast** (Classical Greece; 9, 14-16, 45, 46, 60 the Running Field with the philosopher and the footrace): Acropolis, Epidaurus theatre, Delphi, Cycladic harbour, Dolphin Isle, a shrine isle.
- **Lotus Heights** (Tibet and India; 10, 21-23; a monk at the Lamp Temple speaks of destiny): prayer-flag pass, cliff gompa, Taj Mahal, Dravidian temple with ghats.
- **Golden River** (Egypt; 17-20, 47; a priest in the Hall of Pillars teaches religion): Nile delta, Giza, Karnak hypostyle hall, Valley of the Kings, Luxor.
- **Celestial Court** (China; 24-27): Great Wall, Forbidden City, Terracotta Army, Li River karst (the sage Liang teaches the flute).
- **Sunrise Isles** (Japan; 28-31; a master teaches fighting at the White Heron castle): Itsukushima torii, Mount Fuji with monkeys, Himeji, Kyoto Zen garden.
- **Southern Reach** (Aboriginal Australia; 32-35, boat only except for a walk from the Vermilion Palace into 33, 32 and 34; Bennelong on Shell Beach teaches sailing): red plains, Uluru, Shell Beach, Great Barrier Reef.
- **Vine Kingdoms** (Maya; 36-39; Ixchel in the Plaza of Steps asks for the revolt against the tyrant king): Yucatan shore, Chichen Itza, a cenote, El Caracol.
- **Long Cloud Isles** (Polynesia and Aotearoa; 40-44; an elder at Tide Landing teaches the haka): Maori landing and marae, kauri forest, Rotorua, Ha'amonga, moai.
- **Twin Rivers** (Mesopotamia and Persia; 48-51; Nabushar at the Glazed Gate teaches riding, `app/trials.rs`): Ishtar Gate, ziggurat, Persepolis-style palace, hanging gardens.
- **Broad Lands** (North America; 52-59, two of each kind): Great Lakes and a wild rice lake, plains and the Spirit Field (burial scaffolds, the medicine man Black Elk), Grand Canyon and a Cliff Palace, Arctic shore and an inuksuk coast with whale bone. Its new props are in `broad_props.rs`, its new rooms in `rooms/broad_lands.rs`.

- **Tasks.** Every teacher now sets a task before teaching (`app/tombs.rs` priest, `app/keep.rs` Nabushar, `app/dragon.rs` sage, `app/sea.rs` Bennelong's sharks and `Room::wade`, flower in `flower.rs`). Teachers set tasks (`app/hunt.rs` talk branches, `app/trials.rs` `training_step`, `wolf_count`, `FEED_NEED`); state is in `save::Extra`. The druid's YES/NO uses `hunt::DRUID_ASK`.

### Redoing a cluster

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
