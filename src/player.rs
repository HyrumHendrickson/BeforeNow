//! The hero as the player moves him: walking, turning, jumping, rolling, swinging, and drawing him and his shadow.

use crate::*;

pub(crate) const WALK_SPEED: f32 = 240.0; // render pixels / second
pub(crate) const CROUCH_SPEED: f32 = 104.0;
pub(crate) const LEAP_SPEED: f32 = 440.0; // forward speed while jumping
pub(crate) const JUMP_VELOCITY: f32 = 600.0;
pub(crate) const GRAVITY: f32 = 2400.0;
pub(crate) const ROLL_SECS: f32 = 0.55; // a sideways roll
pub(crate) const ROLL_SPEED: f32 = 400.0;
pub(crate) const JUMP_WINDUP: f32 = 0.14; // seconds spent squatting before take-off
pub(crate) const LAND_RECOVER: f32 = 0.12; // seconds spent absorbing the landing
pub(crate) const TURN_SPEED: f32 = 3.6;
/// Walking backwards is half speed and sideways three-quarter speed (as a fraction of the forward speed).
pub(crate) const BACK_FACTOR: f32 = 0.5;
pub(crate) const SIDE_FACTOR: f32 = 0.75;
pub(crate) const ACCEL: f32 = 1800.0; // render pixels / second^2 when starting to move
pub(crate) const DECEL: f32 = 2400.0; // and when stopping
pub(crate) const TURN_EASE: f32 = 12.0; // how quickly the turn rate follows the keys // radians per second while a turn key is held

pub(crate) const SHOW_FACING_MARKER: bool = true;

/// Unit vector for a facing angle (radians; 0 = east, pi/2 = south because screen y grows downward).
pub(crate) fn dir_vec(angle: f32) -> Vec2 {
    vec2(angle.cos(), angle.sin())
}

/// Hearts the hero has, and the seconds one heart takes to come back.
pub(crate) const HERO_HP: i32 = 5;
pub(crate) const REGEN_SECS: f32 = 10.0;

pub(crate) struct Player {
    pub(crate) character: usize,
    /// Arthur has nothing in his hands yet: no swinging, and the weapon is not drawn.
    pub(crate) unarmed: bool,
    /// Riding a horse: faster, sitting high, and no jumping, rolling, swinging or crouching.
    pub(crate) mounted: bool,
    pub(crate) pos: Vec2, // ground position of the feet
    pub(crate) z: f32,    // height above ground while jumping
    pub(crate) vz: f32,
    pub(crate) facing: f32, // radians, see `dir_vec`
    pub(crate) crouching: bool,
    pub(crate) airborne: bool,
    pub(crate) leap: Vec2,                // direction locked in at take-off
    pub(crate) vel: Vec2,                 // current velocity, eased towards the wanted one
    pub(crate) turn_rate: f32,            // current turn speed in radians per second
    pub(crate) move_local: Vec2, // movement relative to the facing (forwards, left) as a fraction of full speed
    pub(crate) turn: f32,        // +1 turning left, -1 turning right, 0 not turning
    pub(crate) swing: Option<f32>, // seconds into a weapon swing
    pub(crate) hit_done: bool,   // this swing has already struck (or missed)
    pub(crate) carrying: bool,   // a dead animal is on the hero's shoulders: no swinging
    pub(crate) fluting: bool,    // playing the flute: standing still
    pub(crate) forced: Option<Pose>, // a pose the story asks for (sitting, playing) instead of the animator's
    pub(crate) flute_vis: bool,  // the flute is in the hands
    pub(crate) notes: bool,      // music notes drift up
    pub(crate) blink: bool,      // hidden for this frame (the flicker after a hit)
    pub(crate) stick: bool,      // a branch is held in the right hand
    pub(crate) flower: bool,     // the heron flower is held in the right hand
    pub(crate) treasure: bool,   // a tomb treasure is held in both hands
    pub(crate) crowned: bool,    // Merlin has crowned him: drawn with the crown
    pub(crate) wading: bool,     // standing in shallow water: slower, legs in the sea
    pub(crate) windup: Option<f32>, // seconds left squatting before a jump
    pub(crate) roll: Option<(f32, Vec2)>, // seconds into a sideways roll and its direction
    pub(crate) landing: f32,     // seconds left recovering from a landing
    pub(crate) dust: Vec<Dust>,
    pub(crate) animator: Animator,
    pub(crate) pose: Pose,
    pub(crate) stepper: Stepper,
    pub(crate) shown: Pose,
    pub(crate) trail: RefCell<Vec<TrailPoint>>,
}

