//! Rebindable keyboard controls.
//!
//! Every action has two key slots. Bindings are saved next to the save files
//! in a small text file (`controls.cfg`). Escape always pauses and cancels, and
//! Enter / Backspace / Delete / F11 are reserved, so they cannot be bound.

use std::io;
use std::path::Path;

use macroquad::prelude::{KeyCode, is_key_down, is_key_pressed};

use crate::save;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Forward,
    Backward,
    StrafeLeft,
    StrafeRight,
    TurnLeft,
    TurnRight,
    Crouch,
    Jump,
    Attack,
    Use,
    Grab,
    Pause,
    Map,
    Flute,
    Dance,
}

pub const ACTIONS: [Action; 15] = [
    Action::Forward,
    Action::Backward,
    Action::StrafeLeft,
    Action::StrafeRight,
    Action::TurnLeft,
    Action::TurnRight,
    Action::Crouch,
    Action::Jump,
    Action::Attack,
    Action::Use,
    Action::Grab,
    Action::Pause,
    Action::Map,
    Action::Flute,
    Action::Dance,
];

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Action::Forward => "MOVE FORWARD",
            Action::Backward => "MOVE BACKWARD",
            Action::StrafeLeft => "STRAFE LEFT",
            Action::StrafeRight => "STRAFE RIGHT",
            Action::TurnLeft => "TURN LEFT",
            Action::TurnRight => "TURN RIGHT",
            Action::Crouch => "CROUCH",
            Action::Jump => "JUMP",
            Action::Attack => "ATTACK",
            Action::Use => "USE / BOARD",
            Action::Grab => "GRAB / DROP",
            Action::Pause => "PAUSE",
            Action::Map => "WORLD MAP",
            Action::Flute => "PLAY FLUTE",
            Action::Dance => "DANCE",
        }
    }

    /// Name used in the config file.
    fn config_name(self) -> &'static str {
        match self {
            Action::Forward => "forward",
            Action::Backward => "backward",
            Action::StrafeLeft => "strafe_left",
            Action::StrafeRight => "strafe_right",
            Action::TurnLeft => "turn_left",
            Action::TurnRight => "turn_right",
            Action::Crouch => "crouch",
            Action::Jump => "jump",
            Action::Attack => "attack",
            Action::Use => "use",
            Action::Grab => "grab",
            Action::Pause => "pause",
            Action::Map => "map",
            Action::Flute => "flute",
            Action::Dance => "dance",
        }
    }

    fn index(self) -> usize {
        ACTIONS.iter().position(|&a| a == self).expect("action in ACTIONS")
    }
}

// ---------------------------------------------------------------------------
// Keys that can be bound: (key, config name, on-screen label)
// ---------------------------------------------------------------------------

macro_rules! keys {
    ($($k:ident => $label:expr),* $(,)?) => {
        &[$((KeyCode::$k, stringify!($k), $label)),*]
    };
}

const KEYS: &[(KeyCode, &str, &str)] = keys![
    A => "A", B => "B", C => "C", D => "D", E => "E", F => "F", G => "G", H => "H", I => "I",
    J => "J", K => "K", L => "L", M => "M", N => "N", O => "O", P => "P", Q => "Q", R => "R",
    S => "S", T => "T", U => "U", V => "V", W => "W", X => "X", Y => "Y", Z => "Z",
    Key0 => "0", Key1 => "1", Key2 => "2", Key3 => "3", Key4 => "4",
    Key5 => "5", Key6 => "6", Key7 => "7", Key8 => "8", Key9 => "9",
    Up => "UP", Down => "DOWN", Left => "LEFT", Right => "RIGHT",
    Space => "SPACE", Tab => "TAB",
    LeftShift => "L SHIFT", RightShift => "R SHIFT",
    LeftControl => "L CTRL", RightControl => "R CTRL",
    LeftAlt => "L ALT", RightAlt => "R ALT",
    Insert => "INSERT", Home => "HOME", End => "END", PageUp => "PAGE UP", PageDown => "PAGE DN",
    F1 => "F1", F2 => "F2", F3 => "F3", F4 => "F4", F5 => "F5",
    F6 => "F6", F7 => "F7", F8 => "F8", F9 => "F9", F10 => "F10",
];

pub fn key_label(k: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|(key, _, _)| *key == k).map(|(_, _, label)| *label)
}

fn key_from_name(name: &str) -> Option<KeyCode> {
    KEYS.iter().find(|(_, n, _)| *n == name).map(|(key, _, _)| *key)
}

fn key_name(k: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|(key, _, _)| *key == k).map(|(_, n, _)| *n)
}

