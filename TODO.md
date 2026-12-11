# To do

Plans for work that is not finished yet. Move an item to `CHANGELOG.md` when it ships, and keep this file short.

## In progress: finish the Green Hollows (rooms 0-3)

The first repaint kept most silhouettes. The standard for every cluster is a total redo of each room, not a new paint job.

- [x] Help text: a "Show help text" setting for the bottom hint line, saved in `options.cfg`, on by default.
- [x] Floor plans: an audit test and debug overlay (prop overlaps, props on paths or exits, props clipped by the room
      edge, unreachable areas), then rework the four layouts by hand. Room ids and exits stay fixed.
- [x] New designs, not recolours, for every sprite: roundhouses, boats, barrow, cauldron, standing stones, trilithons,
      barrels, bonfire, bison and so on. Change the silhouette and the construction, not only the shading.
- [x] Ground integration (patch 2): mounds painted into the terrain as lit swells with grass skirts, contact shadows and skirts
      under props.
- [x] Roads (patch 2): seeded meandering splines merged into one distance field per room, so junctions blend and nothing is
      straight. Check first whether paths affect gameplay.
- [ ] Layers (patch 2): backdrop, ground and decals, y-sorted props, canopy and foreground (crowns drawn over the hero and faded
      where the hero stands behind them, gentle sway).
- [x] Trees (patch 2): composed from layers (trunk x3, crown x3, tint x3, details x3 = 81 looks per species) with several
      species, chosen per placement from a seed and cached.
- [x] Creatures (patch 3): sheep, deer, hare and bison graze, walk, rest and flee (`creatures.rs`). Still to do: herd cohesion,
      crows, and converting the other rooms' animals (kangaroos, llamas and so on) as their clusters are redone.
- [x] Water (patch 2): smooth the animation (more frames, cross-faded at draw time instead of 4 frames stepping at 3.2 per second).
- [x] Music (patch 3): procedural loop for the Green Hollows (`music.rs`), low by default, MUSIC row in Settings, fades between
      tunes, silent without a sound device. Each later cluster needs its own `Track` (add it to `track_for`).
- [ ] Open Green Hollows leftovers: a tune that changes with the time of day or with the Ring of Giants being nearer.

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

- [ ] Movement: walking backwards at half speed and sideways at three-quarter speed.
- [ ] Jumping clears small obstacles (small rocks, bushes, logs) but not large ones (trees, stones, houses): give each
      footprint a height and let a jump of enough height pass over low ones.

- [ ] Repaint the other twelve clusters one at a time, in id order, as total redos: the Rimelands (Viking) next, then the
      Marble Dominion (Rome), then the rest as listed in the world guide in `AGENTS.md`. One patch per cluster, with a
      review between.
- [ ] A tune for each cluster as it is redone.
- [ ] Convert the remaining animals (elephants, yaks, snow monkeys, roos, koi and so on) to the creature system.
- [ ] Run the floor-plan audit on all 56 rooms and fix each cluster's rooms when it is redone.
- [ ] Parallax between layers (dropped for now; revisit once the layered rendering exists).
- [ ] Test the GitHub workflows on a real push and tag; they could not be run during development.
