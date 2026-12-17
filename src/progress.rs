//! The hero's progress in one place: lessons learned and tasks taken up or done (`Flag`), numbers (`Count`), the
//! horse, the names heard, and the rooms and ways seen. Each flag and count is one named key in the save file, so new
//! progress is one more line in `flags!` or `counts!`; save files from before keep loading.

use crate::bits::Bits;

macro_rules! flags {
    ($($(#[$m:meta])* $v:ident = $k:literal),* $(,)?) => {
        /// Something learned, taken up or done.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Flag { $($(#[$m])* $v),* }
        impl Flag {
            pub const ALL: &[Flag] = &[$(Flag::$v),*];
            pub fn key(self) -> &'static str {
                match self { $(Flag::$v => $k),* }
            }
        }
    };
}

macro_rules! counts {
    ($($(#[$m:meta])* $v:ident = ($k:literal, $max:expr, $missing:expr)),* $(,)?) => {
        /// A number the game keeps; each has its largest value and the value a save without the key gets.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Count { $($(#[$m])* $v),* }
        impl Count {
            pub const ALL: &[Count] = &[$(Count::$v),*];
            pub fn key(self) -> &'static str {
                match self { $(Count::$v => $k),* }
            }
            pub fn max(self) -> u16 {
                match self { $(Count::$v => $max),* }
            }
            fn missing(self) -> u16 {
                match self { $(Count::$v => $missing),* }
            }
        }
    };
}

impl Flag {
    /// What the hero must have learned before Merlin will crown him.
    pub const LESSONS: &[Flag] = &[
        Flag::Promise,
        Flag::Knife,
        Flag::Flute,
        Flag::Fire,
        Flag::Sail,
        Flag::Ride,
        Flag::Wise,
        Flag::Law,
        Flag::Fight,
        Flag::Destiny,
        Flag::Religion,
        Flag::Dance,
    ];
}

flags! {
    // lessons
    Promise = "promise",
    Knife = "knife",
    Flute = "flute",
    Fire = "fire",
    Sail = "sail",
    Ride = "ride",
    Wise = "wise",
    Law = "law",
    Fight = "fight",
    Destiny = "destiny",
    Religion = "religion",
    Dance = "dance",
    Crowned = "crowned",
    // tasks taken up, and done
    WolfOn = "wolf_on",
    TrainOn = "train_on",
    Raced = "raced",
    StillOn = "still_on",
    FlowerOn = "flower_on",
    Planted = "planted",
    TombOn = "tomb_on",
    DragonOn = "dragon_on",
    DragonDone = "dragon_done",
    KeepOn = "keep_on",
    SharkOn = "shark_on",
    Free = "free",
}

counts! {
    /// What the hero fights with: 0 nothing, 1 the druid's club, 2 a sword (saves from before the club have 2).
    Arms = ("arms", 2, 2),
    /// Pieces of meat carried.
    Meat = ("meat", u16::MAX, 0),
    Wolves = ("wolves", 3, 0),
    /// Seconds of exercise and of stillness.
    Train = ("train", 60, 0),
    Still = ("still", 60, 0),
    /// Bits: the tombs cleansed, the robber bands beaten, the treasures returned, the rooms of the keep won.
    Tombs = ("tombs", 3, 0),
    Freed = ("freed", 7, 0),
    Delivered = ("delivered", 7, 0),
    Keep = ("keep", 7, 0),
    Sharks = ("sharks", 4, 0),
    /// What is in the hero's hands: bit 0 the heron flower, bit 1 a branch, bit 2 a tomb treasure (bits 3-4 say which).
    Held = ("held", 31, 0),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    flags: Bits,
    counts: Vec<u16>,
    /// Where the hero's horse is (room, art-pixel position) and whether they are riding it.
    pub horse: Option<(usize, f32, f32, bool)>,
    /// The figures whose names the hero has heard (see `characters::CHARS`).
    pub met: Bits,
    /// The rooms visited, and the walks and voyages made between rooms (the map shows only these unless the world
    /// has the full map).
    pub seen: Bits,
    pub paths: Vec<(u16, u16)>,
}

impl Default for Progress {
    fn default() -> Progress {
        Progress {
            flags: Bits::default(),
            counts: vec![0; Count::ALL.len()],
            horse: None,
            met: Bits::default(),
            seen: Bits::default(),
            paths: Vec::new(),
        }
    }
}

impl Progress {
    pub fn has(&self, f: Flag) -> bool {
        self.flags.has(f as usize)
    }

    pub fn set(&mut self, f: Flag) {
        self.flags.set(f as usize);
    }

    pub fn get(&self, c: Count) -> u16 {
        self.counts.get(c as usize).copied().unwrap_or(0)
    }

    /// Set a count, held to its largest value.
    pub fn put(&mut self, c: Count, v: u16) {
        let i = c as usize;
        if self.counts.len() <= i {
            self.counts.resize(i + 1, 0);
        }
        self.counts[i] = v.min(c.max());
    }

    pub fn add(&mut self, c: Count, n: u16) {
        self.put(c, self.get(c).saturating_add(n));
    }

    /// Bit `b` of count `c` (for the counts that are sets of bits).
    pub fn bit(&self, c: Count, b: usize) -> bool {
        self.get(c) >> b & 1 == 1
    }

    pub fn set_bit(&mut self, c: Count, b: usize) {
        self.put(c, self.get(c) | 1 << b);
    }

    /// The `key=value` lines of the save file.
    pub fn write(&self, out: &mut String) {
        for &f in Flag::ALL {
            out.push_str(&format!("{}={}\n", f.key(), self.has(f) as u8));
        }
        for &c in Count::ALL {
            out.push_str(&format!("{}={}\n", c.key(), self.get(c)));
        }
        let horse = self.horse.map_or("none".to_owned(), |(r, x, y, riding)| format!("{r},{x},{y},{}", riding as u8));
        let paths: Vec<String> = self.paths.iter().map(|(a, b)| format!("{a}-{b}")).collect();
        out.push_str(&format!(
            "horse={horse}\nmet={}\nseen={}\npaths={}\n",
            self.met.encode(),
            self.seen.encode(),
            paths.join(",")
        ));
    }

    /// Progress before any line of a save file is read: what a save without a key gets.
    pub fn reading() -> Progress {
        let mut p = Progress::default();
        for &c in Count::ALL {
            p.put(c, c.missing());
        }
        p
    }

    /// Read one line of a save file; false if the key is not progress.
    pub fn read(&mut self, key: &str, v: &str) -> bool {
        let v = v.trim();
        if let Some(&f) = Flag::ALL.iter().find(|f| f.key() == key) {
            if v == "1" {
                self.set(f);
            }
        } else if let Some(&c) = Count::ALL.iter().find(|c| c.key() == key) {
            self.put(c, v.parse::<u16>().unwrap_or(c.missing()));
        } else {
            match key {
                "horse" => {
                    let p: Vec<&str> = v.split(',').collect();
                    if let [r, x, y, riding] = p[..] {
                        if let (Ok(r), Ok(x), Ok(y)) = (r.parse::<usize>(), x.parse::<f32>(), y.parse::<f32>()) {
                            self.horse = Some((r, x, y, riding == "1"));
                        }
                    }
                }
                "met" => self.met = Bits::decode(v),
                "seen" => self.seen = Bits::decode(v),
                "paths" => {
                    self.paths = v
                        .split(',')
                        .filter_map(|p| p.trim().split_once('-'))
                        .filter_map(|(a, b)| Some((a.parse::<u16>().ok()?, b.parse::<u16>().ok()?)))
                        .collect()
                }
                _ => return false,
            }
        }
        true
    }
}