pub fn is_bindable(k: KeyCode) -> bool {
    key_label(k).is_some()
}

// ---------------------------------------------------------------------------
// Controls
// ---------------------------------------------------------------------------

pub const SLOTS_PER_ACTION: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Controls {
    binds: [[Option<KeyCode>; SLOTS_PER_ACTION]; ACTIONS.len()],
}

impl Default for Controls {
    fn default() -> Self {
        let mut binds = [[None; SLOTS_PER_ACTION]; ACTIONS.len()];
        let defaults = [
            (Action::Forward, KeyCode::W),
            (Action::Backward, KeyCode::S),
            (Action::StrafeLeft, KeyCode::A),
            (Action::StrafeRight, KeyCode::D),
            (Action::TurnLeft, KeyCode::Left),
            (Action::TurnRight, KeyCode::Right),
            (Action::Crouch, KeyCode::Down),
            (Action::Jump, KeyCode::Up),
            (Action::Attack, KeyCode::Space),
            (Action::Use, KeyCode::E),
            (Action::Grab, KeyCode::R),
            (Action::Pause, KeyCode::P),
            (Action::Map, KeyCode::M),
            (Action::Flute, KeyCode::F),
            (Action::Dance, KeyCode::G),
        ];
        for (a, k) in defaults {
            binds[a.index()][0] = Some(k);
        }
        Controls { binds }
    }
}

impl Controls {
    pub fn get(&self, a: Action, slot: usize) -> Option<KeyCode> {
        self.binds[a.index()][slot]
    }

    /// Is any key bound to the action held down?
    pub fn down(&self, a: Action) -> bool {
        self.binds[a.index()].iter().flatten().any(|&k| is_key_down(k))
    }

    /// Was any key bound to the action pressed this frame?
    pub fn pressed(&self, a: Action) -> bool {
        self.binds[a.index()].iter().flatten().any(|&k| is_key_pressed(k))
    }

    /// Was any key bound to the action released this frame?
    pub fn released(&self, a: Action) -> bool {
        self.binds[a.index()].iter().flatten().any(|&k| macroquad::input::is_key_released(k))
    }

    /// Bind (or clear, with `None`) one slot. A key can only do one thing, so it
    /// is taken away from any other slot that had it. Returns the action that
    /// lost the key, if any.
    pub fn rebind(&mut self, a: Action, slot: usize, key: Option<KeyCode>) -> Option<Action> {
        let mut taken_from = None;
        if let Some(k) = key {
            for other in ACTIONS {
                for s in 0..SLOTS_PER_ACTION {
                    if (other, s) != (a, slot) && self.binds[other.index()][s] == Some(k) {
                        self.binds[other.index()][s] = None;
                        if other != a {
                            taken_from = Some(other);
                        }
                    }
                }
            }
        }
        self.binds[a.index()][slot] = key;
        taken_from
    }

