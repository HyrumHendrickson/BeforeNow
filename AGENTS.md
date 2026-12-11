# AGENTS.md

Guidance for AI coding agents (and humans) working on Before Now.

## Purpose

Before Now is a game about experiencing the beauty of the world: a hero walks and sails through rooms built from humanity's
old places, art and culture (stone circles, longhouses, forums, pyramids, monasteries, palaces, shrines, reefs, jungle
temples, island statues). It plays like the classic top-down adventure games (one screen per room, exits at the edges) at a high pixel
resolution, but exploration and looking are the point; combat and items come later and must serve that.

Design principles that follow from this:

- **Beauty first.** Add colour, life and small animation before adding systems. If a choice is between prettier and simpler,
  say so and ask.
- **Invented names.** Every name the player sees (clusters, rooms, characters) is invented, never a real culture, place or
  person. Real references live only in this file (see the world guide below) and in code comments.
- **Procedural art.** No image assets; everything is painted in code, in a flat 2D pixel style.
- **A consistent world.** Places lie where their real counterparts lie: boats follow a compass rule and the world map
  mirrors the geography.
- **Step by step.** The game grows one reviewable patch at a time (see `CHANGELOG.md`).

## Overview

Rust 2D pixel-art game on macroquad 0.4. No external assets: heroes, world and font are generated in code.
The game renders into a fixed 1920x1080 target (`gfx::RW`, `gfx::RH`) that is scaled to the window. There are two
coordinate spaces: the world, heroes and weapons use render pixels (call `gfx::use_native()`), while menus and the
HUD are laid out on a 960x540 grid (`gfx::VW`, `gfx::VH`, call `gfx::use_ui()`; one unit is `gfx::PX` = 2 render
pixels). `Screen::begin` leaves the UI space active, and `Screen::mouse()` returns UI coordinates.

## Commands

```sh
cargo run --release                          # play
cargo fmt --all                              # format (rustfmt.toml: width 120)
cargo clippy --all-targets -- -D warnings    # must pass with no warnings
cargo test                                   # unit tests
```

On Linux the build needs `libasound2-dev` (audio), `libx11-dev` and `libxi-dev`. All three of fmt, clippy and test must be clean before a change is complete. CI enforces them.

## Architecture

- `main.rs`: `App` owns the current `Scene` (Title, Slots, CharSelect, ConfirmDelete, Settings, Playing, Paused, Map).
  Each scene has a `*_screen` function that draws and returns a transition.
- `gfx.rs`: `Screen` wraps the render target. Use `Screen::mouse()` for mouse position in virtual coordinates; never
  use raw `mouse_position()`. Text uses the built-in 5x7 bitmap font (A-Z, 0-9 and `- / : . ! ?`); other
  characters are not drawn, so keep UI strings uppercase and within that set.
- `rig.rs`: the hero renderer. A hero is a list of `Prim`s (ellipsoid, tapered capsule, rounded box; optional clip
  plane and fixed tone) attached to the 16 `Bone`s of a skeleton. `Pose` holds every joint angle; `skeleton` turns a
  pose and a yaw into bone transforms; `render` ray-marches the parts from a side-on camera (`PITCH` is 0), shades each region flat with a
  bevel (lit upper-left rim tone 2, shadowed lower-right rim tone 0, glint tone 3; there is no lighting), adds dark lines where limbs overlap and an
  outline, and returns an `art::Canvas`. Model space: +y up, +z the way the hero faces, +x the hero's left.
- `heroes.rs`: the parts of each hero (`hero_parts`) and weapon (`weapon_parts`, in the right hand's space, the weapon
  extending along -y from the grip). To change a look, edit these lists; sizes are model units (about pixels at scale 1).
- `anim.rs`: poses and the `Animator`. Locomotion, jump wind-up, air and landing poses are blended from continuous inputs
  (`AnimInput`) and eased towards the target every frame; swings are keyframed (`swing_pose`) and layered on top.
  `ground` lowers the pelvis so the lowest foot touches the ground; the foot stays flat automatically (`Leg::ankle` is
  an offset from flat).
