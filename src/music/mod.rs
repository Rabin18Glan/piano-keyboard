//! Pure musical domain models: notes, chords, diatonic scales, SATB choir harmony, and keymaps.

pub mod choir;
pub mod chord;
pub mod keymap;
pub mod note;
pub mod scale;

pub use choir::{
    ChoirPart, ChoirVowel, SatbMask, SatbVoicing, harmonize_melody_satb, voice_degree_satb,
};
pub use chord::detect_chord;
pub use keymap::{
    DEFAULT_BASE_OCTAVE, KeymapLayout, MAX_BASE_OCTAVE, MIN_BASE_OCTAVE, visible_note_bounds,
};
pub use note::{MidiNote, PitchClass, chromatic_range};
pub use scale::{ALL_PITCH_CLASSES, ChordVoicing, DiatonicChord, ScaleMode, build_relative_chords};
