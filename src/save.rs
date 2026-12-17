//! Save files: three slots stored as small `key=value` text files.
//!
//! Location (override with the `BEFORE_NOW_SAVE_DIR` environment variable):
//!   Windows: %APPDATA%\before_now
//!   macOS:   ~/Library/Application Support/before_now
//!   Other:   $XDG_DATA_HOME/before_now or ~/.local/share/before_now
//!
//! The game was first called Pixel Quest and kept its files in a `pixel_quest` folder. On first run the files found
//! there are copied into the new folder (see `migrate_legacy`); the old folder is left untouched.

use crate::progress::Progress;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::characters::CHAR_COUNT;

pub const SLOTS: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct SaveData {
    pub character: usize,
    pub x: f32,
    pub y: f32,
    /// Facing angle in radians on screen (0 = east, pi/2 = south; y grows downward).
    pub facing: f32,
    pub play_secs: f32,
    /// Which room the hero is in (see `rooms`).
    pub room: usize,
    /// This world has the world map (chosen when the world is created).
    pub map: bool,
    pub progress: Progress,
}

/// Folder name of the current game and of its first name (see the module comment).
const DIR_NAME: &str = "before_now";
const LEGACY_DIR_NAME: &str = "pixel_quest";
/// The files a player can have in the folder; only these are carried over by `migrate_legacy`.
const LEGACY_FILES: [&str; 5] = ["slot1.sav", "slot2.sav", "slot3.sav", "controls.cfg", "options.cfg"];

/// The folder that holds saves and settings. Decided once per run; the first call migrates saves from the old
/// `pixel_quest` folder when there is nothing in the new one yet.
pub fn save_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        if let Some(d) = std::env::var_os("BEFORE_NOW_SAVE_DIR") {
            return PathBuf::from(d);
        }
        let base = data_base().unwrap_or_else(|| PathBuf::from("."));
        let dir = base.join(DIR_NAME);
        // A failed migration is not fatal: the player simply starts fresh and the old files stay where they are.
        let _ = migrate_legacy(&base.join(LEGACY_DIR_NAME), &dir);
        dir
    })
    .clone()
}

fn data_base() -> Option<PathBuf> {
    if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    }
}

/// Copies saves and settings from the old folder to the new one, but only when the old folder exists and the new one
/// does not, so it never overwrites anything. The old files are kept (copied, not moved).
pub fn migrate_legacy(old: &Path, new: &Path) -> io::Result<()> {
    if new.exists() || !old.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(new)?;
    for name in LEGACY_FILES {
        let from = old.join(name);
        if from.is_file() {
            fs::copy(&from, new.join(name))?;
        }
    }
    Ok(())
}

fn slot_path(dir: &Path, slot: usize) -> PathBuf {
    dir.join(format!("slot{}.sav", slot + 1))
}

pub fn encode(d: &SaveData) -> String {
    let mut out = format!(
        "version=5\ncharacter={}\nroom={}\nx={}\ny={}\nangle={}\nplay_secs={}\nmap={}\n",
        d.character, d.room, d.x, d.y, d.facing, d.play_secs, d.map as u8
    );
    d.progress.write(&mut out);
    out
}

