# To do

Plans for work that is not finished yet. Move an item to `CHANGELOG.md` when it ships, and keep this file short.

## Status

Done: the Rimelands (rooms 4-7), a total redo in `rimelands.rs` and `rimelands_props.rs` (see `CHANGELOG.md`). Before that, the Green Hollows (rooms 0-3): help-text setting, layout audit and new floor plans, redesigned sprites, fused
winding roads, ground skirts, layered trees (81 looks), 12-frame cross-faded sea, wandering sheep, deer, hares and
bison, a procedural tune with a MUSIC setting, canopy fade over the hero, direction-dependent walking speed, jumping
over low obstacles. See `CHANGELOG.md`.

Next job: **repaint the next cluster, the Marble Dominion (Rome, rooms 8 and 11-13; read the world guide in
`AGENTS.md`)** as a total redo, one patch per cluster, then stop for the user's review. Then the rest in id order.

## Handover to the next agent (Marble Dominion)

What the Rimelands taught us, so the next cluster goes in one review round instead of five:

- **Look at real captures before you send anything.** Dumps (`BN_ROOMS`, `BN_SPRITES` with `BN_GRADE=1`) are not enough;
  render the real game with `BN_ROOM=n BN_AT=x,y` (see `AGENTS.md`). Look at every ambient effect in motion, the
  doors, and one walk in and out of a building.
- **Per cluster, plan these from the start:** 3D buildings (second face, roof thickness, footing); each building kind
  that has a door added to `interior::enterable`, `label` and `style` (Rome probably wants `Style::Grand` for villas and
  temples; add a style with its own furniture for baths, a forum hall or a barracks); open flames inside go in
  `Inside::flames` (animated), never painted into the picture; anything with a visible door (tombs, mounds, gates) is
  enterable too.
- **Keep doors clear.** `B::keep_doors_clear` removes props in front of an enterable building and a test checks it, but
  also compose rooms so the way to each door is a road or open ground.
- **Fewer, clearer things.** He asked for fewer rocks twice and for readable painted stones. A ring must read as a ring,
  a road as a road. Prefer one strong feature per area. Check every painted symbol at game scale.
- **Sky effects** (like the aurora, `ambient::draw_sky`) are drawn before the props, belong to one room, close the top of
  the room with solids (`Room.extra`), and nothing but trees may reach into them (a test checks bushes and houses).
  Smoke and trees stand in front of the sky.
- **Draw order:** props, animals and the hero are one depth-sorted pass in `Game::scene`. Do not add a separate pass
  that draws creatures over tree crowns.
- **Open question from the user:** he asked for "the program ready to be scaled". It is unclear whether that means more
  rooms, speed or code structure; ask him once before a big refactor. So far only dead code was removed and duplicate
  helpers merged (`paint::put`). `props.rs` (3800 lines), `rooms.rs` (2800) and `main.rs` (1800) are the big files, and
  `props.rs` carries a module-wide `allow(dead_code)` for the sprites of clusters not yet in a room.
- **Patch delivery:** he applies one patch at a time on top of what he already has. Keep a clone of his last applied
  state, rebuild the diff against it, and never include deletions of files he removed by hand. Verify on a fresh clone.

## How the user works (read this first)

- The user (Hyrum) plays and reviews each patch, then reports what looks wrong. Expect feedback like "x looks weird";
  fix it and send a follow-up. He wants the full redo each time, not a paint job, with vibrant but not neon colour.
- He does not want to use git beyond applying one file. Deliver **one patch file** that applies cleanly to his current
  tree with `git apply` (or `git am`), built from `git diff`/`git format-patch` against the last patch he received.
  Never leave stray files in the diff: check `git status` and `git diff --stat` first. Test that the patch applies to a
  fresh clone and passes `cargo check --locked`.
- Do not push to his remote. Keep replies short and professional (no emojis or slang); he is a software engineer with a
  maths degree and is on Debian (also Windows). Offer the next step in a line.
- Always run fmt, clippy `-D warnings`, `cargo test --release`, and look at real captures (`/tmp/tools`-style helpers
  are not in the repo: use `BN_ROOMS`, `BN_ROOM`, and xvfb with `LIBGL_ALWAYS_SOFTWARE=1`, see `AGENTS.md`).
- Rust 1.85, edition 2024: no let-chains. Room ids and the order of characters are append-only (saves store them).

## What the user likes and dislikes (read this second)

Collected from his reviews; follow these in every cluster without being asked again.

**Look and feel**
- Historical flavour first. Each cluster should look like the real place and period it is based on (see the world guide
  in `AGENTS.md`), with invented names for everything the player sees.
- Buildings must look **3D**: show a second face (an end wall and gable seen at an angle), roof thickness, eave shadow,
  a stone footing and corner posts, not a flat front elevation. Do the same for ships, huts and monuments where it fits.
- **No coloured orbs.** He dislikes painted shield discs, bead-like dots and other round colour accents on houses and
  ships. Use structure instead (oar ports, carved bands, planks, furniture).
- **Not crowded.** Fewer props with room to walk and breathe. One main feature per area, a few supporting pieces, thin
  scatter and a thin tree border. When he says "a little crowded", cut roughly a third of the props and scatter.
- Ground must be calm and clean. No blotchy camouflage patches, no high-contrast granite or mud blotches, no strange
  stains. Keep covers soft, low in contrast and few; plain turf with gentle variation beats busy patterns.
