//! Game options that are not key bindings. Stored as `options.cfg` beside the controls.

use crate::save;
use std::io;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// Whether the world map can be opened. Off by default.
    pub world_map: bool,
    /// Whether the line of key hints is shown along the bottom of the screen. On by default.
    pub help_text: bool,
    /// Music volume: 0 is off, 1 low, 2 medium, 3 high. Low by default.
    pub music: u8,
}

impl Default for Options {
    fn default() -> Self {
        Options { world_map: false, help_text: true, music: 1 }
    }
}

fn on_off(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}

fn is_on(v: &str) -> bool {
    matches!(v.trim(), "on" | "1" | "true" | "yes")
}

impl Options {
    /// The next music setting in the cycle off, low, medium, high.
    pub fn next_music(&self) -> u8 {
        (self.music + 1) % 4
    }

    /// The volume to play at, from 0.0 to 1.0.
    pub fn music_volume(&self) -> f32 {
        [0.0, 0.22, 0.45, 0.8][self.music.min(3) as usize]
    }

    pub fn encode(&self) -> String {
        format!(
            "# Before Now options\nworld_map={}\nhelp_text={}\nmusic={}\n",
            on_off(self.world_map),
            on_off(self.help_text),
            self.music.min(3)
        )
    }

    /// Parse a config file. Anything missing or invalid keeps its default.
    pub fn decode(s: &str) -> Options {
        let mut o = Options::default();
        for line in s.lines() {
            let Some((k, v)) = line.trim().split_once('=') else { continue };
            match k.trim() {
                "world_map" => o.world_map = is_on(v),
                "help_text" => o.help_text = is_on(v),
                "music" => {
                    if let Ok(n) = v.trim().parse::<u8>() {
                        o.music = n.min(3);
                    }
                }
                _ => {}
            }
        }
        o
    }

    pub fn load() -> Options {
        std::fs::read_to_string(save::save_dir().join("options.cfg")).map(|s| Options::decode(&s)).unwrap_or_default()
    }

    pub fn store(&self) -> io::Result<()> {
        self.store_in(&save::save_dir())
    }

    pub fn store_in(&self, dir: &Path) -> io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join("options.cfg");
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, self.encode())?;
        std::fs::rename(&tmp, &path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_is_off_by_default() {
        assert!(!Options::default().world_map);
        assert!(!Options::decode("").world_map);
        assert!(!Options::decode("garbage\nworld_map=maybe\n").world_map);
    }

    #[test]
    fn the_help_text_is_on_by_default_and_old_files_keep_it() {
        assert!(Options::default().help_text);
        assert!(Options::decode("").help_text);
        // a file written before the setting existed
        assert!(Options::decode("# Before Now options\nworld_map=on\n").help_text);
        assert!(!Options::decode("help_text=off\n").help_text);
    }

    #[test]
    fn music_defaults_to_low_cycles_and_survives_bad_values() {
        assert_eq!(Options::default().music, 1);
        assert_eq!(Options::decode("world_map=on\n").music, 1);
        assert_eq!(Options::decode("music=0\n").music, 0);
        assert_eq!(Options::decode("music=9\n").music, 3);
        assert_eq!(Options::decode("music=loud\n").music, 1);
        let mut o = Options::default();
        let seen: Vec<u8> = (0..4)
            .map(|_| {
                o.music = o.next_music();
                o.music
            })
            .collect();
        assert_eq!(seen, [2, 3, 0, 1]);
        assert_eq!(Options { music: 0, ..Options::default() }.music_volume(), 0.0);
        assert!(Options { music: 3, ..Options::default() }.music_volume() > Options::default().music_volume());
    }

    #[test]
    fn roundtrip_and_file() {
        let on = Options { world_map: true, help_text: false, music: 3 };
        assert_eq!(Options::decode(&on.encode()), on);
        assert_eq!(Options::decode(&Options::default().encode()), Options::default());
        let dir = std::env::temp_dir().join(format!("bn_opt_{}", std::process::id()));
        on.store_in(&dir).unwrap();
        let text = std::fs::read_to_string(dir.join("options.cfg")).unwrap();
        assert_eq!(Options::decode(&text), on);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
