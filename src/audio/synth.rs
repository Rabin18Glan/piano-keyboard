//! Real-time polyphonic synthesizer engine (allocation-free audio DSP core).

use super::instrument::InstrumentPreset;
use super::voice::Voice;
use crate::music::{ChoirPart, ChoirVowel, MidiNote};

/// Maximum simultaneous polyphonic voices.
pub const MAX_VOICES: usize = 32;

/// Lock-free commands dispatched from the UI thread to the audio DSP thread.
#[derive(Debug, Clone, Copy)]
pub enum SynthCommand {
    NoteOn {
        note: MidiNote,
        velocity: f32,
        part: Option<ChoirPart>,
    },
    NoteOff {
        note: MidiNote,
    },
    SetSustain(bool),
    SetVolume(f32),
    SetInstrument(InstrumentPreset),
    SetChoirVowel(ChoirVowel),
    AllNotesOff,
}

/// Polyphonic synthesizer managing a fixed pool of voices, sustain pedal, and master limiter.
pub struct Synthesizer {
    voices: [Voice; MAX_VOICES],
    sample_rate: f32,
    instrument: InstrumentPreset,
    choir_vowel: ChoirVowel,
    sustain_pedal: bool,
    target_volume: f32,
    smoothed_volume: f32,
    generation: u64,
}