- Resolution: heroes render at `WORLD_K = 0.5` art pixels per model unit and are drawn 2x (`PIXEL`), so keep part radii
  at about 1.5 model units or more or they drop out. Menu draws must use whole-number scales to keep pixels even.
- `art.rs`: `Canvas` of pixels that carry a material (`Part`) and a tone 0..3; colours come from per-hero palettes.
- `combat.rs`: `Weapon` kinds, durations, motion type (slash or thrust) and length. `CHARS[i].weapon` selects the weapon.
- `characters.rs`: `CHARS` is the roster (order is persisted in saves as an index, so do not reorder or insert
  entries without a migration), the palettes, and `Heroes`, which owns the parts and the textures: `draw_world` for the
  player, `draw_still` for finished menu pictures and `draw_live` for the one animated menu hero. Each texture is
  shared, so draw at most one hero per frame through `draw_world` and one through `draw_live`.
- `controls.rs`: `Action` enum and `Controls`. Gameplay code asks `controls.down(Action)` or `pressed(Action)`;
  never hardcode gameplay keys. Menus intentionally use fixed navigation keys.
- `save.rs`: text `key=value` slot files in `before_now` (the game's first name was Pixel Quest; `migrate_legacy` copies the old
  `pixel_quest` folder once and must keep working), atomic write (temp file then rename). Validate on decode. Version 1
  saves used a 960x540 world and are scaled by 2 on load; version 3 adds `room`; version 4 renumbers the rooms (older saves start in room 0).
- `canvas.rs`, `props.rs`, `rooms.rs`, `world.rs`: the map. Everything is painted in code at art resolution (960x540,
  one art pixel is 2x2 render pixels). `props.rs` has one painter per `Kind` plus its blocking `footprint`; `rooms.rs`
  builds each `Room` (exits, paths, water, props); `world.rs` holds `Room` (collision, exits), the ground painter and
  `WorldGfx` (textures). Room ids are persisted in saves: only add new ids at the end. To add a room, write a builder in
  `rooms.rs`, add it to `build()`, connect it with an entry in `LINKS` (both exits are made from it; a room has at most one exit per side) or a `Dock` for
  boats, and run the tests: they check that
  exits are reciprocal, arrivals are free and every exit is reachable. `BN_SPRITES=/tmp/s.ppm cargo test dump_sprites` and
  `BN_ROOMS=/tmp/room cargo test dump_rooms` write contact sheets to look at.
- The world map (`worldmap.rs`) has an overview (cluster tiles at `overview_pos`) and a per-cluster view that uses `POS`; a new
  cluster needs an `overview_pos` entry and a `PALETTE` colour (tests check both).
- Docks follow a compass rule (pier on the shore facing the destination; arrival on the opposite shore). Update `geo()` in the
  `rooms.rs` tests when adding a docked room: `every_pier_faces_the_way_the_boat_goes` checks it.
- Loading: `WorldGfx::start_bake` paints rooms on worker threads (room 0 first) and `Baker::pump` uploads the textures a
  little each frame, so the title screen opens at once. Draw code must tolerate missing textures; gameplay shows a progress
  screen until `Baker::done()`. `BN_TIMING=1` prints timings; `BN_TIME=1 cargo test --release where_the_time_goes` profiles painting.
- `options.rs`: `Options` (currently `world_map`, default off) in `options.cfg`. `worldmap.rs`: `POS` gives every room a
  grid square (east is +column, south is +row); a new room needs an entry there, and the tests check that links agree with
  it. The map is only reachable when `Options::world_map` is on.
- `voyage.rs` holds the boat journey state and timings (driven by `App::voyage_step`); `ambient.rs` draws smoke, fire,
  wind, leaves, gulls, sheep, koi, reef fish, kangaroos, butterflies, fireflies, water glints and cloud shadows as pure
  functions of time over the finished scene. `WorldGfx::draw_props` adds contact shadows and the wind sway (`shadow_radius`, `sway_of`).
