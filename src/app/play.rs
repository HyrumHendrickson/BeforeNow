use crate::*;

// Playing, doors and interiors, the map, voyages and the pause menu.
impl App {
    /// Blows land halfway through a swing; the grab key lifts the nearest dead animal or puts the carried one down.
    fn fight_and_carry(&mut self, room: &Room, hero: Vec2) {
        let p = &mut self.player;
        if let Some(t) = p.swing {
            let w = CHARS[p.character].weapon;
            if !p.hit_done && t / w.duration() >= 0.4 {
                p.hit_done = true;
                let fwd = dir_vec(p.facing);
                let reach = 14.0 + w.length() * 0.3;
                for c in self.critters.iter_mut().filter(|c| !c.dead()) {
                    let d = c.pos - hero;
                    if d.length() < reach && d.normalize_or_zero().dot(fwd) > 0.25 {
                        c.strike(room, hero);
                    }
                }
            }
        }
        if self.controls.pressed(Action::Grab) && !self.player.airborne && self.player.swing.is_none() {
            if let Some(c) = self.carried.take() {
                let mut c = c;
                let ahead = hero + dir_vec(self.player.facing) * 14.0;
                c.pos = if room.blocked(ahead) { hero } else { ahead };
                self.critters.push(c);
            } else {
                let near = self
                    .critters
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.dead() && (c.pos - hero).length() < 28.0)
                    .min_by(|a, b| (a.1.pos - hero).length().total_cmp(&(b.1.pos - hero).length()))
                    .map(|(i, _)| i);
                if let Some(i) = near {
                    self.carried = Some(self.critters.remove(i));
                }
            }
        }
    }

    pub(crate) fn playing(&mut self, a: &Assets, mouse: Vec2, click: bool, dt: f32) {
        self.play_secs += dt;
        self.banner = (self.banner - dt).max(0.0);
        if self.door.is_some() {
            self.door_step(a, dt);
            return;
        }
        if self.inside.is_some() {
            self.indoors(a, mouse, click, dt);
            return;
        }
        let room = &a.rooms[self.room];
        // the room's animals wander while it is on screen
        if self.critters_room != Some(self.room) {
            self.critters = creatures::spawn_room(room);
            self.critters_room = Some(self.room);
        }
        let hero = self.player.pos / 2.0;
        for c in &mut self.critters {
            c.update(room, hero, dt);
        }
        self.player.carrying = self.carried.is_some();
        self.fight_and_carry(room, hero);
        let mut near_dock = None;
        let mut near_house = None;
        if self.voyage.is_some() {
            self.voyage_step(a, dt);
        } else if self.choice.is_none() {
            match &mut self.fade {
                None => {
                    self.player.update(dt, &self.controls, room);
                    // dust puffs while walking on ground (not on planks, and not in the air)
                    self.dust_clock += dt;
                    let moved = (self.player.pos - self.last_pos).length();
                    if moved > 0.5 && moved < 40.0 && !self.player.airborne && self.dust_clock > 0.13 {
                        let p = self.player.pos / 2.0;
                        if !room.decks.iter().any(|d| p.x >= d.x0 && p.x <= d.x1 && p.y >= d.y0 && p.y <= d.y1) {
                            self.dust.push((self.player.pos + vec2(0.0, -2.0), 0.0));
                        }
                        self.dust_clock = 0.0;
                    }
                    self.last_pos = self.player.pos;
                    // walking out through a gap in the border leads to the next room
                    if !self.player.airborne {
                        if let Some(i) = room.exit_at(self.player.pos) {
                            let e = &room.exits[i];
                            let (p, angle) = a.rooms[e.to].arrival(e.to_exit);
                            self.fade = Some(Fade { t: 0.0, to: e.to, pos: p * 2.0, angle, swapped: false });
                        }
                        near_dock = room
                            .docks
                            .iter()
                            .position(|d| (self.player.pos - vec2(d.stand.0, d.stand.1) * 2.0).length() < DOCK_REACH);
                        near_house = house_at(room, self.player.pos);
                    }
                }
                Some(f) => {
                    f.t += dt;
                    if f.t >= FADE && !f.swapped {
                        f.swapped = true;
                        self.room = f.to;
                        self.banner = BANNER_SECS;
                        let mut p = Player::new(self.player.character);
                        p.pos = f.pos;
                        p.facing = f.angle;
                        self.player = p;
                    }
                    if f.t >= 2.0 * FADE {
                        self.fade = None;
                    }
                }
            }
        }
        for d in &mut self.dust {
            d.1 += dt;
        }
        self.dust.retain(|d| d.1 < 0.5);
        self.scene(a);

        // the hero's status sits on translucent bars over the trees at the top and bottom
        rect(0.0, 0.0, VW, 28.0, Color::from_rgba(0, 0, 0, 120));
        rect(0.0, VH - 26.0, VW, 26.0, Color::from_rgba(0, 0, 0, 120));
        if self.banner > 0.0 {
            let k = (self.banner / 0.5).min(1.0).min((BANNER_SECS - self.banner) / 0.3 + 0.0).clamp(0.0, 1.0);
            let name = a.rooms[self.room].name;
            let w = text_w(name, 3.0) + 28.0;
            let x = ((VW - w) / 2.0).floor();
            rect(x, 40.0, w, 48.0, Color::from_rgba(10, 10, 24, (170.0 * k) as u8));
            let c = Color::new(GOLD.r, GOLD.g, GOLD.b, k);
            text_center(name, 48.0, 3.0, c);
            text_center(rooms::cluster(self.room), 72.0, 2.0, Color::new(0.8, 0.84, 0.95, k));
        }
        if let Some(v) = &self.voyage {
            let k = v.darkness();
            if k > 0.0 {
                rect(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, k));
            }
        }
        if let Some(f) = &self.fade {
            let k = if f.t < FADE { f.t / FADE } else { 1.0 - (f.t - FADE) / FADE };
            rect(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, k.clamp(0.0, 1.0)));
        }

        let who = format!(
            "SLOT {}  {}  {}",
            self.slot + 1,
            CHARS[self.player.character].name,
            save::fmt_time(self.play_secs)
        );
        text_shadow(&who, 16.0, 9.0, 2.0, rgb(240, 240, 240));
        if self.options.help_text {
            let k = &self.controls;
            let hint = format!(
                "{}/{}/{}/{} MOVE  {}/{} TURN  {} CROUCH  {} JUMP  {} ATTACK  {} GRAB  {} PAUSE",
                k.hint(Action::Forward),
                k.hint(Action::StrafeLeft),
                k.hint(Action::Backward),
                k.hint(Action::StrafeRight),
                k.hint(Action::TurnLeft),
                k.hint(Action::TurnRight),
                k.hint(Action::Crouch),
                k.hint(Action::Jump),
                k.hint(Action::Attack),
                k.hint(Action::Grab),
                k.hint(Action::Pause),
            );
            let hsc = if text_w(&hint, 2.0) > VW - 40.0 { 1.0 } else { 2.0 };
            text_shadow(
                &hint,
                ((VW - text_w(&hint, hsc)) / 2.0).floor(),
                VH - 12.0 - 7.0 * hsc / 2.0 - 4.0,
                hsc,
                rgb(240, 240, 240),
            );
        }

        let (bx, by, bw, bh) = (VW - 136.0, 4.0, 124.0, 24.0);
        let hover = in_rect(mouse, bx, by, bw, bh);
        draw_button("PAUSE", bx, by, bw, bh, 2.0, hover);
        // the map is only offered when it has been switched on in the settings
        let map_rect = (VW - 272.0, 4.0, 124.0, 24.0);
        let map_hover = self.options.world_map && in_rect(mouse, map_rect.0, map_rect.1, map_rect.2, map_rect.3);
        if self.options.world_map {
            draw_button("MAP", map_rect.0, map_rect.1, map_rect.2, map_rect.3, 2.0, map_hover);
        }

        // the offer to board, and the menu of destinations
        let mut taken = false;
        if let Some(i) = near_dock {
            let label = format!("{} BOARD BOAT", self.controls.hint(Action::Use));
            let (px, py, pw, ph) = (VW / 2.0 - 130.0, VH - 92.0, 260.0, 32.0);
            let over = in_rect(mouse, px, py, pw, ph);
            draw_button(&label, px, py, pw, ph, 2.0, over);
            if (over && click) || self.controls.pressed(Action::Use) {
                taken = true;
                let d = &a.rooms[self.room].docks[i];
                if d.to.len() == 1 {
                    self.start_voyage(a, i, d.to[0]);
                } else {
                    self.choice = Some((i, 0));
                }
            }
        }
        if let (None, Some(pi)) = (near_dock, near_house) {
            let kind = a.rooms[self.room].props[pi].kind;
            let label = format!("{} ENTER {}", self.controls.hint(Action::Use), interior::label(kind));
            let (px, py, pw, ph) = (VW / 2.0 - 130.0, VH - 92.0, 260.0, 32.0);
            let over = in_rect(mouse, px, py, pw, ph);
            draw_button(&label, px, py, pw, ph, 2.0, over);
            if (over && click) || self.controls.pressed(Action::Use) {
                self.door = Some(DoorWalk { enter: true, pi, back: self.player.pos, t: 0.0, swapped: false });
                return;
            }
        }
        if let Some((i, mut sel)) = self.choice {
            let d = &a.rooms[self.room].docks[i];
            rect(0.0, 0.0, VW, VH, Color::from_rgba(0, 0, 20, 150));
            text_center("SAIL TO", 70.0, 6.0, GOLD);
            let mut names: Vec<&str> = d.to.iter().map(|t| a.rooms[t.0].name).collect();
            names.push("STAY HERE");
            let picked = menu(&names, 150.0, &mut sel, mouse, click);
            self.choice = Some((i, sel));
            if let Some(p) = picked {
                self.choice = None;
                if p < d.to.len() {
                    self.start_voyage(a, i, d.to[p]);
                }
            } else if is_key_pressed(KeyCode::Escape) {
                self.choice = None;
            }
            return;
        }
        if taken {
            return;
        }

        if self.options.world_map
            && self.voyage.is_none()
            && self.fade.is_none()
            && ((map_hover && click) || self.controls.pressed(Action::Map))
        {
            self.scene = Scene::Map;
            self.map_view = worldmap::View::Overview;
            return;
        }
        if (hover && click) || is_key_pressed(KeyCode::Escape) || self.controls.pressed(Action::Pause) {
            self.scene = Scene::Paused;
            self.sel = 0;
        }
    }

    /// Put the hero inside the building `pi` of the room, in its doorway.
    pub(crate) fn go_in(&mut self, a: &Assets, pi: usize, back: Vec2) {
        let room = &a.rooms[self.room];
        let p = &room.props[pi];
        let ins = interior::build(p.kind, p.v, room.theme, room.seed);
        let c = &ins.art;
        let tex = Texture2D::from_rgba8(c.w as u16, c.h as u16, &c.rgba_bytes());
        tex.set_filter(FilterMode::Nearest);
        let mut pl = Player::new(self.player.character);
        pl.pos = interior::doorway();
        pl.facing = world::Side::S.inward_angle();
        self.player = pl;
        self.inside = Some(Indoors { ins, tex, back, name: interior::label(p.kind), pi });
    }

    /// Where the hero is while he is stepping through the door of building `pi` (behind its front wall).
    pub(crate) fn door_spot(a: &Assets, room: usize, pi: usize, x: f32) -> Vec2 {
        vec2(x, (a.rooms[room].props[pi].y - 14.0) * 2.0)
    }

    /// One frame of a walk through a door: walk to it, fade out, swap the scene, fade in and walk on.
    pub(crate) fn door_step(&mut self, a: &Assets, dt: f32) {
        let Some(mut w) = self.door.take() else { return };
        w.t += dt;
        let mut done = false;
        match (w.enter, w.swapped) {
            (true, false) => {
                self.player.autowalk(dt, Self::door_spot(a, self.room, w.pi, w.back.x));
                if w.t >= DOOR_WALK + DOOR_FADE {
                    self.go_in(a, w.pi, w.back);
                    w.swapped = true;
                    w.t = 0.0;
                }
            }
            (true, true) => {
                let arrived = self.player.autowalk(dt, interior::start());
                done = arrived && w.t >= DOOR_FADE;
            }
            (false, false) => {
                self.player.autowalk(dt, interior::doorway());
                if w.t >= DOOR_WALK + DOOR_FADE {
                    self.inside = None;
                    let mut p = Player::new(self.player.character);
                    p.pos = Self::door_spot(a, self.room, w.pi, w.back.x);
                    p.facing = world::Side::N.inward_angle();
                    self.player = p;
                    w.swapped = true;
                    w.t = 0.0;
                }
            }
            (false, true) => {
                let arrived = self.player.autowalk(dt, w.back);
                self.last_pos = self.player.pos;
                done = arrived && w.t >= DOOR_FADE;
            }
        }
        self.scene(a);
        rect(0.0, 0.0, VW, 28.0, Color::from_rgba(0, 0, 0, 120));
        rect(0.0, VH - 26.0, VW, 26.0, Color::from_rgba(0, 0, 0, 120));
        let dark = if w.swapped { 1.0 - w.t / DOOR_FADE } else { (w.t - DOOR_WALK) / DOOR_FADE };
        rect(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, dark.clamp(0.0, 1.0)));
        if !done {
            self.door = Some(w);
        }
    }

    /// One frame inside a building: walk about, look at the furnishings, and leave by the door.
    pub(crate) fn indoors(&mut self, a: &Assets, mouse: Vec2, click: bool, dt: f32) {
        let Some(h) = &self.inside else { return };
        self.player.update(dt, &self.controls, &h.ins.room);
        let art = self.player.pos / 2.0;
        let at_door =
            art.x >= h.ins.door.x0 && art.x <= h.ins.door.x1 && art.y >= h.ins.door.y0 && art.y <= h.ins.door.y1;
        self.scene(a);
        rect(0.0, 0.0, VW, 28.0, Color::from_rgba(0, 0, 0, 120));
        rect(0.0, VH - 26.0, VW, 26.0, Color::from_rgba(0, 0, 0, 120));
        let who = format!(
            "SLOT {}  {}  {}",
            self.slot + 1,
            CHARS[self.player.character].name,
            save::fmt_time(self.play_secs)
        );
        text_shadow(&who, 16.0, 9.0, 2.0, rgb(240, 240, 240));
        let name = h.name;
        let mut leave = false;
        if at_door {
            let label = format!("{} LEAVE", self.controls.hint(Action::Use));
            let (px, py, pw, ph) = (VW / 2.0 - 130.0, VH - 92.0, 260.0, 32.0);
            let over = in_rect(mouse, px, py, pw, ph);
            draw_button(&label, px, py, pw, ph, 2.0, over);
            leave = (over && click) || self.controls.pressed(Action::Use);
        }
        text_center(name, 40.0, 3.0, GOLD);
        let (bx, by, bw, bh) = (VW - 136.0, 4.0, 124.0, 24.0);
        let hover = in_rect(mouse, bx, by, bw, bh);
        draw_button("PAUSE", bx, by, bw, bh, 2.0, hover);
        if leave {
            self.door = Some(DoorWalk { enter: false, pi: h.pi, back: h.back, t: 0.0, swapped: false });
        } else if (hover && click) || is_key_pressed(KeyCode::Escape) || self.controls.pressed(Action::Pause) {
            self.scene = Scene::Paused;
            self.sel = 0;
        }
    }

    /// The world map, over the frozen game. It is closed by the map key, Escape or a click on CLOSE.
    pub(crate) fn map_screen(&mut self, a: &Assets, mouse: Vec2, click: bool) {
        if !self.options.world_map {
            // switched off while open (it cannot be, but stay safe)
            self.scene = Scene::Playing;
            return;
        }
        self.scene(a);
        let hovered = worldmap::draw(&a.rooms, &a.world, self.room, self.map_view, self.t, mouse);
        let (x, y, w, h) = (VW - 136.0, 4.0, 124.0, 24.0);
        let hover = in_rect(mouse, x, y, w, h);
        draw_button("CLOSE", x, y, w, h, 2.0, hover);
        let inside = matches!(self.map_view, worldmap::View::Cluster(_));
        let back = (VW - 272.0, 4.0, 124.0, 24.0);
        let back_hover = inside && in_rect(mouse, back.0, back.1, back.2, back.3);
        if inside {
            draw_button("BACK", back.0, back.1, back.2, back.3, 2.0, back_hover);
        }
        let key = self.controls.hint(Action::Map);
        let hint = if inside { "ESC GOES BACK, CLICK A ROOM TO TRAVEL" } else { "ESC CLOSES THE MAP" };
        text_center(&format!("{key} OR {hint}"), 516.0, 2.0, rgb(150, 156, 196));
        if hover && click {
            self.scene = Scene::Playing;
        } else if let (worldmap::View::Overview, Some(i), true) = (self.map_view, hovered, click) {
            self.map_view = worldmap::View::Cluster(i);
        } else if let (worldmap::View::Cluster(_), Some(i), true) = (self.map_view, hovered, click) {
            // a click on a room of the open cluster travels there: the screen fades and the hero stands at the room's middle
            if i != self.room {
                let pos = a.rooms[i].free_spot(vec2(480.0, 270.0) * 2.0);
                self.fade = Some(Fade { t: 0.0, to: i, pos, angle: std::f32::consts::FRAC_PI_2, swapped: false });
                self.voyage = None;
            }
            self.scene = Scene::Playing;
        } else if (back_hover && click) || (inside && is_key_pressed(KeyCode::Escape)) {
            self.map_view = worldmap::View::Overview;
        } else if is_key_pressed(KeyCode::Escape) || self.controls.pressed(Action::Map) {
            self.scene = Scene::Playing;
        }
    }

    /// Begin a journey from dock `i` of the current room to `to`.
    pub(crate) fn start_voyage(&mut self, a: &Assets, i: usize, to: (usize, usize)) {
        let from = &a.rooms[self.room].docks[i];
        self.player.stand_still();
        // until the boat has sailed, a save puts the hero back on the pier they left
        let back = vec2(from.stand.0, from.stand.1) * 2.0;
        self.voyage = Some(Voyage::new(i, to, (self.room, back)));
    }

    /// One frame of a boat journey.
    pub(crate) fn voyage_step(&mut self, a: &Assets, dt: f32) {
        let Some(mut v) = self.voyage.take() else { return };
        v.t += dt;
        let room = &a.rooms[self.room];
        let d = &room.docks[v.dock];
        let out = vec2(d.out.0, d.out.1);
        let board = vec2(d.board.0, d.board.1);
        match v.stage {
            Stage::Embark => {
                if self.player.autowalk(dt, board * 2.0) {
                    v.stage = Stage::Sail;
                    v.t = 0.0;
                }
            }
            Stage::Sail | Stage::Arrive => {
                self.player.stand_still();
                self.player.facing =
                    out.y.atan2(out.x) + std::f32::consts::PI * (v.stage == Stage::Arrive) as i32 as f32;
                let at = board + out * v.offset() + vec2(0.0, voyage::bob(self.t + v.dock as f32 * 1.7));
                self.player.pos = at * 2.0;
                self.player.animate(dt);
                if v.stage == Stage::Sail && v.t >= voyage::SAIL_SECS {
                    // out of sight: the room changes and the boat comes in
                    let (room_to, dock_to) = v.to;
                    let dest = &a.rooms[room_to].docks[dock_to];
                    self.room = room_to;
                    self.banner = BANNER_SECS;
                    v.dock = dock_to;
                    v.stage = Stage::Arrive;
                    v.t = 0.0;
                    v.save_at = (room_to, vec2(dest.stand.0, dest.stand.1) * 2.0);
                } else if v.stage == Stage::Arrive && v.t >= voyage::ARRIVE_SECS {
                    v.stage = Stage::Disembark;
                    v.t = 0.0;
                }
            }
            Stage::Disembark => {
                if self.player.autowalk(dt, vec2(d.stand.0, d.stand.1) * 2.0) {
                    return; // the journey is over: the hero is on the pier and in control again
                }
            }
        }
        self.voyage = Some(v);
    }

    pub(crate) fn paused(&mut self, a: &Assets, mouse: Vec2, click: bool) -> bool {
        self.scene(a);
        rect(0.0, 0.0, VW, VH, Color::from_rgba(0, 0, 0, 150));
        text_center("PAUSED", 64.0, 8.0, GOLD);

        let resume_key = is_key_pressed(KeyCode::Escape) || self.controls.pressed(Action::Pause);
        match menu(&["RESUME", "SETTINGS", "SAVE GAME", "MAIN MENU", "CLOSE GAME"], 144.0, &mut self.sel, mouse, click)
        {
            Some(0) => self.scene = Scene::Playing,
            Some(1) => self.open_settings(Scene::Paused),
            Some(2) => {
                let ok = self.save_now();
                self.say(if ok { "GAME SAVED" } else { "SAVE FAILED" });
            }
            Some(3) => {
                if self.save_now() {
                    self.sel = 0;
                    self.scene = Scene::Title;
                } else {
                    self.say("SAVE FAILED");
                }
            }
            Some(4) => {
                if self.save_now() {
                    return true;
                }
                self.say("SAVE FAILED");
            }
            _ => {
                if resume_key {
                    self.scene = Scene::Playing;
                }
            }
        }
        false
    }
}
