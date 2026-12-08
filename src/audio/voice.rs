//! Allocation-free polyphonic synthesizer voice with ADSR envelope, sustain, and SATB choir formants.

use super::instrument::{CHOIR_HARMONICS, InstrumentPreset, compute_choir_formant_weights};
use crate::music::{ChoirPart, ChoirVowel, MidiNote};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnvelopeStage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

/// A single polyphonic synthesizer voice executed on the real-time audio thread.
#[derive(Debug, Clone, Copy)]
pub struct Voice {
    stage: EnvelopeStage,
    note: MidiNote,
    frequency: f32,
    velocity: f32,
    instrument: InstrumentPreset,
    choir_part: Option<ChoirPart>,
    choir_weights: [f32; CHOIR_HARMONICS],
    phase: f32,
    phase_detune: f32,
    phase_detune2: f32,
    age_secs: f32,
    stage_secs: f32,
    env_level: f32,
    release_start_level: f32,
    key_held: bool,
    sustained: bool,
    generation: u64,
}

impl Default for Voice {
    fn default() -> Self {
        Self::new_idle()
    }
}

impl Voice {
    pub const fn new_idle() -> Self {
        Self {
            stage: EnvelopeStage::Idle,
            note: MidiNote::MIDDLE_C,
            frequency: 261.6256,
            velocity: 0.0,
            instrument: InstrumentPreset::GrandPiano,
            choir_part: None,
            choir_weights: [0.0; CHOIR_HARMONICS],
            phase: 0.0,
            phase_detune: 0.0,
            phase_detune2: 0.0,
            age_secs: 0.0,
            stage_secs: 0.0,
            env_level: 0.0,
            release_start_level: 0.0,
            key_held: false,
            sustained: false,
            generation: 0,
        }
    }

    pub const fn is_active(&self) -> bool {
        !matches!(self.stage, EnvelopeStage::Idle)
    }

    pub const fn is_releasing(&self) -> bool {
        matches!(self.stage, EnvelopeStage::Release)
    }

    pub const fn note(&self) -> MidiNote {
        self.note
    }