- `paint.rs` and `hollows.rs`: the painterly toolkit and the first cluster painted with it. `paint.rs` has six-tone
  hue-shifted ramps (`ramp6`: cool shadows, warm lights), lit spheres (`lump`), faceted lit stone blocks (`faceted`) and
  cylinder-lit trunks. `hollows.rs` has the Green Hollows sprites and the ground, path, plaza, water, beach, decoration,
  rampart and chalk-horse painters. `world.rs` calls them only for themes where `hollows::redone(theme)` is true.
- `creatures.rs`: wandering animals. A room lists `Spawn`s with `B::critter`; the App runs them (`update`) and draws them in the hero's depth order. Poses are painted in code.
- `music.rs`: tunes written as notes and synthesised at start-up into an in-memory WAV (no audio files). Add a `Track`, its notes and a `track_for` arm when a cluster is redone.
- `hollows_props.rs`: the Green Hollows' buildings, boat and monuments, each designed from scratch (a roundhouse with a
  porch, a hide boat, a barrow that melts into the ground, trilithons with three visible faces). Take new clusters' big sprites
  from here as the model: redo the silhouette and construction, not only the colours.
- `rimelands.rs` and `rimelands_props.rs`: the Rimelands' ground, roads, court, fjord, shore, piers, decoration and skirts, and its sprites (trees, halls, longship, runestones, ship mound, forge, slip, boat shed, fish rack, charcoal clamp, feast table). `hollows::redone` includes `Theme::Viking`; `hollows.rs` hands `terrain`, `path_pixel` and `decorate` to `rimelands`, and `world.rs` branches on the theme for the plaza, water, beach, deck and skirts. Build new clusters the same way: their own module pair and a branch in those places. `rimelands_props.rs` also has helpers for boards, logs, roofs (turf, shingle, sod, thatch), carved doors, shields and stems that follow a path.
- `ambient::draw_sky` draws a room's sky (the northern lights, Mead Hall only) right after the ground; `ambient::draw` draws the rest above the props.
- `interior.rs`: the rooms behind doors. `enterable(kind)` lists the buildings with a door; `build` paints one interior (hall, hut, workshop, boat shed or grand house) and its collision from the building's kind, look and theme. The hero presses the use key (E) at a building's front to go in and at the door mat to come out; `App::go_in` and `App::indoors` in `main.rs` run it. The walk through the door is `DoorWalk`/`door_step` in `main.rs` (walk to the door, fade, walk on); fires inside are `Inside::flames`, drawn animated by `interior::draw_flames` over a picture that holds only embers. Mounds (barrow, ship mound) are enterable too. `Room::finish` callers go through `B::keep_doors_clear`, which removes anything in front of a door. Interiors are decoration only so far. `BN_INTERIORS=/tmp/in cargo test --release dump_interiors` writes pictures, and `BN_AT=x,y` (art pixels) with `BN_ROOM` puts the hero beside a door in the real game.
- Props are drawn sorted by their base y with the hero in between (`Room::split_at`); keep that order. Bake once,
  keep per-frame drawing cheap.

## Redoing a cluster's art

The user's standing preferences (3D-looking buildings, no coloured orbs, uncrowded rooms, calm ground, believable trees,
subtle smooth effects, enterable buildings) are written in `TODO.md` under "What the user likes and dislikes". Read it
before starting and check every item against your captures.

A redo is total: new silhouettes, new constructions and new floor plans, not recolours. Run the layout audit (`cargo test
audit_report -- --nocapture`) and keep the redone rooms at zero findings; set `b.clear_art = true` in a room's builder so
large features keep trees away from their pictures, and use `put_v` to choose a stone's shape or a house's look.

Clusters are repainted one at a time, in id order (the Green Hollows and the Rimelands are done). To repaint one:

