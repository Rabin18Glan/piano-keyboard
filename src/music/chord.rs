//! Real-time chord detection from a set of active MIDI notes.

use super::note::{MidiNote, PitchClass};

/// Recognized chord pattern defined as a 12-bit pitch-class interval mask relative to root.
struct ChordPattern {
    mask: u16,
    suffix: &'static str,
}

const fn intervals_mask(intervals: &[u8]) -> u16 {
    let mut mask = 0u16;
    let mut i = 0;
    while i < intervals.len() {
        mask |= 1u16 << (intervals[i] % 12);
        i += 1;
    }
    mask
}

/// Ordered from most specific / common jazz & pop voicings to basic triads and dyads.
const PATTERNS: &[ChordPattern] = &[
    // 7th chords
    ChordPattern {
        mask: intervals_mask(&[0, 4, 7, 11]),
        suffix: "maj7",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 3, 7, 10]),
        suffix: "m7",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 4, 7, 10]),
        suffix: "7",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 3, 6, 9]),
        suffix: "dim7",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 3, 6, 10]),
        suffix: "m7b5",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 3, 7, 11]),
        suffix: "mMaj7",
    },
    // Extended / 6th / add9
    ChordPattern {
        mask: intervals_mask(&[0, 2, 4, 7]),
        suffix: "add9",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 2, 3, 7]),
        suffix: "m(add9)",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 4, 7, 9]),
        suffix: "6",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 3, 7, 9]),
        suffix: "m6",
    },
    // Triads
    ChordPattern {
        mask: intervals_mask(&[0, 4, 7]),
        suffix: "Maj",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 3, 7]),
        suffix: "min",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 3, 6]),
        suffix: "dim",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 4, 8]),
        suffix: "aug",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 5, 7]),
        suffix: "sus4",
    },
    ChordPattern {
        mask: intervals_mask(&[0, 2, 7]),
        suffix: "sus2",
    },
    // Power chord
    ChordPattern {
        mask: intervals_mask(&[0, 7]),
        suffix: "5",
    },
];

/// Identify a chord symbol from the currently sounding `MidiNote`s.
///
/// Prefers root-position matches (bass note == chord root) before inversions
/// (which are formatted with slash bass notation, e.g., `"C Maj/E"`).
pub fn detect_chord(notes: &[MidiNote]) -> Option<String> {
    if notes.len() < 2 {
        return None;
    }

    let bass = *notes.iter().min()?;
    let bass_pc = bass.pitch_class().semitone();

    let mut pc_mask = 0u16;
    for &note in notes {
        pc_mask |= 1u16 << note.pitch_class().semitone();
    }

    // Only octaves of the same pitch class.
    if pc_mask.count_ones() < 2 {
        return None;
    }

    // 1. Try root-position match anchored on the bass note first.
    let bass_relative = rotate_mask_right(pc_mask, bass_pc);
    if let Some(pattern) = PATTERNS.iter().find(|p| p.mask == bass_relative) {
        return Some(format!("{} {}", bass.pitch_class().name(), pattern.suffix));
    }

    // 2. Try inversions across the other present pitch classes.
    for candidate_root in 0u8..12 {
        if candidate_root == bass_pc || (pc_mask & (1u16 << candidate_root)) == 0 {
            continue;
        }
        let relative = rotate_mask_right(pc_mask, candidate_root);
        if let Some(pattern) = PATTERNS.iter().find(|p| p.mask == relative) {
            let root_name = PitchClass::from_semitone(candidate_root).name();
            let bass_name = bass.pitch_class().name();
            return Some(format!("{} {}/{}", root_name, pattern.suffix, bass_name));
        }
    }

    None
}

/// Rotate a 12-bit pitch-class bitmask right by `shift` semitones.
const fn rotate_mask_right(mask: u16, shift: u8) -> u16 {
    let s = shift % 12;
    let low = mask >> s;
    let high = (mask << (12 - s)) & 0x0FFF;
    low | high
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_c_major_and_inversions() {
        let c_maj = [MidiNote::new(60), MidiNote::new(64), MidiNote::new(67)];
        assert_eq!(detect_chord(&c_maj).as_deref(), Some("C Maj"));

        let c_maj_inv = [MidiNote::new(64), MidiNote::new(67), MidiNote::new(72)];
        assert_eq!(detect_chord(&c_maj_inv).as_deref(), Some("C Maj/E"));
    }

    #[test]
    fn detects_a_minor_7() {
        let am7 = [
            MidiNote::new(57),
            MidiNote::new(60),
            MidiNote::new(64),
            MidiNote::new(67),
        ];
        assert_eq!(detect_chord(&am7).as_deref(), Some("A m7"));
    }
}