/// A sideways roll at progress `k` (0..1): the hero tucks, turns once over and comes up crouched. `side` is +1 for a roll
/// to the left.
pub(crate) fn roll_pose(k: f32, side: f32) -> Pose {
    let e = k * k * (3.0 - 2.0 * k);
    let tuck = (std::f32::consts::PI * k).sin().powf(0.6);
    let mut p = anim::idle(characters::ARTHUR);
    p.bare = false;
    for l in &mut p.leg {
        l.fwd = 1.5 * tuck + 0.9 * (1.0 - k) * (k < 0.15) as i32 as f32;
        l.knee = 2.3 * tuck;
    }
    p.torso.x = 0.8 * tuck;
    p.head.x = 0.5 * tuck;
    p.arm[0].fwd = 1.2 * tuck + 0.1;
    p.arm[0].elbow = 1.4 * tuck;
    p.arm[1].fwd = 1.2 * tuck + 0.1;
    p.arm[1].elbow = 1.4 * tuck;
    p.pelvis.z = side * std::f32::consts::TAU * e;
    let mut p = anim::ground(p);
    p.hip.y += 5.0 * tuck;
    p
}

/// What the movement keys ask for, as (forwards, left) fractions of full speed: backwards is slower than forwards and
/// sideways is in between, and no mix of keys is faster than walking straight ahead.
pub(crate) fn move_vector(forward: i32, left: i32) -> Vec2 {
    let f = if forward > 0 { 1.0 } else { forward as f32 * BACK_FACTOR };
    let v = vec2(f, left as f32 * SIDE_FACTOR);
    v.clamp_length_max(1.0)
}

/// A puff of dust kicked up by jumping and landing.
pub(crate) struct Dust {
    pub(crate) pos: Vec2,
    pub(crate) vel: Vec2,
    pub(crate) age: f32,
}

/// One sample of the weapon's path, for the swoosh behind a fast swing.
pub(crate) struct TrailPoint {
    pub(crate) tip: Vec2,
    pub(crate) mid: Vec2,
    pub(crate) born: f64,
}

impl Player {
    /// A fresh hero at `pos` facing `facing` for a new room or scene, who keeps whatever is in their hands.
    pub(crate) fn moved_to(&self, pos: Vec2, facing: f32) -> Self {
        let mut p = Player::new(self.character);
        (p.pos, p.facing) = (pos, facing);
        (p.stick, p.flower, p.treasure, p.carrying) = (self.stick, self.flower, self.treasure, self.carrying);
        p
    }

    pub(crate) fn new(character: usize) -> Self {
        Player {
            character,
            unarmed: false,
            mounted: false,
            pos: vec2(RW / 2.0, RH / 2.0 + 80.0),
            z: 0.0,
            vz: 0.0,
            facing: std::f32::consts::FRAC_PI_2,
            crouching: false,
            airborne: false,
            leap: Vec2::ZERO,
            vel: Vec2::ZERO,
            turn_rate: 0.0,
            move_local: Vec2::ZERO,
            turn: 0.0,
            swing: None,
            hit_done: false,
            carrying: false,
            fluting: false,
            forced: None,
            flute_vis: false,
            notes: false,
            blink: false,
            stick: false,
            flower: false,
            treasure: false,
            crowned: false,
            wading: false,
            windup: None,
            roll: None,
            landing: 0.0,
            dust: Vec::new(),
            animator: Animator::new(character),
            pose: anim::idle(character),
            stepper: Stepper::new(anim::idle(character)),
            shown: anim::idle(character),
            trail: RefCell::new(Vec::new()),
        }
    }