impl Synthesizer {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            voices: [Voice::new_idle(); MAX_VOICES],
            sample_rate: sample_rate.max(8_000.0),
            instrument: InstrumentPreset::GrandPiano,
            choir_vowel: ChoirVowel::Aah,
            sustain_pedal: false,
            target_volume: 0.80,
            smoothed_volume: 0.80,
            generation: 0,
        }
    }

    pub fn handle_command(&mut self, command: SynthCommand) {
        match command {
            SynthCommand::NoteOn {
                note,
                velocity,
                part,
            } => self.note_on(note, velocity, part),
            SynthCommand::NoteOff { note } => self.note_off(note),
            SynthCommand::SetSustain(engaged) => self.set_sustain(engaged),
            SynthCommand::SetVolume(vol) => self.target_volume = vol.clamp(0.0, 1.0),
            SynthCommand::SetInstrument(preset) => self.instrument = preset,
            SynthCommand::SetChoirVowel(vowel) => {
                self.choir_vowel = vowel;
                for voice in &mut self.voices {
                    voice.update_choir_vowel(vowel);
                }
            }
            SynthCommand::AllNotesOff => self.all_notes_off(),
        }
    }

    fn note_on(&mut self, note: MidiNote, velocity: f32, part: Option<ChoirPart>) {
        self.generation = self.generation.wrapping_add(1);
        let voice_gen = self.generation;

        if let Some(voice) = self
            .voices
            .iter_mut()
            .find(|v| v.is_active() && v.note() == note)
        {
            voice.trigger(
                note,
                velocity,
                self.instrument,
                part,
                self.choir_vowel,
                voice_gen,
            );
            return;
        }

        if let Some(voice) = self.voices.iter_mut().find(|v| !v.is_active()) {
            voice.trigger(
                note,
                velocity,
                self.instrument,
                part,
                self.choir_vowel,
                voice_gen,
            );
            return;
        }

        let steal_index = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, v)| v.is_releasing())
            .min_by(|(_, a), (_, b)| a.env_level().total_cmp(&b.env_level()))
            .or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, v)| v.generation())
            })
            .map(|(idx, _)| idx)
            .unwrap_or(0);

        self.voices[steal_index].trigger(
            note,
            velocity,
            self.instrument,
            part,
            self.choir_vowel,
            voice_gen,
        );
    }

    fn note_off(&mut self, note: MidiNote) {
        for voice in &mut self.voices {
            if voice.is_active() && voice.note() == note && voice.is_key_held() {
                voice.release_key(self.sustain_pedal);
            }
        }
    }

    fn set_sustain(&mut self, engaged: bool) {
        let was_engaged = self.sustain_pedal;
        self.sustain_pedal = engaged;
        if was_engaged && !engaged {
            for voice in &mut self.voices {
                if voice.is_active() && voice.is_sustained() {
                    voice.release_sustain();
                }
            }
        }
    }

    fn all_notes_off(&mut self) {
        self.sustain_pedal = false;
        for voice in &mut self.voices {
            if voice.is_active() {
                voice.force_release();
            }
        }
    }

    pub fn active_voice_count(&self) -> usize {
        self.voices.iter().filter(|v| v.is_active()).count()
    }

    #[inline]
    pub fn next_stereo_frame(&mut self) -> (f32, f32) {
        let dt = 1.0 / self.sample_rate;
        let mut left = 0.0_f32;
        let mut right = 0.0_f32;

        for voice in &mut self.voices {
            if voice.is_active() {
                let (l, r) = voice.next_stereo_sample(dt);
                left += l;
                right += r;
            }
        }

        self.smoothed_volume += (self.target_volume - self.smoothed_volume) * 0.0025;
        let gain = self.smoothed_volume;

        let out_l = (left * gain * 1.15).tanh();
        let out_r = (right * gain * 1.15).tanh();
        (out_l, out_r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synth_generates_non_zero_audio_on_note_on_and_decays_on_release() {
        let mut synth = Synthesizer::new(48_000.0);
        synth.handle_command(SynthCommand::NoteOn {
            note: MidiNote::MIDDLE_C,
            velocity: 0.9,
            part: None,
        });
        assert_eq!(synth.active_voice_count(), 1);

        let mut peak = 0.0_f32;
        for _ in 0..2_000 {
            let (l, r) = synth.next_stereo_frame();
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert!(peak > 0.05, "expected audible output, got peak {peak}");

        synth.handle_command(SynthCommand::NoteOff {
            note: MidiNote::MIDDLE_C,
        });
        for _ in 0..48_000 {
            let _ = synth.next_stereo_frame();
        }
        assert_eq!(synth.active_voice_count(), 0);
    }

    #[test]
    fn sustain_holds_released_notes_until_pedal_lifted() {
        let mut synth = Synthesizer::new(48_000.0);
        synth.handle_command(SynthCommand::SetSustain(true));
        synth.handle_command(SynthCommand::NoteOn {
            note: MidiNote::MIDDLE_C,
            velocity: 0.8,
            part: None,
        });
        synth.handle_command(SynthCommand::NoteOff {
            note: MidiNote::MIDDLE_C,
        });
        for _ in 0..4_800 {
            let _ = synth.next_stereo_frame();
        }
        assert_eq!(synth.active_voice_count(), 1);

        synth.handle_command(SynthCommand::SetSustain(false));
        for _ in 0..48_000 {
            let _ = synth.next_stereo_frame();
        }
        assert_eq!(synth.active_voice_count(), 0);
    }

    #[test]
    fn satb_choir_preset_renders_clean_stereo_voices() {
        let mut synth = Synthesizer::new(48_000.0);
        synth.handle_command(SynthCommand::SetInstrument(InstrumentPreset::Choir));
        synth.handle_command(SynthCommand::SetChoirVowel(ChoirVowel::Aah));

        for (midi, part) in [
            (48, ChoirPart::Bass),
            (55, ChoirPart::Tenor),
            (64, ChoirPart::Alto),
            (72, ChoirPart::Soprano),
        ] {
            synth.handle_command(SynthCommand::NoteOn {
                note: MidiNote::new(midi),
                velocity: 0.8,
                part: Some(part),
            });
        }

        assert_eq!(synth.active_voice_count(), 4);
        let mut peak = 0.0_f32;
        for _ in 0..8_000 {
            let (l, r) = synth.next_stereo_frame();
            assert!(l.is_finite() && r.is_finite());
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert!(peak > 0.08 && peak <= 1.0, "unexpected choir peak: {peak}");
    }
}
