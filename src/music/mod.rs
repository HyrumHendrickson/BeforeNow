//! Procedural music: one short looping tune for each cluster of rooms.
//!
//! There are no audio files in the repository. Each tune is written below as notes, synthesised once at start-up into
//! a mono 16-bit WAV held in memory, and looped by the game. A missing sound device never stops the game: the audio
//! thread simply fails to start and playing becomes a no-op.

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume, stop_sound};
use std::f32::consts::TAU;

pub const RATE: u32 = 22_050;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    GreenHollows,
    Rimelands,
    Marble,
    OliveCoast,
    LotusHeights,
    GoldenRiver,
    CelestialCourt,
    SunriseIsles,
    SouthernReach,
    VineKingdoms,
    LongCloudIsles,
    TwinRivers,
    BroadLands,
}

impl Track {
    /// Every track, in the order the player keeps them.
    const ALL: [Track; 13] = [
        Track::GreenHollows,
        Track::Rimelands,
        Track::Marble,
        Track::OliveCoast,
        Track::LotusHeights,
        Track::GoldenRiver,
        Track::CelestialCourt,
        Track::SunriseIsles,
        Track::SouthernReach,
        Track::VineKingdoms,
        Track::LongCloudIsles,
        Track::TwinRivers,
        Track::BroadLands,
    ];
}

mod scores;
use scores::*;

/// The frequency of a MIDI note.
fn hz(n: u8) -> f32 {
    440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
}

struct Voice {
    samples: Vec<f32>,
}

impl Voice {
    fn new(len: usize) -> Voice {
        Voice { samples: vec![0.0; len] }
    }