    pub(crate) fn from_save(s: &SaveData) -> Self {
        // older saves may name one of the other figures: the only hero now is Arthur
        let mut p = Player::new(characters::ARTHUR);
        p.pos = vec2(s.x, s.y);
        p.facing = s.facing;
        p
    }

    pub(crate) fn to_save(&self, play_secs: f32, room: usize) -> SaveData {
        SaveData {
            character: if self.character == characters::ARTHUR_CLUB { ARTHUR } else { self.character },
            x: self.pos.x,
            y: self.pos.y,
            facing: self.facing,
            play_secs,
            room,
            map: false,
            progress: Default::default(),
        }
    }

    /// Kick up `n` puffs of dust around the feet.
    pub(crate) fn puff(&mut self, n: usize, speed: f32) {
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let jitter = 0.6 + 0.4 * ((i * 7 % 5) as f32 / 4.0);
            self.dust.push(Dust {
                pos: self.pos + vec2(a.cos() * 8.0, a.sin() * 3.0),
                vel: vec2(a.cos(), a.sin() * 0.35) * speed * jitter,
                age: 0.0,
            });
        }
    }

    /// Move into the room's rules: slide along whatever blocks the way and stop pushing into it.
    pub(crate) fn collide(&mut self, old: Vec2, room: &Room) {
        let wanted = self.pos;
        self.pos = room.resolve(old, wanted, self.z);
        if (self.pos.x - wanted.x).abs() > 0.01 {
            self.vel.x = 0.0;
        }
        if (self.pos.y - wanted.y).abs() > 0.01 {
            self.vel.y = 0.0;
        }
    }

    pub(crate) fn update(&mut self, dt: f32, ctl: &Controls, room: &Room) {
        self.step(dt, ctl, room);
        self.animate(dt);
    }

    /// Walk (ignoring obstacles) towards `to` for one frame, and report whether the hero has arrived.
    /// Used aboard ship and on the pier, where the way is already known to be clear.
    pub(crate) fn autowalk(&mut self, dt: f32, to: Vec2) -> bool {
        self.stand_still();
        let d = to - self.pos;
        let step = voyage::BOARD_SPEED * dt;
        let walking = d.length() > step;
        if walking {
            self.pos += d / d.length() * step;
            self.facing = d.y.atan2(d.x);
        } else {
            self.pos = to;
        }
        self.move_local = if walking { vec2(0.7, 0.0) } else { Vec2::ZERO };
        self.animate(dt);
        !walking
    }

    /// Drop whatever the hero was doing so a scripted movement starts from rest.
    pub(crate) fn stand_still(&mut self) {
        self.z = 0.0;
        self.vz = 0.0;
        self.vel = Vec2::ZERO;
        self.airborne = false;
        self.crouching = false;
        self.swing = None;
        self.windup = None;
        self.roll = None;
        self.landing = 0.0;
        self.turn = 0.0;
        self.turn_rate = 0.0;
        self.move_local = Vec2::ZERO;
    }

    pub(crate) fn animate(&mut self, dt: f32) {
        let w = CHARS[self.character].weapon;
        let input = AnimInput {
            moving: self.move_local,
            crouch: self.crouching,
            airborne: self.airborne,
            vz: (self.vz / JUMP_VELOCITY).clamp(-1.0, 1.0),
            windup: self.windup.map(|t| 1.0 - t / JUMP_WINDUP),
            landing: self.landing / LAND_RECOVER,
            swing: self.swing.map(|t| t / w.duration()),
            turn: self.turn,
        };
        self.pose = self.animator.update(self.character, dt, &input);
        // a new action starts on the very next drawn frame
        let start = self.swing.is_some_and(|t| t < dt * 1.5) || self.windup.is_some_and(|t| t > JUMP_WINDUP - dt * 1.5);
        self.shown = self.stepper.hold(dt, &self.pose, start);
    }

    /// Movement, turning, jumping and attacking.
    pub(crate) fn step(&mut self, dt: f32, ctl: &Controls, room: &Room) {
        let old = self.pos;
        self.turn_step(dt, ctl);

        // Dust puffs drift outwards and fade.
        for d in &mut self.dust {
            d.age += dt;
            d.pos += d.vel * dt;
            d.vel *= 1.0 - 4.0 * dt;
        }
        self.dust.retain(|d| d.age < 0.4);
        self.landing = (self.landing - dt).max(0.0);

        // Weapon swing in progress.
        let weapon = CHARS[self.character].weapon;
        if let Some(t) = self.swing {
            let t = t + dt;
            self.swing = if t >= weapon.duration() { None } else { Some(t) };
            if self.airborne {
                self.swing = None;
            }
        }

        if let Some((t, dir)) = self.roll {
            self.roll_step(t + dt, dir, dt);
            self.collide(old, room);
            return;
        }

        if self.airborne {
            self.air_step(dt);
        } else {
            self.crouching = ctl.down(Action::Crouch);

            // Squat, then spring: the jump leaves the ground after a short wind-up.
            if let Some(t) = self.windup {
                let t = t - dt;
                if t <= 0.0 {
                    self.windup = None;
                    self.airborne = true;
                    self.vz = JUMP_VELOCITY;
                    self.puff(8, 110.0);
                } else {
                    self.windup = Some(t);
                }
                self.vel *= (-12.0 * dt).exp();
                self.pos += self.vel * dt;
                self.move_local = Vec2::ZERO;
                self.collide(old, room);
                return;
            }

            self.start_moves(ctl);
            self.walk(dt, ctl);
        }
        self.collide(old, room);
    }

    /// Turn smoothly while a turn key is held (left is counter-clockwise on screen). The hero stands his ground while
    /// swinging.
    fn turn_step(&mut self, dt: f32, ctl: &Controls) {
        let swinging = self.swing.is_some() && !self.airborne;
        if !swinging {
            let turn = ctl.down(Action::TurnRight) as i32 - ctl.down(Action::TurnLeft) as i32;
            let want = turn as f32 * TURN_SPEED;
            self.turn_rate += (want - self.turn_rate) * (1.0 - (-TURN_EASE * dt).exp());
        } else {
            self.turn_rate *= (-TURN_EASE * 2.0 * dt).exp();
        }
        if self.turn_rate.abs() > 0.001 {
            let a = self.facing + self.turn_rate * dt;
            self.facing = a.sin().atan2(a.cos());
        }
        self.turn = -self.turn_rate / TURN_SPEED;
    }

    /// A roll: a tucked somersault sideways along the ground, quick at the start and slowing to a crouch.
    fn roll_step(&mut self, t: f32, dir: Vec2, dt: f32) {
        let k = (t / ROLL_SECS).min(1.0);
        self.vel = dir * ROLL_SPEED * (1.0 - k * 0.7);
        self.pos += self.vel * dt;
        self.move_local = Vec2::ZERO;
        self.swing = None;
        self.forced = Some(roll_pose(k, dir.dot(vec2(dir_vec(self.facing).y, -dir_vec(self.facing).x)).signum()));
        if t > dt * 1.5 && t - dt < dt * 1.5 {
            self.puff(6, 90.0);
        }
        if t >= ROLL_SECS {
            self.roll = None;
            self.vel *= 0.3;
            self.puff(5, 80.0);
        } else {
            self.roll = Some((t, dir));
        }
    }

    /// Committed to the leap: move along the take-off direction, and land.
    fn air_step(&mut self, dt: f32) {
        self.pos += self.leap * LEAP_SPEED * dt;
        self.z += self.vz * dt;
        self.vz -= GRAVITY * dt;
        if self.z <= 0.0 {
            self.z = 0.0;
            self.vz = 0.0;
            self.airborne = false;
            self.landing = LAND_RECOVER;
            self.puff(10, 150.0);
        }
        self.move_local = Vec2::ZERO;
        if !self.airborne {
            // keep some of the leap's momentum and slide to a stop
            self.vel = self.leap * LEAP_SPEED * 0.35;
        }
    }

    /// A swing, a leap or a roll, started by its key.
    fn start_moves(&mut self, ctl: &Controls) {
        if ctl.pressed(Action::Attack)
            && !self.unarmed
            && !self.mounted
            && !self.crouching
            && !self.carrying
            && !self.fluting
            && self.swing.is_none()
        {
            self.swing = Some(0.0);
            self.hit_done = false;
        }

        if ctl.pressed(Action::Jump)
            && !self.mounted
            && !self.crouching
            && !self.fluting
            && self.swing.is_none()
            && self.landing <= 0.0
        {
            // W: leap forwards. A or D: roll to that side. Neither: jump straight up.
            let fwd = dir_vec(self.facing);
            let left = vec2(fwd.y, -fwd.x);
            let side = ctl.down(Action::StrafeLeft) as i32 - ctl.down(Action::StrafeRight) as i32;
            if side != 0 {
                self.roll = Some((0.0, left * side as f32));
                self.vel = Vec2::ZERO;
            } else {
                self.windup = Some(JUMP_WINDUP);
                self.leap = if ctl.down(Action::Forward) { fwd } else { Vec2::ZERO };
            }
        }
    }

    /// Walking: WASD relative to the way the hero faces, eased towards the speed the keys ask for.
    fn walk(&mut self, dt: f32, ctl: &Controls) {
        // WASD is relative to the way the hero is facing.
        let fwd = dir_vec(self.facing);
        let left = vec2(fwd.y, -fwd.x);
        let f = ctl.down(Action::Forward) as i32 - ctl.down(Action::Backward) as i32;
        let l = ctl.down(Action::StrafeLeft) as i32 - ctl.down(Action::StrafeRight) as i32;
        let mut mv = move_vector(f, l);
        if self.swing.is_some() || self.fluting || self.landing > LAND_RECOVER * 0.5 {
            mv = Vec2::ZERO; // no walking mid-swing or while absorbing a hard landing
        }
        let wade = if self.wading { app::sea::WADE_SLOW } else { 1.0 };
        let top = wade
            * if self.mounted {
                WALK_SPEED * app::trials::RIDE_SPEED
            } else if self.crouching {
                CROUCH_SPEED
            } else {
                WALK_SPEED
            };
        let want = (fwd * mv.x + left * mv.y) * top;
        // ease the velocity towards what the keys ask for instead of jumping to it
        let rate = if want == Vec2::ZERO { DECEL } else { ACCEL };
        let delta = want - self.vel;
        self.vel += delta.clamp_length_max(rate * dt);
        if self.vel.length() < 4.0 && want == Vec2::ZERO {
            self.vel = Vec2::ZERO;
        }
        self.pos += self.vel * dt;
        let k = self.vel / top;
        self.move_local = vec2(k.dot(fwd), k.dot(left));
    }

    /// The figure to draw: Arthur wears the crown only once crowned.
    pub(crate) fn look(&self) -> usize {
        match (self.crowned, self.character) {
            (true, characters::ARTHUR) => characters::ARTHUR_CROWNED,
            (true, characters::ARTHUR_CLUB) => characters::ARTHUR_CLUB_CROWNED,
            (_, c) => c,
        }
    }

    pub(crate) fn draw(&self, heroes: &Heroes) {
        if SHOW_FACING_MARKER {
            let m = (self.pos + dir_vec(self.facing) * 88.0).round();
            rect(m.x - 4.0, m.y - 1.0, 9.0, 2.0, GOLD);
            rect(m.x - 1.0, m.y - 4.0, 2.0, 9.0, GOLD);
        }
        if !self.mounted {
            draw_shadow(self.pos.x, self.pos.y, self.z);
        }
        for d in &self.dust {
            let k = 1.0 - d.age / 0.4;
            let size = (4.0 + 8.0 * (1.0 - k)).round();
            let p = d.pos.round();
            rect(p.x - size / 2.0, p.y - size / 2.0, size, size, Color::from_rgba(224, 214, 186, (150.0 * k) as u8));
        }
        let mut held = self.shown;
        let holding = (self.stick || self.flower || self.treasure) && self.forced.is_none();
        if holding {
            held.bare = true;
            held.arm[1].fwd = 0.95;
            held.arm[1].out = 0.25;
            held.arm[1].elbow = 1.2;
        }
        let mut shown = *self.forced.as_ref().unwrap_or(&self.shown);
        shown.bare |= self.unarmed;
        let pose = if holding { &held } else { &shown };
        if self.blink {
            return;
        }
        let a = heroes.draw_world(
            self.look(),
            pose,
            self.facing,
            self.pos,
            self.z + if self.mounted { app::trials::RIDE_LIFT } else { 0.0 },
        );
        if holding {
            let (_, r) = heroes.hands(pose, self.facing);
            let hand = self.pos + r + vec2(0.0, -self.z);
            if self.treasure {
                flower::draw_treasure(hand + vec2(0.0, -6.0));
            } else if self.flower {
                flower::draw_held(hand, dir_vec(self.facing).x, get_time() as f32);
            } else {
                sticks::draw_held(hand, dir_vec(self.facing).x);
            }
        }
        if self.flute_vis {
            let (l, r) = heroes.hands(pose, self.facing);
            druid::draw_flute(self.pos + l, self.pos + r);
        }
        if self.notes {
            druid::draw_notes(self.pos + vec2(0.0, -78.0), get_time() as f32);
        }
        self.draw_trail(self.pos + vec2(0.0, -self.z) + a.tip, self.pos + vec2(0.0, -self.z) + a.mid);
    }

    /// A fading swoosh along the weapon's path; only fast movement shows it.
    pub(crate) fn draw_trail(&self, tip: Vec2, mid: Vec2) {
        let now = get_time();
        let mut trail = self.trail.borrow_mut();
        if self.swing.is_some() {
            trail.push(TrailPoint { tip, mid, born: now });
        }
        trail.retain(|p| now - p.born < 0.16);
        for pair in trail.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let speed = (b.tip - a.tip).length();
            let fade = (1.0 - (now - b.born) as f32 / 0.16).clamp(0.0, 1.0);
            let alpha = (speed / 18.0).clamp(0.0, 1.0) * fade * 105.0;
            if alpha < 4.0 || speed > 110.0 {
                continue;
            }
            let c = Color::from_rgba(226, 236, 255, alpha as u8);
            draw_triangle(a.mid.round(), a.tip.round(), b.tip.round(), c);
            draw_triangle(a.mid.round(), b.tip.round(), b.mid.round(), c);
        }
    }
}

pub(crate) fn draw_shadow(fx: f32, fy: f32, z: f32) {
    let k = (1.0 - z / 160.0).clamp(0.4, 1.0);
    let half = 30.0 * k;
    let c = Color::from_rgba(0, 0, 0, 85);
    let (fx, fy) = (fx.round(), fy.round());
    for dy in -6..=6 {
        let t = dy as f32 / 7.2;
        let hw = (half * (1.0 - t * t).sqrt()).round();
        rect(fx - hw, fy + dy as f32, hw * 2.0, 1.0, c);
    }
}