    /// Short label for one slot ("W", "L SHIFT", "---" when empty).
    pub fn slot_label(&self, a: Action, slot: usize) -> &'static str {
        self.get(a, slot).and_then(key_label).unwrap_or("---")
    }

    /// First bound key of an action, for on-screen hints.
    pub fn hint(&self, a: Action) -> &'static str {
        (0..SLOTS_PER_ACTION).find_map(|s| self.get(a, s).and_then(key_label)).unwrap_or("-")
    }

    // ----- persistence --------------------------------------------------

    pub fn encode(&self) -> String {
        let mut out = String::from("# Before Now controls: action=key,key  (- means unbound)\n");
        for a in ACTIONS {
            let names: Vec<&str> =
                (0..SLOTS_PER_ACTION).map(|s| self.get(a, s).and_then(key_name).unwrap_or("-")).collect();
            out.push_str(&format!("{}={}\n", a.config_name(), names.join(",")));
        }
        out
    }

    /// Parse a config file. Anything missing or invalid keeps its default.
    pub fn decode(s: &str) -> Controls {
        let mut c = Controls::default();
        let mut seen = Controls { binds: [[None; SLOTS_PER_ACTION]; ACTIONS.len()] };
        let mut any = false;
        for line in s.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            let Some((name, value)) = line.split_once('=') else { continue };
            let Some(action) = ACTIONS.iter().copied().find(|a| a.config_name() == name.trim()) else { continue };
            any = true;
            for (slot, part) in value.split(',').take(SLOTS_PER_ACTION).enumerate() {
                seen.binds[action.index()][slot] = key_from_name(part.trim());
            }
            // apply through rebind so a hand-edited file cannot bind a key twice
            for slot in 0..SLOTS_PER_ACTION {
                c.binds[action.index()][slot] = None;
            }
            for slot in 0..SLOTS_PER_ACTION {
                if let Some(k) = seen.binds[action.index()][slot] {
                    c.rebind(action, slot, Some(k));
                }
            }
        }
        if any { c } else { Controls::default() }
    }

    pub fn load() -> Controls {
        std::fs::read_to_string(save::save_dir().join("controls.cfg")).map(|s| Controls::decode(&s)).unwrap_or_default()
    }

    pub fn store(&self) -> io::Result<()> {
        self.store_in(&save::save_dir())
    }

    pub fn store_in(&self, dir: &Path) -> io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join("controls.cfg");
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, self.encode())?;
        std::fs::rename(&tmp, &path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_table_is_consistent() {
        for (i, (k, name, label)) in KEYS.iter().enumerate() {
            assert!(!label.is_empty() && label.len() <= 8, "{name}");
            assert_eq!(key_from_name(name), Some(*k));
            for (k2, n2, _) in &KEYS[i + 1..] {
                assert!(k != k2 && name != n2, "duplicate {name}/{n2}");
            }
        }
        for reserved in [KeyCode::Escape, KeyCode::Enter, KeyCode::Backspace, KeyCode::Delete, KeyCode::F11] {
            assert!(!is_bindable(reserved), "{reserved:?} must stay reserved");
        }
    }

    #[test]
    fn defaults_are_conflict_free() {
        let c = Controls::default();
        let mut seen = Vec::new();
        for a in ACTIONS {
            for s in 0..SLOTS_PER_ACTION {
                if let Some(k) = c.get(a, s) {
                    assert!(!seen.contains(&k), "{k:?} bound twice");
                    seen.push(k);
                }
            }
        }
        assert_eq!(c.hint(Action::Forward), "W");
        assert_eq!(c.slot_label(Action::Forward, 1), "---");
    }

    #[test]
    fn rebinding_steals_the_key() {
        let mut c = Controls::default();
        // give "jump" the W key that "forward" had
        assert_eq!(c.rebind(Action::Jump, 1, Some(KeyCode::W)), Some(Action::Forward));
        assert_eq!(c.get(Action::Forward, 0), None);
        assert_eq!(c.get(Action::Jump, 1), Some(KeyCode::W));
        assert_eq!(c.get(Action::Jump, 0), Some(KeyCode::Up));
        // rebinding the same slot to its own key is a no-op
        assert_eq!(c.rebind(Action::Jump, 1, Some(KeyCode::W)), None);
        // moving a key between slots of one action leaves no duplicate
        c.rebind(Action::Jump, 0, Some(KeyCode::W));
        assert_eq!(c.get(Action::Jump, 1), None);
        // clearing works
        c.rebind(Action::Jump, 0, None);
        assert_eq!(c.get(Action::Jump, 0), None);
    }

    #[test]
    fn space_attacks_by_default() {
        assert_eq!(Controls::default().get(Action::Attack, 0), Some(KeyCode::Space));
    }

    #[test]
    fn roundtrip_and_robust_decode() {
        let mut c = Controls::default();
        c.rebind(Action::Forward, 1, Some(KeyCode::Tab));
        c.rebind(Action::Crouch, 0, Some(KeyCode::LeftShift));
        assert_eq!(Controls::decode(&c.encode()), c);

        assert_eq!(Controls::decode(""), Controls::default());
        assert_eq!(Controls::decode("garbage\n=\nforward"), Controls::default());
        // unknown keys fall back to unbound for that slot, other actions keep defaults
        let d = Controls::decode("forward=Nonsense,-\n");
        assert_eq!(d.get(Action::Forward, 0), None);
        assert_eq!(d.get(Action::Jump, 0), Some(KeyCode::Up));
        // a hand-edited file cannot bind one key to two actions
        let d = Controls::decode("forward=W,-\njump=W,-\n");
        assert_eq!(d.get(Action::Jump, 0), Some(KeyCode::W));
        assert_eq!(d.get(Action::Forward, 0), None);
    }

    #[test]
    fn store_and_load_file() {
        let dir = std::env::temp_dir().join(format!("bn_ctl_{}", std::process::id()));
        let mut c = Controls::default();
        c.rebind(Action::Jump, 0, Some(KeyCode::Tab));
        c.store_in(&dir).unwrap();
        let text = std::fs::read_to_string(dir.join("controls.cfg")).unwrap();
        assert_eq!(Controls::decode(&text), c);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
