//! Computer keyboard to MIDI note mapping layouts.

use super::note::{MidiNote, PitchClass};

/// Minimum allowed base octave for the lowest key (`C1`..`C4`).
pub const MIN_BASE_OCTAVE: i8 = 1;
/// Maximum allowed base octave for the lowest key (`C4`..`C7`).
pub const MAX_BASE_OCTAVE: i8 = 4;
/// Default starting base octave (`C3`..`C6`).
pub const DEFAULT_BASE_OCTAVE: i8 = 3;
/// Total chromatic keys displayed on the visual keybed (3 full octaves + top C = 37 keys).
pub const VISIBLE_KEY_COUNT: u8 = 37;

/// Available computer-keyboard-to-piano layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeymapLayout {
    /// Standard DAW / Ableton / FL Studio two-tier layout where every black key
    /// sits physically between its adjacent white keys on QWERTY.
    StudioDaw,
    /// Classic layout preserved from the original project (`Z A X S C...` + `Q 1 W 2 E...`).
    Classic,
}

impl KeymapLayout {
    pub const fn label(self) -> &'static str {
        match self {
            Self::StudioDaw => "DAW",
            Self::Classic => "Classic",
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            Self::StudioDaw => Self::Classic,
            Self::Classic => Self::StudioDaw,
        }
    }
}

/// A single binding from a normalized GPUI key identifier to a semitone offset from base C.
#[derive(Debug, Clone, Copy)]
pub struct KeyBinding {
    /// Normalized lowercase GPUI `Keystroke::key` string.
    pub key_id: &'static str,
    /// Short keycap label rendered on the piano key.
    pub cap_label: &'static str,
    /// Semitone offset relative to `(base_octave, C)`.
    pub semitone_offset: u8,
}

/// Standard DAW QWERTY layout:
/// - Lower row (`Z..M` + `S D G H J`): `C` through `B` (offset 0..11)
/// - Upper row (`Q..U` + `2 3 5 6 7`): `C+1` through `B+1` (offset 12..23)
/// - High extension (`I O P [ ]` + `9 0 =`): `C+2` through `G+2` (offset 24..31)
const STUDIO_DAW_BINDINGS: &[KeyBinding] = &[
    // Base octave (C..B)
    KeyBinding {
        key_id: "z",
        cap_label: "Z",
        semitone_offset: 0,
    },
    KeyBinding {
        key_id: "s",
        cap_label: "S",
        semitone_offset: 1,
    },
    KeyBinding {
        key_id: "x",
        cap_label: "X",
        semitone_offset: 2,
    },
    KeyBinding {
        key_id: "d",
        cap_label: "D",
        semitone_offset: 3,
    },
    KeyBinding {
        key_id: "c",
        cap_label: "C",
        semitone_offset: 4,
    },
    KeyBinding {
        key_id: "v",
        cap_label: "V",
        semitone_offset: 5,
    },
    KeyBinding {
        key_id: "g",
        cap_label: "G",
        semitone_offset: 6,
    },
    KeyBinding {
        key_id: "b",
        cap_label: "B",
        semitone_offset: 7,
    },
    KeyBinding {
        key_id: "h",
        cap_label: "H",
        semitone_offset: 8,
    },
    KeyBinding {
        key_id: "n",
        cap_label: "N",
        semitone_offset: 9,
    },
    KeyBinding {
        key_id: "j",
        cap_label: "J",
        semitone_offset: 10,
    },
    KeyBinding {
        key_id: "m",
        cap_label: "M",
        semitone_offset: 11,
    },
    // Middle octave (C+1..B+1)
    KeyBinding {
        key_id: "q",
        cap_label: "Q",
        semitone_offset: 12,
    },
    KeyBinding {
        key_id: "2",
        cap_label: "2",
        semitone_offset: 13,
    },
    KeyBinding {
        key_id: "w",
        cap_label: "W",
        semitone_offset: 14,
    },
    KeyBinding {
        key_id: "3",
        cap_label: "3",
        semitone_offset: 15,
    },
    KeyBinding {
        key_id: "e",
        cap_label: "E",
        semitone_offset: 16,
    },
    KeyBinding {
        key_id: "r",
        cap_label: "R",
        semitone_offset: 17,
    },
    KeyBinding {
        key_id: "5",
        cap_label: "5",
        semitone_offset: 18,
    },
    KeyBinding {
        key_id: "t",
        cap_label: "T",
        semitone_offset: 19,
    },
    KeyBinding {
        key_id: "6",
        cap_label: "6",
        semitone_offset: 20,
    },
    KeyBinding {
        key_id: "y",
        cap_label: "Y",
        semitone_offset: 21,
    },
    KeyBinding {
        key_id: "7",
        cap_label: "7",
        semitone_offset: 22,
    },
    KeyBinding {
        key_id: "u",
        cap_label: "U",
        semitone_offset: 23,
    },
    // High octave extension (C+2..G+2)
    KeyBinding {
        key_id: "i",
        cap_label: "I",
        semitone_offset: 24,
    },
    KeyBinding {
        key_id: "9",
        cap_label: "9",
        semitone_offset: 25,
    },
    KeyBinding {
        key_id: "o",
        cap_label: "O",
        semitone_offset: 26,
    },
    KeyBinding {
        key_id: "0",
        cap_label: "0",
        semitone_offset: 27,
    },
    KeyBinding {
        key_id: "p",
        cap_label: "P",
        semitone_offset: 28,
    },
    KeyBinding {
        key_id: "[",
        cap_label: "[",
        semitone_offset: 29,
    },
    KeyBinding {
        key_id: "=",
        cap_label: "=",
        semitone_offset: 30,
    },
    KeyBinding {
        key_id: "]",
        cap_label: "]",
        semitone_offset: 31,
    },
];