    /// Add one note starting at `start` seconds. `kind` shapes the tone and the envelope.
    fn note(&mut self, start: f32, dur: f32, freq: f32, gain: f32, kind: Kind) {
        let first = (start * RATE as f32) as usize;
        let n = ((dur + 0.08) * RATE as f32) as usize;
        let mut phase = 0.0f32;
        for i in 0..n {
            let Some(slot) = self.samples.get_mut(first + i) else { break };
            let t = i as f32 / RATE as f32;
            let (wave, env) = match kind {
                Kind::Flute => {
                    // a breathy sine with a little second harmonic and a late, gentle vibrato
                    let vib = 1.0 + 0.006 * (t * 5.2 * TAU).sin() * (t * 4.0).min(1.0);
                    phase += freq * vib / RATE as f32;
                    let w = (phase * TAU).sin() + 0.32 * (phase * 2.0 * TAU).sin() + 0.08 * (phase * 3.0 * TAU).sin();
                    let env = (t / 0.03).min(1.0)
                        * (1.0 - ((t - dur) / 0.08).clamp(0.0, 1.0))
                        * (1.0 - 0.18 * (t / dur).min(1.0));
                    (w * 0.62, env)
                }
                Kind::Bass => {
                    // a plucked, rounded triangle that decays quickly
                    phase += freq / RATE as f32;
                    let p = phase.fract();
                    let tri = 4.0 * (p - 0.5).abs() - 1.0;
                    (tri, (t / 0.008).min(1.0) * (-t * 4.5).exp() * (1.0 - ((t - dur) / 0.08).clamp(0.0, 1.0)))
                }
                Kind::Pluck => {
                    // a bright, short harp-like note
                    phase += freq / RATE as f32;
                    let w = (phase * TAU).sin() + 0.45 * (phase * 3.0 * TAU).sin() + 0.2 * (phase * 5.0 * TAU).sin();
                    (w * 0.55, (t / 0.004).min(1.0) * (-t * 9.0).exp())
                }
            };
            *slot += wave * env * gain;
        }
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Flute,
    Bass,
    Pluck,
}

/// Synthesise a track into 16-bit samples that loop without a click.
pub fn render(track: Track) -> Vec<i16> {
    let (bars, chords, eighth) = match track {
        Track::GreenHollows => (&GREEN_HOLLOWS[..], &GH_CHORDS[..], 0.17f32),
        Track::Rimelands => (&RIMELANDS[..], &RL_CHORDS[..], 0.25f32),
        Track::Marble => (&MARBLE[..], &MB_CHORDS[..], 0.21f32),
        Track::OliveCoast => (&OLIVE_COAST[..], &OC_CHORDS[..], 0.19f32),
        Track::LotusHeights => (&LOTUS_HEIGHTS[..], &LH_CHORDS[..], 0.22f32),
        Track::GoldenRiver => (&GOLDEN_RIVER[..], &GR_CHORDS[..], 0.2f32),
        Track::CelestialCourt => (&CELESTIAL_COURT[..], &CC_CHORDS[..], 0.23f32),
        Track::SunriseIsles => (&SUNRISE_ISLES[..], &SI_CHORDS[..], 0.26f32),
        Track::SouthernReach => (&SOUTHERN_REACH[..], &SR_CHORDS[..], 0.3f32),
        Track::VineKingdoms => (&VINE_KINGDOMS[..], &VK_CHORDS[..], 0.18f32),
        Track::LongCloudIsles => (&LONG_CLOUD_ISLES[..], &LC_CHORDS[..], 0.3f32),
        Track::TwinRivers => (&TWIN_RIVERS[..], &TR_CHORDS[..], 0.22f32),
        Track::BroadLands => (&BROAD_LANDS[..], &BL_CHORDS[..], 0.34f32),
    };
    let bar_len = 6.0 * eighth;
    let total = (bars.len() as f32 * bar_len * RATE as f32) as usize;
    let (mut lead, mut bass, mut arp) = (Voice::new(total), Voice::new(total), Voice::new(total));
    for (b, notes) in bars.iter().enumerate() {
        let t0 = b as f32 * bar_len;
        let mut at = 0.0;
        for &(n, len) in notes.iter() {
            let d = len as f32 * eighth;
            lead.note(t0 + at, d * 0.94, hz(n), 0.5, Kind::Flute);
            at += d;
        }
        let (root, minor) = chords[b];
        // the bass lands on the first and fourth eighths, root then fifth below
        bass.note(t0, eighth * 2.6, hz(root), 0.42, Kind::Bass);
        bass.note(t0 + 3.0 * eighth, eighth * 2.6, hz(root + 7 - 12), 0.34, Kind::Bass);
        // a rocking figure of chord notes between the bass notes
        let third = if minor { 3 } else { 4 };
        let tones = [root + 12, root + 12 + third, root + 19];
        for (slot, k) in [(1usize, 1usize), (2, 2), (4, 1), (5, 2)] {
            arp.note(t0 + slot as f32 * eighth, eighth * 1.5, hz(tones[k]), 0.2, Kind::Pluck);
        }
    }
    // a touch of echo on the lead makes the room sound bigger; the tail wraps round so the loop is seamless
    let delay = (eighth * 3.0 * RATE as f32) as usize;
    let mut mix: Vec<f32> = (0..total).map(|i| lead.samples[i] + bass.samples[i] + arp.samples[i]).collect();
    for i in 0..total {
        mix[(i + delay) % total] += lead.samples[i] * 0.22;
        mix[(i + 2 * delay) % total] += lead.samples[i] * 0.1;
    }
    let peak = mix.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(1e-3);
    mix.iter().map(|v| (v / peak * 0.8 * 32767.0) as i16).collect()
}

/// The druid's flute tune: exactly `TUNE_SECS` long, so that it loops cleanly while a key is held.
pub fn render_flute() -> Vec<i16> {
    // (MIDI note, beats): a slow, winding phrase in D dorian that comes to rest on the tonic
    const TUNE: [(u8, f32); 15] = [
        (74, 1.0),
        (77, 1.0),
        (81, 2.0),
        (79, 1.0),
        (77, 1.0),
        (74, 2.0),
        (76, 1.0),
        (77, 1.0),
        (81, 1.0),
        (84, 1.0),
        (81, 2.0),
        (79, 1.0),
        (77, 1.0),
        (76, 1.0),
        (74, 3.0),
    ];
    let beat = crate::druid::TUNE_SECS / 20.0;
    let total = (crate::druid::TUNE_SECS * RATE as f32) as usize;
    let mut lead = Voice::new(total);
    let mut at = 0.0;
    for (n, b) in TUNE {
        lead.note(at, b * beat * 0.92, hz(n), 0.6, Kind::Flute);
        // a soft low drone under the phrase gives the tone some body
        lead.note(at, b * beat * 0.92, hz(n - 12), 0.12, Kind::Flute);
        at += b * beat;
    }
    let delay = (beat * 1.5 * RATE as f32) as usize;
    let mut mix = lead.samples.clone();
    for i in 0..total {
        mix[(i + delay) % total] += lead.samples[i] * 0.25;
    }
    let peak = mix.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(1e-3);
    mix.iter().map(|v| (v / peak * 0.85 * 32767.0) as i16).collect()
}

/// Wrap mono 16-bit samples in a WAV file.
pub fn wav(samples: &[i16]) -> Vec<u8> {
    let data = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// Plays the tune that fits the room and fades it in, out and between clusters.
pub struct Player {
    /// One sound per track, in the order of `Track::ALL`.
    sounds: Vec<Option<Sound>>,
    flute: Option<Sound>,
    flute_on: bool,
    now: Option<Track>,
    volume: f32,
    /// The volume last sent to the mixer, so that a steady tune sends nothing.
    sent: f32,
}

impl Player {
    /// A player that makes no sound (until the real one is loaded).
    pub fn silent() -> Player {
        Player { sounds: Vec::new(), flute: None, flute_on: false, now: None, volume: 0.0, sent: -1.0 }
    }

    pub async fn load() -> Player {
        let mut sounds = Vec::new();
        for track in Track::ALL {
            sounds.push(load_sound_from_bytes(&wav(&render(track))).await.ok());
        }
        let flute = load_sound_from_bytes(&wav(&render_flute())).await.ok();
        Player { sounds, flute, flute_on: false, now: None, volume: 0.0, sent: -1.0 }
    }

    /// Start or stop the flute (it loops while on). It is heard at a fixed volume, whatever the music is set to.
    pub fn flute(&mut self, on: bool) {
        if on == self.flute_on {
            return;
        }
        self.flute_on = on;
        if let Some(s) = &self.flute {
            if on {
                play_sound(s, PlaySoundParams { looped: true, volume: 0.8 });
            } else {
                stop_sound(s);
            }
        }
    }

    fn sound(&self, t: Track) -> Option<&Sound> {
        let i = Track::ALL.iter().position(|&x| x == t)?;
        self.sounds.get(i)?.as_ref()
    }

    /// Call every frame with the track wanted (if any) and the volume the player chose (0 to 1).
    pub fn update(&mut self, want: Option<Track>, level: f32, dt: f32) {
        let want = if level > 0.0 { want } else { None };
        if self.now != want {
            // fade the old tune out, then switch
            self.volume = (self.volume - dt / 0.8).max(0.0);
            if let Some(old) = self.now.and_then(|t| self.sound(t)) {
                set_sound_volume(old, self.volume * level);
            }
            self.sent = -1.0;
            if self.volume > 0.0 {
                return;
            }
            if let Some(old) = self.now.and_then(|t| self.sound(t)) {
                stop_sound(old);
            }
            self.now = want;
            if let Some(s) = want.and_then(|t| self.sound(t)) {
                play_sound(s, PlaySoundParams { looped: true, volume: 0.0 });
            }
        } else if want.is_some() {
            self.volume = (self.volume + dt / 1.5).min(1.0);
            let v = self.volume * level;
            if (v - self.sent).abs() > 0.004 {
                if let Some(s) = want.and_then(|t| self.sound(t)) {
                    set_sound_volume(s, v);
                    self.sent = v;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `BN_WAV=/tmp/tune.wav cargo test dump_tune` writes the tune for listening to.
    #[test]
    fn dump_tune() {
        if let Ok(path) = std::env::var("BN_WAV") {
            std::fs::write(path, wav(&render(Track::GreenHollows))).unwrap();
        }
    }
}