pub fn decode(s: &str) -> Option<SaveData> {
    let (mut character, mut x, mut y, mut facing, mut play_secs) = (None, None, None, None, None);
    let (mut room, mut map, mut version) = (0usize, false, 1u32);
    let mut progress = Progress::reading();
    for line in s.lines() {
        let (k, v) = line.split_once('=')?;
        match k.trim() {
            "version" => version = v.trim().parse::<u32>().unwrap_or(1),
            "character" => character = v.trim().parse::<usize>().ok(),
            "x" => x = v.trim().parse::<f32>().ok(),
            "y" => y = v.trim().parse::<f32>().ok(),
            "angle" => facing = v.trim().parse::<f32>().ok(),
            // older saves stored one of eight facings, counter-clockwise from south
            "facing" if facing.is_none() => {
                facing = v
                    .trim()
                    .parse::<usize>()
                    .ok()
                    .filter(|f| *f < 8)
                    .map(|f| std::f32::consts::FRAC_PI_2 - f as f32 * std::f32::consts::FRAC_PI_4)
            }
            "play_secs" => play_secs = v.trim().parse::<f32>().ok(),
            "map" => map = v.trim() == "1",
            "room" => room = v.trim().parse::<usize>().ok().unwrap_or(usize::MAX),
            k => {
                progress.read(k, v);
            }
        }
    }
    // version 1 saves used a 960x540 world; the world is now 1920x1080
    let k = if version < 2 { 2.0 } else { 1.0 };
    // the rooms were renumbered in version 4: older saves start in the first room of the new map
    let room = if version < 4 { 0 } else { room };
    let d = SaveData {
        character: character?,
        x: x? * k,
        y: y? * k,
        facing: facing?,
        play_secs: play_secs?,
        room,
        map,
        progress,
    };
    let ok = d.character < CHAR_COUNT
        && d.room < crate::rooms::ROOM_COUNT
        && d.facing.is_finite()
        && d.x.is_finite()
        && d.y.is_finite()
        && d.play_secs.is_finite()
        && d.play_secs >= 0.0;
    ok.then_some(d)
}

pub fn load_in(dir: &Path, slot: usize) -> Option<SaveData> {
    decode(&fs::read_to_string(slot_path(dir, slot)).ok()?)
}

pub fn store_in(dir: &Path, slot: usize, d: &SaveData) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let path = slot_path(dir, slot);
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, encode(d))?; // write then rename so a crash never leaves half a save
    fs::rename(&tmp, &path)
}

pub fn delete_in(dir: &Path, slot: usize) -> io::Result<()> {
    match fs::remove_file(slot_path(dir, slot)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

pub fn load(slot: usize) -> Option<SaveData> {
    load_in(&save_dir(), slot)
}
pub fn store(slot: usize, d: &SaveData) -> io::Result<()> {
    store_in(&save_dir(), slot, d)
}
pub fn delete(slot: usize) -> io::Result<()> {
    delete_in(&save_dir(), slot)
}

/// "HH:MM" play time.
pub fn fmt_time(secs: f32) -> String {
    let m = (secs / 60.0) as u32;
    format!("{:02}:{:02}", m / 60, m % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bits::Bits;
    use crate::progress::{Count, Flag};

    fn sample() -> SaveData {
        let mut progress = Progress::default();
        for f in [Flag::Flute, Flag::Knife, Flag::Law, Flag::WolfOn] {
            progress.set(f);
        }
        for (c, v) in [(Count::Arms, 1), (Count::Meat, 7), (Count::Wolves, 2), (Count::Tombs, 3), (Count::Held, 13)] {
            progress.put(c, v);
        }
        progress.horse = Some((48, 120.5, 300.0, true));
        progress.met = Bits::decode("5");
        progress.seen = Bits::decode("11");
        progress.paths = vec![(0, 1), (3, 9)];
        SaveData { character: 3, x: 123.5, y: 300.25, facing: 1.25, play_secs: 4321.5, room: 5, map: true, progress }
    }

    #[test]
    fn roundtrip() {
        assert_eq!(decode(&encode(&sample())), Some(sample()));
    }

    #[test]
    fn reads_old_eight_way_saves() {
        let old = "version=2\ncharacter=1\nx=100\ny=200\nfacing=2\nplay_secs=5\n";
        let d = decode(old).unwrap();
        assert!(d.facing.abs() < 1e-5, "east is angle 0, got {}", d.facing);
    }

    #[test]
    fn rejects_garbage_and_out_of_range() {
        assert_eq!(decode("nonsense"), None);
        assert_eq!(decode(""), None);
        let bad = SaveData { character: 26, ..sample() };
        assert_eq!(decode(&encode(&bad)), None);
        let bad = SaveData { room: 99, ..sample() };
        assert_eq!(decode(&encode(&bad)), None);
        let bad = SaveData { facing: f32::NAN, ..sample() };
        assert_eq!(decode(&encode(&bad)), None);
    }
}