1. Read `paint.rs` and the sprites in `hollows.rs`, and render the cluster first (`BN_ROOMS=/tmp/room cargo test --release
   dump_rooms`, then look at the PNGs). The dump applies the game's colour grade, which already boosts saturation by
   30-85%, so write palettes with moderate chroma: a palette that looks vivid raw turns neon in the game.
2. Redesign sprites freely, but set their footprints in `props::footprint` to match the new art, check the layout audit,
   and add a size/footprint test like `redesigned_sprites_cover_their_footprints` in `hollows.rs`.
3. Paint with the toolkit: light from the upper left, six tones per material, dithering only where two tones meet, no
   noise standing in for form. Prefer lit volumes (clumps, facets, cylinders) over random speckle.
4. Add the cluster's themes to `hollows::redone` (or give the cluster its own module and the same kind of switch) so
   the older painters in `world.rs` keep serving the clusters not yet done. Props shared with other clusters (trees,
   rocks, barrels) improve everywhere at once; look at them in their other rooms.
5. Update `CHANGELOG.md`, and run fmt, clippy and the tests.

## Adding a cluster

1. Add the room ids at the end of the id list in `rooms.rs` (ids are persisted in saves), bump `ROOM_COUNT`, and add the ids to
   `cluster()`.
2. Write a builder per room, add it to `build()`, connect rooms with `LINKS` and boats with docks (pick sides by the compass
   rule), and add each room to `geo()` in the tests if it has a dock.
3. Give each room a grid square in `worldmap::POS`, the cluster a tile in `overview_pos` and a colour in `PALETTE`.
4. New props go in `props.rs` (a `Kind`, `footprint`, `sprite` arm, and the `ALL` test list); new themes need arms in every
   `Theme` match in `world.rs`.
5. Add the cluster to the world guide below, update `CHANGELOG.md` and the README counts, regenerate `docs/images/world.png`,
   and run fmt, clippy and the tests.

## World guide: what each section is based on

Clusters are listed in the order of their ids. "Reached" says how a player gets in. The real-world references are for
developers; they never appear in the game.

**The Green Hollows** (Celtic and Neolithic Britain and Ireland; rooms 0-3). Reached from the start.
- The Deep Wood: the dense sacred forests of Iron Age Europe; the hub, with its tree walls.
- Mistletoe Grove: a druids' grove, with a cauldron and a standing stone.
- Hillfort of the Chalk Horse: Iron Age hillforts and chalk hill figures such as the Uffington horse.
- The Ring of Giants: stone circles and trilithons (Stonehenge, Avebury, Callanish) on an island, with a dawn sunrise.

**The Rimelands** (Viking-age Scandinavia; rooms 4-7).
- Gale Harbor: a longship harbour on a cold sea, with wind streaks.
- The Mead Hall: a longhouse feast hall; aurora overhead.
- Rune Ridge: rune stones and stone ship settings, plus a ship-burial mound (Oseberg and Gokstad), with aurora.
- The Ember Forge: a smithy with glowing coals, charcoal clamps and a shipwright's slip.

**The Marble Dominion** (Imperial Rome; rooms 8, 11-13).
- The Grand Forum: the Roman Forum, with columns and statues.
- The Sand Arena: the Colosseum and amphitheatres, with chariot ruts in the sand.
- Aqueduct Road: aqueducts such as the Pont du Gard, with a bathhouse (thermae) giving off steam.
- Lantern Harbor: a Roman port with a lighthouse (Ostia and the Pharos).

**The Olive Coast** (Classical Greece and its islands; rooms 9, 14-16, 45, 46).
- The High Citadel: the Athenian Acropolis, with a Parthenon.
- The Stone Theatre: the stone theatre at Epidaurus.
- Oracle Cliff: Delphi and its sanctuary on a cliff.
- Whitewash Harbor: whitewashed Cycladic villages, with a pottery market and triremes.
- Dolphin Isle: a small Aegean island with a tholos, olive groves and the dolphins of Minoan art.
- Shrine Isle: a rocky isle with a hilltop temple and a lighthouse (Sounion, Aegina).