/// Classic 2-row layout matching the original repository's key mapping,
/// without rendering a duplicate visual C4 key (`,` aliases to C4 cleanly).
const CLASSIC_BINDINGS: &[KeyBinding] = &[
    KeyBinding {
        key_id: "z",
        cap_label: "Z",
        semitone_offset: 0,
    },
    KeyBinding {
        key_id: "a",
        cap_label: "A",
        semitone_offset: 1,
    },
    KeyBinding {
        key_id: "x",
        cap_label: "X",
        semitone_offset: 2,
    },
    KeyBinding {
        key_id: "s",
        cap_label: "S",
        semitone_offset: 3,
    },
    KeyBinding {
        key_id: "c",
        cap_label: "C",
        semitone_offset: 4,
    },
    KeyBinding {
        key_id: "v",
        cap_label: "V",
        semitone_offset: 5,
    },
    KeyBinding {
        key_id: "f",
        cap_label: "F",
        semitone_offset: 6,
    },
    KeyBinding {
        key_id: "b",
        cap_label: "B",
        semitone_offset: 7,
    },
    KeyBinding {
        key_id: "g",
        cap_label: "G",
        semitone_offset: 8,
    },
    KeyBinding {
        key_id: "n",
        cap_label: "N",
        semitone_offset: 9,
    },
    KeyBinding {
        key_id: "h",
        cap_label: "H",
        semitone_offset: 10,
    },
    KeyBinding {
        key_id: "m",
        cap_label: "M",
        semitone_offset: 11,
    },
    // Upper row
    KeyBinding {
        key_id: "q",
        cap_label: "Q",
        semitone_offset: 12,
    },
    KeyBinding {
        key_id: "1",
        cap_label: "1",
        semitone_offset: 13,
    },
    KeyBinding {
        key_id: "w",
        cap_label: "W",
        semitone_offset: 14,
    },
    KeyBinding {
        key_id: "2",
        cap_label: "2",
        semitone_offset: 15,
    },
    KeyBinding {
        key_id: "e",
        cap_label: "E",
        semitone_offset: 16,
    },
    KeyBinding {
        key_id: "r",
        cap_label: "R",
        semitone_offset: 17,
    },
    KeyBinding {
        key_id: "4",
        cap_label: "4",
        semitone_offset: 18,
    },
    KeyBinding {
        key_id: "t",
        cap_label: "T",
        semitone_offset: 19,
    },
    KeyBinding {
        key_id: "5",
        cap_label: "5",
        semitone_offset: 20,
    },
    KeyBinding {
        key_id: "y",
        cap_label: "Y",
        semitone_offset: 21,
    },
    KeyBinding {
        key_id: "6",
        cap_label: "6",
        semitone_offset: 22,
    },
    KeyBinding {
        key_id: "u",
        cap_label: "U",
        semitone_offset: 23,
    },
    // High octave
    KeyBinding {
        key_id: "i",
        cap_label: "I",
        semitone_offset: 24,
    },
    KeyBinding {
        key_id: "8",
        cap_label: "8",
        semitone_offset: 25,
    },
    KeyBinding {
        key_id: "o",
        cap_label: "O",
        semitone_offset: 26,
    },
    KeyBinding {
        key_id: "9",
        cap_label: "9",
        semitone_offset: 27,
    },
    KeyBinding {
        key_id: "p",
        cap_label: "P",
        semitone_offset: 28,
    },
    KeyBinding {
        key_id: "[",
        cap_label: "[",
        semitone_offset: 29,
    },
    KeyBinding {
        key_id: "-",
        cap_label: "-",
        semitone_offset: 30,
    },
    KeyBinding {
        key_id: "]",
        cap_label: "]",
        semitone_offset: 31,
    },
    KeyBinding {
        key_id: "=",
        cap_label: "=",
        semitone_offset: 32,
    },
    KeyBinding {
        key_id: "\\",
        cap_label: "\\",
        semitone_offset: 33,
    },
    // Secondary alias for lower-row C+1 (comma)
    KeyBinding {
        key_id: ",",
        cap_label: ",",
        semitone_offset: 12,
    },
];

