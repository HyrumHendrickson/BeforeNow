//! Save files: three slots stored as small `key=value` text files.
//!
//! Location (override with the `BEFORE_NOW_SAVE_DIR` environment variable):
//!   Windows: %APPDATA%\before_now
//!   macOS:   ~/Library/Application Support/before_now
//!   Other:   $XDG_DATA_HOME/before_now or ~/.local/share/before_now
//!
//! The game was first called Pixel Quest and kept its files in a `pixel_quest` folder. On first run the files found
//! there are copied into the new folder (see `migrate_legacy`); the old folder is left untouched.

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
    /// The druid has taught the hero the flute.
    pub flute: bool,
    /// Deer carcasses given to the druid so far.
    pub deer: u8,
    /// Bit n is set once the hero has heard the name of figure n (see `characters::CHARS`).
    pub met: u32,
    /// Leif's hunting knife is the hero's.
    pub knife: bool,
    /// Meat and pelts the hero carries.
    pub meat: u16,
    pub pelts: u16,
    /// The medicine man has taught the hero to make fire.
    pub fire: bool,
    /// The elder of Shell Beach has taught the hero to sail.
    pub sail: bool,
    /// What the hero fights with: 0 nothing, 1 the druid's club, 2 a sword (old saves, made before there was a club, have 2).
    pub arms: u8,
    /// The things the hero has learned and done in the later quests.
    pub extra: Extra,
    /// This world has the world map (chosen when the world is created).
    pub map: bool,
    /// Bit n is set once room n has been visited, and the walks and voyages between rooms that have been made (the map
    /// shows only these unless the world has the full map).
    pub seen: u128,
    pub paths: Vec<(u8, u8)>,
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

/// Progress in the later quests, saved as one group.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extra {
    /// The horse master has taught the hero to ride.
    pub ride: bool,
    /// Where the hero's horse is (room, art-pixel position) and whether they are riding it.
    pub horse: Option<(usize, f32, f32, bool)>,
    /// The philosopher has taught the hero his way.
    pub wise: bool,
    /// The hero has won the footrace.
    pub raced: bool,
    /// The tyrant king is dead and the Maya are free.
    pub free: bool,
    /// The senator has taught the hero law; the sensei has taught them to fight; the monk has told them their destiny.
    pub law: bool,
    pub fight: bool,
    pub destiny: bool,
    /// The priest has taught the hero religion; the Maori elder has taught them to dance; Merlin has crowned them.
    pub religion: bool,
    pub dance: bool,
    pub crowned: bool,
    /// The druid has the hero's promise to seek wisdom; Leif's wolf hunt is on and how many wolves are dead; seconds of
    /// exercise in the Running Field and of stillness at the Lamp Temple, and whether those tasks have been taken up.
    pub promise: bool,
    pub wolf_on: bool,
    pub wolves: u8,
    pub train_on: bool,
    pub train: u8,
    pub still_on: bool,
    pub still: u8,
    /// The sensei's flower: asked for, and planted in the Ring of Giants.
    pub flower_on: bool,
    pub planted: bool,
    /// The priest's task: asked for, the tombs cleansed (bits), the bands beaten (bits) and the treasures returned (bits).
    pub tomb_on: bool,
    pub tombs: u8,
    pub freed: u8,
    pub delivered: u8,
    /// The sage's trial: set, and passed (the dragon touched and the lair left alive).
    pub dragon_on: bool,
    pub dragon_done: bool,
    /// Nabushar's task: asked for, and the rooms of the keep won (bits).
    pub keep_on: bool,
    pub keep: u8,
    /// Bennelong's trial: asked for, and sharks killed.
    pub shark_on: bool,
    pub sharks: u8,
    /// What is in the hero's hands: bit 0 the heron flower, bit 1 a branch, bit 2 a tomb treasure (bits 3-4 say which).
    pub held: u8,
}