**The Lotus Heights** (Tibet and India; rooms 10, 21-23).
- The Flag Pass: Himalayan passes with yaks, chortens, mani walls and prayer flags that flutter.
- The Cliff Gompa: a Tibetan cliff monastery (dzong and gompa).
- The Pearl Tomb: the Taj Mahal and its reflecting pools.
- The Lamp Temple: a Dravidian Hindu temple with a gopuram, a shikhara and the ghats at Varanasi, with elephants.

**The Golden River** (Ancient Egypt; rooms 17-20, 47).
- Reed Landing: the Nile delta, with papyrus reeds and mud huts; the Egyptian side of the Mediterranean.
- The Great Peaks: the pyramids and sphinx of Giza.
- The Hall of Pillars: the hypostyle hall at Karnak, with pylons and obelisks.
- The Valley of Sleepers: rock-cut tombs of the Valley of the Kings.
- The Great River: the Nile at Luxor, with a bridge, feluccas, papyrus fishing boats, shadufs and an obelisk.
- It joins the Twin Rivers on foot (Great River to the Bull Palace).

**The Celestial Court** (Imperial China; rooms 24-27).
- The Long Wall: the Great Wall, with watchtowers and a pailou gate.
- The Vermilion Palace: the Forbidden City, with a pagoda and tea terraces.
- The Clay Army: the Terracotta Army of Qin Shi Huang.
- Mist River: the karst peaks of the Li River at Guilin, with mist and junks.

**The Sunrise Isles** (Japan; rooms 28-31). Reached by sea from Mist River.
- Floating Gate Cove: the torii of Itsukushima standing in the tide.
- The Sacred Peak: Mount Fuji, with a hot spring where snow monkeys bathe.
- Castle of the White Heron: Himeji Castle.
- The Quiet Garden: Kyoto's raked-gravel Zen gardens.

**The Southern Reach** (Aboriginal Australia and the Great Barrier Reef; rooms 32-35). Boat only, by design.
- The Red Plains: the red centre, with gum trees, termite mounds and kangaroos.
- The Great Monolith: Uluru, with a rock-art cave and a billabong with galahs and egrets.
- Shell Beach: Shark Bay's Shell Beach on the Indian Ocean.
- The Coral Reef: the Great Barrier Reef; only reachable from inside this cluster.

**The Vine Kingdoms** (Maya Yucatan; rooms 36-39). Boat only, and on foot from the Broad Lands.
- The Jungle Shore: the Caribbean coast of the Yucatan, with macaws overhead.
- The Plaza of Steps: Chichen Itza, with a stepped pyramid and a ball court.
- The Sacred Sinkhole: a cenote.
- The Star Tower: El Caracol, the observatory at Chichen Itza.

