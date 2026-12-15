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
}

/// The tune for a room, if its cluster has one yet.
pub fn track_for(room: usize) -> Option<Track> {
    match room {
        0..=3 => Some(Track::GreenHollows),
        4..=7 => Some(Track::Rimelands),
        8 | 11..=13 => Some(Track::Marble),
        _ => None,
    }
}

/// The frequency of a MIDI note.
fn hz(n: u8) -> f32 {
    440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
}

/// A note of the lead: pitch and length in eighth notes.
type N = (u8, u8);

/// The Green Hollows: a Dorian folk jig in D, sixteen bars of six eighth notes (6/8). Eight bars of the tune, then eight
/// that climb a little higher and come home.
const GREEN_HOLLOWS: [&[N]; 16] = [
    &[(62, 1), (65, 1), (69, 1), (74, 1), (72, 1), (69, 1)],
    &[(67, 1), (69, 1), (71, 1), (69, 1), (67, 1), (65, 1)],
    &[(62, 1), (65, 1), (69, 1), (74, 1), (76, 1), (77, 1)],
    &[(76, 1), (74, 1), (72, 1), (74, 3)],
    &[(62, 1), (65, 1), (69, 1), (74, 1), (72, 1), (69, 1)],
    &[(67, 1), (71, 1), (74, 1), (72, 1), (69, 1), (65, 1)],
    &[(64, 1), (67, 1), (69, 1), (72, 1), (71, 1), (69, 1)],
    &[(62, 6)],
    &[(69, 1), (74, 1), (77, 1), (81, 1), (77, 1), (74, 1)],
    &[(79, 1), (76, 1), (72, 1), (76, 1), (72, 1), (69, 1)],
    &[(77, 1), (74, 1), (71, 1), (74, 1), (71, 1), (67, 1)],
    &[(69, 1), (72, 1), (76, 1), (74, 3)],
    &[(69, 1), (74, 1), (77, 1), (81, 1), (77, 1), (74, 1)],
    &[(79, 1), (76, 1), (72, 1), (71, 1), (72, 1), (74, 1)],
    &[(76, 1), (72, 1), (69, 1), (67, 1), (69, 1), (71, 1)],
    &[(74, 3), (62, 3)],
];

/// The root of the chord under each bar (a MIDI note near the bottom of the bass range) and whether it is minor.
const GH_CHORDS: [(u8, bool); 16] = [
    (50, true),
    (55, false),
    (50, true),
    (57, true),
    (50, true),
    (55, false),
    (57, true),
    (50, true),
    (50, true),
    (52, false),
    (55, false),
    (57, true),
    (50, true),
    (52, false),
    (57, true),
    (50, true),
];

/// The Rimelands: a slow, modal tune in A (Aeolian), sixteen bars of six eighths, the long notes of a lyre over a hollow
/// fifth. The first eight bars state the tune, the second eight lift it a third and settle back on the tonic.
const RIMELANDS: [&[N]; 16] = [
    &[(69, 3), (72, 1), (71, 1), (69, 1)],
    &[(67, 3), (69, 3)],
    &[(64, 1), (67, 1), (69, 1), (72, 3)],
    &[(71, 3), (69, 3)],
    &[(69, 3), (72, 1), (74, 1), (76, 1)],
    &[(77, 3), (76, 1), (74, 1), (72, 1)],
    &[(74, 3), (72, 1), (71, 1), (69, 1)],
    &[(69, 6)],
    &[(76, 3), (76, 1), (74, 1), (72, 1)],
    &[(74, 3), (72, 3)],
    &[(72, 1), (74, 1), (76, 1), (79, 3)],
    &[(77, 3), (76, 3)],
    &[(74, 2), (72, 1), (71, 2), (69, 1)],
    &[(67, 3), (69, 1), (71, 1), (72, 1)],
    &[(71, 3), (67, 1), (69, 1), (71, 1)],
    &[(69, 6)],
];

/// The chord root under each bar of the Rimelands tune.
const RL_CHORDS: [(u8, bool); 16] = [
    (45, true),
    (43, false),
    (45, true),
    (40, true),
    (45, true),
    (41, false),
    (43, false),
    (45, true),
    (45, true),
    (43, false),
    (48, false),
    (41, false),
    (43, false),
    (48, false),
    (40, true),
    (45, true),
];

