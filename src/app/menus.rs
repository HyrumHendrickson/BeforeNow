use crate::*;

// The title, save slots, character select and settings screens.
impl App {
    pub(crate) fn title(&mut self, a: &Assets, mouse: Vec2, click: bool) -> bool {
        self.backdrop(a, 110);
        text_center("BEFORE NOW", 64.0, 10.0, GOLD);
        text_center("A JOURNEY THROUGH OLD WORLDS", 156.0, 4.0, rgb(220, 230, 255));

        // Arthur stands along the bottom.
        a.heroes.draw_still(ARTHUR, vec2(VW / 2.0, 498.0), 1.0);

        match menu(&["PLAY", "SETTINGS", "CLOSE GAME"], 200.0, &mut self.sel, mouse, click) {
            Some(0) => {
                self.refresh_slots();
                self.scene = Scene::Slots;
                self.sel = self.slots.iter().position(|s| s.is_some()).unwrap_or(0);
            }
            Some(1) => self.open_settings(Scene::Title),
            Some(2) => return true,
            _ => {}
        }
        false
    }

    // ----- save slots -----------------------------------------------------

    pub(crate) fn slots_screen(&mut self, a: &Assets, mouse: Vec2, click: bool) {
        self.backdrop(a, 150);
        text_center("SELECT SAVE", 52.0, 6.0, GOLD);

        let (cx, cw, ch, y0, gap) = (170.0, 620.0, 100.0, 110.0, 8.0);
        let moved = mouse_delta_position() != Vec2::ZERO;

        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.sel = (self.sel + 1) % (SLOTS + 1);
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.sel = (self.sel + SLOTS) % (SLOTS + 1);
        }

        let mut activate: Option<usize> = None;
        let mut delete: Option<usize> = None;

        for i in 0..SLOTS {
            let y = y0 + i as f32 * (ch + gap);
            let hover = in_rect(mouse, cx, y, cw, ch);
            if hover && moved {
                self.sel = i;
            }
            let selected = self.sel == i;
            rect(cx - 3.0, y - 3.0, cw + 6.0, ch + 6.0, if selected { GOLD } else { rgb(18, 18, 30) });
            rect(cx, y, cw, ch, if selected { rgb(70, 76, 150) } else { rgb(40, 44, 88) });
            rect(cx, y, cw, 2.0, Color::from_rgba(255, 255, 255, 40));

            text_shadow(&format!("SLOT {}", i + 1), cx + 24.0, y + 12.0, 3.0, rgb(200, 204, 236));
            match &self.slots[i] {
                Some(s) => {
                    text_shadow(
                        &format!("PLAYTIME {}", save::fmt_time(s.play_secs)),
                        cx + 24.0,
                        y + 76.0,
                        2.0,
                        rgb(200, 204, 236),
                    );

                    let (dx, dy, dw, dh) = (cx + cw - 140.0, y + 30.0, 120.0, 40.0);
                    let dh_hover = in_rect(mouse, dx, dy, dw, dh);
                    draw_button("DELETE", dx, dy, dw, dh, 2.0, dh_hover);
                    if dh_hover && click {
                        delete = Some(i);
                    }
                }
                None => {
                    text_shadow("EMPTY", cx + 24.0, y + 40.0, 4.0, rgb(150, 156, 196));
                    text_shadow("START A NEW GAME", cx + 24.0, y + 76.0, 2.0, rgb(150, 156, 196));
                }
            }
            if hover && click && delete.is_none() {
                activate = Some(i);
            }
        }

