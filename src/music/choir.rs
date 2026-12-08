//! Four-part SATB (Soprano, Alto, Tenor, Bass) choral voicing & scale harmonization.

use super::note::{MidiNote, PitchClass};
use super::scale::ChordVoicing;
use super::scale::{ScaleMode, build_relative_chords};

/// The four classical choral vocal sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChoirPart {
    Soprano,
    Alto,
    Tenor,
    Bass,
}

impl ChoirPart {
    pub const ALL: [Self; 4] = [Self::Soprano, Self::Alto, Self::Tenor, Self::Bass];

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Soprano => "S",
            Self::Alto => "A",
            Self::Tenor => "T",
            Self::Bass => "B",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Soprano => "Soprano",
            Self::Alto => "Alto",
            Self::Tenor => "Tenor",
            Self::Bass => "Bass",
        }
    }

    /// Standard vocal range `(min_midi, max_midi)` for each choral section.
    pub const fn midi_range(self) -> (u8, u8) {
        match self {
            Self::Bass => (40, 62),    // E2 .. D4
            Self::Tenor => (48, 67),   // C3 .. G4
            Self::Alto => (55, 74),    // G3 .. D5
            Self::Soprano => (60, 84), // C4 .. C6
        }
    }

    /// Ideal tessitura center pitch (biased so all 4 voices shine cleanly inside C3..C6).
    pub const fn ideal_center(self) -> i16 {
        match self {
            Self::Bass => 50,    // D3
            Self::Tenor => 58,   // A#3
            Self::Alto => 65,    // F4
            Self::Soprano => 72, // C5
        }
    }

    /// Stereo stage placement (`-1.0` left .. `+1.0` right) matching a concert choir seating plan.
    pub const fn stereo_pan(self) -> f32 {
        match self {
            Self::Soprano => -0.32,
            Self::Tenor => -0.14,
            Self::Bass => 0.16,
            Self::Alto => 0.30,
        }
    }

    /// Formant frequency multiplier giving each vocal section its natural vocal-tract timbre.
    pub const fn formant_scale(self) -> f32 {
        match self {
            Self::Soprano => 1.14,
            Self::Alto => 1.04,
            Self::Tenor => 0.94,
            Self::Bass => 0.85,
        }
    }

    /// Infer an appropriate vocal section from pitch register when playing unharmonized choir keys.
    pub const fn infer_from_note(note: MidiNote) -> Self {
        match note.raw() {
            0..=52 => Self::Bass,
            53..=60 => Self::Tenor,
            61..=68 => Self::Alto,
            _ => Self::Soprano,
        }
    }
}

/// Choir vowel timbre modeled via 3 vocal-tract formant resonances.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChoirVowel {
    Aah,
    Ooh,
    Ohh,
}

impl ChoirVowel {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Aah => "Aah",
            Self::Ooh => "Ooh",
            Self::Ohh => "Ohh",
        }
    }

    /// Three formant peaks `(center_hz, bandwidth_hz, gain_weight)`.
    pub const fn formants(self) -> [(f32, f32, f32); 3] {
        match self {
            Self::Aah => [
                (730.0, 140.0, 1.00),
                (1150.0, 180.0, 0.72),
                (2550.0, 260.0, 0.28),
            ],
            Self::Ooh => [
                (320.0, 100.0, 1.00),
                (860.0, 150.0, 0.48),
                (2250.0, 220.0, 0.14),
            ],
            Self::Ohh => [
                (500.0, 120.0, 1.00),
                (920.0, 160.0, 0.62),
                (2450.0, 240.0, 0.22),
            ],
        }
    }
}

/// Toggle mask controlling which of the 4 SATB choir sections are active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SatbMask {
    pub soprano: bool,
    pub alto: bool,
    pub tenor: bool,
    pub bass: bool,
}

impl Default for SatbMask {
    fn default() -> Self {
        Self::ALL_ON
    }
}

impl SatbMask {
    pub const ALL_ON: Self = Self {
        soprano: true,
        alto: true,
        tenor: true,
        bass: true,
    };

    pub const fn is_enabled(self, part: ChoirPart) -> bool {
        match part {
            ChoirPart::Soprano => self.soprano,
            ChoirPart::Alto => self.alto,
            ChoirPart::Tenor => self.tenor,
            ChoirPart::Bass => self.bass,
        }
    }