- No odd or "weird" trees (for example the hollow oaks with ribbons in the Mistletoe Grove were removed). Trees should
  read as a believable species: spruce with drooping boughs, Scots pine with bare trunk, birch.
- Ambient effects must be smooth and subtle, never blocky. The aurora is soft curtains of rays (many thin slices,
  green and violet, faint), not stacked rectangles. Check every moving effect in the real game, not only in dumps.
- Runestones and painted stones must be **readable at a glance**: a clear red cross, a dark serpent, a ship. Avoid
  tangles of small marks. Bases must not be thin; a stone stands on a broad foot. He liked the dark serpent beside a red
  cross and the obelisk.
- **No bare granite** or exposed rock patches on the ground, and no rock clusters where a ring or a line is meant (the
  Ring of Giants must read as a ring).
- Weather and sky effects such as the northern lights belong to **one room** and sit at the top like a horizon, over open
  sky instead of a wall of trees.
- Doors must never be blocked by stones or trees. Animals must be drawn in depth order with trees (never on top of a
  crown). Fires inside buildings must move.
- Vibrant but not neon. The in-game colour grade already adds saturation, so use moderate chroma.

**Gameplay and structure**
- Buildings can be entered with the use key (E, same as boarding a boat). Inside is a small decorated sub room
  (`interior.rs`); for now it is decoration only and has no other function. Keep every building kind that has a door
  enterable and give each style its own furniture.
- Animals and life are wanted in every room (ponies, goats, sheep, smoke, gulls).

**Process**
- Show results by looking at real captures, and say so briefly. Deliver one patch, short professional reply, one-line
  next step. He reviews each patch and sends corrections as plain sentences; apply them all, rerun the checks and send a
  fresh patch against his current tree (rebuild it from the clean baseline plus all changes so far).

## Open items for the Green Hollows

- [ ] Herd cohesion for sheep and bison, and crows (small). Hare and deer behaviour can still be tuned.
- [ ] A tune that changes with the time of day, or a second section near the Ring of Giants.
- [ ] The Hillfort gate gap is a clean vertical cut in the ramparts (they now taper, but check it in the game).
- [ ] Sway of tree crowns beyond the existing whole-sprite sway (would need a shader).

## Gameplay still to do

- [ ] Give interiors a purpose (people to meet, items, quests). They are decoration only so far; see `interior.rs`.
- [ ] Jump heights: only `Rock`, `SnowRock`, `Bush`, `Barrel` and `Amphora` can be jumped (`props::low_height`). Decide
      with the user about other small props (fences, logs, low walls) when later clusters add them.
- [ ] The hero can land inside a low obstacle he jumped at the edge of; he can walk out. A push-out on landing would be
      tidier.
- [ ] Test the GitHub workflows (CI and release); they have never run on the new audio dependency
      (`libasound2-dev` is installed in both).
- [ ] Run the layout audit on all 56 rooms (`BN_AUDIT=1 cargo test --release audit_report -- --nocapture`) and fix what
      it finds as each cluster is redone.
- [ ] Convert the remaining ambient animals (kangaroos, koi, llamas and so on) to `creatures.rs` as their clusters are
      redone; add species there (poses are painted in code, see `animal`).
- [ ] Parallax backdrops were skipped on purpose; revisit after several clusters are done.

## The standard for every cluster (read before starting one)

A cluster redo is a rebuild, not a repaint. Anything left looking like the old version is a defect. For each cluster:

1. **Every sprite gets a new silhouette and construction.** Compare the old and new at 2x: if the outline is the same,
   redo it. Buildings need a distinct roof form, entrance, wall construction, base and weathering; boats need real hulls
   with interiors; monuments need three visible faces (lit top, front, dark flank); props need companions and variants.
2. **Every kind has at least three variants** (ideally layered, like trees: trunk x crown x tint x detail), chosen per
   placement from a seed, so no two neighbours match.
3. **Every room gets a new floor plan.** Move, add and remove props freely (room ids and exits stay). Compose scenes
   (a hamlet round a fire, a ring with an avenue) instead of scattering. The layout audit must report zero findings.
4. **Ground:** new terrain with at least three materials per room, mounds and walls painted into the ground with skirts
   and cast shadows, worn earth round big props, and no hard prop outlines at the foot.
5. **Roads:** winding splines merged into one surface at junctions, never straight, with banks, ruts and varied width.
6. **Water and shores:** at least 12 cross-faded frames, a lit shore, foam, and piers with piles, rope and shadows.
7. **Layers:** ground, decals, y-sorted props, canopy over the hero, foreground edge foliage; drifting cloud shadow or
   light shafts where it suits the theme.
8. **Life:** wandering creatures with walk cycles, ambient motion (smoke, flags, birds) positioned from the new art.
9. **Music:** one short looping tune per cluster.
10. **Colour:** vibrant but not neon; check the real in-game capture, since the colour grade is applied on top.
11. **Check** with old/new sprite sheets and room captures, then the real game under a virtual display.

## Later

- [ ] Repaint the other eleven clusters one at a time in id order as total redos (the Marble Dominion next). One patch per
      cluster, with a review between, following the standard above.
- [ ] A tune for each cluster as it is redone: add a `Track`, its notes and a `track_for` arm in `music.rs`
      (rooms outside the done clusters are silent until then).
