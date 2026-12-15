# To do

## Status

Every cluster is redone (rooms 0-55). All were checked in room renders and sprite sheets only; a live-game pass over all
of them is what is left, after the user's review.

## How the user works

- Applies one patch at a time with `git apply` and reviews it: build against his last applied state, no stray files, check
  it applies to a fresh clone and builds with `cargo check --locked`. Do not push.
- Replies short and professional, no emojis, one-line offer for the next step. Limited tokens: skip needless tests.

## Taste

- Finished, solid 3D buildings; statues with real volume, never stick figures.
- No people, only animals.
- Not crowded: one strong feature per area, a few supporting pieces, thin scatter. If he says "crowded", cut a third.
- Calm ground: soft variation, no blotches or high-contrast stains.
- Rich, specific detail where it matters. Smooth, subtle effects; vibrant but not neon colour.
- Every building with a door is enterable, doors never blocked, fires inside animate.
- Life in every room (animals, smoke, steam, birds); one tune per cluster.

## Standard for a cluster

Total redo: new silhouettes (at least three variants per kind), new floor plans with a clean audit, at least three ground
materials per room, winding roads, a 12-frame water animation, life and ambient effects, one tune.

## Open items

- [ ] **Next update:** add a Viking NPC (Rimelands) who teaches the player how to butcher animals (what a carcass can be cut into; the first use for the bodies the hero carries).
- [ ] Give interiors a purpose (people, items, quests) once NPCs exist.
- [ ] Jumping: only `Rock`, `SnowRock`, `Bush`, `Barrel`, `Amphora` can be jumped (`props::low_height`).
- [ ] Convert the remaining ambient animals (kangaroos, koi, llamas) to `creatures.rs`.