    pub const fn env_level(&self) -> f32 {
        self.env_level
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub const fn is_key_held(&self) -> bool {
        self.key_held
    }

    pub const fn is_sustained(&self) -> bool {
        self.sustained
    }

    /// Start or re-trigger this voice on `note`.
    pub fn trigger(
        &mut self,
        note: MidiNote,
        velocity: f32,
        instrument: InstrumentPreset,
        choir_part: Option<ChoirPart>,
        choir_vowel: ChoirVowel,
        generation: u64,
    ) {
        self.stage = EnvelopeStage::Attack;
        self.note = note;
        self.frequency = note.frequency_hz();
        self.velocity = velocity.clamp(0.05, 1.0);
        self.instrument = instrument;
        self.choir_part = choir_part;
        self.choir_weights = if instrument == InstrumentPreset::Choir {
            let effective_part = choir_part.unwrap_or_else(|| ChoirPart::infer_from_note(note));
            compute_choir_formant_weights(self.frequency, choir_vowel, effective_part)
        } else {
            [0.0; CHOIR_HARMONICS]
        };
        self.phase = 0.0;
        self.phase_detune = 0.17;
        self.phase_detune2 = 0.41;
        self.age_secs = 0.0;
        self.stage_secs = 0.0;
        self.env_level = self.env_level.min(0.15);
        self.release_start_level = 0.0;
        self.key_held = true;
        self.sustained = false;
        self.generation = generation;
    }

    /// Update formant weights live if the user switches choir vowels while notes are held.
    pub fn update_choir_vowel(&mut self, vowel: ChoirVowel) {
        if self.is_active() && self.instrument == InstrumentPreset::Choir {
            let effective_part = self
                .choir_part
                .unwrap_or_else(|| ChoirPart::infer_from_note(self.note));
            self.choir_weights =
                compute_choir_formant_weights(self.frequency, vowel, effective_part);
        }
    }

    /// Handle key release. If `sustain_pedal` is down, hold the voice until the pedal lifts.
    pub fn release_key(&mut self, sustain_pedal: bool) {
        self.key_held = false;
        if sustain_pedal {
            self.sustained = true;
        } else {
            self.enter_release();
        }
    }

    /// Release voice if it was only kept alive by the sustain pedal.
    pub fn release_sustain(&mut self) {
        if self.sustained && !self.key_held {
            self.sustained = false;
            self.enter_release();
        }
    }

    /// Immediately enter release envelope (used for All-Notes-Off panic).
    pub fn force_release(&mut self) {
        self.key_held = false;
        self.sustained = false;
        self.enter_release();
    }

    fn enter_release(&mut self) {
        if matches!(self.stage, EnvelopeStage::Idle | EnvelopeStage::Release) {
            return;
        }
        self.stage = EnvelopeStage::Release;
        self.release_start_level = self.env_level;
        self.stage_secs = 0.0;
    }

    /// Render the next stereo sample `(left, right)` for this voice.
    #[inline]
    pub fn next_stereo_sample(&mut self, dt: f32) -> (f32, f32) {
        if matches!(self.stage, EnvelopeStage::Idle) {
            return (0.0, 0.0);
        }

        let env_params = self.instrument.envelope();
        self.advance_envelope(dt, env_params);

        if matches!(self.stage, EnvelopeStage::Idle) {
            return (0.0, 0.0);
        }

        let raw = self.instrument.sample(
            self.phase,
            self.phase_detune,
            self.phase_detune2,
            self.age_secs,
            self.frequency,
            &self.choir_weights,
        );

        let (detune_up_hz, detune_down_hz) = match self.instrument {
            InstrumentPreset::GrandPiano => (0.42, -0.42),
            InstrumentPreset::RhodesEp => (0.55, -0.55),
            InstrumentPreset::ClassicSynth => (0.85, -0.85),
            InstrumentPreset::WarmOrgan => (0.35, -0.35),
            InstrumentPreset::Choir => (self.frequency * 0.0042, -self.frequency * 0.0038),
        };
        self.phase = (self.phase + self.frequency * dt).fract();
        self.phase_detune = (self.phase_detune + (self.frequency + detune_up_hz) * dt).fract();
        self.phase_detune2 = (self.phase_detune2 + (self.frequency + detune_down_hz) * dt).fract();
        self.age_secs += dt;

        let mono = raw * self.env_level * self.velocity * env_params.voice_gain;

        // Concert choir stereo stage panning when a choir part is active, else piano keybed spread.
        let pan = match self.choir_part {
            Some(part) => part.stereo_pan(),
            None => ((self.note.raw() as f32 - 60.0) / 42.0).clamp(-0.42, 0.42),
        };
        let left_gain = 0.707 * (1.0 - pan);
        let right_gain = 0.707 * (1.0 + pan);
        (mono * left_gain, mono * right_gain)
    }

    #[inline]
    fn advance_envelope(&mut self, dt: f32, params: super::instrument::EnvelopeParams) {
        self.stage_secs += dt;

        match self.stage {
            EnvelopeStage::Idle => {}
            EnvelopeStage::Attack => {
                let attack = params.attack_secs.max(0.001);
                self.env_level += dt / attack;
                if self.env_level >= 1.0 {
                    self.env_level = 1.0;
                    self.stage = EnvelopeStage::Decay;
                    self.stage_secs = 0.0;
                }
            }
            EnvelopeStage::Decay => {
                let scale = if params.pitch_scaled_decay {
                    (261.6256 / self.frequency).powf(0.45).clamp(0.42, 2.2)
                } else {
                    1.0
                };
                let decay_time = (params.decay_secs * scale).max(0.01);
                let t = (self.stage_secs / decay_time).min(1.0);
                let curve = (-3.5 * t).exp();
                let norm = (curve - (-3.5_f32).exp()) / (1.0 - (-3.5_f32).exp());
                self.env_level =
                    params.sustain_level + (1.0 - params.sustain_level) * norm.clamp(0.0, 1.0);

                if t >= 1.0 {
                    self.env_level = params.sustain_level;
                    self.stage = EnvelopeStage::Sustain;
                    self.stage_secs = 0.0;
                }
            }
            EnvelopeStage::Sustain => {
                if params.pitch_scaled_decay {
                    self.env_level *= (-dt * 0.35).exp();
                    if self.env_level < 0.0005 {
                        self.env_level = 0.0;
                        self.stage = EnvelopeStage::Idle;
                    }
                } else {
                    self.env_level = params.sustain_level;
                }
            }
            EnvelopeStage::Release => {
                let release = params.release_secs.max(0.01);
                let t = self.stage_secs / release;
                self.env_level = self.release_start_level * (-5.2 * t).exp();
                if self.env_level < 0.0004 || t >= 1.5 {
                    self.env_level = 0.0;
                    self.stage = EnvelopeStage::Idle;
                    self.sustained = false;
                }
            }
        }
    }
}