    pub fn toggle(&mut self, part: ChoirPart) {
        match part {
            ChoirPart::Soprano => self.soprano = !self.soprano,
            ChoirPart::Alto => self.alto = !self.alto,
            ChoirPart::Tenor => self.tenor = !self.tenor,
            ChoirPart::Bass => self.bass = !self.bass,
        }
    }

    pub const fn enabled_count(self) -> usize {
        self.soprano as usize + self.alto as usize + self.tenor as usize + self.bass as usize
    }
}

/// Complete 4-part SATB choral assignment for a single chord.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SatbVoicing {
    pub bass: MidiNote,
    pub tenor: MidiNote,
    pub alto: MidiNote,
    pub soprano: MidiNote,
}

impl SatbVoicing {
    #[allow(dead_code)]
    pub const fn note_for(self, part: ChoirPart) -> MidiNote {
        match part {
            ChoirPart::Soprano => self.soprano,
            ChoirPart::Alto => self.alto,
            ChoirPart::Tenor => self.tenor,
            ChoirPart::Bass => self.bass,
        }
    }

    /// Filter this 4-part voicing down to only the currently enabled choir sections.
    pub fn active_parts(self, mask: SatbMask) -> Vec<(MidiNote, ChoirPart)> {
        let mut out = Vec::with_capacity(4);
        if mask.bass {
            out.push((self.bass, ChoirPart::Bass));
        }
        if mask.tenor {
            out.push((self.tenor, ChoirPart::Tenor));
        }
        if mask.alto {
            out.push((self.alto, ChoirPart::Alto));
        }
        if mask.soprano {
            out.push((self.soprano, ChoirPart::Soprano));
        }
        out
    }
}

/// Generate a musically spaced 4-part SATB voicing for a diatonic chord degree (`0..8`)
/// within `(root, scale)`, optionally voice-led from `previous` and anchored near `base_octave`.
pub fn voice_degree_satb(
    root: PitchClass,
    scale: ScaleMode,
    degree: usize,
    use_seventh: bool,
    base_octave: i8,
    previous: Option<SatbVoicing>,
) -> SatbVoicing {
    let voicing_kind = if use_seventh {
        ChordVoicing::Seventh
    } else {
        ChordVoicing::Triad
    };
    let chords = build_relative_chords(root, scale, voicing_kind, base_octave);
    let chord = &chords[degree.min(chords.len().saturating_sub(1))];

    let chord_pcs: Vec<PitchClass> = chord.notes.iter().map(|n| n.pitch_class()).collect();
    let root_pc = chord_pcs.first().copied().unwrap_or(root);

    // Shift vocal centers gently if the user shifts the keyboard octave up/down.
    let octave_shift = (base_octave as i16 - 3) * 12;
    let bass_target = previous
        .map(|p| p.bass.raw() as i16)
        .unwrap_or(ChoirPart::Bass.ideal_center() + octave_shift)
        .clamp(40, 62);

    let bass = nearest_midi_for_pitch(root_pc, bass_target, 40, 62);

    // For octave VIII, bias soprano higher so the 8-chord scale ascends naturally to the octave.
    let soprano_boost = if degree == 7 { 5 } else { 0 };
    let tenor_target = previous
        .map(|p| p.tenor.raw() as i16)
        .unwrap_or(ChoirPart::Tenor.ideal_center() + octave_shift);
    let alto_target = previous
        .map(|p| p.alto.raw() as i16)
        .unwrap_or(ChoirPart::Alto.ideal_center() + octave_shift);
    let soprano_target = previous
        .map(|p| p.soprano.raw() as i16)
        .unwrap_or(ChoirPart::Soprano.ideal_center() + octave_shift + soprano_boost);

    let best = find_best_upper_voices(
        bass,
        &chord_pcs,
        tenor_target,
        alto_target,
        soprano_target,
        None,
    );

    best.unwrap_or_else(|| fallback_satb(bass, &chord_pcs))
}

