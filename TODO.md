# To do

Keep this file short. Move finished items to `CHANGELOG.md`.

## Status

Done: Green Hollows (rooms 0-3), Rimelands (4-7), Marble Dominion (8, 11-13). All other rooms still use the old art.

Fix pass on the three finished clusters (see `STYLE.md` for the rules): DONE: one shared shadow system, new northern lights with a soft horizon, new marble statues, the forum paving as a raised floor, solid Rome buildings (temple, tombs, arch passage, nymphaeum) and an oval Colosseum, and raised Hollows ramparts (lit bank, cast shadow in the ditch). STILL OPEN: the bronze rider and she-wolf statues are not yet redone as detailed figures; the round temple's ring of columns and the lighthouse's upper tiers could use side faces.

Next: **repaint the Olive Coast** (Greece; rooms 9, 14-16, 45, 46; see the world guide in `AGENTS.md`) as a total redo, one
patch, then stop for the user's review. Then the other clusters in id order.

## How the user works

- Hyrum applies one patch at a time with `git apply` and reviews it. Deliver one patch built against what he already has
  (keep a clone of his last applied state and diff against it), with no stray files and no deletions of files he removed.
  Check it applies to a fresh clone and builds with `cargo check --locked`. Do not push.
- Replies are short and professional, no emojis; offer the next step in one line. He sends corrections as plain sentences.
- He has limited tokens: be efficient, skip needless tests (see `AGENTS.md`).

## What he likes and dislikes

- **Finished, solid, 3D buildings:** a second face, roof thickness, a footing, no gaps, floating parts or misaligned
  sections. Look at sprites enlarged. Statues and figures must have real volume and proportions, never stick figures.
- **No people.** No NPCs anywhere yet (coming later): only animals. The hero is the only person.
- **Not crowded.** One strong feature per area, a few supporting pieces, thin scatter. If he says "crowded", cut a third.
- **Calm ground.** No blotchy patches, no high-contrast stains; plain turf with soft variation.
- **Believable trees**, readable painted symbols, no coloured orbs or bead dots, no odd banners or cloth hung at random.
- **Rich, specific detail** where it matters: a Roman fountain is ornate, an aqueduct has depth and a channel on top.
- **Smooth, subtle effects**; fires inside buildings animate; colours vibrant but not neon.
- Every building with a door is enterable, with its own interior. Doors are never blocked. Animals sort with trees.
- Life in every room: animals, smoke, steam, birds. One tune per cluster.

## The standard for every cluster

Total redo: new silhouettes and constructions for every sprite (at least three variants of each kind), new floor plans
with a clean layout audit, at least three ground materials per room, winding roads, a 12-frame water animation where
there is water, life and ambient effects placed from the new art, one tune, and colour checked in the real game.

## Open items

- [ ] Ask the user once what "ready to be scaled" means (more rooms, speed or code structure) before any big refactor.
- [ ] Give interiors a purpose (people, items, quests) once NPCs exist.
- [ ] Jumping: only `Rock`, `SnowRock`, `Bush`, `Barrel` and `Amphora` can be jumped (`props::low_height`).
- [ ] Convert the remaining ambient animals (kangaroos, koi, llamas) to `creatures.rs` as their clusters are redone.
- [ ] Green Hollows: herd cohesion, a time-of-day tune, a check of the hillfort gate gap.