/// The Marble Dominion: a stately march in C major, sixteen bars of six eighths, a lead like a processional horn over
/// a plain bass. Eight bars state the theme, the second eight climb to the A and come home.
const MARBLE: [&[N]; 16] = [
    &[(72, 3), (76, 1), (74, 1), (72, 1)],
    &[(71, 3), (74, 3)],
    &[(72, 1), (74, 1), (76, 1), (79, 3)],
    &[(77, 3), (76, 3)],
    &[(76, 3), (79, 1), (77, 1), (76, 1)],
    &[(74, 3), (72, 1), (71, 1), (74, 1)],
    &[(72, 3), (69, 1), (71, 1), (72, 1)],
    &[(67, 6)],
    &[(79, 3), (79, 1), (77, 1), (76, 1)],
    &[(77, 3), (76, 3)],
    &[(76, 1), (77, 1), (79, 1), (81, 3)],
    &[(79, 3), (77, 3)],
    &[(77, 2), (76, 1), (74, 2), (72, 1)],
    &[(74, 3), (72, 1), (71, 1), (74, 1)],
    &[(72, 3), (71, 1), (74, 1), (71, 1)],
    &[(72, 6)],
];

/// The chord root under each bar of the Marble tune.
const MB_CHORDS: [(u8, bool); 16] = [
    (48, false),
    (43, false),
    (48, false),
    (41, false),
    (48, false),
    (43, false),
    (45, true),
    (43, false),
    (48, false),
    (41, false),
    (45, true),
    (43, false),
    (41, false),
    (43, false),
    (43, false),
    (48, false),
];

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
    green_hollows: Option<Sound>,
    rimelands: Option<Sound>,
    marble: Option<Sound>,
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
        Player {
            green_hollows: None,
            rimelands: None,
            marble: None,
            flute: None,
            flute_on: false,
            now: None,
            volume: 0.0,
            sent: -1.0,
        }
    }

    pub async fn load() -> Player {
        let bytes = wav(&render(Track::GreenHollows));
        let green_hollows = load_sound_from_bytes(&bytes).await.ok();
        let rimelands = load_sound_from_bytes(&wav(&render(Track::Rimelands))).await.ok();
        let marble = load_sound_from_bytes(&wav(&render(Track::Marble))).await.ok();
        let flute = load_sound_from_bytes(&wav(&render_flute())).await.ok();
        Player { green_hollows, rimelands, marble, flute, flute_on: false, now: None, volume: 0.0, sent: -1.0 }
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
        match t {
            Track::GreenHollows => self.green_hollows.as_ref(),
            Track::Rimelands => self.rimelands.as_ref(),
            Track::Marble => self.marble.as_ref(),
        }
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

    #[test]
    fn the_tune_is_a_valid_looping_wav() {
        for track in [Track::GreenHollows, Track::Rimelands, Track::Marble] {
            let pcm = render(track);
            let secs = pcm.len() as f32 / RATE as f32;
            assert!((14.0..40.0).contains(&secs), "{secs} s");
            let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap();
            assert!(peak > 12_000 && peak < 30_000, "peak {peak}");
            // the loop point is continuous (the echo wraps round): no more than a high note moves between samples
            let jump = (pcm[0] as i32 - pcm[pcm.len() - 1] as i32).abs();
            assert!(jump < 9000, "jump of {jump} at the loop point");
            let w = wav(&pcm);
            assert_eq!(&w[..4], b"RIFF");
            assert_eq!(&w[8..16], b"WAVEfmt ");
            assert_eq!(w.len(), 44 + pcm.len() * 2);
            assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize, w.len() - 8);
        }
    }

    #[test]
    fn every_bar_adds_up_to_six_eighths() {
        for tune in [&GREEN_HOLLOWS, &RIMELANDS, &MARBLE] {
            for (i, bar) in tune.iter().enumerate() {
                assert_eq!(bar.iter().map(|n| n.1 as u32).sum::<u32>(), 6, "bar {i}");
            }
        }
        assert_eq!(GREEN_HOLLOWS.len(), GH_CHORDS.len());
        assert_eq!(RIMELANDS.len(), RL_CHORDS.len());
        assert_eq!(MARBLE.len(), MB_CHORDS.len());
    }

    #[test]
    fn only_the_finished_clusters_have_music() {
        assert_eq!(track_for(0), Some(Track::GreenHollows));
        assert_eq!(track_for(3), Some(Track::GreenHollows));
        assert_eq!(track_for(4), Some(Track::Rimelands));
        assert_eq!(track_for(7), Some(Track::Rimelands));
        assert_eq!(track_for(8), Some(Track::Marble));
        assert_eq!(track_for(11), Some(Track::Marble));
        assert_eq!(track_for(13), Some(Track::Marble));
        assert_eq!(track_for(9), None);
        assert_eq!(track_for(14), None);
    }

    /// `BN_WAV=/tmp/tune.wav cargo test dump_tune` writes the tune for listening to.
    #[test]
    fn dump_tune() {
        if let Ok(path) = std::env::var("BN_WAV") {
            std::fs::write(path, wav(&render(Track::GreenHollows))).unwrap();
        }
    }
}