        // Back button
        let (bx, by, bw, bh) = ((VW - 240.0) / 2.0, y0 + SLOTS as f32 * (ch + gap) + 4.0, 240.0, 52.0);
        let back_hover = in_rect(mouse, bx, by, bw, bh);
        if back_hover && moved {
            self.sel = SLOTS;
        }
        draw_button("BACK", bx, by, bw, bh, 3.0, self.sel == SLOTS);
        let mut go_back = back_hover && click;

        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            if self.sel == SLOTS {
                go_back = true;
            } else {
                activate = Some(self.sel);
            }
        }
        if (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace))
            && self.sel < SLOTS
            && self.slots[self.sel].is_some()
        {
            delete = Some(self.sel);
        }
        if is_key_pressed(KeyCode::Escape) {
            go_back = true;
        }

        if let Some(i) = delete {
            self.slot = i;
            self.sel = 1; // default to CANCEL
            self.scene = Scene::ConfirmDelete;
        } else if let Some(i) = activate {
            self.slot = i;
            match self.slots[i].clone() {
                Some(data) => self.start_slot(a, &data, i),
                None => {
                    self.char_sel = ARTHUR;
                    self.new_map = false;
                    self.scene = Scene::CharSelect;
                }
            }
        } else if go_back {
            self.sel = 0;
            self.scene = Scene::Title;
        }
    }

    pub(crate) fn confirm_delete(&mut self, a: &Assets, mouse: Vec2, click: bool) {
        self.backdrop(a, 190);
        text_center(&format!("DELETE SLOT {}?", self.slot + 1), 100.0, 6.0, GOLD);
        text_center("THIS CANNOT BE UNDONE", 168.0, 3.0, rgb(230, 200, 200));
        let result = menu(&["DELETE", "CANCEL"], 228.0, &mut self.sel, mouse, click);
        let esc = is_key_pressed(KeyCode::Escape);
        if result == Some(0) {
            if let Err(e) = save::delete(self.slot) {
                eprintln!("could not delete slot {}: {e}", self.slot + 1);
                self.say("DELETE FAILED");
            } else {
                self.say("SLOT DELETED");
            }
            self.refresh_slots();
            self.sel = self.slot;
            self.scene = Scene::Slots;
        } else if result == Some(1) || esc {
            self.sel = self.slot;
            self.scene = Scene::Slots;
        }
    }

    // ----- character select -----------------------------------------------

    pub(crate) fn char_select(&mut self, a: &Assets, mouse: Vec2, click: bool) {
        self.backdrop(a, 150);
        text_center("YOUR HERO", 50.0, 6.0, GOLD);
        text_center(&format!("SLOT {}", self.slot + 1), 100.0, 3.0, rgb(200, 204, 236));

        let (cw, ch, gap, y) = (168.0, 290.0, 12.0, 130.0);
        let count = PLAYABLE.len() as f32;
        let x0 = ((VW - (count * cw + (count - 1.0) * gap)) / 2.0).floor();

        // The selected hero turns slowly on the spot, walking in place.
        if self.preview.0 != self.char_sel {
            self.preview = (self.char_sel, Animator::new(self.char_sel), Stepper::new(anim::idle(self.char_sel)));
        }
        let walking = AnimInput { moving: vec2(1.0, 0.0), ..Default::default() };
        let dt = get_frame_time().min(0.05);
        let live = self.preview.1.update(self.char_sel, dt, &walking);
        let pose = self.preview.2.hold(dt, &live, false);

        for (n, &i) in PLAYABLE.iter().enumerate() {
            let hero = &CHARS[i];
            let x = x0 + n as f32 * (cw + gap);
            let hover = in_rect(mouse, x, y, cw, ch);
            if hover && click {
                self.char_sel = i;
            }
            let selected = self.char_sel == i;
            let border = if selected {
                GOLD
            } else if hover {
                rgb(120, 126, 190)
            } else {
                rgb(18, 18, 30)
            };
            let fill = if selected {
                rgb(70, 76, 150)
            } else if hover {
                rgb(52, 56, 108)
            } else {
                rgb(40, 44, 88)
            };
            rect(x - 4.0, y - 4.0, cw + 8.0, ch + 8.0, border);
            rect(x, y, cw, ch, fill);
            rect(x, y, cw, 2.0, Color::from_rgba(255, 255, 255, 40));
            // ground patch under the hero
            rect(x + 12.0, y + 214.0, cw - 24.0, 6.0, Color::from_rgba(0, 0, 0, 60));

            let feet = vec2(x + cw / 2.0, y + 218.0);
            if selected {
                let yaw = (self.t * 0.8).sin() * 1.1 + 0.2;
                a.heroes.draw_live(i, &pose, yaw, feet, 2.0);
            } else {
                a.heroes.draw_still(i, feet, 2.0);
            }
            let name = hero.name;
            let (nsc, ny) = if name.len() <= 9 { (3.0, y + 232.0) } else { (2.0, y + 236.0) };
            text_center_at(name, x + cw / 2.0, ny, nsc, if selected { WHITE } else { rgb(200, 204, 236) });
        }

        // the world map is chosen once, when the world is made
        let map_box = (VW / 2.0 + 120.0, 240.0, 330.0, 56.0);
        let map_hover = in_rect(mouse, map_box.0, map_box.1, map_box.2, map_box.3);
        if (map_hover && click) || is_key_pressed(KeyCode::M) {
            self.new_map = !self.new_map;
        }
        let label = if self.new_map { "FULL MAP: ON" } else { "FULL MAP: OFF" };
        draw_button(label, map_box.0, map_box.1, map_box.2, map_box.3, 3.0, map_hover);
        text_center_at(
            "ON: SEE AND TRAVEL TO EVERY ROOM. OFF: THE MAP FILLS AS YOU EXPLORE. M TOGGLES",
            map_box.0 + map_box.2 / 2.0,
            map_box.1 + 66.0,
            2.0,
            rgb(200, 204, 236),
        );

        let (bw, bh, by) = (250.0, 56.0, 442.0);
        let back = (VW / 2.0 - bw - 20.0, by);
        let start = (VW / 2.0 + 20.0, by);
        let back_hover = in_rect(mouse, back.0, back.1, bw, bh);
        let start_hover = in_rect(mouse, start.0, start.1, bw, bh);
        draw_button("BACK", back.0, back.1, bw, bh, 3.0, back_hover);
        draw_button("START GAME", start.0, start.1, bw, bh, 3.0, start_hover || true);

        let confirm = (start_hover && click) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space);
        let go_back = (back_hover && click) || is_key_pressed(KeyCode::Escape);

        if confirm {
            let data = SaveData {
                character: self.char_sel,
                x: RW / 2.0,
                y: RH / 2.0 + 80.0,
                facing: std::f32::consts::FRAC_PI_2,
                play_secs: 0.0,
                room: rooms::FOREST,
                flute: false,
                deer: 0,
                met: 0,
                knife: false,
                meat: 0,
                pelts: 0,
                fire: false,
                sail: false,
                arms: 0,
                extra: Default::default(),
                seen: 0,
                paths: Vec::new(),
                map: self.new_map,
            };
            match save::store(self.slot, &data) {
                Ok(()) => {
                    self.slots[self.slot] = Some(data.clone());
                    self.start_slot(a, &data, self.slot);
                    // a new world opens in the dark, with Arthur lying on the ground until he sits up
                    self.intro = Some(0.0);
                    self.rise = RISE_SECS;
                }
                Err(e) => {
                    eprintln!("could not create save: {e}");
                    self.say("SAVE FAILED");
                }
            }
        } else if go_back {
            self.sel = self.slot;
            self.scene = Scene::Slots;
        }
    }

    // ----- settings -----------------------------------------------------------

    pub(crate) fn open_settings(&mut self, from: Scene) {
        self.settings_from = from;
        self.settings = SettingsUi { row: 0, col: 0, capture: None };
        self.scene = Scene::Settings;
    }

    pub(crate) fn persist_options(&mut self) {
        if let Err(e) = self.options.store() {
            eprintln!("could not save options: {e}");
            self.say("COULD NOT SAVE OPTIONS");
        }
    }

    pub(crate) fn persist_controls(&mut self) {
        if let Err(e) = self.controls.store() {
            eprintln!("could not save controls: {e}");
            self.say("COULD NOT SAVE CONTROLS");
        }
    }

    pub(crate) fn settings_screen(&mut self, a: &Assets, mouse: Vec2, click: bool, dt: f32) {
        self.backdrop(a, 190);
        text_center("SETTINGS", 30.0, 5.0, GOLD);

        let (row_y0, row_h, box_w, box_h) = (74.0, 23.0, 150.0, 21.0);
        let help_y = row_y0 + ACTIONS.len() as f32 * row_h + 4.0;
        let box_x = [540.0, 700.0];
        let reset_rect = (VW / 2.0 - 320.0, 474.0, 300.0, 46.0);
        let back_rect = (VW / 2.0 + 20.0, 474.0, 300.0, 46.0);
        let moved = mouse_delta_position() != Vec2::ZERO;

        let mut start_capture: Option<(usize, usize)> = None;
        let mut reset = false;
        let mut go_back = false;
        let mut toggle_help = false;
        let mut cycle_music = false;
        let music_y = help_y + row_h;
        let mut clicked_something = false;

        // mouse
        for i in 0..ACTIONS.len() {
            let y = row_y0 + i as f32 * row_h;
            for (slot, &bx) in box_x.iter().enumerate() {
                if in_rect(mouse, bx, y, box_w, box_h) {
                    if moved && self.settings.capture.is_none() {
                        self.settings.row = i;
                        self.settings.col = slot;
                    }
                    if click {
                        start_capture = Some((i, slot));
                        clicked_something = true;
                    }
                }
            }
        }
        if in_rect(mouse, box_x[0], help_y, box_w, box_h) {
            if moved && self.settings.capture.is_none() {
                self.settings.row = ROW_HELP;
            }
            if click {
                toggle_help = true;
                clicked_something = true;
            }
        }
        if in_rect(mouse, box_x[0], music_y, box_w, box_h) {
            if moved && self.settings.capture.is_none() {
                self.settings.row = ROW_MUSIC;
            }
            if click {
                cycle_music = true;
                clicked_something = true;
            }
        }
        for (row, r) in [(ROW_RESET, reset_rect), (ROW_BACK, back_rect)] {
            if in_rect(mouse, r.0, r.1, r.2, r.3) {
                if moved && self.settings.capture.is_none() {
                    self.settings.row = row;
                }
                if click {
                    clicked_something = true;
                    if row == ROW_RESET {
                        reset = true;
                    } else {
                        go_back = true;
                    }
                }
            }
        }

        // keyboard
        if let Some((row, slot, waited)) = self.settings.capture {
            let waited = waited + dt;
            self.settings.capture = Some((row, slot, waited));
            if click && !clicked_something {
                self.settings.capture = None; // click elsewhere cancels
            } else if waited > 0.12 {
                if is_key_pressed(KeyCode::Escape) {
                    self.settings.capture = None;
                } else if is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace) {
                    self.controls.rebind(ACTIONS[row], slot, None);
                    self.persist_controls();
                    self.settings.capture = None;
                } else if let Some(k) = get_last_key_pressed() {
                    if controls::is_bindable(k) {
                        let taken = self.controls.rebind(ACTIONS[row], slot, Some(k));
                        self.persist_controls();
                        if let Some(other) = taken {
                            self.say(&format!("TAKEN FROM {}", other.label()));
                        }
                        self.settings.capture = None;
                    } else {
                        self.say("THAT KEY CANNOT BE USED");
                    }
                }
            }
        } else {
            let last = ROW_BACK;
            if is_key_pressed(KeyCode::Down) {
                self.settings.row = (self.settings.row + 1) % (last + 1);
            }
            if is_key_pressed(KeyCode::Up) {
                self.settings.row = (self.settings.row + last) % (last + 1);
            }
            if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Right) {
                if self.settings.row < ACTIONS.len() {
                    self.settings.col = (self.settings.col + 1) % SLOTS_PER_ACTION;
                } else if self.settings.row == ROW_HELP {
                    toggle_help = true;
                } else if self.settings.row == ROW_MUSIC {
                    cycle_music = true;
                } else {
                    self.settings.row = if self.settings.row == ROW_RESET { ROW_BACK } else { ROW_RESET };
                }
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                match self.settings.row {
                    ROW_HELP => toggle_help = true,
                    ROW_MUSIC => cycle_music = true,
                    ROW_RESET => reset = true,
                    ROW_BACK => go_back = true,
                    r => start_capture = Some((r, self.settings.col)),
                }
            }
            if (is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace))
                && self.settings.row < ACTIONS.len()
            {
                self.controls.rebind(ACTIONS[self.settings.row], self.settings.col, None);
                self.persist_controls();
            }
            if is_key_pressed(KeyCode::Escape) {
                go_back = true;
            }
        }

        if let Some((r, c)) = start_capture {
            self.settings.row = r;
            self.settings.col = c;
            self.settings.capture = Some((r, c, 0.0));
        }
        if toggle_help {
            self.options.help_text = !self.options.help_text;
            self.persist_options();
        }
        if cycle_music {
            self.options.music = self.options.next_music();
            self.persist_options();
        }
        if reset {
            self.controls = Controls::default();
            self.options = Options::default();
            self.persist_options();
            self.settings.capture = None;
            self.persist_controls();
            self.say("DEFAULTS RESTORED");
        }

        // drawing
        for (i, act) in ACTIONS.iter().enumerate() {
            let y = row_y0 + i as f32 * row_h;
            if i % 2 == 0 {
                rect(120.0, y - 2.0, 720.0, row_h - 1.0, Color::from_rgba(0, 0, 0, 80));
            }
            let row_sel = self.settings.row == i;
            text_shadow(act.label(), 150.0, y + 4.0, 2.0, if row_sel { WHITE } else { rgb(200, 204, 236) });
            for (slot, &bx) in box_x.iter().enumerate() {
                let selected = row_sel && self.settings.col == slot;
                let capturing = matches!(self.settings.capture, Some((r, s, _)) if r == i && s == slot);
                let border = if selected { GOLD } else { rgb(18, 18, 30) };
                let fill = if capturing {
                    rgb(150, 70, 70)
                } else if selected {
                    rgb(84, 90, 168)
                } else {
                    rgb(48, 52, 100)
                };
                rect(bx - 2.0, y - 2.0, box_w + 4.0, box_h + 4.0, border);
                rect(bx, y, box_w, box_h, fill);
                let (label, ink) = if capturing {
                    ("PRESS A KEY", WHITE)
                } else {
                    let l = self.controls.slot_label(*act, slot);
                    (l, if l == "---" { rgb(130, 136, 176) } else { rgb(232, 236, 255) })
                };
                let tx = (bx + (box_w - text_w(label, 2.0)) / 2.0).floor();
                text_shadow(label, tx, y + 4.0, 2.0, ink);
            }
        }

        // the switches
        {
            let (row, y, label, on, note) =
                (ROW_HELP, help_y, "SHOW HELP TEXT", self.options.help_text, "THE KEY HINTS AT THE BOTTOM");
            let row_sel = self.settings.row == row;
            rect(120.0, y - 2.0, 720.0, row_h - 1.0, Color::from_rgba(0, 0, 0, 80));
            text_shadow(label, 150.0, y + 4.0, 2.0, if row_sel { WHITE } else { rgb(200, 204, 236) });
            let border = if row_sel { GOLD } else { rgb(18, 18, 30) };
            rect(box_x[0] - 2.0, y - 2.0, box_w + 4.0, box_h + 4.0, border);
            let fill = if on {
                rgb(54, 128, 84)
            } else if row_sel {
                rgb(84, 90, 168)
            } else {
                rgb(48, 52, 100)
            };
            rect(box_x[0], y, box_w, box_h, fill);
            let word = if on { "ON" } else { "OFF" };
            text_shadow(word, (box_x[0] + (box_w - text_w(word, 2.0)) / 2.0).floor(), y + 4.0, 2.0, rgb(232, 236, 255));
            text_shadow(note, box_x[1], y + 4.0, 1.0, rgb(150, 156, 196));
        }

        {
            let row_sel = self.settings.row == ROW_MUSIC;
            let y = music_y;
            rect(120.0, y - 2.0, 720.0, row_h - 1.0, Color::from_rgba(0, 0, 0, 80));
            text_shadow("MUSIC", 150.0, y + 4.0, 2.0, if row_sel { WHITE } else { rgb(200, 204, 236) });
            rect(box_x[0] - 2.0, y - 2.0, box_w + 4.0, box_h + 4.0, if row_sel { GOLD } else { rgb(18, 18, 30) });
            let fill = if self.options.music > 0 {
                rgb(54, 128, 84)
            } else if row_sel {
                rgb(84, 90, 168)
            } else {
                rgb(48, 52, 100)
            };
            rect(box_x[0], y, box_w, box_h, fill);
            let word = ["OFF", "LOW", "MEDIUM", "HIGH"][self.options.music.min(3) as usize];
            text_shadow(word, (box_x[0] + (box_w - text_w(word, 2.0)) / 2.0).floor(), y + 4.0, 2.0, rgb(232, 236, 255));
            text_shadow("CLICK TO CHANGE THE VOLUME", box_x[1], y + 4.0, 1.0, rgb(150, 156, 196));
        }

        let hint = if self.settings.capture.is_some() {
            "PRESS A KEY   DEL CLEARS   ESC CANCELS"
        } else {
            "CLICK A KEY BOX TO CHANGE IT   ESC GOES BACK"
        };
        text_center(hint, 432.0, 2.0, rgb(200, 204, 236));
        text_center("ESC ALWAYS PAUSES THE GAME", 452.0, 2.0, rgb(150, 156, 196));

        draw_button(
            "RESET DEFAULTS",
            reset_rect.0,
            reset_rect.1,
            reset_rect.2,
            reset_rect.3,
            3.0,
            self.settings.row == ROW_RESET,
        );
        draw_button("BACK", back_rect.0, back_rect.1, back_rect.2, back_rect.3, 3.0, self.settings.row == ROW_BACK);

        if go_back {
            self.scene = self.settings_from;
            self.sel = 1;
        }
    }

    // ----- gameplay ---------------------------------------------------------
}
