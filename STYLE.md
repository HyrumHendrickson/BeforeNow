# STYLE.md: rules every cluster follows

These rules keep all clusters looking like one world. They bind every new cluster and every redo. `AGENTS.md` says how
to work; `TODO.md` says what is next and what the user likes; this file says what "correct" looks like. If a rule here
and a cluster disagree, fix the cluster, not the rule. Change a rule only when the user asks.

## 1. One light, one shadow system

- The light comes from the **upper left and a little towards the viewer** (`paint::LIGHT`). It never changes, in any
  room, cluster or interior.
- Lit faces: top and left. Shaded faces: right and front-low. A building's visible side wall is its **right** wall, and
  it is always the darker of the two walls. Never light a right wall brighter than the front.
- Cast shadows fall **to the right and a little towards the viewer** (down on screen). A shadow is the thing's own
  silhouette laid on the ground from its base, so it has the thing's shape (a tree has a crown-shaped shadow, a statue
  a figure-shaped one, a house a box-shaped one). No blobs, no shadows to the left, no shadow that starts away from the
  base.
- There is **one** shadow system for a prop, baked into the ground by `shadows::cast` for every redone cluster. A new
  cluster gets it by being listed in `hollows::redone`; a kind that must not cast is added to `shadows::casts`. Do not add
  a second shadow for the same prop (no extra ellipse under a prop that already casts a baked shadow). Shadows lie on
  the ground only: never over a sprite, never over water except a pier's or a bridge's, and they are drawn after paving,
  roads and plazas, so they fall across those too.
- Shadow colour leans cool (blue-violet), never grey or black, and never more than about 45 percent darker than the
  ground under it (`shadows.rs` uses about 30 percent). Soft ground shows through. The shadow of a small thing is small: a hare or a bush casts almost none.
- Flying and floating things (birds, smoke, sparks) do not cast a ground shadow in the baked pass.
- Shadow edges are hard but dithered by one pixel; no smooth gradients inside a shadow.

## 2. Perspective: the game's oblique view

The world is seen from the south, slightly above, in a 3/4 view. Everything obeys it.

- A paved floor (a forum, a court) is laid in a plain grid of slabs wider than deep (about 26 by 15), never in running bond,
  which reads as a standing wall. Give it thickness: a front face of blocks, a lit lip and a contact shadow.
- A passage or arch has depth: a left wall in shade, a vault overhead, a paved floor, and a far opening through which
  only the overlap of the near and far openings shows (`monuments.rs::arch`). Curved walls (amphitheatres, drums) are
  bent so their base, tiers and rim curve together.
- Ground is a plane seen at a shallow slope: circles on the ground are drawn as ellipses about 0.3 to 0.45 as tall as
  wide (rings, plazas, fountains, mounds, water edges). Never a perfect circle on the ground; never a flat top-down
  rectangle for a tall thing.
- **Every building and monument is a solid with**: a front face (south), one visible side face (east, drawn at an angle
  and shaded), a roof or top with real thickness and an overhang, a footing or plinth, and a contact line where it meets
  the ground. No gaps, no floating parts, no section whose edge fails to meet its neighbour, no hole through a wall
  where the sky or ground shows. Check each sprite enlarged.
- Receding edges (the side wall's top and bottom, roof ridges seen from the side) slope **up and to the right** by the
  same angle for every building in the game (about 1 pixel up per 2 pixels across). Vertical edges stay vertical.
- Things further away are not smaller; depth is shown only by where the base sits (higher on screen is further) and
  by draw order. Props are drawn sorted by base y, with the hero in between. Never break that order for looks.
- Bigger things sit lower and are drawn fuller; do not draw a detail on a far wall that could not be seen from the south.
- Columns, statues and trees are **cylinders and volumes**: lit on the left, shaded on the right, with a cast shadow on
  the ground. Round things are lit as spheres (`paint::lump`), never as flat discs.

## 3. Doors and entrances

- Every door faces **south** (towards the viewer) on the front face. A door is a dark opening with a frame, a lintel and
  a sill or step, and a mat in the theme's cloth colour in front of it. No door on a side or back wall.
- A building with a door is enterable (`interior::enterable`) and has its own interior (`interior::style`). A fake door
  on something that cannot be entered is not allowed; remove it or make the thing enterable.
- The ground in front of a door stays **clear**: nothing stands within the door's width and a hero's height in front of
  it, and a road or path leads to it. Room builders remove stray props there and a test checks it. Doors are never
  blocked by trees, stones, tables or animals.
- Inside, fires and flames are animated (`Inside::flames`); a door out is always in the middle of the front edge.
- A door is sized to the hero: he must be able to walk through it, so the opening is taller than he is. A hut door is not a gate.

## 4. Water

- Water has **12 frames** in every redone room (`frames_for`), cross-faded when drawn. Blend without touching alpha; no
  frame may flash, pulse or pop. Glints, foam and shimmer change smoothly from frame to frame.
- Water is deep and calm in the middle and paler near the shore, with a foam or wet-sand line where it meets land. The
  shore line is organic and never a ruler-straight edge, unless a quay or pier is built there.
- Sea and lake are a vivid but not neon blue or blue-green, set by the cluster's climate (cold green fjord, bright
  Mediterranean blue). Never pure `(0, 0, 255)` cyan or blue.
- Piers, bridges and boats stand **on** piles or hulls with a shadow on the water to the right and a little below, a
  contact line of foam, and planks drawn from the front with the same oblique rule as buildings.
- Boats follow the compass rule in `voyage.rs`; docks are placed so a boat approaching faces its landing.
- Nothing walks on water except over a pier or bridge.

