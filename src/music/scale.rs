//! Diatonic / relative chord generation for any musical key and scale mode.

use super::note::{MidiNote, PitchClass};

/// Number of relative chords in the diatonic scale strip (`I` through octave `VIII`).
pub const RELATIVE_CHORD_COUNT: usize = 8;

/// All 12 chromatic pitch classes in ascending order for root selection.
pub const ALL_PITCH_CLASSES: [PitchClass; 12] = [
    PitchClass::C,
    PitchClass::CSharp,
    PitchClass::D,
    PitchClass::DSharp,
    PitchClass::E,
    PitchClass::F,
    PitchClass::FSharp,
    PitchClass::G,
    PitchClass::GSharp,
    PitchClass::A,
    PitchClass::ASharp,
    PitchClass::B,
];

/// Supported diatonic scale modes for relative chord harmonization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleMode {
    Major,
    Minor,
}

impl ScaleMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Major => "Major",
            Self::Minor => "Minor",
        }
    }

    /// Semitone offsets of the 8 scale degrees (`I` through octave `VIII`).
    pub const fn degree_semitones(self) -> [u8; RELATIVE_CHORD_COUNT] {
        match self {
            Self::Major => [0, 2, 4, 5, 7, 9, 11, 12],
            Self::Minor => [0, 2, 3, 5, 7, 8, 10, 12],
        }
    }

    /// Returns `true` if `pitch` belongs to this scale rooted at `root`.
    pub const fn contains_pitch(self, root: PitchClass, pitch: PitchClass) -> bool {
        let interval = (pitch.semitone() + 12 - root.semitone()) % 12;
        let degrees = self.degree_semitones();
        let mut i = 0;
        while i < 7 {
            if degrees[i] == interval {
                return true;
            }
            i += 1;
        }
        false
    }
}

/// Chord voicing richness options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordVoicing {
    /// Classic 3-note diatonic triad (`C`, `Dm`, `Em`, `F`, `G`, `Am`, `Bdim`, `C`).
    Triad,
    /// Diatonic 4-note seventh chords (`Cmaj7`, `Dm7`, `Em7`, `Fmaj7`, `G7`, `Am7`, `Bm7b5`).
    Seventh,
    /// Pianist open spread: bass root octave below + upper triad (`C3 + C4 E4 G4`).
    Spread,
}

impl ChordVoicing {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Triad => "Triad",
            Self::Seventh => "7th",
            Self::Spread => "Spread",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Triad => Self::Seventh,
            Self::Seventh => Self::Spread,
            Self::Spread => Self::Triad,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DegreeQuality {
    Major { major_seventh: bool },
    Minor,
    Diminished,
}

struct DegreeSpec {
    roman: &'static str,
    quality: DegreeQuality,
}

const MAJOR_SPECS: [DegreeSpec; RELATIVE_CHORD_COUNT] = [
    DegreeSpec {
        roman: "I",
        quality: DegreeQuality::Major {
            major_seventh: true,
        },
    },
    DegreeSpec {
        roman: "ii",
        quality: DegreeQuality::Minor,
    },
    DegreeSpec {
        roman: "iii",
        quality: DegreeQuality::Minor,
    },
    DegreeSpec {
        roman: "IV",
        quality: DegreeQuality::Major {
            major_seventh: true,
        },
    },
    DegreeSpec {
        roman: "V",
        quality: DegreeQuality::Major {
            major_seventh: false,
        },
    },
    DegreeSpec {
        roman: "vi",
        quality: DegreeQuality::Minor,
    },
    DegreeSpec {
        roman: "vii°",
        quality: DegreeQuality::Diminished,
    },
    DegreeSpec {
        roman: "VIII",
        quality: DegreeQuality::Major {
            major_seventh: true,
        },
    },
];

const MINOR_SPECS: [DegreeSpec; RELATIVE_CHORD_COUNT] = [
    DegreeSpec {
        roman: "i",
        quality: DegreeQuality::Minor,
    },
    DegreeSpec {
        roman: "ii°",
        quality: DegreeQuality::Diminished,
    },
    DegreeSpec {
        roman: "III",
        quality: DegreeQuality::Major {
            major_seventh: true,
        },
    },
    DegreeSpec {
        roman: "iv",
        quality: DegreeQuality::Minor,
    },
    DegreeSpec {
        roman: "v",
        quality: DegreeQuality::Minor,
    },
    DegreeSpec {
        roman: "VI",
        quality: DegreeQuality::Major {
            major_seventh: true,
        },
    },
    DegreeSpec {
        roman: "VII",
        quality: DegreeQuality::Major {
            major_seventh: false,
        },
    },
    DegreeSpec {
        roman: "viii",
        quality: DegreeQuality::Minor,
    },
];

/// A playable diatonic chord within a selected key and scale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiatonicChord {
    /// 0-based scale degree index (`0..8`).
    pub degree: usize,
    /// Roman numeral analysis (`"I"`, `"ii"`, `"vii°"`, `"VIII"`, etc.).
    pub roman: &'static str,
    /// Concise chord symbol (e.g., `"C"`, `"Dm"`, `"Em"`, `"Bdim"`, `"Cmaj7"`).
    pub symbol: String,
    /// Constituent MIDI notes to voice when this chord is played.
    pub notes: Vec<MidiNote>,
    /// Compact pitch-class readout (e.g., `"C · E · G"`).
    pub tone_summary: String,
}

