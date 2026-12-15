use crate::druid::{self, Druid};
use crate::*;

// The old druid: talking, the flute lesson, his fight, and the hero's hearts.
impl App {
    /// A bear's swipe takes a heart from the hero and knocks them back.
    pub(crate) fn bear_blows(&mut self, hero: Vec2) {
        for c in self.critters.iter_mut().filter(|c| c.swipe) {
            c.swipe = false;
            if self.invuln <= 0.0 && self.hp > 0 {
                self.hp -= 1;
                self.invuln = 0.9;
                let away = (hero - c.pos).normalize_or_zero();
                self.player.vel = away * 380.0;
                self.player.swing = None;
                self.regen = 0.0;
            }
        }
    }

    /// The druid, if the hero is in his room.
    fn druid_here(&self) -> bool {
        self.druid.is_some() && self.druid_room == self.room
    }

    /// Everything that has to do with the druid and the hero's health for one frame of the open world.
    pub(crate) fn quest_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        self.want_flute = false;
        self.talk_hint = None;
        // what Arthur is drawn holding
        self.player.character = if self.arms == 1 { characters::ARTHUR_CLUB } else { ARTHUR };
        self.player.unarmed = self.arms == 0;
        let p = &mut self.player;
        (p.forced, p.flute_vis, p.notes, p.blink) = (None, false, false, false);
        // hearts: one comes back every ten seconds, and a blow leaves the hero unhurtable for a moment
        self.invuln = (self.invuln - dt).max(0.0);
        if self.hp < HERO_HP {
            self.regen += dt;
            if self.regen >= REGEN_SECS {
                self.regen = 0.0;
                self.hp += 1;
            }
        } else {
            self.regen = 0.0;
        }
        self.player.blink = self.invuln > 0.0 && ((self.invuln * 16.0) as i32) % 2 == 0 && self.hp > 0;
        if self.druid.is_none() {
            if let Some(n) = room.npcs.first() {
                self.druid = Some(Druid::new(vec2(n.0, n.1)));
                self.druid_room = self.room;
            }
        }
        if let Some((_, t)) = &mut self.talk {
            *t -= dt;
        }
        if self.talk.as_ref().is_some_and(|t| t.1 <= 0.0) {
            self.talk = None;
        }
        self.next_line();
        self.sword_step(hero);
        self.lesson_step(room, hero, dt);
        if !self.druid_here() || self.fade.is_some() {
            self.hold_flute();
            return;
        }
        let vel = self.player.vel / 2.0;
        let Some(d) = self.druid.as_mut() else { return };
        let hits = d.update(room, hero, vel, self.player.z, dt);
        let near = (d.pos - hero).length();
        if self.talk.is_some() && (near > 100.0 || d.mad) {
            self.talk = None;
        }
        // he is solid while he stands
        if !d.dead() && near < 9.0 {
            let away = (hero - d.pos).normalize_or_zero();
            let away = if away == Vec2::ZERO { vec2(0.0, 1.0) } else { away };
            let at = (d.pos + away * 9.0) * 2.0;
            if !room.blocked(at / 2.0) {
                self.player.pos = at;
            }
        }
        for _ in 0..hits {
            if self.invuln <= 0.0 && self.hp > 0 {
                self.hp -= 1;
                self.invuln = 0.9;
                let away = (hero - d.pos).normalize_or_zero();
                self.player.vel = away * 380.0;
                self.player.swing = None;
                self.regen = 0.0;
            }
        }
        let talkable = d.can_talk() && near < 34.0;
        if talkable {
            self.talk_hint = Some(format!("{} TALK", self.controls.hint(Action::Use)));
            if self.controls.pressed(Action::Use) && !self.talk_cancel {
                self.talk_to_druid();
            }
        }
        self.hold_flute();
    }

    /// The flute lesson the sage gives: the hero sits, takes the flute, listens, and plays.
    fn lesson_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        let Some(i) = self.folk.iter().position(|f| f.lesson.is_some() && f.ch != crate::characters::MERLIN) else {
            return;
        };
        let spot = self.folk[i].pos;
        if self.sit_spot.is_none() {
            self.sit_spot = Some(sit_spot(room, spot, hero) * 2.0);
        }
        let t = self.folk[i].lesson.map_or(0.0, |t| t + dt);
        self.folk[i].lesson = Some(t);
        self.talk = None;
        let toward = spot - hero;
        self.folk[i].face = (-toward).y.atan2((-toward).x);
        if self.folk[i].ch == crate::characters::DANCER {
            // the dance: he dances, the hero watches, then dances with him
            let p = &mut self.player;
            p.swing = None;
            p.vel = Vec2::ZERO;
            p.facing = toward.y.atan2(toward.x);
            p.forced = Some(if t < 7.5 { druid::base() } else { crate::dance::pose((t - 1.5).max(0.0)) });
            if t >= 14.0 {
                self.folk[i].lesson = None;
                self.sit_spot = None;
                self.ex.dance = true;
                let ch = self.folk[i].ch;
                self.say_as(ch, "YOU DANCE LIKE ONE OF OUR PEOPLE. HOLD G ANYWHERE, AND LET THE EARTH ANSWER.");
            }
            return;
        }
        let (part, sit) = (druid::part_at(t), druid::sit_k(t));
        let p = &mut self.player;
        p.swing = None;
        p.vel = Vec2::ZERO;
        if part == druid::Part::Sitting {
            p.facing = toward.y.atan2(toward.x);
            // settle a good way from him, so the two never overlap
            if let Some(s) = self.sit_spot {
                let step = s - p.pos;
                p.pos += step.normalize_or_zero() * step.length().min(110.0 * dt);
            }
        }
        let mut pose = druid::sit_pose(druid::base(), sit);
        if druid::hero_plays(t) {
            pose = druid::flute_pose(pose, true, self.t);
            p.notes = true;
            self.want_flute = true;
        }
        if druid::teacher_plays(t) {
            self.want_flute = true;
        }
        p.forced = Some(pose);
        p.flute_vis = matches!(part, druid::Part::Demo | druid::Part::Wait | druid::Part::Turn | druid::Part::Done);
        if druid::lesson_over(t) {
            self.folk[i].lesson = None;
            self.flute = true;
            self.sit_spot = None;
            let ch = self.folk[i].ch;
            self.say_as(ch, "THE FLUTE IS YOURS. HOLD F AND LET IT SING.");
        }
    }

    /// The sword in the stone at the heart of the Ring of Giants: E beside it pulls it free.
    fn sword_step(&mut self, hero: Vec2) {
        if self.room != rooms::GIANTS_RING || self.arms >= 2 || self.talk.is_some() || self.fade.is_some() {
            return;
        }
        if (hero - sticks::STONE).length() > 46.0 || self.player.airborne || self.player.carrying {
            return;
        }
        self.talk_hint = Some(format!("{} PULL THE SWORD", self.controls.hint(Action::Use)));
        if self.controls.pressed(Action::Use) && !self.talk_cancel {
            self.arms = 2;
            self.say("THE SWORD COMES FREE OF THE STONE");
        }
    }

    /// Holding the flute key plays the flute (once it is learned).
    fn hold_flute(&mut self) {
        let p = &mut self.player;
        let on = self.flute
            && self.controls.down(Action::Flute)
            && !p.airborne
            && p.swing.is_none()
            && !p.carrying
            && !p.mounted
            && self.fade.is_none()
            && self.voyage.is_none();
        // a learned dance: hold the dance key while standing free
        let dance = !on
            && self.ex.dance
            && self.controls.down(Action::Dance)
            && !p.airborne
            && p.swing.is_none()
            && !p.carrying
            && !p.mounted
            && self.fade.is_none()
            && self.voyage.is_none()
            && self.talk.is_none();
        p.fluting = on || dance;
        if dance {
            p.forced = Some(crate::dance::pose(self.t));
        }
        if on {
            p.forced = Some(druid::flute_pose(druid::base(), true, self.t));
            p.flute_vis = true;
            p.notes = true;
            self.want_flute = true;
        }
    }

    fn say_druid(&mut self, text: &str) {
        self.say_as(druid::DRUID, text);
    }

    fn talk_to_druid(&mut self) {
        const ASK: &str =
            "WILL YOU PROMISE ME TO SEEK WISDOM FROM THE WISEST OF MEN ACROSS ALL THE WORLD, AND LEARN FROM THEM?";
        if self.ex.promise {
            self.say_druid("THE OAK REMEMBERS YOUR PROMISE. SEEK THE WISE, AND WALK GENTLY, TRAVELLER.");
        } else if self.arms >= 1 {
            self.say_druid(ASK);
            self.ask = Some((super::hunt::DRUID_ASK, 0));
        } else {
            self.say_all(
                druid::DRUID,
                &[
                    "YOU WALK THE OLD ROADS WITH EMPTY HANDS. THE WOODS ARE NOT ALWAYS KIND.",
                    "TAKE THIS OAK CLUB. IT WAS CUT FROM A TREE THE LIGHTNING STRUCK.",
                    ASK,
                ],
            );
        }
    }

    /// The druid takes a blow from the hero (called by the fight code).
    pub(crate) fn strike_druid(&mut self, room: &Room, hero: Vec2, reach: f32, fwd: Vec2, dmg: i32) {
        if !self.druid_here() {
            return;
        }
        let Some(d) = self.druid.as_mut() else { return };
        let to = d.pos - hero;
        if d.dead() || !hits_cone(to, reach + 4.0, fwd) {
            return;
        }
        d.strike(hero, dmg);
        let _ = room;
    }

    /// A fall: the hero wakes in the first room with all their hearts, and the druid forgives.
    pub(crate) fn start_fall(&mut self) {
        if self.fade.is_some() {
            return;
        }
        self.invuln = 99.0;
        if let Some((r, _, _, true)) = self.ex.horse {
            // the horse waits where the hero fell
            let at = self.player.pos / 2.0;
            self.ex.horse = Some((r, at.x, at.y, false));
        }
        let start = Player::new(self.player.character);
        self.fade = Some(Fade {
            t: 0.0,
            to: rooms::FOREST,
            pos: start.pos,
            angle: std::f32::consts::FRAC_PI_2,
            swapped: false,
            died: true,
        });
    }

    /// Hearts, the red flash of a blow, and the druid's words, over the world.
    pub(crate) fn quest_hud(&self, mouse: Vec2) {
        if self.invuln > 0.0 && self.invuln < 5.0 {
            let k = ((self.invuln - 0.45) / 0.45).clamp(0.0, 1.0);
            rect(0.0, 0.0, VW, VH, Color::new(0.8, 0.05, 0.05, 0.28 * k));
        }
        let (w, gap) = (21.0, 5.0);
        let x0 = ((VW - (HERO_HP as f32 * (w + gap) - gap)) / 2.0).floor();
        for i in 0..HERO_HP {
            let x = x0 + i as f32 * (w + gap);
            let col = if i < self.hp {
                rgb(226, 52, 66)
            } else if i == self.hp {
                let k = self.regen / REGEN_SECS;
                rgb((70.0 + 150.0 * k) as u8, (26.0 + 20.0 * k) as u8, (36.0 + 20.0 * k) as u8)
            } else {
                rgb(62, 28, 38)
            };
            draw_heart(x, 3.0, 3.0, col, i < self.hp);
        }
        if let Some(r) = &self.raid {
            if self.talk.is_none() {
                let left = (super::camp::RAID_SECS - r.t).ceil().max(0.0);
                text_center(&format!("HOLD THE GRAVES  {left}"), 32.0, 2.0, GOLD);
            }
        }
        if let Some(h) = &self.talk_hint {
            let (px, py, pw, ph) = (VW / 2.0 - 130.0, VH - 92.0, 260.0, 32.0);
            draw_button(h, px, py, pw, ph, 2.0, in_rect(mouse, px, py, pw, ph));
        }
        if self.ask.is_some() {
            let sel = self.ask.map_or(0, |a| a.1);
            for (n, (r, label)) in super::hunt::ask_rects().iter().zip(["YES", "NO"]).enumerate() {
                draw_button(label, r.0, r.1, r.2, r.3, 2.0, sel == n || in_rect(mouse, r.0, r.1, r.2, r.3));
            }
        }
        if let Some((text, _)) = &self.talk {
            let max = 720.0;
            let mut lines: Vec<String> = vec![String::new()];
            for word in text.split(' ') {
                let cur = lines.last().cloned().unwrap_or_default();
                let try_ = if cur.is_empty() { word.to_owned() } else { format!("{cur} {word}") };
                if text_w(&try_, 2.0) > max && !cur.is_empty() {
                    lines.push(word.to_owned());
                } else if let Some(l) = lines.last_mut() {
                    *l = try_;
                }
            }
            let h = 34.0 + lines.len() as f32 * 20.0;
            let (x, y, w) = (VW / 2.0 - max / 2.0 - 14.0, VH - 100.0 - h, max + 28.0);
            rect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, rgb(18, 18, 30));
            rect(x, y, w, h, rgb(40, 44, 84));
            text_shadow(self.talk_who.map_or("STRANGER", |c| CHARS[c].name), x + 14.0, y + 8.0, 2.0, GOLD);
            for (i, l) in lines.iter().enumerate() {
                text_shadow(l, x + 14.0, y + 30.0 + i as f32 * 20.0, 2.0, rgb(240, 240, 240));
            }
        }
    }
}