## 5. Colour

- Every surface uses a six-tone ramp (`paint::ramp6`): darkest, shadow, core shadow, base, light, highlight. Shadows are
  pulled towards violet-blue and lights towards warm yellow. Never darken by multiplying toward grey.
- The in-game grade already adds saturation, so use **moderate chroma** in the sprite. Colours are vibrant, never neon;
  no pure primaries, no flat black and no flat white (white marble is warm white with blue-violet shadows).
- A cluster has one palette family: three ground colours, two roof or cloth colours, one stone, one wood. Reuse it on
  every prop in the cluster so that rooms read as one place. A new accent may appear on one or two things only.
- Ground is **calm**: soft variation in value of a single hue family, no blotchy patches, no high-contrast stains, no
  dotted noise. Roads are a different material from the ground and wind gently, with edges that fuse where roads meet.
- No coloured orbs, bead dots or odd banners or cloth hung at random. Painted symbols (runes, frescoes, shields) must
  be readable at game size.
- Check colour in the real game (`xvfb-run`), not only in a sprite sheet: the grade changes it. Use `BN_GRADE=1` to
  dump sheets as the game shows them.

## 6. Animals

- Animals only; **no people** anywhere except the hero (statues are allowed). Animals belong to the region's real fauna:
  sheep, deer, hares, bison, horses and goats exist now; add species in `creatures.rs`, never as static props.
- Every animal is a wandering `creatures.rs` animal placed with `B::critter`: it grazes, walks, rests, and moves away
  when the hero comes near, and stays on free ground (never on a road edge, in a building footprint, on water, or under
  a tree crown). A static animal is only allowed in a place built as a picture (a chalk horse hill figure).
- Animals are drawn with legs, a neck, a head in proportion and real volume, lit by the same light, and sorted by depth
  with trees and props. A deer behind a tree is hidden by its crown.
- Each room has some life: animals, smoke, steam, birds. Herds stay together; a lone animal wanders a short range.
- Animals do not bend into odd poses, freeze mid-step or clip into props.

## 7. Buildings, monuments and statues

- Each kind has **at least three variants** with different silhouettes, not recolours.
- Statues and figures have real volume and proportions: head, neck, torso, arms, legs and drapery, finished to the same
  detail as the hero. Never a stick figure. Marble statues are built on the hero's solid body model
  (`marble_props/statuary.rs`) but are their own figures: idealised proportions, carved hair, a blank noble face and a
  costume (toga, cuirass, chiton, himation). A statue is never a hero copy, and carries no hero kit or weapon. Marble is white, bronze is warm; both have shaded right sides and a plinth.
- A tall monument stands on a plinth with a footing wider than its body, and its shadow is cast by the whole figure.
- Trees are layered (trunk, crown shape, leaf tint, blossom), crowns made of lit lumps, never a single flat blob. A tree's
  trunk is pinned at its base; only the crown sways.
- Fires and open flames animate. Smoke rises from every chimney, louvre and furnace that is lit.
- Rich, specific detail where it matters (an ornate Roman fountain, carved gable beams); calm plain surfaces elsewhere.

## 8. Layout and density

- One strong feature per area, a few supporting pieces, thin scatter. If the user says "crowded", cut a third.
- Props never overlap, stand on a road, a pier or water, block an exit, or are cut by the room edge. The layout audit
  must report **zero findings** for every redone room (`BN_AUDIT=1 cargo test --release audit_report -- --nocapture`).
- Roads wind; they do not run ruler-straight, and they end at something (a door, a gate, a pier, an exit).
- The edge of a room is a wall of trees or mountains, a coast, or open sky (northern lights); the hero can never leave
  a room except by an exit.
- Draw things to the same scale everywhere: the hero is about 36 art pixels tall, a statue about twice that, a tree two
  to four heroes. Do not scale a kind between clusters.

## 9. Sky effects and ambient

- The northern lights belong to one room (the Mead Hall) alone. Everything stands in front of them; nothing walks
  under them. They are smooth (gradient ribbons, no stacked blocks), green low and violet high, and fade to nothing at
  the top and ends of a ribbon.
- A sky must **meet the room softly**: rolling hills (never a straight horizon), a spruce fringe, then a haze that fades
  the ground into them over about sixty pixels. Never a hard straight line where sky ends and ground begins. Macroquad batches at most 5000 indices per
  mesh, so draw long ribbons in runs of about 40 columns.
- Weather, cloud shadows and shimmer are smooth and subtle and **never flash the screen**.
- No sun disc or other solid yellow ball sitting on the ground or sea.
- Ambient effects are placed from the new art (smoke from the chimney that exists), not from a generic table.

## 10. Names, music and saves

- Every name the player sees is invented; real references live only in comments and `AGENTS.md`.
- One tune per cluster (`music.rs`), each in its own mode and key, with a `Track` and a `track_for` arm.
- Room ids are saved: only append. The character roster order is saved: never reorder.

## 11. Before sending a patch

1. Render the cluster (`BN_ROOMS=/tmp/room cargo test --release dump_rooms`) and look at **every** room, then at the
   enlarged sprite sheets (`dump_sprites`, `BN_GRADE=1`), then at the real game.
2. Check the rules above, section by section, against what you see, in this order: shadows, perspective, doors, water,
   colour, animals, density.
3. `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo check --locked`, and the layout audit.
4. Update `CHANGELOG.md` briefly and `TODO.md`. Build one patch against the user's last applied state, check it applies
   to a fresh clone, and do not push.
