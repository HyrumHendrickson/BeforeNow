//! Game options that are not key bindings. Stored as `options.cfg` beside the controls.

use crate::save;
use std::io;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Options {
    /// Whether the world map can be opened. Off by default.
    pub world_map: bool,
}

impl Options {
    pub fn encode(&self) -> String {
        format!("# Before Now options\nworld_map={}\n", if self.world_map { "on" } else { "off" })
    }

    /// Parse a config file. Anything missing or invalid keeps its default.
    pub fn decode(s: &str) -> Options {
        let mut o = Options::default();
        for line in s.lines() {
            let Some((k, v)) = line.trim().split_once('=') else { continue };
            if k.trim() == "world_map" {
                o.world_map = matches!(v.trim(), "on" | "1" | "true" | "yes");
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
    fn roundtrip_and_file() {
        let on = Options { world_map: true };
        assert_eq!(Options::decode(&on.encode()), on);
        assert_eq!(Options::decode(&Options::default().encode()), Options::default());
        let dir = std::env::temp_dir().join(format!("pq_opt_{}", std::process::id()));
        on.store_in(&dir).unwrap();
        let text = std::fs::read_to_string(dir.join("options.cfg")).unwrap();
        assert_eq!(Options::decode(&text), on);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
