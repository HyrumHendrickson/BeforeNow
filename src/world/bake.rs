use super::*;

/// The world's pictures being painted in the background.
pub struct Baker {
    rx: mpsc::Receiver<Baked>,
    total: usize,
    got: usize,
    /// The sprites of room 0, which the title screen needs.
    first_keys: Vec<(Kind, u32)>,
    /// Jobs to do before the rest, shared with the painting threads.
    prio: Arc<Mutex<Vec<usize>>>,
    key_job: HashMap<(Kind, u32), usize>,
    n_first: usize,
    rooms_len: usize,
    wanted: std::collections::HashSet<usize>,
}

impl Baker {
    /// How much has been uploaded, from 0 to 1.
    pub fn progress(&self) -> f32 {
        self.got as f32 / self.total.max(1) as f32
    }

    pub fn done(&self) -> bool {
        self.got >= self.total
    }

    /// Room 0 and everything in it is ready, enough for the title screen.
    pub fn title_ready(&self, gfx: &WorldGfx) -> bool {
        gfx.ground[0].iter().all(|f| f.is_some()) && self.first_keys.iter().all(|k| gfx.sprites.contains_key(k))
    }

    /// Ask for a room and its sprites to be painted next, so the game can start in it without waiting for the world.
    pub fn want(&mut self, idx: usize, room: &Room) {
        if !self.wanted.insert(idx) {
            return;
        }
        let Ok(mut prio) = self.prio.lock() else { return };
        for p in &room.props {
            if let Some(&s) = self.key_job.get(&(p.kind, p.v)) {
                prio.push(if s < self.n_first { s + 1 } else { s + self.rooms_len });
            }
        }
        for d in &room.docks {
            if let Some(&s) = self.key_job.get(&(d.boat, 0)) {
                prio.push(if s < self.n_first { s + 1 } else { s + self.rooms_len });
            }
        }
        prio.push(if idx == 0 { 0 } else { self.n_first + idx });
    }

    /// Turn finished pictures into textures for up to `budget`.
    pub fn pump(&mut self, gfx: &mut WorldGfx, budget: Duration) {
        let start = Instant::now();
        while self.got < self.total && start.elapsed() < budget {
            let Ok(msg) = self.rx.recv_timeout(Duration::from_millis(2)) else { break };
            self.got += 1;
            match msg {
                Baked::Ground { room, frame, w, h, rgba } => {
                    gfx.ground[room][frame] = Some(upload(w, h, &rgba, FilterMode::Nearest));
                }
                Baked::Thumb { room, w, h, rgba } => gfx.thumbs[room] = Some(upload(w, h, &rgba, FilterMode::Linear)),
                Baked::Sprite { key, w, h, rgba, ox, oy } => {
                    gfx.sprites.insert(key, (upload(w, h, &rgba, FilterMode::Nearest), ox, oy));
                }
            }
        }
    }
}

/// The world's pictures. While `Baker` is still working some are missing; anything missing is simply not drawn.
pub struct WorldGfx {
    ground: Vec<Vec<Option<Texture2D>>>,
    /// Small smooth copies of every room, for the world map.
    thumbs: Vec<Option<Texture2D>>,
    sprites: HashMap<(Kind, u32), (Texture2D, i32, i32)>,
}

