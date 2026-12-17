// The save slots: listing them, writing the game to one, and starting a game from one.

use crate::*;

impl App {
    pub(crate) fn refresh_slots(&mut self) {
        for i in 0..SLOTS {
            self.slots[i] = save::load(i);
        }
    }

    /// Note that the way from room `a` to room `b` has been walked or sailed.
    pub(crate) fn found_path(&mut self, a: usize, b: usize) {
        let p = (a.min(b) as u16, a.max(b) as u16);
        if !self.pr.paths.contains(&p) {
            self.pr.paths.push(p);
        }
    }

    /// Write the current game to its slot. Returns false on failure.
    pub(crate) fn save_now(&mut self) -> bool {
        // a save made mid-voyage puts the hero ashore at the dock they are heading for
        let mut data = self.player.to_save(self.play_secs, self.room);
        data.progress = self.pr.clone();
        let held = self.player.flower as u16
            | (self.stick as u16) << 1
            | (self.tasks.held_loot.is_some() as u16) << 2
            | (self.tasks.held_loot.unwrap_or(0) as u16 & 3) << 3;
        data.progress.put(Count::Held, held);
        data.map = self.map_on;
        if let Some(v) = &self.voyage {
            data.room = v.save_at.0;
            data.x = v.save_at.1.x;
            data.y = v.save_at.1.y;
        }
        if let Some(h) = &self.inside {
            data.x = h.back.x;
            data.y = h.back.y;
        }
        match save::store(self.slot, &data) {
            Ok(()) => {
                self.slots[self.slot] = Some(data);
                true
            }
            Err(e) => {
                eprintln!("could not save slot {}: {e}", self.slot + 1);
                false
            }
        }
    }

    pub(crate) fn start_slot(&mut self, a: &Assets, data: &SaveData, slot: usize) {
        self.slot = slot;
        self.player = Player::from_save(data);
        self.map_on = data.map;
        self.pr = data.progress.clone();
        (self.horse_crit, self.here.encounter, self.tasks.thanks_due, self.saved_mark) = (None, None, false, None);
        (self.tasks.train_f, self.tasks.still_f, self.tasks.med_t) =
            (self.pr.get(Count::Train) as f32, self.pr.get(Count::Still) as f32, 0.0);
        self.tasks.crowning = None;
        let held = self.pr.get(Count::Held);
        (self.stick, self.pull, self.lighting, self.tasks.raid_won) = (held & 2 != 0, None, None, false);
        self.player.stick = self.stick;
        (self.player.flower, self.planting, self.last_hp) = (held & 1 != 0, None, self.hp);
        let loot = (held & 4 != 0).then_some(((held >> 3) & 3) as usize);
        (self.player.treasure, self.tasks.held_loot, self.tasks.loot, self.tasks.tomb_in) =
            (loot.is_some(), loot, [None; 3], None);
        (self.tasks.dragon_clock, self.tasks.dragon_touched) = (0.0, false);
        self.here = Default::default();
        (self.talk.queue, self.butcher, self.grab_hold) = (Vec::new(), None, 0.0);
        (self.talk.ask, self.talk.give) = (None, None);
        self.druid = None;
        self.carried = None;
        self.lift_anim = None;
        self.rise = 0.0;
        self.sit_spot = None;
        self.talk.line = None;
        self.hp = HERO_HP;
        self.regen = 0.0;
        self.invuln = 0.0;
        self.room = data.room.min(ROOM_COUNT - 1);
        // developer aid: BN_ROOM=3 starts any slot in that room
        if let Some(r) = std::env::var("BN_ROOM").ok().and_then(|v| v.parse::<usize>().ok()) {
            self.room = r.min(ROOM_COUNT - 1);
        }
        // saves from before the rooms existed may stand inside a tree: step out of it
        self.player.pos = a.rooms[self.room].free_spot(self.player.pos);
        // BN_AT=x,y puts the hero there (art pixels), for looking at one spot in the real game
        if let Some((x, y)) =
            std::env::var("BN_AT").ok().and_then(|v| v.split_once(',').map(|(x, y)| (x.to_owned(), y.to_owned())))
        {
            if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                self.player.pos = vec2(x, y) * 2.0;
            }
        }
        self.fade = None;
        self.voyage = None;
        self.choice = None;
        self.banner = BANNER_SECS;
        self.play_secs = data.play_secs;
        self.scene = Scene::Playing;
    }
}