/// Automatically harmonize a single melody note played on the keyboard into 4-part SATB
/// according to the active `(root, scale)`, anchoring the played note in the Soprano line.
pub fn harmonize_melody_satb(
    melody_note: MidiNote,
    root: PitchClass,
    scale: ScaleMode,
    use_seventh: bool,
    base_octave: i8,
) -> SatbVoicing {
    let voicing_kind = if use_seventh {
        ChordVoicing::Seventh
    } else {
        ChordVoicing::Triad
    };
    let chords = build_relative_chords(root, scale, voicing_kind, base_octave);
    let melody_pc = melody_note.pitch_class();

    // Classical choral harmonization priority: prefer primary chords (I, IV, V, vi) before ii, iii, vii°.
    const PRIORITY_DEGREES: [usize; 7] = [0, 3, 4, 5, 1, 2, 6];

    let chosen_pcs: Vec<PitchClass> = PRIORITY_DEGREES
        .iter()
        .filter_map(|&deg| chords.get(deg))
        .find(|ch| ch.notes.iter().any(|n| n.pitch_class() == melody_pc))
        .map(|ch| ch.notes.iter().map(|n| n.pitch_class()).collect())
        .unwrap_or_else(|| {
            // Non-diatonic passing tone: build a clean major triad rooted on the played pitch.
            vec![
                melody_pc,
                PitchClass::from_semitone(melody_pc.semitone() + 4),
                PitchClass::from_semitone(melody_pc.semitone() + 7),
            ]
        });

    let root_pc = chosen_pcs[0];
    // Ensure Soprano has comfortable room beneath it for Alto, Tenor, and Bass.
    let soprano = if melody_note.raw() < 60 {
        melody_note.transpose(12).unwrap_or(melody_note)
    } else {
        melody_note
    };

    let bass_max = soprano.raw().saturating_sub(14).clamp(40, 62);
    let bass_target = (soprano.raw() as i16 - 21).clamp(40, bass_max as i16);
    let bass = nearest_midi_for_pitch(root_pc, bass_target, 40, bass_max);

    let alto_target = (soprano.raw() as i16 - 5).max(52);
    let tenor_target = (soprano.raw() as i16 - 11).max(46);

    find_best_upper_voices(
        bass,
        &chosen_pcs,
        tenor_target,
        alto_target,
        soprano.raw() as i16,
        Some(soprano),
    )
    .unwrap_or_else(|| fallback_satb(bass, &chosen_pcs))
}

fn find_best_upper_voices(
    bass: MidiNote,
    chord_pcs: &[PitchClass],
    tenor_target: i16,
    alto_target: i16,
    soprano_target: i16,
    fixed_soprano: Option<MidiNote>,
) -> Option<SatbVoicing> {
    let required_mask = pitch_class_mask(chord_pcs);
    let bass_pc_bit = 1u16 << bass.pitch_class().semitone();

    let (t_min, t_max) = ChoirPart::Tenor.midi_range();
    let (a_min, a_max) = ChoirPart::Alto.midi_range();
    let (s_min, s_max) = ChoirPart::Soprano.midi_range();

    let tenors = candidate_notes_for_pcs(chord_pcs, t_min.max(bass.raw() + 3), t_max);
    let altos = candidate_notes_for_pcs(chord_pcs, a_min, a_max);
    let sopranos = match fixed_soprano {
        Some(s) => vec![s],
        None => candidate_notes_for_pcs(chord_pcs, s_min, s_max),
    };

    let mut best: Option<(i32, SatbVoicing)> = None;

    for &t in &tenors {
        for &a in &altos {
            if a.raw() <= t.raw() || (a.raw() - t.raw()) > 12 {
                continue;
            }
            for &s in &sopranos {
                if s.raw() <= a.raw() || (s.raw() - a.raw()) > 12 {
                    continue;
                }

                let covered = bass_pc_bit
                    | (1u16 << t.pitch_class().semitone())
                    | (1u16 << a.pitch_class().semitone())
                    | (1u16 << s.pitch_class().semitone());

                // Require full chord coverage (all 3 triad tones, or all 4 tones for 7th chords).
                if (covered & required_mask) != required_mask {
                    continue;
                }

                let mut cost = (t.raw() as i32 - tenor_target as i32).abs() * 2
                    + (a.raw() as i32 - alto_target as i32).abs() * 2
                    + (s.raw() as i32 - soprano_target as i32).abs() * 2;

                // Gently prefer doubling the root (classical SATB rule) over doubling the 3rd.
                if chord_pcs.len() == 3 {
                    let third_pc = chord_pcs[1];
                    let third_count = [bass, t, a, s]
                        .iter()
                        .filter(|n| n.pitch_class() == third_pc)
                        .count();
                    if third_count > 1 {
                        cost += 4;
                    }
                }

                // Prefer balanced spacing (avoid cramping two voices a minor 2nd apart).
                if (a.raw() - t.raw()) < 3 || (s.raw() - a.raw()) < 3 {
                    cost += 6;
                }

                let voicing = SatbVoicing {
                    bass,
                    tenor: t,
                    alto: a,
                    soprano: s,
                };

                if best.as_ref().is_none_or(|(best_cost, _)| cost < *best_cost) {
                    best = Some((cost, voicing));
                }
            }
        }
    }

    best.map(|(_, v)| v)
}