pub fn encode(d: &SaveData) -> String {
    format!(
        "version=5\ncharacter={}\nroom={}\nx={}\ny={}\nangle={}\nplay_secs={}\nflute={}\ndeer={}\nmap={}\nmet={}\nknife={}\nmeat={}\npelts={}\nseen={}\npaths={}\nfire={}\nsail={}\narms={}\nride={}\nhorse={}\nwise={}\nraced={}\nfree={}\nlaw={}\nfight={}\ndestiny={}\nreligion={}\ndance={}\ncrowned={}\npromise={}\nwolf_on={}\nwolves={}\ntrain_on={}\ntrain={}\nstill_on={}\nstill={}\nflower_on={}\nplanted={}\ntomb_on={}\ntombs={}\nfreed={}\ndelivered={}\ndragon_on={}\ndragon_done={}\nkeep_on={}\nkeep={}\nshark_on={}\nsharks={}\nheld={}\n",
        d.character,
        d.room,
        d.x,
        d.y,
        d.facing,
        d.play_secs,
        d.flute as u8,
        d.deer,
        d.map as u8,
        d.met,
        d.knife as u8,
        d.meat,
        d.pelts,
        d.seen,
        d.paths.iter().map(|(a, b)| format!("{a}-{b}")).collect::<Vec<_>>().join(","),
        d.fire as u8,
        d.sail as u8,
        d.arms,
        d.extra.ride as u8,
        d.extra.horse.map_or(String::from("none"), |(r, x, y, riding)| format!("{r},{x},{y},{}", riding as u8)),
        d.extra.wise as u8,
        d.extra.raced as u8,
        d.extra.free as u8,
        d.extra.law as u8,
        d.extra.fight as u8,
        d.extra.destiny as u8,
        d.extra.religion as u8,
        d.extra.dance as u8,
        d.extra.crowned as u8,
        d.extra.promise as u8,
        d.extra.wolf_on as u8,
        d.extra.wolves,
        d.extra.train_on as u8,
        d.extra.train,
        d.extra.still_on as u8,
        d.extra.still,
        d.extra.flower_on as u8,
        d.extra.planted as u8,
        d.extra.tomb_on as u8,
        d.extra.tombs,
        d.extra.freed,
        d.extra.delivered,
        d.extra.dragon_on as u8,
        d.extra.dragon_done as u8,
        d.extra.keep_on as u8,
        d.extra.keep,
        d.extra.shark_on as u8,
        d.extra.sharks,
        d.extra.held
    )
}

