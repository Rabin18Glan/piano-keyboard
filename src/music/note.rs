//! Musical pitch and MIDI note domain types.

use std::fmt;

/// The 12 chromatic pitch classes within an octave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum PitchClass {
    C = 0,
    CSharp = 1,
    D = 2,
    DSharp = 3,
    E = 4,
    F = 5,
    FSharp = 6,
    G = 7,
    GSharp = 8,
    A = 9,
    ASharp = 10,
    B = 11,
}

impl PitchClass {
    /// Convert a semitone index (0..12) to a `PitchClass`.
    pub const fn from_semitone(semitone: u8) -> Self {
        match semitone % 12 {
            0 => Self::C,
            1 => Self::CSharp,
            2 => Self::D,
            3 => Self::DSharp,
            4 => Self::E,
            5 => Self::F,
            6 => Self::FSharp,
            7 => Self::G,
            8 => Self::GSharp,
            9 => Self::A,
            10 => Self::ASharp,
            _ => Self::B,
        }
    }

    /// Returns `true` if this pitch corresponds to a black key on a piano.
    pub const fn is_black_key(self) -> bool {
        matches!(
            self,
            Self::CSharp | Self::DSharp | Self::FSharp | Self::GSharp | Self::ASharp
        )
    }

    /// Standard display name using sharps (e.g., `"C"`, `"F#"`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::C => "C",
            Self::CSharp => "C#",
            Self::D => "D",
            Self::DSharp => "D#",
            Self::E => "E",
            Self::F => "F",
            Self::FSharp => "F#",
            Self::G => "G",
            Self::GSharp => "G#",
            Self::A => "A",
            Self::ASharp => "A#",
            Self::B => "B",
        }
    }

    /// Semitone offset within the octave (`0..=11`).
    pub const fn semitone(self) -> u8 {
        self as u8
    }
}

/// A validated MIDI note number (`0..=127`, where `60` is Middle C / `C4`, `69` is `A4 = 440 Hz`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MidiNote(u8);

impl MidiNote {
    pub const MIN: u8 = 0;
    pub const MAX: u8 = 127;
    pub const MIDDLE_C: Self = Self(60);

    /// Construct a `MidiNote`, clamping to valid MIDI range `0..=127`.
    pub const fn new(value: u8) -> Self {
        if value > Self::MAX {
            Self(Self::MAX)
        } else {
            Self(value)
        }
    }

    /// Construct a `MidiNote` from a `PitchClass` and scientific octave (e.g. `C4` -> `60`).
    pub fn from_pitch_and_octave(pitch: PitchClass, octave: i8) -> Option<Self> {
        let raw = (octave as i16 + 1) * 12 + pitch.semitone() as i16;
        if (Self::MIN as i16..=Self::MAX as i16).contains(&raw) {
            Some(Self(raw as u8))
        } else {
            None
        }
    }

    /// Raw MIDI number (`0..=127`).
    pub const fn raw(self) -> u8 {
        self.0
    }

    /// Pitch class within the octave.
    pub const fn pitch_class(self) -> PitchClass {
        PitchClass::from_semitone(self.0 % 12)
    }

    /// Scientific pitch octave (C4 -> 4, C0 -> 0, C-1 -> -1).
    pub const fn octave(self) -> i8 {
        (self.0 as i8 / 12) - 1
    }

    /// Returns `true` if this note is a black key.
    pub const fn is_black_key(self) -> bool {
        self.pitch_class().is_black_key()
    }

    /// Returns `true` if this note is Middle C (`C4`, MIDI 60).
    pub const fn is_middle_c(self) -> bool {
        self.0 == Self::MIDDLE_C.0
    }

    /// Equal-temperament frequency in Hz (`A4 = 440.0 Hz`).
    pub fn frequency_hz(self) -> f32 {
        440.0 * 2.0_f32.powf((self.0 as f32 - 69.0) / 12.0)
    }

    /// Transpose by a signed number of semitones, returning `None` if out of MIDI range.
    pub fn transpose(self, semitones: i16) -> Option<Self> {
        let next = self.0 as i16 + semitones;
        if (Self::MIN as i16..=Self::MAX as i16).contains(&next) {
            Some(Self(next as u8))
        } else {
            None
        }
    }

    /// Short scientific note label (e.g., `"C4"`, `"F#3"`).
    pub fn label(self) -> String {
        format!("{}{}", self.pitch_class().name(), self.octave())
    }
}

impl fmt::Display for MidiNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.pitch_class().name(), self.octave())
    }
}

/// Generate a contiguous chromatic range of `MidiNote`s from `start` through `end` inclusive.
pub fn chromatic_range(start: MidiNote, end: MidiNote) -> Vec<MidiNote> {
    (start.raw()..=end.raw()).map(MidiNote::new).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a4_is_440_hz() {
        let a4 = MidiNote::from_pitch_and_octave(PitchClass::A, 4).unwrap();
        assert_eq!(a4.raw(), 69);
        assert!((a4.frequency_hz() - 440.0).abs() < 1e-4);
        assert_eq!(a4.label(), "A4");
    }

    #[test]
    fn middle_c_is_midi_60() {
        let c4 = MidiNote::MIDDLE_C;
        assert_eq!(c4.pitch_class(), PitchClass::C);
        assert_eq!(c4.octave(), 4);
        assert!((c4.frequency_hz() - 261.6256).abs() < 1e-2);
        assert!(!c4.is_black_key());
    }
}
