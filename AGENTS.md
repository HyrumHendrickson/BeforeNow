# AGENTS.md

Guidance for AI agents (and humans) working on Before Now. Read this, `STYLE.md` (the rules every cluster must follow:
light and shadows, perspective, doors, water, colour, animals) and `TODO.md`, then start.

## Work efficiently

The user has a limited token budget. Do the essentials, make decisions yourself, and do not re-verify what does not matter.
Build and look at the pictures; do not run the whole test suite on every change (see Commands). Keep replies short.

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
cargo run --release                          # play
cargo fmt --all
cargo clippy --all-targets -- -D warnings    # must be clean
BN_AUDIT=1 cargo test --release audit_report -- --nocapture   # layout audit
```

Do not run `cargo test` as a routine: it is slow and mostly checks things that rarely break. Run it only if you changed
something it covers (saves, exits, controls). On Linux the build needs `libasound2-dev`, `libx11-dev` and `libxi-dev`.

## Architecture (the map of the code)

- `main.rs`: `Player`, the game loop; `app/` holds the `App` screens (`menus.rs`, `play.rs`). `gfx.rs`: the render target (1920x1080, menus on a 960x540 grid).
- Heroes: `rig.rs`, `heroes.rs`, `anim.rs`, `characters.rs` (the roster order is saved: never reorder), `art.rs`, `combat.rs`.
- The world is painted in code at 960x540 art pixels (each is 2x2 on screen): `canvas.rs` (pixels), `paint.rs` (six-tone
  hue-shifted ramps, lit spheres; light comes from the upper left), `props/` (`mod.rs`: `Kind`, footprints, dispatch; sprite painters by region),
  `rooms/` (`mod.rs`: ids, links, builder `B`, tests; builders by region), `world/` (`mod.rs`: `Room`; `ground.rs`: ground painters; `bake.rs`: background baking).
- One module pair per redone cluster: `hollows*.rs` (Green Hollows), `rimelands*.rs`, `marble*.rs`. `hollows::redone(theme)`
  switches a theme to its own painters; `world/` branches on the theme. Copy this pattern for a new cluster.
- `interior.rs`: rooms behind doors (`enterable`, `label`, `style`); open flames go in `Inside::flames` so they animate.
- `ambient.rs` (smoke, fire, steam, sparks, birds), `creatures.rs` (wandering animals, placed with `B::critter`),
  `music.rs` (tunes synthesised from notes; add a `Track` and a `track_for` arm per cluster), `voyage.rs` (boats),
  `worldmap.rs` (always available; shows only the rooms and ways found, `Known`, unless the world has the full map, which also allows travel by the map), `sticks.rs`, `app/camp.rs` (branches, the fire drill, the graveyard raid), `save.rs` (room ids are saved: only append), `options.rs`.
- Startup: the title opens as soon as room 0 is painted; the rest of the world is painted on worker threads, and the game
  waits only for the room the hero is in (`Baker::want`, `WorldGfx::room_ready`). Draw code must tolerate missing textures.
- Props are drawn sorted by base y with the hero in between; keep that order.

## Redoing a cluster

The user's tastes are in `TODO.md`. In short: a redo is total (new silhouettes, new floor plans, never recolours), buildings
are 3D and finished, rooms are uncrowded, ground is calm, and colour is vibrant but not neon (the in-game grade already adds
saturation, so use moderate chroma). Method:

1. Render the cluster first (`BN_ROOMS=/tmp/room cargo test --release dump_rooms`, then `convert x.ppm x.png`) and look.
2. Paint with the toolkit in `paint.rs`: lit volumes (balls, cylinders, facets) beat flat shapes and speckle.
3. Set each new sprite's footprint in `props::footprint` and its picture size in `art_reach` (`rooms/mod.rs`); set
   `b.clear_art = true` in room builders; keep the layout audit at zero findings for the redone rooms.
4. Look at enlarged sprite sheets (`BN_SPRITES=/tmp/s.ppm BN_KINDS=A,B BN_VS=0,1 BN_GRADE=1 cargo test --release
   dump_sprites`) and at the real game under `xvfb-run` with `LIBGL_ALWAYS_SOFTWARE=1`, `BEFORE_NOW_SAVE_DIR=<tmp>`,
   `BN_ROOM=n BN_AT=x,y`, keys by `xdotool`, captures by `import -window root`.
5. Update `CHANGELOG.md` (briefly), `TODO.md` and this file.

To add a cluster: append room ids in `rooms/mod.rs`, write the builders, add `LINKS` or docks (update `geo()` in the tests for
docked rooms), a `worldmap::POS` square, an `overview_pos` entry and a `PALETTE` colour, and new `Theme` arms in `world/`.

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

## Conventions

- **Keep files small** (agents read whole files). Aim for 1000 lines or fewer. Before a file passes that, turn it into a
  directory (`foo/mod.rs` plus submodules with `use super::*;`) grouped by cluster or purpose. New clusters get new files.
- Pixel look: draw at virtual resolution, no smoothing. No binary assets (no stray images in the repo root).
- Rust 1.85, edition 2024 (no let-chains). Save and control formats stay backward compatible.
- Never run `BN_ROOMS` with a bare name; use a path prefix such as `/tmp/room`. Check `git status` before delivering.
- Dev switches: `BN_ROOM`, `BN_AT`, `BN_ROOMS`, `BN_SPRITES`/`BN_KINDS`/`BN_VS`/`BN_GRADE`, `BN_INTERIORS`, `BN_AUDIT`, `BN_TIMING`.

## Definition of done

Builds in release mode, fmt and clippy clean, audit clean for the redone rooms, the result looked at in the real game, and
`CHANGELOG.md`, `TODO.md` and this file updated if the structure changed.
