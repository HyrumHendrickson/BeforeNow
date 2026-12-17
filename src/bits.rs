//! A set of small numbers (room ids, roster places) that grows as the world does, saved on one line.

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Bits(Vec<u64>);

impl Bits {
    pub fn has(&self, i: usize) -> bool {
        self.0.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1)
    }

    pub fn set(&mut self, i: usize) {
        if self.0.len() <= i / 64 {
            self.0.resize(i / 64 + 1, 0);
        }
        self.0[i / 64] |= 1 << (i % 64);
    }

    /// Hex words, lowest first, after an `x` (`x1f.0`).
    pub fn encode(&self) -> String {
        let words: Vec<String> = self.0.iter().map(|w| format!("{w:x}")).collect();
        format!("x{}", words.join("."))
    }

    /// Reads `encode`'s form, or the plain decimal number older saves wrote; anything else is empty.
    pub fn decode(s: &str) -> Bits {
        let s = s.trim();
        let mut words: Vec<u64> = match s.strip_prefix('x') {
            Some(hex) => hex.split('.').map(|w| u64::from_str_radix(w, 16).unwrap_or(0)).collect(),
            None => {
                let n = s.parse::<u128>().unwrap_or(0);
                vec![n as u64, (n >> 64) as u64]
            }
        };
        while words.last() == Some(&0) {
            words.pop();
        }
        Bits(words)
    }
}
