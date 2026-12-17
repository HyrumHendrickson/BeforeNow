// The teachers' tasks: what is kept while playing but not saved (what is saved is in `progress`).

use crate::*;

#[derive(Default)]
pub(crate) struct Tasks {
    /// The priest's tomb task: the room the robbers were last set in, where each of the three treasures lies (room,
    /// place), and which one the hero carries.
    pub tomb_in: Option<usize>,
    pub loot: [Option<(usize, Vec2)>; 3],
    pub held_loot: Option<usize>,
    /// Seconds exercised, seconds sat still, and seconds into the current stillness (f32 copies of the saved whole
    /// seconds).
    pub train_f: f32,
    pub still_f: f32,
    pub med_t: f32,
    /// Merlin's crowning in progress.
    pub crowning: Option<app::trials::Crowning>,
    /// The young Maya's thanks are due once the revolt is won; the raid on the graveyard has been held off.
    pub thanks_due: bool,
    pub raid_won: bool,
    /// The dragon trial: seconds the fire clock has run in the lair, and whether the dragon has been touched.
    pub dragon_clock: f32,
    pub dragon_touched: bool,
}