/// Build the 8 relative diatonic chords (`I`..`VIII`) for `(root, scale, voicing)`
/// anchored cleanly inside the visible piano range starting at `base_octave`.
pub fn build_relative_chords(
    root: PitchClass,
    scale: ScaleMode,
    voicing: ChordVoicing,
    base_octave: i8,
) -> Vec<DiatonicChord> {
    // Anchor the chord root in the middle octave of the 3-octave display (`base_octave + 1`).
    let anchor_octave = (base_octave + 1).clamp(2, 5);
    let root_midi =
        MidiNote::from_pitch_and_octave(root, anchor_octave).unwrap_or(MidiNote::MIDDLE_C);

    let offsets = scale.degree_semitones();
    let specs = match scale {
        ScaleMode::Major => &MAJOR_SPECS,
        ScaleMode::Minor => &MINOR_SPECS,
    };

    (0..RELATIVE_CHORD_COUNT)
        .map(|degree| {
            let spec = &specs[degree];
            let chord_root = root_midi
                .transpose(offsets[degree] as i16)
                .unwrap_or(root_midi);
            let chord_root_pc = chord_root.pitch_class();

            let symbol = format_chord_symbol(chord_root_pc, spec.quality, voicing);
            let intervals: &[i16] = match (spec.quality, voicing) {
                (DegreeQuality::Major { .. }, ChordVoicing::Triad) => &[0, 4, 7],
                (DegreeQuality::Minor, ChordVoicing::Triad) => &[0, 3, 7],
                (DegreeQuality::Diminished, ChordVoicing::Triad) => &[0, 3, 6],

                (
                    DegreeQuality::Major {
                        major_seventh: true,
                    },
                    ChordVoicing::Seventh,
                ) => &[0, 4, 7, 11],
                (
                    DegreeQuality::Major {
                        major_seventh: false,
                    },
                    ChordVoicing::Seventh,
                ) => &[0, 4, 7, 10],
                (DegreeQuality::Minor, ChordVoicing::Seventh) => &[0, 3, 7, 10],
                (DegreeQuality::Diminished, ChordVoicing::Seventh) => &[0, 3, 6, 10],

                (DegreeQuality::Major { .. }, ChordVoicing::Spread) => &[-12, 0, 4, 7],
                (DegreeQuality::Minor, ChordVoicing::Spread) => &[-12, 0, 3, 7],
                (DegreeQuality::Diminished, ChordVoicing::Spread) => &[-12, 0, 3, 6],
            };

            let notes: Vec<MidiNote> = intervals
                .iter()
                .filter_map(|&semi| chord_root.transpose(semi))
                .collect();

            // Display unique upper triad/7th pitch names cleanly (skip duplicate bass octave).
            let tone_summary = intervals
                .iter()
                .filter(|&&semi| semi >= 0)
                .filter_map(|&semi| chord_root.transpose(semi))
                .map(|n| n.pitch_class().name())
                .collect::<Vec<_>>()
                .join(" · ");

            DiatonicChord {
                degree,
                roman: spec.roman,
                symbol,
                notes,
                tone_summary,
            }
        })
        .collect()
}

