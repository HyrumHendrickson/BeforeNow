use crate::*;

// Playing, doors and interiors, the map, voyages and the pause menu.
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

    /// Blows land halfway through a swing; the grab key lifts the nearest dead animal or puts the carried one down.
    fn fight_and_carry(&mut self, room: &Room, hero: Vec2, dt: f32) {
        let p = &mut self.player;
        if let Some(t) = p.swing {
            let w = CHARS[p.character].weapon;
            if !p.hit_done && t / w.duration() >= 0.33 {
                p.hit_done = true;
                let fwd = dir_vec(p.facing);
                // a wide fan out to the weapon's tip and a little beyond
                let reach = 26.0 + w.length() * 0.4;
                let dmg = 1 + self.ex.fight as i32 + (self.arms == 2) as i32;
                for c in self.critters.iter_mut().filter(|c| !c.dead()) {
                    if super::quest::hits_cone(c.pos - hero, reach, fwd) {
                        c.strike(room, hero, dmg);
                    }
                }
                for s in self.sharks.iter_mut().filter(|s| !s.dead()) {
                    if super::quest::hits_cone(s.pos - hero, reach + 8.0, fwd) {
                        s.strike(hero, dmg);
                    }
                }
                self.strike_druid(room, hero, reach, fwd, dmg);
                for f in self.folk.iter_mut() {
                    if super::quest::hits_cone(f.pos - hero, reach, fwd) {
                        f.strike(hero, dmg);
                    }
                }
            }
        }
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
                .ground_sticks
                .iter()
                .position(|s| (*s - hero).length() < sticks::REACH && self.carried.is_none() && !self.stick);
            if self.stick {
                self.drop_stick(room, hero);
            } else if let (Some(j), None) = (stick_at, &self.carried) {
                self.ground_sticks.remove(j);
                self.stick = true;
            } else if let Some(c) = self.carried.take() {
                let mut c = c;
                let ahead = hero + dir_vec(self.player.facing) * 14.0;
                c.pos = if room.blocked(ahead) { hero } else { ahead };
                self.lift_anim = Some(LiftAnim { from: c.pos, c, t: 0.0, up: false });
            } else {
                let near = self
                    .critters
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.carryable() && (c.pos - hero).length() < 28.0)
                    .min_by(|a, b| (a.1.pos - hero).length().total_cmp(&(b.1.pos - hero).length()))
                    .map(|(i, _)| i);
                if let Some(i) = near {
                    let c = self.critters.remove(i);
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
                l.c.hurt = 9.0;
                self.critters.push(l.c);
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
        self.seen |= 1u128 << self.room;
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
        if self.critters_room != Some(self.room) {
            self.critters = creatures::spawn_room(room);
            self.folk = folk::spawn_room(room);
            self.sharks_due = true;
            if self.ex.wolf_on && self.ex.wolves < 3 && self.folk.iter().any(|f| f.ch == 0) {
                self.wolves_due = true;
            }
            self.critters_room = Some(self.room);
            (self.ask, self.give) = (None, None);
            (self.ground_sticks, self.fires, self.arrows) = (Vec::new(), Vec::new(), Vec::new());
            (self.pull, self.lighting, self.raid) = (None, None, None);
        }
        let hero = self.player.pos / 2.0;
        for c in &mut self.critters {
            c.update(room, hero, dt);
        }
        for f in &mut self.folk {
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
        self.bear_blows(hero);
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
        self.folk_step(room, hero, dt);
        self.camp_step(room, hero, dt);
        let mut near_dock = None;
        let mut near_house = None;
        if self.voyage.is_some() {
            self.voyage_step(a, dt);
        } else if self.choice.is_none() {
            match &mut self.fade {
                None => {
                    let locked = self.folk.iter().any(|f| f.lesson.is_some());
                    if let Some(l) = &self.lift_anim {
                        // bend to the carcass, then straighten up with it
                        let p = &mut self.player;
                        p.vel = Vec2::ZERO;
                        p.move_local = Vec2::ZERO;
                        p.crouching = l.t < LIFT_SECS * 0.7;
                        p.animate(dt);
                    } else if self.talk.is_some() || self.give.is_some() || self.crowning.is_some() {
                        // standing still while someone speaks; taking the knife when it is held out
                        let p = &mut self.player;
                        p.vel = Vec2::ZERO;
                        p.move_local = Vec2::ZERO;
                        p.swing = None;
                        p.crouching = false;
                        p.animate(dt);
                        if let Some(t) = self.give {
                            if let Some(f) = self.folk.iter().find(|f| f.ch == 0) {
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
                            self.fade =
                                Some(Fade { t: 0.0, to: e.to, pos: p * 2.0, angle, swapped: false, died: false });
                        }
                        near_dock = room
                            .docks
                            .iter()
                            .position(|d| (self.player.pos - vec2(d.stand.0, d.stand.1) * 2.0).length() < DOCK_REACH)
                            .filter(|_| !self.player.mounted);
                        near_house = house_at(room, self.player.pos).filter(|_| !self.player.mounted);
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
                        if f.died {
                            self.player.facing = 0.0;
                            self.hp = HERO_HP;
                            self.regen = 0.0;
                            self.invuln = 0.0;
                            self.carried = None;
                            self.lift_anim = None;
                            self.talk = None;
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
            }
        }
        for d in &mut self.dust {
            d.1 += dt;
        }
        self.dust.retain(|d| d.1 < 0.5);
        self.scene(a);
        self.quest_hud(mouse);
        self.trials_hud();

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
                if self.flute { format!("  {} FLUTE", k.hint(Action::Flute)) } else { String::new() },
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
        let map_hover = in_rect(mouse, map_rect.0, map_rect.1, map_rect.2, map_rect.3);
        {
            draw_button("MAP", map_rect.0, map_rect.1, map_rect.2, map_rect.3, 2.0, map_hover);
        }

        // the offer to board, and the menu of destinations
        let mut taken = false;
        if let Some(i) = near_dock {
            let label = if self.sail_known {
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
                if !self.sail_known {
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
        self.scene(a);
        let hovered = worldmap::draw(
            &a.rooms,
            &a.world,
            self.room,
            self.map_view,
            self.t,
            mouse,
            &worldmap::Known { full: self.map_on, seen: self.seen, paths: &self.paths },
        );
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
        let hint = if inside && self.map_on {
            "ESC GOES BACK, CLICK A ROOM TO TRAVEL"
        } else if inside {
            "ESC GOES BACK"
        } else {
            "ESC CLOSES THE MAP"
        };
        text_center(&format!("{key} OR {hint}"), 516.0, 2.0, rgb(150, 156, 196));
        if hover && click {
            self.scene = Scene::Playing;
        } else if let (worldmap::View::Overview, Some(i), true) = (self.map_view, hovered, click) {
            self.map_view = worldmap::View::Cluster(i);
        } else if let (worldmap::View::Cluster(_), Some(i), true) = (self.map_view, hovered, click) {
            // travelling by the map is only for worlds that have the full map
            // a click on a room of the open cluster travels there: the screen fades and the hero stands at the room's middle
            if self.map_on {
                if i != self.room {
                    let pos = a.rooms[i].free_spot(vec2(480.0, 270.0) * 2.0);
                    self.fade = Some(Fade {
                        t: 0.0,
                        to: i,
                        pos,
                        angle: std::f32::consts::FRAC_PI_2,
                        swapped: false,
                        died: false,
                    });
                    self.voyage = None;
                }
                self.scene = Scene::Playing;
            }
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
                    self.found_path(self.room, room_to);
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
