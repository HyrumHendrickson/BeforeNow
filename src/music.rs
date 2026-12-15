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

/// The tune for a room, if its cluster has one yet.
pub fn track_for(room: usize) -> Option<Track> {
    match room {
        0..=3 => Some(Track::GreenHollows),
        4..=7 => Some(Track::Rimelands),
        8 | 11..=13 => Some(Track::Marble),
        9 | 14..=16 | 45 | 46 => Some(Track::OliveCoast),
        10 | 21..=23 => Some(Track::LotusHeights),
        17..=20 | 47 => Some(Track::GoldenRiver),
        24..=27 => Some(Track::CelestialCourt),
        28..=31 => Some(Track::SunriseIsles),
        32..=35 => Some(Track::SouthernReach),
        36..=39 => Some(Track::VineKingdoms),
        40..=44 => Some(Track::LongCloudIsles),
        48..=51 => Some(Track::TwinRivers),
        52..=55 => Some(Track::BroadLands),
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

/// The Olive Coast: a dance in A Phrygian dominant (A B-flat C-sharp D E F G), sixteen bars of six eighths, a reedy lead
/// over a drone bass with the flat second leaning on the tonic. Eight bars state the tune; the second eight climb to the
/// high A and settle back home.
const OLIVE_COAST: [&[N]; 16] = [
    &[(69, 3), (73, 1), (74, 1), (73, 1)],
    &[(70, 3), (69, 3)],
    &[(70, 1), (73, 1), (77, 1), (76, 3)],
    &[(74, 2), (73, 1), (70, 1), (69, 2)],
    &[(67, 3), (70, 1), (69, 1), (67, 1)],
    &[(65, 3), (69, 3)],
    &[(76, 2), (74, 1), (73, 1), (70, 1), (73, 1)],
    &[(69, 6)],
    &[(81, 3), (81, 1), (79, 1), (77, 1)],
    &[(77, 3), (76, 1), (74, 1), (73, 1)],
    &[(73, 1), (74, 1), (76, 1), (81, 3)],
    &[(79, 3), (77, 3)],
    &[(77, 2), (76, 1), (74, 2), (73, 1)],
    &[(76, 3), (74, 1), (73, 1), (70, 1)],
    &[(74, 3), (73, 1), (70, 1), (73, 1)],
    &[(69, 6)],
];

/// The chord root under each bar of the Olive Coast tune.
const OC_CHORDS: [(u8, bool); 16] = [
    (45, false),
    (46, false),
    (45, false),
    (46, false),
    (43, true),
    (41, false),
    (40, false),
    (45, false),
    (45, false),
    (46, false),
    (45, false),
    (43, true),
    (41, false),
    (40, false),
    (46, false),
    (45, false),
];

/// The Lotus Heights: a slow raga-like dance in D with a flat second and a flat sixth (D E-flat F-sharp G A B-flat
/// C-sharp), sixteen bars of six eighths over a drone. Eight bars climb through the lower register, the next eight
/// begin an octave up and settle back onto the drone.
const LOTUS_HEIGHTS: [&[N]; 16] = [
    &[(62, 3), (63, 1), (66, 1), (67, 1)],
    &[(69, 3), (67, 1), (66, 1), (63, 1)],
    &[(66, 2), (67, 1), (69, 2), (70, 1)],
    &[(69, 3), (67, 3)],
    &[(62, 1), (63, 1), (66, 1), (69, 3)],
    &[(70, 3), (69, 1), (67, 1), (66, 1)],
    &[(67, 2), (66, 1), (63, 2), (62, 1)],
    &[(62, 6)],
    &[(74, 3), (75, 1), (78, 1), (79, 1)],
    &[(81, 3), (79, 1), (78, 1), (75, 1)],
    &[(78, 2), (79, 1), (81, 2), (79, 1)],
    &[(78, 3), (75, 3)],
    &[(74, 1), (75, 1), (78, 1), (81, 3)],
    &[(79, 3), (78, 1), (75, 1), (74, 1)],
    &[(75, 2), (74, 1), (73, 2), (70, 1)],
    &[(62, 6)],
];

/// The chord root under each bar of the Lotus Heights tune.
const LH_CHORDS: [(u8, bool); 16] = [
    (38, false),
    (38, false),
    (39, false),
    (43, true),
    (38, false),
    (43, true),
    (39, false),
    (38, false),
    (38, false),
    (45, false),
    (39, false),
    (43, true),
    (38, false),
    (45, false),
    (39, false),
    (38, false),
];

/// The Golden River: a measured, stately walk in A Phrygian dominant (A B-flat C-sharp D E F G), sixteen bars of six
/// eighths. The first eight bars answer each other in two-bar calls; the last eight climb an octave and come to rest on
/// the tonic.
const GOLDEN_RIVER: [&[N]; 16] = [
    &[(69, 3), (70, 1), (73, 1), (70, 1)],
    &[(69, 2), (68, 1), (69, 3)],
    &[(73, 3), (74, 1), (76, 1), (74, 1)],
    &[(73, 2), (70, 1), (69, 3)],
    &[(70, 2), (73, 1), (76, 3)],
    &[(77, 3), (76, 1), (74, 1), (73, 1)],
    &[(74, 2), (73, 1), (70, 2), (69, 1)],
    &[(69, 6)],
    &[(81, 3), (82, 1), (85, 1), (82, 1)],
    &[(81, 2), (79, 1), (81, 3)],
    &[(85, 3), (86, 1), (88, 1), (86, 1)],
    &[(85, 2), (82, 1), (81, 3)],
    &[(82, 2), (85, 1), (88, 3)],
    &[(89, 3), (88, 1), (86, 1), (85, 1)],
    &[(86, 2), (85, 1), (82, 2), (81, 1)],
    &[(69, 6)],
];

/// The chord root under each bar of the Golden River tune.
const GR_CHORDS: [(u8, bool); 16] = [
    (45, false),
    (45, false),
    (50, false),
    (45, false),
    (46, false),
    (50, false),
    (46, false),
    (45, false),
    (45, false),
    (45, false),
    (50, false),
    (45, false),
    (46, false),
    (50, false),
    (46, false),
    (45, false),
];

/// The Celestial Court: an unhurried pentatonic melody in D (D E F-sharp A B), sixteen bars of six eighths. Wide leaps
/// answer step-wise phrases; the second half sings an octave higher and comes home to the tonic.
const CELESTIAL_COURT: [&[N]; 16] = [
    &[(62, 3), (66, 1), (69, 2)],
    &[(71, 3), (69, 1), (66, 2)],
    &[(64, 2), (66, 1), (69, 3)],
    &[(66, 3), (64, 1), (62, 2)],
    &[(69, 2), (71, 1), (74, 3)],
    &[(73, 2), (71, 1), (69, 3)],
    &[(66, 2), (64, 1), (62, 1), (64, 1), (66, 1)],
    &[(62, 6)],
    &[(74, 3), (78, 1), (81, 2)],
    &[(83, 3), (81, 1), (78, 2)],
    &[(76, 2), (78, 1), (81, 3)],
    &[(78, 3), (76, 1), (74, 2)],
    &[(81, 2), (83, 1), (86, 3)],
    &[(85, 2), (83, 1), (81, 3)],
    &[(78, 2), (76, 1), (74, 1), (76, 1), (78, 1)],
    &[(62, 6)],
];

/// The chord root under each bar of the Celestial Court tune.
const CC_CHORDS: [(u8, bool); 16] = [
    (38, false),
    (43, false),
    (45, false),
    (38, false),
    (47, false),
    (45, false),
    (43, false),
    (38, false),
    (38, false),
    (43, false),
    (45, false),
    (38, false),
    (47, false),
    (45, false),
    (43, false),
    (38, false),
];

/// The Sunrise Isles: a spare, drifting melody in the in-sen scale on D (D E-flat G A B-flat), sixteen bars of six eighths
/// with long rests in the phrase. The second half lifts an octave and settles back to the tonic.
const SUNRISE_ISLES: [&[N]; 16] = [
    &[(62, 4), (63, 2)],
    &[(67, 3), (69, 3)],
    &[(70, 4), (69, 2)],
    &[(67, 6)],
    &[(69, 2), (67, 2), (63, 2)],
    &[(62, 3), (63, 1), (67, 2)],
    &[(69, 3), (67, 1), (63, 2)],
    &[(62, 6)],
    &[(74, 4), (75, 2)],
    &[(79, 3), (81, 3)],
    &[(82, 4), (81, 2)],
    &[(79, 6)],
    &[(81, 2), (79, 2), (75, 2)],
    &[(74, 3), (75, 1), (79, 2)],
    &[(81, 3), (79, 1), (75, 2)],
    &[(62, 6)],
];

/// The chord root under each bar of the Sunrise Isles tune.
const SI_CHORDS: [(u8, bool); 16] = [
    (38, false),
    (38, false),
    (43, false),
    (38, false),
    (46, false),
    (38, false),
    (43, false),
    (38, false),
    (38, false),
    (38, false),
    (43, false),
    (38, false),
    (46, false),
    (38, false),
    (43, false),
    (38, false),
];

/// The Southern Reach: a slow, open call-and-answer in a pentatonic minor on A (A C D E G), sixteen bars of six eighths
/// over a drone, the lead leaving long silences like the country between. The second half climbs an octave.
const SOUTHERN_REACH: [&[N]; 16] = [
    &[(57, 4), (60, 2)],
    &[(62, 3), (60, 3)],
    &[(64, 4), (62, 2)],
    &[(60, 3), (57, 3)],
    &[(55, 2), (57, 2), (60, 2)],
    &[(62, 4), (64, 2)],
    &[(67, 3), (64, 1), (62, 2)],
    &[(57, 6)],
    &[(69, 4), (72, 2)],
    &[(74, 3), (72, 3)],
    &[(76, 4), (74, 2)],
    &[(72, 3), (69, 3)],
    &[(67, 2), (69, 2), (72, 2)],
    &[(74, 4), (76, 2)],
    &[(79, 3), (76, 1), (74, 2)],
    &[(57, 6)],
];

/// The chord root under each bar of the Southern Reach tune: a drone on the tonic with a fifth below it.
const SR_CHORDS: [(u8, bool); 16] = [
    (45, false),
    (45, false),
    (40, false),
    (45, false),
    (43, false),
    (45, false),
    (40, false),
    (45, false),
    (45, false),
    (45, false),
    (40, false),
    (45, false),
    (43, false),
    (45, false),
    (40, false),
    (45, false),
];

/// The Vine Kingdoms: a rolling, rhythmic tune in E Phrygian (E F G A B C D), sixteen bars of six eighths, built on a
/// repeating figure that the second half takes up an octave higher. A drone on E with a flat second below it.
const VINE_KINGDOMS: [&[N]; 16] = [
    &[(64, 1), (64, 1), (67, 1), (65, 1), (64, 1), (60, 1)],
    &[(62, 1), (64, 2), (60, 1), (59, 2)],
    &[(64, 1), (64, 1), (67, 1), (69, 1), (67, 1), (65, 1)],
    &[(64, 3), (59, 3)],
    &[(65, 1), (65, 1), (69, 1), (67, 1), (65, 1), (64, 1)],
    &[(62, 1), (64, 2), (65, 1), (67, 2)],
    &[(69, 1), (67, 1), (65, 1), (64, 1), (62, 1), (60, 1)],
    &[(64, 6)],
    &[(76, 1), (76, 1), (79, 1), (77, 1), (76, 1), (72, 1)],
    &[(74, 1), (76, 2), (72, 1), (71, 2)],
    &[(76, 1), (76, 1), (79, 1), (81, 1), (79, 1), (77, 1)],
    &[(76, 3), (71, 3)],
    &[(77, 1), (77, 1), (81, 1), (79, 1), (77, 1), (76, 1)],
    &[(74, 1), (76, 2), (77, 1), (79, 2)],
    &[(81, 1), (79, 1), (77, 1), (76, 1), (74, 1), (72, 1)],
    &[(64, 6)],
];

/// The chord root under each bar of the Vine Kingdoms tune.
const VK_CHORDS: [(u8, bool); 16] = [
    (40, false),
    (41, false),
    (40, false),
    (40, false),
    (41, false),
    (40, false),
    (45, false),
    (40, false),
    (40, false),
    (41, false),
    (40, false),
    (40, false),
    (41, false),
    (40, false),
    (45, false),
    (40, false),
];

/// The Long Cloud Isles: a slow, swaying tune in G major pentatonic (G A B D E), sixteen bars of six eighths, rocking
/// like a canoe on a long swell; the second half sings the first an octave higher.
const LONG_CLOUD_ISLES: [&[N]; 16] = [
    &[(67, 2), (71, 1), (74, 2), (71, 1)],
    &[(69, 3), (67, 1), (64, 2)],
    &[(67, 2), (71, 1), (74, 2), (76, 1)],
    &[(74, 3), (71, 3)],
    &[(69, 2), (74, 1), (76, 2), (74, 1)],
    &[(71, 3), (69, 1), (67, 2)],
    &[(64, 2), (67, 1), (69, 2), (71, 1)],
    &[(67, 6)],
    &[(79, 2), (83, 1), (86, 2), (83, 1)],
    &[(81, 3), (79, 1), (76, 2)],
    &[(79, 2), (83, 1), (86, 2), (88, 1)],
    &[(86, 3), (83, 3)],
    &[(81, 2), (86, 1), (88, 2), (86, 1)],
    &[(83, 3), (81, 1), (79, 2)],
    &[(76, 2), (79, 1), (81, 2), (83, 1)],
    &[(79, 6)],
];

/// The chord root under each bar of the Long Cloud Isles tune.
const LC_CHORDS: [(u8, bool); 16] = [
    (43, false),
    (45, true),
    (43, false),
    (43, false),
    (45, true),
    (43, false),
    (40, true),
    (43, false),
    (43, false),
    (45, true),
    (43, false),
    (43, false),
    (45, true),
    (43, false),
    (40, true),
    (43, false),
];

/// Twin Rivers: a winding, ornamented tune in D Hijaz (D Eb F# G A Bb C), sixteen bars of six eighths, circling the
/// augmented second between Eb and F#; the second half climbs an octave.
const TWIN_RIVERS: [&[N]; 16] = [
    &[(62, 2), (63, 1), (66, 2), (63, 1)],
    &[(62, 1), (63, 1), (66, 1), (67, 2), (66, 1)],
    &[(69, 2), (67, 1), (66, 2), (63, 1)],
    &[(62, 3), (57, 3)],
    &[(62, 2), (63, 1), (66, 2), (67, 1)],
    &[(69, 1), (70, 1), (69, 1), (67, 2), (66, 1)],
    &[(67, 2), (66, 1), (63, 2), (62, 1)],
    &[(62, 6)],
    &[(74, 2), (75, 1), (78, 2), (75, 1)],
    &[(74, 1), (75, 1), (78, 1), (79, 2), (78, 1)],
    &[(81, 2), (79, 1), (78, 2), (75, 1)],
    &[(74, 3), (69, 3)],
    &[(74, 2), (75, 1), (78, 2), (79, 1)],
    &[(81, 1), (82, 1), (81, 1), (79, 2), (78, 1)],
    &[(79, 2), (78, 1), (75, 2), (74, 1)],
    &[(62, 6)],
];

/// The chord root under each bar of the Twin Rivers tune.
const TR_CHORDS: [(u8, bool); 16] = [
    (38, false),
    (38, false),
    (43, true),
    (38, false),
    (38, false),
    (43, true),
    (39, false),
    (38, false),
    (38, false),
    (38, false),
    (43, true),
    (38, false),
    (38, false),
    (43, true),
    (39, false),
    (38, false),
];

/// The Broad Lands: a wide, slow tune in D minor pentatonic (D F G A C), sixteen bars of six eighths, long held notes
/// like a view over open country, answered an octave higher in the second half.
const BROAD_LANDS: [&[N]; 16] = [
    &[(62, 3), (65, 3)],
    &[(67, 2), (65, 1), (62, 3)],
    &[(69, 3), (67, 1), (65, 2)],
    &[(62, 6)],
    &[(65, 3), (67, 3)],
    &[(69, 2), (72, 1), (69, 3)],
    &[(67, 2), (65, 1), (62, 1), (60, 2)],
    &[(62, 6)],
    &[(74, 3), (77, 3)],
    &[(79, 2), (77, 1), (74, 3)],
    &[(81, 3), (79, 1), (77, 2)],
    &[(74, 6)],
    &[(77, 3), (79, 3)],
    &[(81, 2), (84, 1), (81, 3)],
    &[(79, 2), (77, 1), (74, 1), (72, 2)],
    &[(62, 6)],
];

/// The chord root under each bar of the Broad Lands tune.
const BL_CHORDS: [(u8, bool); 16] = [
    (38, true),
    (38, true),
    (43, false),
    (38, true),
    (46, false),
    (45, true),
    (43, false),
    (38, true),
    (38, true),
    (38, true),
    (43, false),
    (38, true),
    (46, false),
    (45, true),
    (43, false),
    (38, true),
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

    #[test]
    fn the_tune_is_a_valid_looping_wav() {
        for track in Track::ALL {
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
        for tune in [
            &GREEN_HOLLOWS,
            &RIMELANDS,
            &MARBLE,
            &OLIVE_COAST,
            &LOTUS_HEIGHTS,
            &GOLDEN_RIVER,
            &CELESTIAL_COURT,
            &SUNRISE_ISLES,
            &SOUTHERN_REACH,
            &VINE_KINGDOMS,
            &LONG_CLOUD_ISLES,
            &TWIN_RIVERS,
            &BROAD_LANDS,
        ] {
            for (i, bar) in tune.iter().enumerate() {
                assert_eq!(bar.iter().map(|n| n.1 as u32).sum::<u32>(), 6, "bar {i}");
            }
        }
        assert_eq!(GREEN_HOLLOWS.len(), GH_CHORDS.len());
        assert_eq!(RIMELANDS.len(), RL_CHORDS.len());
        assert_eq!(MARBLE.len(), MB_CHORDS.len());
        assert_eq!(OLIVE_COAST.len(), OC_CHORDS.len());
        assert_eq!(LOTUS_HEIGHTS.len(), LH_CHORDS.len());
        assert_eq!(GOLDEN_RIVER.len(), GR_CHORDS.len());
        assert_eq!(CELESTIAL_COURT.len(), CC_CHORDS.len());
        assert_eq!(SUNRISE_ISLES.len(), SI_CHORDS.len());
        assert_eq!(SOUTHERN_REACH.len(), SR_CHORDS.len());
        assert_eq!(VINE_KINGDOMS.len(), VK_CHORDS.len());
        assert_eq!(LONG_CLOUD_ISLES.len(), LC_CHORDS.len());
        assert_eq!(TWIN_RIVERS.len(), TR_CHORDS.len());
        assert_eq!(BROAD_LANDS.len(), BL_CHORDS.len());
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
        assert_eq!(track_for(9), Some(Track::OliveCoast));
        assert_eq!(track_for(16), Some(Track::OliveCoast));
        assert_eq!(track_for(46), Some(Track::OliveCoast));
        assert_eq!(track_for(10), Some(Track::LotusHeights));
        assert_eq!(track_for(23), Some(Track::LotusHeights));
        assert_eq!(track_for(24), Some(Track::CelestialCourt));
        assert_eq!(track_for(28), Some(Track::SunriseIsles));
        assert_eq!(track_for(32), Some(Track::SouthernReach));
        assert_eq!(track_for(36), Some(Track::VineKingdoms));
        assert_eq!(track_for(40), Some(Track::LongCloudIsles));
        assert_eq!(track_for(48), Some(Track::TwinRivers));
        assert_eq!(track_for(52), Some(Track::BroadLands));
        assert_eq!(track_for(56), None);
    }

    /// `BN_WAV=/tmp/tune.wav cargo test dump_tune` writes the tune for listening to.
    #[test]
    fn dump_tune() {
        if let Ok(path) = std::env::var("BN_WAV") {
            std::fs::write(path, wav(&render(Track::GreenHollows))).unwrap();
        }
    }
}
