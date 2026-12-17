// Going between places: through doors into interiors, the world map, and voyages by boat.

use crate::*;

impl App {
    /// Put the hero inside the building `pi` of the room, in its doorway.
    pub(crate) fn go_in(&mut self, a: &Assets, pi: usize, back: Vec2) {
        let room = &a.rooms[self.room];
        let p = &room.props[pi];
        let ins = interior::build(p.kind, p.v, room.theme, room.seed);
        let c = &ins.art;
        let tex = Texture2D::from_rgba8(c.w as u16, c.h as u16, &c.rgba_bytes());
        tex.set_filter(FilterMode::Nearest);
        self.player = self.player.moved_to(interior::doorway(), world::Side::S.inward_angle());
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
                    let at = Self::door_spot(a, self.room, w.pi, w.back.x);
                    self.player = self.player.moved_to(at, world::Side::N.inward_angle());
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
            &worldmap::Known { full: self.map_on, seen: &self.pr.seen, paths: &self.pr.paths },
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
}