fn candidate_notes_for_pcs(pcs: &[PitchClass], min_midi: u8, max_midi: u8) -> Vec<MidiNote> {
    if min_midi > max_midi {
        return Vec::new();
    }
    let mask = pitch_class_mask(pcs);
    (min_midi..=max_midi)
        .filter(|&m| (mask & (1u16 << (m % 12))) != 0)
        .map(MidiNote::new)
        .collect()
}

fn nearest_midi_for_pitch(pc: PitchClass, target: i16, min_midi: u8, max_midi: u8) -> MidiNote {
    let mut best = MidiNote::new(min_midi);
    let mut best_dist = i16::MAX;
    for raw in min_midi..=max_midi {
        if raw % 12 == pc.semitone() {
            let dist = (raw as i16 - target).abs();
            if dist < best_dist {
                best_dist = dist;
                best = MidiNote::new(raw);
            }
        }
    }
    best
}

fn pitch_class_mask(pcs: &[PitchClass]) -> u16 {
    let mut mask = 0u16;
    for &pc in pcs {
        mask |= 1u16 << pc.semitone();
    }
    mask
}

fn fallback_satb(bass: MidiNote, chord_pcs: &[PitchClass]) -> SatbVoicing {
    let third_offset = chord_pcs
        .get(1)
        .map(|pc| ((pc.semitone() + 12 - bass.pitch_class().semitone()) % 12) as i16)
        .unwrap_or(4);
    let fifth_offset = chord_pcs
        .get(2)
        .map(|pc| ((pc.semitone() + 12 - bass.pitch_class().semitone()) % 12) as i16)
        .unwrap_or(7);

    let tenor = bass.transpose(fifth_offset).unwrap_or(bass);
    let alto = bass.transpose(12 + third_offset).unwrap_or(tenor);
    let soprano = bass.transpose(24).unwrap_or(alto);
    SatbVoicing {
        bass,
        tenor,
        alto,
        soprano,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_major_satb_degrees_obey_voice_order_spacing_and_chord_tones() {
        let mut prev = None;
        for degree in 0..8 {
            let v = voice_degree_satb(PitchClass::C, ScaleMode::Major, degree, false, 3, prev);
            assert!(v.bass < v.tenor && v.tenor < v.alto && v.alto < v.soprano);
            assert!(v.alto.raw() - v.tenor.raw() <= 12);
            assert!(v.soprano.raw() - v.alto.raw() <= 12);

            let chord =
                &build_relative_chords(PitchClass::C, ScaleMode::Major, ChordVoicing::Triad, 3)
                    [degree];
            let expected_mask = pitch_class_mask(
                &chord
                    .notes
                    .iter()
                    .map(|n| n.pitch_class())
                    .collect::<Vec<_>>(),
            );
            let actual_mask = pitch_class_mask(&[
                v.bass.pitch_class(),
                v.tenor.pitch_class(),
                v.alto.pitch_class(),
                v.soprano.pitch_class(),
            ]);
            assert_eq!(
                actual_mask, expected_mask,
                "degree {degree} must cover exact chord tones"
            );
            prev = Some(v);
        }
    }

    #[test]
    fn melody_harmonizer_anchors_soprano_and_voices_in_scale() {
        let e5 = MidiNote::from_pitch_and_octave(PitchClass::E, 5).unwrap();
        let v = harmonize_melody_satb(e5, PitchClass::C, ScaleMode::Major, false, 3);
        assert_eq!(v.soprano, e5);
        assert!(v.bass < v.tenor && v.tenor < v.alto && v.alto < v.soprano);
        for part in ChoirPart::ALL {
            assert!(ScaleMode::Major.contains_pitch(PitchClass::C, v.note_for(part).pitch_class()));
        }
    }
}
