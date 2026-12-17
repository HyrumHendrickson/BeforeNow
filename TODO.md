# To do

Future work only, for agents. Take the top open item unless the user names another; remove an item when it is done.

## How the user works

- Reviews one patch at a time: build against his last applied state, no stray files, `cargo check --locked` passes, do
  not push.
- Short, professional replies, no emojis, a one-line offer for the next step. Limited tokens: no needless tests.

## Foundations (before the room passes)

From the code audit of 2026-12-17, in order. Each is one patch; keep save files readable after each.

- [ ] **One ground painter.** `hollows`, `rimelands`, `marble`, `olive`, `heights` and `lotus` repeat the ten painters
  and copy the helpers `regions.rs` already has (`sstep` 6 times, `tuft` 6, `pebble` 6, `deck` 7, `skirts` 7, `cliff`
  5). Move them to `regions` palettes with a per-region list of ground decorations.
- [ ] **Small shared helpers.** `smooth` is copied in `anim`, `dance`, `druid`, `fall` and written inline 9 more times;
  put one in `paint.rs`. `heroes/` and `marble_props/statuary.rs` copy the rig's `ell` and `cone`; use `rig::Prim`.
  The `dump_*` tools each write their own PPM file (10 copies); give them one writer and fold the figure tools into one.
- [ ] **Painter arguments.** 20 files allow `clippy::too_many_arguments`: painters take long runs of positional
  numbers (one of `dome`'s was unused and nobody noticed). Pass small named spans and boxes instead, and drop the
  allows.
- [ ] **Duplicate match arms.** 65 arms repeat another arm's body (29 in `characters`, 22 in `regions.rs`, 17 in
  `props/mod.rs`); merge them with `|` so a shared value lives in one place.
- [ ] **Explicit imports.** 112 files start `use crate::*` or `use super::*`, so no file shows what it depends on.
  Give the crate a small `prelude` (macroquad, `Rgb`, `Cv`, the shared painters) and import the rest by name.
- [ ] **The druid as folk.** He is a separate NPC kind (`Room::npcs`, `druid.rs`) beside the folk; make him a `Folk`
  with a fireball weapon (missiles are shared now), leaving `druid.rs` to the flute lesson.
- [ ] **One puzzle system.** A small shared kit for room puzzles (things pushed, lit, turned, placed or struck; a saved
  room state; a visible change when solved), placed in room data like encounters.

## Room passes

- [ ] Bring each room to full quality, one room or small cluster per patch, starting at the Green Hollows (where the
  game begins) and following the hero's natural path: art to `STYLE.md` (checked in the live game), a puzzle, a fight,
  and a moral lesson where the room has a teacher.

## Game

- [ ] Every lesson used afterwards: fire cooks meat, the flute calms animals, sailing and riding open places that need
  them, mercy changes how foes respond.
- [ ] An ending after the crowning.
- [ ] Interiors with a purpose: a person, a clue or a reward behind each door.
- [ ] Sound effects (steps, hits, water, doors) to the same quality as the music.
- [ ] Jumping over more low props (`props::low_height` lists the few that can be cleared).
