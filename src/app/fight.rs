use crate::combat::foe::swing;
use crate::*;

// The hero's side of every fight: the swing that lands on foes, the blows the hero takes, and missiles in flight.
impl App {
    /// Can a blow land on the hero? Not while unhurtable after a blow, fallen, rolling or high in a jump.
    pub(crate) fn hero_open(&self) -> bool {
        self.invuln <= 0.0 && self.hp > 0 && self.player.roll.is_none() && self.player.z < 14.0
    }

    /// A blow lands on the hero unless they dodge it: a heart, a shove along `away` and a moment unhurtable.
    pub(crate) fn hurt_hero(&mut self, away: Vec2, push: f32) {
        if !self.hero_open() {
            return;
        }
        self.hp -= 1;
        self.invuln = 0.9;
        self.player.vel = away.normalize_or_zero() * push;
        self.player.swing = None;
        self.regen = 0.0;
    }

    /// The hero's swing lands halfway through on every foe in its fan.
    pub(crate) fn swing_step(&mut self, room: &Room, hero: Vec2) {
        let p = &mut self.player;
        let Some(t) = p.swing else { return };
        let w = CHARS[p.character].weapon;
        if p.hit_done || t / w.duration() < 0.33 {
            return;
        }
        p.hit_done = true;
        let fwd = dir_vec(p.facing);
        // a wide fan out to the weapon's tip and a little beyond
        let reach = 26.0 + w.length() * 0.4;
        let dmg = 1 + self.pr.has(Flag::Fight) as i32 + (self.pr.get(Count::Arms) == 2) as i32;
        swing(self.here.critters.iter_mut(), room, hero, fwd, reach, dmg);
        swing(self.here.folk.iter_mut(), room, hero, fwd, reach, dmg);
        if self.druid_room == self.room {
            swing(self.druid.iter_mut(), room, hero, fwd, reach, dmg);
        }
    }

    /// Blows that land on the hero this frame from animals and from the folk's weapons.
    pub(crate) fn blows_step(&mut self, hero: Vec2) {
        let mut from = Vec::new();
        for c in self.here.critters.iter_mut().filter(|c| c.swipe) {
            c.swipe = false;
            from.push(c.pos);
        }
        for f in self.here.folk.iter_mut() {
            if f.take_blow() {
                from.push(f.pos);
            }
        }
        for at in from {
            self.hurt_hero(hero - at, 380.0);
        }
    }

    /// Arrows and fireballs: new ones are loosed, all fly on, and one that reaches the hero strikes them.
    pub(crate) fn missile_step(&mut self, room: &Room, hero: Vec2, dt: f32) {
        let loosed: Vec<Missile> = self.here.folk.iter_mut().filter_map(|f| f.take_shot()).collect();
        self.here.missiles.extend(loosed);
        if let (Some(d), true) = (self.druid.as_mut(), self.druid_room == self.room) {
            self.here.missiles.extend(d.take_shots());
        }
        let mut struck = None;
        let open = self.hero_open();
        self.here.missiles.retain_mut(|m| {
            if !m.fly(room, dt) {
                return false;
            }
            if open && struck.is_none() && m.hits(hero) {
                struck = Some(m.vel);
                return false;
            }
            true
        });
        if let Some(way) = struck {
            self.hurt_hero(way, 340.0);
        }
    }
}