impl KeymapLayout {
    fn bindings(self) -> &'static [KeyBinding] {
        match self {
            Self::StudioDaw => STUDIO_DAW_BINDINGS,
            Self::Classic => CLASSIC_BINDINGS,
        }
    }

    /// Resolve a GPUI key name into a playable `MidiNote` given the current `base_octave`.
    pub fn resolve_key(self, key: &str, base_octave: i8) -> Option<MidiNote> {
        let base_c = MidiNote::from_pitch_and_octave(PitchClass::C, base_octave)?;
        let normalized = key.to_ascii_lowercase();
        let binding = self.bindings().iter().find(|b| b.key_id == normalized)?;
        base_c.transpose(binding.semitone_offset as i16)
    }

    /// Find the primary keycap label for a visual `MidiNote` at `base_octave`, if mapped.
    pub fn keycap_for_note(self, note: MidiNote, base_octave: i8) -> Option<&'static str> {
        let base_c = MidiNote::from_pitch_and_octave(PitchClass::C, base_octave)?;
        let offset = note.raw().checked_sub(base_c.raw())?;
        self.bindings()
            .iter()
            .find(|b| b.semitone_offset == offset)
            .map(|b| b.cap_label)
    }
}

/// Returns the `(start, end)` `MidiNote`s for the visible 37-key keyboard at `base_octave`.
pub fn visible_note_bounds(base_octave: i8) -> (MidiNote, MidiNote) {
    let clamped = base_octave.clamp(MIN_BASE_OCTAVE, MAX_BASE_OCTAVE);
    let start =
        MidiNote::from_pitch_and_octave(PitchClass::C, clamped).unwrap_or(MidiNote::new(48));
    let end = start
        .transpose((VISIBLE_KEY_COUNT - 1) as i16)
        .unwrap_or(MidiNote::new(84));
    (start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_daw_maps_q_to_middle_c_at_default_octave() {
        let note = KeymapLayout::StudioDaw
            .resolve_key("q", DEFAULT_BASE_OCTAVE)
            .unwrap();
        assert_eq!(note, MidiNote::MIDDLE_C);
        assert_eq!(
            KeymapLayout::StudioDaw.keycap_for_note(MidiNote::MIDDLE_C, DEFAULT_BASE_OCTAVE),
            Some("Q")
        );
    }

    #[test]
    fn classic_comma_aliases_to_middle_c_without_overriding_q_label() {
        let comma = KeymapLayout::Classic
            .resolve_key(",", DEFAULT_BASE_OCTAVE)
            .unwrap();
        assert_eq!(comma, MidiNote::MIDDLE_C);
        assert_eq!(
            KeymapLayout::Classic.keycap_for_note(MidiNote::MIDDLE_C, DEFAULT_BASE_OCTAVE),
            Some("Q")
        );
    }
}
