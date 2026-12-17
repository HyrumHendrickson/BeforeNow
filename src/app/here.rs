// The life of the room the hero is in: made when he comes in, dropped when he leaves.

use crate::*;

#[derive(Default)]
pub(crate) struct Here {
    /// The room this is the life of (None before the first room is entered).
    pub room: Option<usize>,
    pub critters: Vec<creatures::Critter>,
    pub folk: Vec<folk::Folk>,
    /// Arrows and fireballs in flight.
    pub missiles: Vec<Missile>,
    /// Branches and fires on the ground.
    pub sticks: Vec<Vec2>,
    pub fires: Vec<Vec2>,
    /// The fight set here, and whether one is to be looked for (on coming in, or when a task is taken up).
    pub encounter: Option<app::encounter::Encounter>,
    pub encounter_due: bool,
}

impl Here {
    /// The room `id` as the hero comes in: its animals and folk, and a fight to be looked for.
    pub(crate) fn enter(id: usize, room: &Room) -> Here {
        Here {
            room: Some(id),
            critters: creatures::spawn_room(room),
            folk: folk::spawn_room(room),
            encounter_due: true,
            ..Default::default()
        }
    }
}
