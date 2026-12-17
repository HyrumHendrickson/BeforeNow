//! The tunes: each cluster's lead, sixteen bars of (MIDI note, eighth notes), and its chords, one a bar (root, minor).

/// A note of the lead: pitch and length in eighth notes.
pub(super) type N = (u8, u8);

/// The Green Hollows: a Dorian folk jig in D, sixteen bars of six eighth notes (6/8). Eight bars of the tune, then eight
/// that climb a little higher and come home.
pub(super) const GREEN_HOLLOWS: [&[N]; 16] = [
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
pub(super) const GH_CHORDS: [(u8, bool); 16] = [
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
pub(super) const RIMELANDS: [&[N]; 16] = [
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
pub(super) const RL_CHORDS: [(u8, bool); 16] = [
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
pub(super) const MARBLE: [&[N]; 16] = [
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
pub(super) const MB_CHORDS: [(u8, bool); 16] = [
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
pub(super) const OLIVE_COAST: [&[N]; 16] = [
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
pub(super) const OC_CHORDS: [(u8, bool); 16] = [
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
pub(super) const LOTUS_HEIGHTS: [&[N]; 16] = [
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
pub(super) const LH_CHORDS: [(u8, bool); 16] = [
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
pub(super) const GOLDEN_RIVER: [&[N]; 16] = [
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
pub(super) const GR_CHORDS: [(u8, bool); 16] = [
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
pub(super) const CELESTIAL_COURT: [&[N]; 16] = [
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
pub(super) const CC_CHORDS: [(u8, bool); 16] = [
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
pub(super) const SUNRISE_ISLES: [&[N]; 16] = [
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
pub(super) const SI_CHORDS: [(u8, bool); 16] = [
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
pub(super) const SOUTHERN_REACH: [&[N]; 16] = [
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
pub(super) const SR_CHORDS: [(u8, bool); 16] = [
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
pub(super) const VINE_KINGDOMS: [&[N]; 16] = [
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
pub(super) const VK_CHORDS: [(u8, bool); 16] = [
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
pub(super) const LONG_CLOUD_ISLES: [&[N]; 16] = [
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
pub(super) const LC_CHORDS: [(u8, bool); 16] = [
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
pub(super) const TWIN_RIVERS: [&[N]; 16] = [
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
pub(super) const TR_CHORDS: [(u8, bool); 16] = [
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
pub(super) const BROAD_LANDS: [&[N]; 16] = [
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
pub(super) const BL_CHORDS: [(u8, bool); 16] = [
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