pub fn decode(s: &str) -> Option<SaveData> {
    let (mut character, mut x, mut y, mut facing, mut play_secs) = (None, None, None, None, None);
    let mut room = 0usize;
    let (mut flute, mut deer, mut map) = (false, 0u8, false);
    let (mut met, mut knife, mut meat, mut pelts) = (0u32, false, 0u16, 0u16);
    let (mut seen, mut paths, mut fire, mut sail, mut arms) = (0u128, Vec::new(), false, false, 2u8);
    let mut ex = Extra::default();
    let mut version = 1u32;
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
            "flute" => flute = v.trim() == "1",
            "deer" => deer = v.trim().parse::<u8>().unwrap_or(0).min(crate::druid::DEER_WANTED),
            "met" => met = v.trim().parse::<u32>().unwrap_or(0),
            "knife" => knife = v.trim() == "1",
            "meat" => meat = v.trim().parse::<u16>().unwrap_or(0),
            "pelts" => pelts = v.trim().parse::<u16>().unwrap_or(0),
            "sail" => sail = v.trim() == "1",
            "arms" => arms = v.trim().parse::<u8>().unwrap_or(2).min(2),
            "ride" => ex.ride = v.trim() == "1",
            "wise" => ex.wise = v.trim() == "1",
            "raced" => ex.raced = v.trim() == "1",
            "free" => ex.free = v.trim() == "1",
            "law" => ex.law = v.trim() == "1",
            "fight" => ex.fight = v.trim() == "1",
            "destiny" => ex.destiny = v.trim() == "1",
            "religion" => ex.religion = v.trim() == "1",
            "dance" => ex.dance = v.trim() == "1",
            "crowned" => ex.crowned = v.trim() == "1",
            "promise" => ex.promise = v.trim() == "1",
            "wolf_on" => ex.wolf_on = v.trim() == "1",
            "wolves" => ex.wolves = v.trim().parse::<u8>().unwrap_or(0).min(3),
            "train_on" => ex.train_on = v.trim() == "1",
            "train" => ex.train = v.trim().parse::<u8>().unwrap_or(0).min(60),
            "still_on" => ex.still_on = v.trim() == "1",
            "flower_on" => ex.flower_on = v.trim() == "1",
            "planted" => ex.planted = v.trim() == "1",
            "tomb_on" => ex.tomb_on = v.trim() == "1",
            "tombs" => ex.tombs = v.trim().parse::<u8>().unwrap_or(0) & 3,
            "freed" => ex.freed = v.trim().parse::<u8>().unwrap_or(0) & 7,
            "delivered" => ex.delivered = v.trim().parse::<u8>().unwrap_or(0) & 7,
            "dragon_on" => ex.dragon_on = v.trim() == "1",
            "dragon_done" => ex.dragon_done = v.trim() == "1",
            "keep_on" => ex.keep_on = v.trim() == "1",
            "keep" => ex.keep = v.trim().parse::<u8>().unwrap_or(0) & 7,
            "shark_on" => ex.shark_on = v.trim() == "1",
            "sharks" => ex.sharks = v.trim().parse::<u8>().unwrap_or(0).min(4),
            "held" => ex.held = v.trim().parse::<u8>().unwrap_or(0) & 0x1f,
            "still" => ex.still = v.trim().parse::<u8>().unwrap_or(0).min(60),
            "horse" => {
                let p: Vec<&str> = v.trim().split(',').collect();
                if let [r, x, y, riding] = p[..] {
                    if let (Ok(r), Ok(x), Ok(y)) = (r.parse::<usize>(), x.parse::<f32>(), y.parse::<f32>()) {
                        ex.horse = Some((r, x, y, riding == "1"));
                    }
                }
            }
            "fire" => fire = v.trim() == "1",
            "seen" => seen = v.trim().parse::<u128>().unwrap_or(0),
            "paths" => {
                paths = v
                    .split(',')
                    .filter_map(|p| p.trim().split_once('-'))
                    .filter_map(|(a, b)| Some((a.parse::<u8>().ok()?, b.parse::<u8>().ok()?)))
                    .collect()
            }
            "map" => map = v.trim() == "1",
            "room" => room = v.trim().parse::<usize>().ok().unwrap_or(usize::MAX),
            _ => {}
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
        flute,
        deer,
        met,
        knife,
        meat,
        pelts,
        map,
        seen,
        paths,
        fire,
        sail,
        arms,
        extra: ex,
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

    fn sample() -> SaveData {
        SaveData {
            character: 3,
            x: 123.5,
            y: 300.25,
            facing: 1.25,
            play_secs: 4321.5,
            room: 5,
            flute: true,
            deer: 2,
            met: 5,
            knife: true,
            meat: 7,
            pelts: 2,
            map: true,
            fire: true,
            sail: true,
            arms: 1,
            extra: Extra {
                ride: true,
                horse: Some((48, 120.5, 300.0, true)),
                wise: true,
                raced: true,
                free: false,
                law: true,
                fight: true,
                destiny: false,
                religion: true,
                dance: false,
                crowned: false,
                promise: true,
                wolf_on: true,
                wolves: 2,
                train_on: true,
                train: 30,
                still_on: false,
                still: 0,
                flower_on: true,
                planted: false,
                tomb_on: true,
                tombs: 3,
                freed: 1,
                delivered: 0,
                dragon_on: true,
                dragon_done: false,
                keep_on: true,
                keep: 3,
                shark_on: true,
                sharks: 2,
                held: 0b01101,
            },
            seen: 0b1011,
            paths: vec![(0, 1), (3, 9)],
        }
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
    fn old_saves_start_in_the_forest() {
        let d = decode("version=2\ncharacter=1\nx=100\ny=200\nangle=1\nplay_secs=5\n").unwrap();
        assert_eq!(d.room, 0);
    }

    #[test]
    fn saves_from_before_the_cluster_map_start_in_the_first_room() {
        let old = "version=3\ncharacter=1\nroom=5\nx=100\ny=200\nangle=1\nplay_secs=5\n";
        assert_eq!(decode(old).unwrap().room, 0);
        let new = "version=4\ncharacter=1\nroom=5\nx=100\ny=200\nangle=1\nplay_secs=5\n";
        assert_eq!(decode(new).unwrap().room, 5);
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

    #[test]
    fn files_store_load_delete() {
        let dir = std::env::temp_dir().join(format!("bn_test_{}", std::process::id()));
        assert_eq!(load_in(&dir, 1), None);
        store_in(&dir, 1, &sample()).unwrap();
        assert_eq!(load_in(&dir, 1), Some(sample()));
        assert_eq!(load_in(&dir, 0), None);
        delete_in(&dir, 1).unwrap();
        assert_eq!(load_in(&dir, 1), None);
        delete_in(&dir, 1).unwrap(); // deleting twice is fine
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_old_folder_once_and_never_overwrites() {
        let root = std::env::temp_dir().join(format!("bn_mig_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (old, new) = (root.join(LEGACY_DIR_NAME), root.join(DIR_NAME));
        // nothing to migrate: no error, and no folder is created
        migrate_legacy(&old, &new).unwrap();
        assert!(!new.exists());
        // old saves and settings are copied; unrelated files are not
        store_in(&old, 0, &sample()).unwrap();
        fs::write(old.join("controls.cfg"), "version=1\n").unwrap();
        fs::write(old.join("notes.txt"), "keep out").unwrap();
        migrate_legacy(&old, &new).unwrap();
        assert_eq!(load_in(&new, 0), Some(sample()));
        assert!(new.join("controls.cfg").is_file());
        assert!(!new.join("notes.txt").exists());
        assert_eq!(load_in(&old, 0), Some(sample()), "the old folder is left as it was");
        // a second run never overwrites what the player has done since
        let newer = SaveData { play_secs: 99.0, ..sample() };
        store_in(&new, 0, &newer).unwrap();
        migrate_legacy(&old, &new).unwrap();
        assert_eq!(load_in(&new, 0), Some(newer));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn time_format() {
        assert_eq!(fmt_time(0.0), "00:00");
        assert_eq!(fmt_time(3725.0), "01:02");
    }
}