impl WorldGfx {
    /// Start painting every room and sprite on background threads. Call `Baker::pump` each frame until it
    /// returns the finished `WorldGfx`; textures can only be made on the main thread, so that is where the
    /// finished pictures are uploaded.
    pub fn start_bake(rooms: Arc<Vec<Room>>) -> (WorldGfx, Baker) {
        let keys_of = |r: &Room| -> Vec<(Kind, u32)> {
            r.docks.iter().map(|d| (d.boat, 0)).chain(r.props.iter().map(|p| (p.kind, p.v))).collect()
        };
        // the title screen shows room 0, so it and its sprites are painted first
        let first_keys: Vec<(Kind, u32)> = {
            let mut seen = std::collections::HashSet::new();
            keys_of(&rooms[0]).into_iter().filter(|k| seen.insert(*k)).collect()
        };
        let mut keys = first_keys.clone();
        let mut seen: std::collections::HashSet<_> = keys.iter().copied().collect();
        for r in rooms.iter() {
            for k in keys_of(r) {
                if seen.insert(k) {
                    keys.push(k);
                }
            }
        }
        let frames_of = frames_for;
        let total = rooms.iter().map(|r| frames_of(r) + 1).sum::<usize>() + keys.len();
        let (tx, rx) = mpsc::channel();
        let next = Arc::new(AtomicUsize::new(0));
        let key_job: HashMap<(Kind, u32), usize> = keys.iter().enumerate().map(|(i, k)| (*k, i)).collect();
        let keys = Arc::new(keys);
        // job order: room 0, its sprites, the other rooms, the other sprites
        let n_first = first_keys.len();
        let n_jobs = rooms.len() + keys.len();
        let job = move |i: usize, rooms_len: usize| -> (bool, usize) {
            // (is a room, index into rooms or keys)
            if i == 0 {
                (true, 0)
            } else if i <= n_first {
                (false, i - 1)
            } else if i < n_first + rooms_len {
                (true, i - n_first)
            } else {
                (false, i - rooms_len)
            }
        };
        // jobs the game asks for ahead of the normal order (the room the hero is in), and which jobs are taken
        let prio: Arc<Mutex<Vec<usize>>> = Arc::new(Mutex::new(Vec::new()));
        let claimed: Arc<Vec<AtomicBool>> = Arc::new((0..n_jobs).map(|_| AtomicBool::new(false)).collect());
        let workers = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).max(1);
        for _ in 0..workers {
            let (tx, next, rooms, keys) = (tx.clone(), next.clone(), rooms.clone(), keys.clone());
            let (prio, claimed) = (prio.clone(), claimed.clone());
            std::thread::spawn(move || {
                loop {
                    let asked = prio.lock().ok().and_then(|mut p| p.pop());
                    let i = match asked {
                        Some(i) => i,
                        None => next.fetch_add(1, Ordering::Relaxed),
                    };
                    if i >= n_jobs {
                        break;
                    }
                    if claimed[i].swap(true, Ordering::Relaxed) {
                        continue;
                    }
                    let (is_room, idx) = job(i, rooms.len());
                    if is_room {
                        let r = &rooms[idx];
                        let mut base = Some(paint_base(r));
                        for f in 0..frames_of(r) {
                            let b = if f + 1 == frames_of(r) {
                                base.take().expect("base is kept until the last frame")
                            } else {
                                base.clone().expect("base is kept until the last frame")
                            };
                            let cv = paint_rest(r, b, f as u32);
                            if f == 0 {
                                let (w, h, rgba) = thumb_bytes(&cv);
                                if tx.send(Baked::Thumb { room: idx, w, h, rgba }).is_err() {
                                    return;
                                }
                            }
                            let rgba = cv.graded().rgba_bytes();
                            let msg = Baked::Ground { room: idx, frame: f, w: cv.w as u16, h: cv.h as u16, rgba };
                            if tx.send(msg).is_err() {
                                return;
                            }
                        }
                    } else {
                        let key = keys[idx];
                        let sp = props::sprite(key.0, key.1);
                        let rgba = sp.cv.graded().rgba_bytes();
                        let msg =
                            Baked::Sprite { key, w: sp.cv.w as u16, h: sp.cv.h as u16, rgba, ox: sp.ox, oy: sp.oy };
                        if tx.send(msg).is_err() {
                            return;
                        }
                    }
                }
            });
        }
        let gfx = WorldGfx {
            ground: rooms.iter().map(|r| (0..frames_of(r)).map(|_| None).collect()).collect(),
            thumbs: vec![None; rooms.len()],
            sprites: HashMap::new(),
        };
        (
            gfx,
            Baker {
                rx,
                total,
                got: 0,
                first_keys,
                prio,
                key_job,
                n_first,
                rooms_len: rooms.len(),
                wanted: Default::default(),
            },
        )
    }

    /// Whether a room's ground and every sprite on it have been painted.
    pub fn room_ready(&self, idx: usize, room: &Room) -> bool {
        self.ground[idx].iter().all(|f| f.is_some())
            && room.props.iter().all(|p| self.sprites.contains_key(&(p.kind, p.v)))
            && room.docks.iter().all(|d| self.sprites.contains_key(&(d.boat, 0)))
    }

    pub fn draw_ground(&self, room: usize, t: f32) {
        let frames = &self.ground[room];
        let n = frames.len();
        let params =
            || DrawTextureParams { dest_size: Some(vec2(AW as f32 * 2.0, AH as f32 * 2.0)), ..Default::default() };
        // the longer animations flow: this frame, with the next one faded in over it
        let speed = if n > 4 { 3.0 } else { 3.2 };
        let f = t * speed;
        let i = (f as usize) % n;
        let Some(tex) = &frames[i] else { return };
        draw_texture_ex(tex, 0.0, 0.0, WHITE, params());
        if n > 4 {
            if let Some(next) = &frames[(i + 1) % n] {
                draw_texture_ex(next, 0.0, 0.0, Color::new(1.0, 1.0, 1.0, f.fract()), params());
            }
        }
    }

    /// A room's picture at menu size (x, y, w, h in menu units), for the world map.
    pub fn draw_thumb(&self, room: usize, x: f32, y: f32, w: f32, h: f32) {
        let Some(thumb) = &self.thumbs[room] else { return };
        draw_texture_ex(thumb, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }

    /// Draw one sprite with its anchor at (x, y) art pixels.
    pub fn draw_sprite(&self, kind: Kind, v: u32, x: f32, y: f32) {
        let Some((tex, ox, oy)) = self.sprites.get(&(kind, v)) else { return };
        let (px, py) = ((x.round() - *ox as f32) * 2.0, (y.round() - *oy as f32) * 2.0);
        draw_texture_ex(
            tex,
            px,
            py,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(tex.width() * 2.0, tex.height() * 2.0)), ..Default::default() },
        );
    }

    /// Draw props `range` of a room (they are sorted by depth, so the caller splits around the hero).
    pub fn draw_props(&self, room: &Room, range: std::ops::Range<usize>, t: f32, hero: Option<Vec2>) {
        for p in &room.props[range] {
            let Some((tex, ox, oy)) = self.sprites.get(&(p.kind, p.v)) else { continue };
            let (x, y) = (((p.x.round() as i32 - ox) * 2) as f32, ((p.y.round() as i32 - oy) * 2) as f32);
            if x > 1920.0 || y > 1080.0 || x + tex.width() * 2.0 < 0.0 || y + tex.height() * 2.0 < 0.0 {
                continue;
            }
            // a soft contact shadow, thrown a little to the right and down from the upper-left light
            if let Some(rx) = shadow_radius(p.kind, tex.width()).filter(|_| !hollows::redone(room.theme)) {
                let (bx, by) = (p.x * 2.0 + rx * 0.5, p.y * 2.0 - 2.0);
                for (k, a) in [(1.0, 0.07), (0.82, 0.07), (0.6, 0.08)] {
                    draw_ellipse(bx, by, rx * k, (rx * 0.26).min(24.0) * k, 0.0, Color::new(0.02, 0.05, 0.1, a));
                }
            }
            let (w, h) = (tex.width() * 2.0, tex.height() * 2.0);
            let sway = sway_of(p.kind);
            let (mut dy, mut dh) = (y, h);
            if matches!(p.kind, Kind::Elephant | Kind::Yak | Kind::Bison | Kind::SnowMonkey) {
                // slow breathing: the body swells a little, the feet stay put
                let k = 0.014 * (t * 1.3 + p.x * 0.1).sin();
                dh = h * (1.0 + k);
                dy = y + h - dh;
            }
            // a crown that hides the hero turns see-through so that he can be seen
            let tint = match hero {
                Some(h) if props::has_canopy(p.kind) => {
                    // (the sprite's corners and top edge are empty, so the crown is a little smaller than its picture)
                    let (l, tp) = (p.x - *ox as f32, p.y - *oy as f32);
                    let crown = (l + tex.width() * 0.12, tp + 12.0, l + tex.width() * 0.88, p.y - 12.0);
                    Color::new(1.0, 1.0, 1.0, canopy_alpha(h, crown))
                }
                _ => WHITE,
            };
            draw_texture_ex(
                tex,
                x,
                dy,
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(w, dh)),
                    rotation: sway * (t * 1.15 + p.x * 0.07 + p.y * 0.031).sin(),
                    pivot: Some(vec2(p.x.round() * 2.0, p.y.round() * 2.0)),
                    ..Default::default()
                },
            );
        }
    }
}