fn format_chord_symbol(root: PitchClass, quality: DegreeQuality, voicing: ChordVoicing) -> String {
    let suffix = match (quality, voicing) {
        (DegreeQuality::Major { .. }, ChordVoicing::Triad | ChordVoicing::Spread) => "",
        (DegreeQuality::Minor, ChordVoicing::Triad | ChordVoicing::Spread) => "m",
        (DegreeQuality::Diminished, ChordVoicing::Triad | ChordVoicing::Spread) => "dim",
        (
            DegreeQuality::Major {
                major_seventh: true,
            },
            ChordVoicing::Seventh,
        ) => "maj7",
        (
            DegreeQuality::Major {
                major_seventh: false,
            },
            ChordVoicing::Seventh,
        ) => "7",
        (DegreeQuality::Minor, ChordVoicing::Seventh) => "m7",
        (DegreeQuality::Diminished, ChordVoicing::Seventh) => "m7b5",
    };
    format!("{}{}", root.name(), suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_major_relative_chords_match_classic_progression() {
        let chords = build_relative_chords(PitchClass::C, ScaleMode::Major, ChordVoicing::Triad, 3);
        let symbols: Vec<&str> = chords.iter().map(|c| c.symbol.as_str()).collect();
        assert_eq!(symbols, vec!["C", "Dm", "Em", "F", "G", "Am", "Bdim", "C"]);
        assert_eq!(
            chords[0].notes,
            vec![MidiNote::new(60), MidiNote::new(64), MidiNote::new(67)]
        );
        assert_eq!(
            chords[6].notes,
            vec![MidiNote::new(71), MidiNote::new(74), MidiNote::new(77)]
        );
        assert_eq!(
            chords[7].notes,
            vec![MidiNote::new(72), MidiNote::new(76), MidiNote::new(79)]
        );
    }

    #[test]
    fn g_major_relative_chords_include_f_sharp_dim() {
        let chords = build_relative_chords(PitchClass::G, ScaleMode::Major, ChordVoicing::Triad, 3);
        let symbols: Vec<&str> = chords.iter().map(|c| c.symbol.as_str()).collect();
        assert_eq!(symbols, vec!["G", "Am", "Bm", "C", "D", "Em", "F#dim", "G"]);
    }

    #[test]
    fn a_minor_relative_chords_match_natural_minor() {
        let chords = build_relative_chords(PitchClass::A, ScaleMode::Minor, ChordVoicing::Triad, 3);
        let symbols: Vec<&str> = chords.iter().map(|c| c.symbol.as_str()).collect();
        assert_eq!(symbols, vec!["Am", "Bdim", "C", "Dm", "Em", "F", "G", "Am"]);
    }

    #[test]
    fn c_major_seventh_voicings_are_diatonic() {
        let chords =
            build_relative_chords(PitchClass::C, ScaleMode::Major, ChordVoicing::Seventh, 3);
        let symbols: Vec<&str> = chords.iter().map(|c| c.symbol.as_str()).collect();
        assert_eq!(
            symbols,
            vec![
                "Cmaj7", "Dm7", "Em7", "Fmaj7", "G7", "Am7", "Bm7b5", "Cmaj7"
            ]
        );
    }
}