/// Where the hero sits for the lesson: on the line from the teacher to where they stand, far enough off that the two
/// are drawn apart (art pixels).
fn sit_spot(room: &Room, teacher: Vec2, hero: Vec2) -> Vec2 {
    let dir = (hero - teacher).normalize_or_zero();
    let dir = if dir == Vec2::ZERO { vec2(0.0, 1.0) } else { dir };
    for r in [58.0f32, 50.0, 44.0] {
        let p = teacher + dir * r;
        if !room.blocked(p) && (40.0..920.0).contains(&p.x) && (70.0..490.0).contains(&p.y) {
            return p;
        }
    }
    hero
}

/// Is something at `to` (from the hero's feet) in the swing's reach? The swing is wide: a fan ahead of the hero that
/// reaches a little behind the shoulders, and anything right next to them is struck whatever the way they face.
pub(crate) fn hits_cone(to: Vec2, reach: f32, fwd: Vec2) -> bool {
    let d = to.length();
    d < reach && (d < 15.0 || to.normalize_or_zero().dot(fwd) > -0.2)
}

fn draw_heart(x: f32, y: f32, s: f32, c: Color, full: bool) {
    const ROWS: [&str; 6] = [".XX.XX.", "XXXXXXX", "XXXXXXX", ".XXXXX.", "..XXX..", "...X..."];
    let dark = Color::new(0.0, 0.0, 0.0, 0.55);
    for (j, row) in ROWS.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            if ch == b'X' {
                rect(x + i as f32 * s + 1.0, y + j as f32 * s + 1.0, s, s, dark);
            }
        }
    }
    for (j, row) in ROWS.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            if ch == b'X' {
                let shine = full && j == 1 && i == 1;
                rect(x + i as f32 * s, y + j as f32 * s, s, s, if shine { rgb(255, 170, 176) } else { c });
            }
        }
    }
}
