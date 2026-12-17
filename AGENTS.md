# AGENTS.md

Read this, `STYLE.md` (how the art must look) and `TODO.md` (what is next), then start. The user has limited tokens:
decide yourself, keep replies short, no emojis.

## Vision

Before Now is a professional-quality top-down adventure about moral character. Arthur wakes with nothing, walks and sails
through one-screen rooms built from humanity's old places and art, learns from the wise people of each culture, and is
crowned only when he has become worthy. The game has four pillars:

- **Beautiful art and music.** Every room should be worth stopping to look at, and every tune worth hearing.
- **Moral lessons.** Each teacher's lesson and task teaches a virtue: wisdom, courage, mercy, justice, humility, faith.
- **Fun combat.** Most rooms have some fight: animals, raiders, guards, a boss. It is readable, fair and satisfying.
- **Many puzzles.** Most rooms become a puzzle: something to work out from what the room shows.

The art and many rooms are still below standard. The game is improved **room by room**: each pass brings one room (or a
small cluster) to full quality in art, puzzle and combat.

## Guiding principles

1. **Beauty first.** Art and music decide everything; a feature with weak art is not done. Paint each sprite with
   care, look at it enlarged, redo it until it matches the rest of the game.
2. **History true, names invented.** Real places, buildings, plants, animals and colours; every name the player sees,
   and every file, folder, type and function name, is the invented one (Golden River, not Egypt). Real references
   live only in this file and code comments.
3. **Every lesson changes play.** A skill learned is used afterwards (fire, riding, sailing, flute, dance, mercy). No
   lesson is only a flag in the save.
4. **The goal of the game is to teach moral character.** Tasks, combat and puzzles serve that goal.
5. **No inventory screens.** What the hero carries is shown on him or told to him by people.
6. **Small, finished, consistent.** One reviewable patch at a time, everything in the house style.

## Code

- **Simple and effective.** The plainest design that works. No dead code, no speculative hooks, no half-finished
  features, no copies. Professional quality throughout.
- **Share, never fork.** Rooms and clusters use the same systems: one puzzle framework, one combat system, one way to
  talk, one ground painter table, one solid-geometry painter. Never write a cluster-specific version of a mechanic that
  exists; extend the shared one. When you find two versions of the same thing, merge them.
- **Small files.** Each file is short and about one thing; past about 600 lines, split it (`foo/mod.rs` with
  `use super::*;` submodules). Nothing over 1000.
- **Few tests, only ones that matter.** Test what would silently break the game: saves and settings load, room links and
  reachability, the layout audit, every sprite and interior builds. Do not test art details, animation curves or tuning
  numbers; look at the result instead. Dev tools (`dump_*`, `reach`) live as env-gated tests.
- Pixel look, no smoothing; no image or sound assets, everything is painted and composed in code. Rust 1.85, edition
  2024 (no let-chains).
- Nothing may cap growth: no fixed-width bitmask or fixed pool for rooms, people or items, no index kept across a
  frame into a list that changes. Saves and controls stay backward compatible. Room ids are saved: only append. The roster in `characters/` is saved:
  never reorder.
- Startup paints room 0 first and the rest on worker threads; draw code must tolerate missing textures.
- Props are drawn sorted by base y with the hero in between.

## Docs

The docs are for agents and must stay efficient: short, current, no repetition, no history (that is `CHANGELOG.md`).
When something changes, edit the line that describes it rather than adding a new one. `TODO.md` holds only future work.

## Commands

```sh
cargo run --release
cargo fmt --all
cargo clippy --release --all-targets -- -D warnings
BN_AUDIT=1 cargo test --release audit_report -- --nocapture   # layout audit per room (the test fails on any finding)
cargo test --release                                          # final check
```

