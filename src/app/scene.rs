// Drawing a room: the ground, the props, the people and animals sorted by depth with the hero, and the sky.

use crate::*;

/// Everything drawn in order of its feet with the props.
enum Who<'a> {
    Hero,
    Critter(&'a creatures::Critter),
    Druid(&'a druid::Druid),
    Folk(&'a folk::Folk),
    Missile(&'a Missile),
    Stick(Vec2),
    Flower(Vec2, bool),
    Treasure(Vec2, bool),
    Dragon,
    Fire(Vec2),
}

impl App {
    /// The world and the hero in render pixels, then back to menu units.
    pub(crate) fn scene(&self, a: &Assets) {
        use_native();
        if let Some(h) = &self.inside {
            self.draw_inside(a, h);
            return;
        }
        let room = &a.rooms[self.room];
        a.world.draw_ground(self.room, self.t);
        if matches!(self.room, rooms::BARRACKS_HALL | rooms::THRONE_HALL) {
            // the keep's inner halls are dim
            rect(0.0, 0.0, VW, VH, Color::new(0.04, 0.03, 0.08, 0.42));
        }
        if self.room == rooms::DRAGON_LAIR {
            // the lair is scorched: a warm ash-dark wash over the ground
            rect(0.0, 0.0, VW, VH, Color::new(0.16, 0.07, 0.04, 0.5));
        }
        a.heroes.begin_frame();
        ambient::draw_sky(room, self.t);
        for (i, d) in room.docks.iter().enumerate() {
            let (mut x, mut y) = d.berth;
            if let Some(v) = self.voyage.as_ref().filter(|v| v.dock == i) {
                x += d.out.0 * v.offset();
                y += d.out.1 * v.offset();
            }
            a.world.draw_sprite(d.boat, 0, x, y + voyage::bob(self.t + i as f32 * 1.7));
        }
        for (p, age) in &self.dust {
            let k = age / 0.5;
            draw_circle(p.x, p.y - k * 6.0, 3.0 + k * 6.0, Color::new(0.86, 0.82, 0.72, 0.38 * (1.0 - k)));
        }
        // fish under the water are part of the ground: bridges, boats and the rest pass over them
        if self.here.room == Some(self.room) {
            for c in self.here.critters.iter().filter(|c| c.under_water()) {
                a.critters.draw(c);
            }
        }
        // everything that stands on the ground is drawn in order of its feet: props, animals and the hero together, so
        // an animal behind a tree is hidden by the crown and one in front of it is not
        let hero_y = self.player.pos.y / 2.0;
        let hero = vec2(self.player.pos.x / 2.0, hero_y);
        let order = self.depth_order(hero_y);

        let split = room.split_at(hero_y);
        let mut drawn = 0;
        for (y, who) in order {
            let upto = room.split_at(y);
            if upto > drawn {
                // props the hero stands in front of are never faded; the rest are drawn after him
                let see = if drawn >= split { Some(hero) } else { None };
                a.world.draw_props(room, drawn..upto, self.t, see);
                drawn = upto;
            }
            match who {
                Who::Critter(c) => a.critters.draw(c),
                Who::Folk(f) => self.draw_folk(a, f),
                Who::Druid(d) => {
                    if !d.dead() {
                        draw_shadow(d.pos.x * 2.0, d.pos.y * 2.0, 0.0);
                    }
                    d.draw(&a.heroes);
                }
                Who::Missile(m) => m.draw(self.t),
                Who::Stick(p) => sticks::draw_ground(p),
                Who::Dragon => a.dragon.draw(self.dragon_mood()),
                Who::Treasure(p, home) => flower::draw_treasure_ground(p, self.t, home),
                Who::Flower(p, planted) => {
                    if planted {
                        flower::draw_planted(p, self.t);
                    } else {
                        flower::draw_patch(p, self.t);
                    }
                }
                Who::Fire(p) => ambient::campfire(p.x, p.y, self.t, p.x as i32),
                Who::Hero => self.draw_hero(a, hero),
            }
        }
        if self.room == rooms::GIANTS_RING && self.pr.get(Count::Arms) < 2 {
            sticks::draw_stone_sword(self.t);
        }
        self.draw_fire();
        a.world.draw_props(room, drawn..room.props.len(), self.t, Some(hero));
        ambient::draw(room, self.t);
        use_ui();
    }

    /// Inside a building: its picture, its flames and the hero.
    fn draw_inside(&self, a: &Assets, h: &Indoors) {
        clear_background(BLACK);
        draw_texture_ex(
            &h.tex,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(AW_PX, AH_PX)), ..Default::default() },
        );
        interior::draw_flames(&h.ins.flames, self.t);
        self.player.draw(&a.heroes);
        use_ui();
    }

    /// The people, animals and things of the room with the hero, sorted by the y of their feet.
    fn depth_order(&self, hero_y: f32) -> Vec<(f32, Who<'_>)> {
        let here = self.here.room == Some(self.room);
        let mut order: Vec<(f32, Who)> = vec![(hero_y, Who::Hero)];
        if here {
            order.extend(self.here.critters.iter().filter(|c| !c.under_water()).map(|c| (c.pos.y, Who::Critter(c))));
            if let (Some(h), Some((r, _, _, false))) = (&self.horse_crit, self.pr.horse) {
                if r == self.room {
                    order.push((h.pos.y, Who::Critter(h)));
                }
            }
            order.extend(self.here.folk.iter().map(|f| (f.pos.y, Who::Folk(f))));
            order.extend(self.here.sticks.iter().map(|&p| (p.y, Who::Stick(p))));
            order.extend(self.here.fires.iter().map(|&p| (p.y, Who::Fire(p))));
            if self.room == rooms::DRAGON_LAIR {
                order.push((app::dragon::AT.y, Who::Dragon));
            }
            for (l, spot) in self.tasks.loot.iter().enumerate() {
                if let Some((r, p)) = spot {
                    if *r == self.room {
                        order.push((p.y, Who::Treasure(*p, self.pr.bit(Count::Delivered, l))));
                    }
                }
            }
            if self.room == rooms::WHITE_HERON && !self.player.flower {
                order.push((flower::PATCH.y, Who::Flower(flower::PATCH, false)));
            }
            if self.room == rooms::GIANTS_RING && self.pr.has(Flag::Planted) {
                order.push((flower::PLANT.y, Who::Flower(flower::PLANT, true)));
            }
        }
        if let Some(d) = self.druid.as_ref().filter(|_| self.druid_room == self.room) {
            order.push((d.pos.y, Who::Druid(d)));
        }
        order.extend(self.here.missiles.iter().map(|m| (m.depth(), Who::Missile(m))));
        order.sort_by(|p, q| p.0.total_cmp(&q.0));
        order
    }

    /// One of the folk, and a flute or knife they are handing over.
    fn draw_folk(&self, a: &Assets, f: &folk::Folk) {
        draw_shadow(f.pos.x * 2.0, f.pos.y * 2.0, 0.0);
        a.heroes.draw_npc(f.ch, &f.pose(), f.face, f.pos * 2.0, f.tilt(), f.tint());
        if let Some(lt) = f.lesson {
            // the flute travels from his hand to the hero's, then he plays it
            let at = f.pos * 2.0;
            let (l, r) = a.heroes.hands(&f.pose(), f.face);
            match druid::part_at(lt) {
                druid::Part::Giving => {
                    let k = druid::ease((lt - druid::SIT) / (druid::GIVE - druid::SIT));
                    let (p, q) = (at + r, self.player.pos + vec2(0.0, -34.0));
                    let p = p + (q - p) * k + vec2(0.0, -16.0 * (std::f32::consts::PI * k).sin());
                    druid::draw_flute(p - vec2(12.0, 0.0), p + vec2(12.0, 0.0));
                }
                druid::Part::Demo => {
                    druid::draw_flute(at + l, at + r);
                    if druid::teacher_plays(lt) {
                        druid::draw_notes(at + vec2(0.0, -70.0), self.t);
                    }
                }
                _ => {}
            }
        }
        if let (Some(t), Some(hp)) = (f.gift, &self.player.forced) {
            // the knife travels from his hand to the hero's
            let (_, from) = a.heroes.hands(&f.pose(), f.face);
            let (_, to) = a.heroes.hands(hp, self.player.facing);
            let (from, to) = (f.pos * 2.0 + from, self.player.pos + to);
            let k = ((t - 1.1) / 0.9).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            butcher::draw_knife(from.lerp(to, k) + vec2(0.0, 2.0), to.x - from.x);
        }
    }

    /// The hero, his horse, the water round his shins, and what he carries or works on.
    fn draw_hero(&self, a: &Assets, hero: Vec2) {
        if let (Some(h), true) = (&self.horse_crit, self.player.mounted) {
            a.critters.draw(h);
        }
        self.player.draw(&a.heroes);
        if self.player.wading {
            // the sea up to the shins: a translucent band over the legs, with a line of foam and rings
            let (x, y) = (self.player.pos.x, self.player.pos.y);
            rect(x - 22.0, y - 16.0, 44.0, 18.0, Color::new(0.2, 0.66, 0.72, 0.55));
            rect(x - 24.0, y - 18.0, 48.0, 3.0, Color::new(0.92, 0.99, 0.99, 0.75));
            let k = (self.t * 2.0).fract();
            rect(x - 14.0 - 18.0 * k, y + 2.0, 28.0 + 36.0 * k, 2.0, Color::new(0.9, 1.0, 1.0, 0.5 * (1.0 - k)));
        }
        if let Some(f) = self.here.folk.iter().find(|f| f.ch == characters::MERLIN) {
            let (l, r) = a.heroes.hands(&f.pose(), f.face);
            if let Some(at) = self.crown_at(f.pos * 2.0 + (l + r) / 2.0) {
                app::trials::draw_crown(at);
            }
        }
        if let Some((j, t)) = self.lighting {
            if let Some(p) = self.here.sticks.get(j) {
                ambient::wisp(p.x, p.y, self.t, (t / sticks::LIGHT_SECS).min(1.0));
            }
        }
        if let Some((_, t)) = self.butcher {
            if let Some(pose) = &self.player.forced {
                let (_, r) = a.heroes.hands(pose, self.player.facing);
                let side = dir_vec(self.player.facing).x;
                butcher::draw_knife(self.player.pos + r + vec2(0.0, 2.0), side);
            }
            let (w, x, y) = (44.0, self.player.pos.x - 22.0, self.player.pos.y - 118.0);
            rect(x - 2.0, y - 2.0, w + 4.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.6));
            rect(x, y, w * (t / butcher::WORK_SECS).min(1.0), 4.0, GOLD);
        }
        if let Some(l) = &self.lift_anim {
            let toward = if dir_vec(self.player.facing).x < 0.0 { -1.0 } else { 1.0 };
            let k = (l.t / LIFT_SECS).clamp(0.0, 1.0);
            let k = if l.up { k } else { 1.0 - k };
            a.critters.draw_lifting(&l.c, l.from, hero, toward, k, 19.0 + self.player.z / 2.0);
        }
        if let Some(c) = &self.carried {
            // slung over the shoulders, head towards the way the hero faces
            let toward = if dir_vec(self.player.facing).x < 0.0 { -1.0 } else { 1.0 };
            let lift = 19.0 + self.player.z / 2.0;
            a.critters.draw_carried(
                c,
                hero,
                toward,
                lift,
                if self.player.vel.length() > 20.0 { self.t * 9.0 } else { 0.0 },
            );
        }
    }

    pub(crate) fn backdrop(&self, a: &Assets, dim: u8) {
        use_native();
        a.world.draw_ground(rooms::FOREST, self.t);
        let forest = &a.rooms[rooms::FOREST];
        a.world.draw_props(forest, 0..forest.props.len(), self.t, None);
        use_ui();
        if dim > 0 {
            rect(0.0, 0.0, VW, VH, Color::from_rgba(0, 0, 20, dim));
        }
    }
}
