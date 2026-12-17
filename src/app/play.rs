use crate::*;

// Playing a room: the hero, the people and animals, the HUD, and the pause menu.
/// The opening of a new world, in seconds: two lines come out of the dark, the screen clears, and Arthur sits up.
const INTRO_BLACK_UNTIL: f32 = 11.0;
const INTRO_RISE_AT: f32 = 12.0;
const INTRO_END: f32 = 13.6;

impl App {
    /// Draw the black screen and the words over the world, and run the clock of the opening.
    pub(crate) fn intro_overlay(&mut self, dt: f32) {
        let Some(t) = self.intro else { return };
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            // skip the words
            self.intro = Some(t.max(INTRO_BLACK_UNTIL));
            return;
        }
        let t = t + dt;
        if t >= INTRO_END {
            self.intro = None;
            return;
        }
        if t - dt < INTRO_BLACK_UNTIL && t >= INTRO_BLACK_UNTIL {
            // the room's name shows as the screen clears
            self.banner = BANNER_SECS;
        }
        self.intro = Some(t);
        let black =
            if t < INTRO_BLACK_UNTIL { 1.0 } else { 1.0 - (t - INTRO_BLACK_UNTIL) / (INTRO_END - INTRO_BLACK_UNTIL) };
        rect(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, black.clamp(0.0, 1.0)));
        // each line fades in, holds and fades out
        let line = |text: &str, from: f32| {
            let k = ((t - from) / 1.0).clamp(0.0, 1.0).min(((from + 4.5 - t) / 1.0).clamp(0.0, 1.0));
            if k > 0.0 {
                text_center(text, 236.0, 4.0, Color::new(0.96, 0.9, 0.7, k));
            }
        };
        line("REMEMBER WHO YOU ARE", 1.0);
        line("REMEMBER WHO YOU WERE BORN TO BE", 6.0);
    }

    /// The swing, and the grab key: it lifts the nearest dead animal or puts the carried one down.
    fn fight_and_carry(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.swing_step(room, hero);
        let busy = self.lift_anim.is_some();
        if self.grab_key(hero, dt) && !busy {
            if self.flower_tap(room, hero) {
                return;
            }
            if self.tomb_tap(room, hero) {
                return;
            }
            if self.player.flower || self.player.treasure {
                return;
            }
            let stick_at = self
                .here
                .sticks
                .iter()
                .position(|s| (*s - hero).length() < sticks::REACH && self.carried.is_none() && !self.stick);
            if self.stick {
                self.drop_stick(room, hero);
            } else if let (Some(j), None) = (stick_at, &self.carried) {
                self.here.sticks.remove(j);
                self.stick = true;
            } else if let Some(c) = self.carried.take() {
                let mut c = c;
                let ahead = hero + dir_vec(self.player.facing) * 14.0;
                c.pos = if room.blocked(ahead) { hero } else { ahead };
                self.lift_anim = Some(LiftAnim { from: c.pos, c, t: 0.0, up: false });
            } else {
                let near = self
                    .here
                    .critters
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.carryable() && (c.pos - hero).length() < 28.0)
                    .min_by(|a, b| (a.1.pos - hero).length().total_cmp(&(b.1.pos - hero).length()))
                    .map(|(i, _)| i);
                if let Some(i) = near {
                    let c = self.here.critters.remove(i);
                    self.lift_anim = Some(LiftAnim { from: c.pos, c, t: 0.0, up: true });
                } else if self.tree_near(room, hero) {
                    // no carcass to lift: reach up and pull a branch off the tree
                    self.pull = Some(0.0);
                    let tree = room
                        .props
                        .iter()
                        .find(|p| props::has_canopy(p.kind) && (vec2(p.x, p.y) - hero).length() < sticks::REACH);
                    if let Some(t) = tree {
                        let to = vec2(t.x, t.y) - hero;
                        self.player.facing = to.y.atan2(to.x);
                    }
                }
            }
        }
    }

    /// Advance a lift or a set-down; the carcass changes hands when it ends.
    fn lift_step(&mut self, dt: f32) {
        let Some(l) = &mut self.lift_anim else { return };
        l.t += dt;
        if l.t < LIFT_SECS {
            return;
        }
        if let Some(mut l) = self.lift_anim.take() {
            if l.up {
                self.carried = Some(l.c);
            } else {
                l.c.down_for = 9.0;
                l.c.life.hurt = 9.0;
                self.here.critters.push(l.c);
            }
        }
    }

    /// The respawn screen: the hero lies where they fell until the player chooses to get up.
    pub(crate) fn fallen(&mut self, a: &Assets, mouse: Vec2, click: bool) -> bool {
        // the hero crumples to the ground and lies there
        self.fall_t += get_frame_time();
        let k = (self.fall_t / FALL_SECS).clamp(0.0, 1.0);
        self.player.forced = Some(fall::fall_pose(k));
        // turn to lie along the screen while falling, never snapping round
        let want = if dir_vec(self.player.facing).x < 0.0 { std::f32::consts::PI } else { 0.0 };
        let mut d = want - self.player.facing;
        while d > std::f32::consts::PI {
            d -= std::f32::consts::TAU;
        }
        while d < -std::f32::consts::PI {
            d += std::f32::consts::TAU;
        }
        self.player.facing += d.clamp(-0.08, 0.08);
        self.scene(a);
        rect(0.0, 0.0, VW, VH, Color::new(0.35, 0.0, 0.02, 0.55));
        text_center("YOU FELL", 64.0, 8.0, rgb(240, 90, 96));
        text_center("THE SPIRITS WAIT FOR YOU AT THE DEEP WOOD", 128.0, 2.0, rgb(236, 220, 220));
        match menu(&["RESPAWN", "MAIN MENU"], 190.0, &mut self.sel, mouse, click) {
            Some(0) => {
                self.scene = Scene::Playing;
                self.rise = RISE_SECS;
                self.start_fall();
            }
            Some(1) => {
                // the last save is kept: leaving does not save the fall
                self.sel = 0;
                self.scene = Scene::Title;
            }
            _ => {}
        }
        false
    }

    pub(crate) fn playing(&mut self, a: &Assets, mouse: Vec2, click: bool, dt: f32) {
        self.play_secs += dt;
        self.pr.seen.set(self.room);
        self.want_flute = false;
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
        if self.here.room != Some(self.room) {
            self.here = app::here::Here::enter(self.room, room);
            (self.talk.ask, self.talk.give) = (None, None);
            (self.pull, self.lighting) = (None, None);
        }
        let hero = self.player.pos / 2.0;
        for c in &mut self.here.critters {
            c.update(room, hero, dt);
        }
        for f in &mut self.here.folk {
            f.update(room, hero, dt);
            // they are solid: Arthur cannot walk through them
            let away = hero - f.pos;
            if away.length() < 9.0 {
                let at = (f.pos + away.normalize_or_zero() * 9.0) * 2.0;
                if !room.blocked(at / 2.0) && away != Vec2::ZERO {
                    self.player.pos = at;
                }
            }
        }
        self.talk_cancel_step();
        self.blows_step(hero);
        self.quest_step(room, hero, dt);
        self.trials_step(room, hero, dt);
        self.ask_step(mouse, click);
        if self.hp <= 0 && self.fade.is_none() {
            // no automatic respawn: the player chooses when to get up
            self.player.swing = None;
            self.player.vel = Vec2::ZERO;
            self.fall_t = 0.0;
            self.scene = Scene::Fallen;
        }
        self.lift_step(dt);
        self.player.carrying = self.carried.is_some()
            || self.lift_anim.is_some()
            || self.stick
            || self.player.flower
            || self.player.treasure
            || self.pull.is_some()
            || self.planting.is_some();
        self.butcher_step(hero, dt);
        self.fight_and_carry(room, hero, dt);
        self.folk_step(hero, dt);
        self.missile_step(room, hero, dt);
        self.camp_step(hero, dt);
        let (near_dock, near_house) = if self.voyage.is_some() {
            self.voyage_step(a, dt);
            (None, None)
        } else if self.choice.is_some() {
            (None, None)
        } else if self.fade.is_some() {
            self.fade_step(dt);
            (None, None)
        } else {
            self.walk_step(a, room, hero, dt)
        };
        for d in &mut self.dust {
            d.1 += dt;
        }
        self.dust.retain(|d| d.1 < 0.5);
        self.scene(a);
        self.quest_hud(mouse);
        self.trials_hud();

        let (hover, map_hover) = self.hud(a, mouse);
        if self.offers(a, mouse, click, near_dock, near_house) {
            return;
        }

        if self.voyage.is_none() && self.fade.is_none() && ((map_hover && click) || self.controls.pressed(Action::Map))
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

    /// The hero moves (or stands while someone speaks, kneels at work, or gets up), kicks up dust, and may walk out
    /// of the room. Returns the dock and the house door he stands at, if any.
    fn walk_step(&mut self, a: &Assets, room: &Room, hero: Vec2, dt: f32) -> (Option<usize>, Option<usize>) {
        let locked = self.here.folk.iter().any(|f| f.lesson.is_some());
        if let Some(l) = &self.lift_anim {
            // bend to the carcass, then straighten up with it
            let p = &mut self.player;
            p.vel = Vec2::ZERO;
            p.move_local = Vec2::ZERO;
            p.crouching = l.t < LIFT_SECS * 0.7;
            p.animate(dt);
        } else if self.talk.line.is_some() || self.talk.give.is_some() || self.tasks.crowning.is_some() {
            // standing still while someone speaks; taking the knife when it is held out
            let p = &mut self.player;
            p.vel = Vec2::ZERO;
            p.move_local = Vec2::ZERO;
            p.swing = None;
            p.crouching = false;
            p.animate(dt);
            if let Some(t) = self.talk.give {
                if let Some(f) = self.here.folk.iter().find(|f| f.ch == characters::LEIF) {
                    let to = f.pos - hero;
                    p.facing = to.y.atan2(to.x);
                }
                let k = ((t - 0.7) / 0.9).clamp(0.0, 1.0);
                let k = k * k * (3.0 - 2.0 * k) * (1.0 - ((t - 2.4) / 0.6).clamp(0.0, 1.0));
                let mut pose = druid::base();
                pose.arm[1].fwd = 0.2 + 1.1 * k;
                pose.arm[1].elbow = 1.2 - 0.8 * k;
                pose.bare = true;
                p.forced = Some(anim::ground(pose));
            }
        } else if self.butcher.is_some() || self.pull.is_some() || self.lighting.is_some() {
            // kneeling over the carcass (the pose is set by `butcher_step`)
        } else if self.rise > 0.0 {
            // getting up: lying, propped on the hands, a squat, standing
            // (in the opening of a new world he stays lying until the screen has begun to clear)
            if self.intro.is_none_or(|t| t >= INTRO_RISE_AT) {
                self.rise = (self.rise - dt).max(0.0);
            }
            let p = &mut self.player;
            p.vel = Vec2::ZERO;
            p.move_local = Vec2::ZERO;
            p.animate(dt);
            if self.rise > 0.0 {
                p.forced = Some(fall::rise_pose(1.0 - self.rise / RISE_SECS));
            }
        } else if !locked {
            self.player.update(dt, &self.controls, room);
        }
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
                let (from, to) = (self.room, e.to);
                self.found_path(from, to);
                self.fade = Some(Fade { t: 0.0, to: e.to, pos: p * 2.0, angle, swapped: false, died: false });
            }
            let near_dock = room
                .docks
                .iter()
                .position(|d| (self.player.pos - vec2(d.stand.0, d.stand.1) * 2.0).length() < DOCK_REACH)
                .filter(|_| !self.player.mounted);
            let near_house = house_at(room, self.player.pos).filter(|_| !self.player.mounted);
            return (near_dock, near_house);
        }
        (None, None)
    }

    /// The fade between rooms: the scene swaps at its darkest.
    fn fade_step(&mut self, dt: f32) {
        let Some(f) = self.fade.as_mut() else { return };
        f.t += dt;
        if f.t >= FADE && !f.swapped {
            f.swapped = true;
            self.room = f.to;
            self.banner = BANNER_SECS;
            self.player = self.player.moved_to(f.pos, f.angle);
            if f.died {
                self.player.facing = 0.0;
                self.hp = HERO_HP;
                self.regen = 0.0;
                self.invuln = 0.0;
                self.carried = None;
                self.lift_anim = None;
                self.talk.line = None;
                if let Some(d) = self.druid.as_mut() {
                    d.calm();
                }
            } else if f.to == self.druid_room {
                if let Some(d) = self.druid.as_mut().filter(|d| d.dead()) {
                    d.calm();
                }
            }
        }
        if f.died {
            // the hero stays lying on the ground through the fade, never standing for a moment
            self.player.forced = Some(fall::rise_pose(0.0));
        }
        if f.t >= 2.0 * FADE {
            self.fade = None;
        }
    }

    /// The bars, the room's name as it is entered, the fades, the slot line, the key hints and the PAUSE and MAP
    /// buttons. Returns whether the mouse is over PAUSE and over MAP.
    fn hud(&mut self, a: &Assets, mouse: Vec2) -> (bool, bool) {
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
            text_center(rooms::cluster(self.room).name, 72.0, 2.0, Color::new(0.8, 0.84, 0.95, k));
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
                "{}/{}/{}/{} MOVE  {}/{} TURN  {} CROUCH  {} JUMP  {} ATTACK  {} GRAB  {} PAUSE{}",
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
                if self.pr.has(Flag::Flute) { format!("  {} FLUTE", k.hint(Action::Flute)) } else { String::new() },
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
        let map_rect = (VW - 272.0, 4.0, 124.0, 24.0);
        let map_hover = in_rect(mouse, map_rect.0, map_rect.1, map_rect.2, map_rect.3);
        draw_button("MAP", map_rect.0, map_rect.1, map_rect.2, map_rect.3, 2.0, map_hover);
        (hover, map_hover)
    }

    /// The offer to board a boat or go in at a door, and the menu of shores. True if it took the frame.
    fn offers(
        &mut self,
        a: &Assets,
        mouse: Vec2,
        click: bool,
        near_dock: Option<usize>,
        near_house: Option<usize>,
    ) -> bool {
        // the offer to board, and the menu of destinations
        let mut taken = false;
        if let Some(i) = near_dock {
            let label = if self.pr.has(Flag::Sail) {
                format!("{} BOARD BOAT", self.controls.hint(Action::Use))
            } else {
                format!("{} A BOAT", self.controls.hint(Action::Use))
            };
            let (px, py, pw, ph) = (VW / 2.0 - 130.0, VH - 92.0, 260.0, 32.0);
            let over = in_rect(mouse, px, py, pw, ph);
            draw_button(&label, px, py, pw, ph, 2.0, over);
            if (over && click) || self.controls.pressed(Action::Use) {
                taken = true;
                let d = &a.rooms[self.room].docks[i];
                if !self.pr.has(Flag::Sail) {
                    self.say("YOU CANNOT SAIL YET. SOMEONE ON A SOUTHERN SHORE CAN TEACH YOU");
                } else if d.to.len() == 1 {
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
                return true;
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
            return true;
        }
        taken
    }

    /// The pause menu.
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