**The Long Cloud Isles** (Polynesia and Aotearoa; rooms 40-44). All islands, many sea routes.
- Tide Landing: a Maori landing place with waka, pataka and carved poles, and a marae where a haka is performed.
- The Great Fern Wood: New Zealand's kauri forest and tree ferns.
- The Steaming Vale: the geothermal country of Rotorua, with a palisaded village and a wharenui (meeting house).
- The Stone Gate Isle: the great stone trilithon of Tonga (Ha'amonga).
- The Watchers Isle: the moai of Rapa Nui (Easter Island).

**The Twin Rivers** (Mesopotamia and Persia; rooms 48-51). On foot from the Cliff Gompa or the Great River.
- The Glazed Gate: the Ishtar Gate of Babylon, in glazed blue brick.
- The Brick Mountain: a ziggurat such as the Great Ziggurat of Ur, beside irrigated fields.
- The Bull Palace: Assyrian and Persian palaces, with lamassu (winged bulls) and columns (Nineveh, Persepolis).
- The Canal Gardens: Mesopotamian irrigation and the Hanging Gardens of Babylon.

**The Broad Lands** (North America; rooms 52-55). Boat from Gale Harbor and the Jungle Shore; on foot from the Vine Kingdoms.
- The Great Lakes: lake country of the Woodland peoples, with canoes and tipis.
- The Great Plains: the prairie of the Plains peoples, with bison and tipis.
- The Grand Canyon: the red buttes and strata of the American Southwest.
- The Frozen Shore: the Arctic coast of the Inuit, with igloos and snow.

## Conventions

- Keep the pixel look: draw at virtual resolution, no sub-pixel smoothing of sprites.
- Prefer small pure functions with unit tests for anything not requiring a window (encoding, bindings, layout math).
- Do not add binary assets without discussion; procedural generation is a project goal.
- Format changes to save or control files must stay backward compatible or bump a documented version.
- Update `CHANGELOG.md` for user-visible changes.

## Previewing heroes and testing the UI

- Every hero from eight angles: `BN_SHEET=/tmp/sheet.ppm cargo test dump_heroes`.
- One hero through walking, jumping and swinging: `BN_ANIM=/tmp/anim.ppm BN_HERO=1 BN_YAW=0.6 cargo test dump_anim`
  (view with `convert /tmp/anim.ppm /tmp/anim.png`).
- Render time per hero: `BN_TIME=1 cargo test --release time_render -- --nocapture` (about 3 ms in the world).
- Headless UI checks on Linux: run under `xvfb-run` with `LIBGL_ALWAYS_SOFTWARE=1` and
  `BEFORE_NOW_SAVE_DIR=<temp dir>` so real saves are untouched; inject keys with XTEST and capture with
  `import -window root`.

## Developer switches and traps

- `BN_ROOM=<id>` starts any save slot in that room (to look at one room in the real game).
- `BN_ROOMS=/tmp/room cargo test --release dump_rooms` writes `/tmp/room<id>.ppm` for every room. The prefix must be a
  path; never run it with a bare name, which writes `.ppm` files into the repo (they are git-ignored now, but a past
  commit shipped 56 of them by accident). Check `git status` before committing, and never `git add -A` blindly.
- `BN_PROBE=<room> cargo test --release probe_water_frames -- --nocapture` prints brightness per water frame
  (`BN_PROBE=list` lists the rooms that have water). `BN_CRITTERS`, `BN_WAV`, `BN_SPRITES`, `BN_KINDS`, `BN_V`, `BN_VS`
  dump animals, the tune and sprites.
- The game draws into an offscreen target that is shown opaque (`gfx.rs`); any translucent layer would otherwise dim the
  screen. If the screen ever pulses, measure real captures (see the xvfb note above) rather than trusting the baked
  frames: the strobe once came from drawing, not from the pictures.
- Audio: `music.rs` needs no files. quad-snd's audio thread panics when there is no sound device; the game survives
  that and prints "Audio thread died", so do not call mixer functions needlessly every frame.

## Definition of done

Builds in release mode, fmt/clippy/test clean, behavior verified by running the game when the change is visual,
and docs (README, CHANGELOG, this file) updated if behavior or structure changed.

## Facing and animation notes

- Leg length is `rig::LEG_K` of the natural model; `ground` and `skeleton` use `rig::THIGH`/`SHIN`. Leg parts in
  `heroes.rs` are written at natural length and squashed in `hero_parts`, so keep writing them at 19.0 / 16.5.
- Idle breathing lives in `anim::locomotion` and is weighted by `1 - amp`.

- Flat 2D style: do not reintroduce lighting or camera tilt. Heroes are drawn in `characters::FACINGS` (32) snapped
  yaws, and the shown pose is held at `anim::ANIM_FPS` (12) by `anim::Stepper`. `Bone::Weapon` keeps weapons at full
  length (see `rig::weapon_xf`).

- `Player.facing` is an angle in radians (0 = east, pi/2 = south). The rig is turned by `pi/2 - facing`; movement and
  weapon aim use the exact angle through `dir_vec`.
- Swings lock movement and turning (`Player::step`); the lunge comes from the key poses' pelvis offset, so the feet stay
  planted. Jump state lives in `Player::windup`, `landing` and `dust`.