Linux needs `libasound2-dev`, `libx11-dev`, `libxi-dev`. Dev switches: `BN_ROOM`, `BN_AT`, `BN_TIMING`; render tools
`BN_ROOMS=<path prefix> dump_rooms`, `BN_SPRITES=<ppm> BN_KINDS=A,B BN_VS=0,1 BN_GRADE=1 dump_sprites`,
`BN_REACH=1 BN_KINDS=A reach`, `BN_INTERIORS=<prefix> dump_interiors`, plus `dump_heroes`, `dump_poses`, `dump_critters`
and the other `dump_*` tools beside the art they show.

## Code map

- Shell: `main.rs` (`App`, `Assets`, the frame), `player.rs` (the hero's movement and drawing), `app/` (screens,
  talk, tasks; the room's life in `here.rs`, unsaved task state in `tasks.rs`, drawing in `scene.rs`), `gfx.rs` (screen, font, menus), `save.rs`, `progress.rs`, `options.rs`,
  `controls.rs`, `bits.rs` (growable id sets for saves), `worldmap.rs`, `voyage.rs` (boats, compass rule), `music/` (one `Track` per cluster; tunes in `scores.rs`).
- Figures: `rig/` (3D skeleton renderer), `heroes/` (outfits), `characters/` (roster; kit colours in `colours.rs`), `anim.rs`, `art.rs`, `fall.rs`, `dance.rs`.
- Painting: `canvas.rs`, `paint.rs` (six-tone ramps, lit volumes), `shadows.rs` (the one shadow pass), `look.rs` (ten
  ground painters per theme), `kit.rs` (shared sea, shore, jetty, crag), `regions.rs` + `regions/palettes.rs` (ground
  painters stamped from a palette), and the cluster ground modules `hollows.rs`, `rimelands.rs`, `marble.rs`,
  `olive.rs`, `heights.rs`, `lotus.rs`.
- Props: `props/` (`Kind`, footprints in `shape.rs`, `dispatch.rs`, shared trees, bushes and rocks), one `<cluster>_props/` per cluster, all built on
  `marble_props/solid.rs`.
- World: `world/` (`Room`, ground, bake), `rooms/` (ids, links, builder `B`, audit; one file per cluster),
  `interior/` (one furnishing function per style in `furnish.rs`), `ambient/` (fire, smoke, wind, glints; `sky.rs`).
- Combat: `combat/` (weapons; `foe.rs`: `Vitals` health, flash, shove and health bar, the `Foe` trait the hero's swing
  strikes; `missile.rs`: arrows and fireballs) and `app/fight.rs` (the swing, `hurt_hero` for every blow on the hero,
  missiles in flight). Every foe is built on these: a new one implements `Foe`, holds a `Vitals`, lands blows through
  `hurt_hero` and shoots `Missile`s. Fights in a room are `app/encounter.rs`: a task returns a `Plan` (foe, placed
  or in waves, a leader, beat-all or hold-out) from its `*_plan` (listed in `plan_here`) or starts one on a yes, and
  handles `Fell` and `Won` in `encounter_event`. Never hand-write spawning or counting.
- Life: `creatures/` (every animal: beasts, bears and wolves, and the harmless wild life of land, water and air in
  `wild.rs`, sharks in `shark.rs`; pictures in `paint.rs`), `bears.rs`, `dragon.rs`, `folk.rs` (NPCs
  who watch, talk and fight), `druid.rs`, `carcass.rs`, `bones.rs`, `butcher.rs`, `sticks.rs`, `flower.rs`.
- Story: `app/talk.rs` (lines, `Cue`s, questions, `talk_to`), `app/teachers.rs` (the teacher table), `app/hunt.rs`
  (folk and butchering), `app/quest.rs` (druid), `app/trials.rs` (training, Merlin's crowning), and the tasks'
  own files `app/tombs.rs`, `app/keep.rs`, `app/dragon.rs`, `app/sea.rs`, `app/camp.rs`. Progress lives in
  `progress.rs`: a new lesson or task is one `Flag` or `Count` line, saved under its own key.

## People

Arthur (`characters::ARTHUR`) is the only playable figure. People are NPCs in `Room::folk` or `Room::npcs`; each says
their name on first talk ("I AM <NAME>."), never shows a floating name, and **fights back** when struck with the weapon
that fits them (melee closes and swings, archers keep distance). A new NPC is not done until it does. Teachers set a
task before teaching; Merlin crowns Arthur in room 0 once he has learned from all of them. A teacher is one entry in
`app/teachers.rs` (stage, offer, yes, no, progress, teach, after); something that happens on a line is a `Cue` on it,
never a match on its text.

## World (real references; never shown in the game)

Clusters and room ids, with each cluster's teacher:

- **Green Hollows** (Celtic and Neolithic Britain; 0-3): sacred forest, druid grove (the druid), hillfort, stone circle
  (the sword in the stone).
- **Rimelands** (Vikings; 4-7): longship harbour (Leif: wolves, the knife, butchering), feast hall, rune ridge, forge.
- **Marble Dominion** (Rome; 8, 11-13): forum, triumphal way (senator: law), baths and tombs, lighthouse harbour.
- **Olive Coast** (Greece; 9, 14-16, 45, 46, 60): Acropolis, theatre, Delphi, Cycladic harbour, Dolphin Isle, shrine
  isle, Running Field (philosopher: mercy).
- **Lotus Heights** (Tibet, India; 10, 21-23): prayer-flag pass, cliff gompa (monk: destiny), Taj Mahal, Dravidian
  temple.
- **Golden River** (Egypt; 17-20, 47): delta, Giza, Karnak (priest: religion), Valley of the Kings, Luxor.
- **Celestial Court** (China; 24-27, 61): Great Wall, Forbidden City, Terracotta Army, Li River (sage: flute), the
  dragon's lair.
- **Sunrise Isles** (Japan; 28-31): Itsukushima, Fuji, Himeji (master: fighting), Zen garden.
- **Southern Reach** (Aboriginal Australia; 32-35): red plains, Uluru, Shell Beach (elder: sailing), reef.
- **Vine Kingdoms** (Maya; 36-39): shore, Chichen Itza (the revolt against the tyrant king), cenote, El Caracol.
- **Long Cloud Isles** (Polynesia, Aotearoa; 40-44): Maori landing (elder: haka), kauri forest, Rotorua, Ha'amonga,
  moai.
- **Twin Rivers** (Mesopotamia, Persia; 48-51, 62-64): Ishtar Gate (horse master: riding), ziggurat, palace, hanging
  gardens, the warlord's keep.
- **Broad Lands** (North America; 52-59): Great Lakes, wild rice lake, plains, Spirit Field (medicine man: fire),
  Grand Canyon, Cliff Palace, Arctic shore, inuksuk coast.

## Upgrading a room

1. Render it (`BN_ROOMS=<path>/room cargo test --release dump_rooms`, convert to PNG) and look.
2. Art: bring ground, props, life and music up to `STYLE.md`. New kinds: append to `props::Kind` (`has_canopy`,
   `footprint`, dispatch, the test `ALL`), a `rooms::wide_reach` entry (from `reach`), `filler()` and theme in
   `rooms/audit.rs`, interiors in `interior/`, no-cast list in `shadows.rs`, a skirt in `regions.rs::skirt`. New
   rooms: ids in `rooms/mod.rs`, builder, links or docks, and one line in `rooms/table.rs` (cluster, map square); a new
   cluster is one line in its `CLUSTERS` (name, tune, map tile and colour).
3. Puzzle and combat: build them from the shared systems; extend those rather than writing a local version.
4. Check enlarged sprites (`dump_sprites`, `BN_GRADE=1`) and the real game.

## Definition of done

Release build, `cargo fmt`, clippy clean, audit at zero, the result looked at in the game, no dead code left behind,
`CHANGELOG.md` updated, and any doc line that changed edited in place (`TODO.md`, this file, `STYLE.md`, `README.md`).
One reviewable patch, then stop for the user's review.
