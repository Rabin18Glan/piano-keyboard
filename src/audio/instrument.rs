//! Instrument synthesis presets (Strategy pattern for voice timbre & responsive ADSR envelopes).

use std::f32::consts::TAU;

use crate::music::{ChoirPart, ChoirVowel};

/// Number of harmonic partials used by the Chebyshev vocal formant choir synthesizer.
pub const CHOIR_HARMONICS: usize = 12;

/// Available synthesizer instrument presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InstrumentPreset {
    GrandPiano,
    RhodesEp,
    ClassicSynth,
    WarmOrgan,
    Choir,
}

/// ADSR envelope timing and level parameters.
#[derive(Debug, Clone, Copy)]
pub struct EnvelopeParams {
    pub attack_secs: f32,
    pub decay_secs: f32,
    pub sustain_level: f32,
    pub release_secs: f32,
    /// If true, decay duration scales inversely with pitch (realistic acoustic strings).
    pub pitch_scaled_decay: bool,
    /// Base per-voice gain before master bus mixing.
    pub voice_gain: f32,
}

impl InstrumentPreset {
    pub const ALL: [Self; 5] = [
        Self::GrandPiano,
        Self::RhodesEp,
        Self::ClassicSynth,
        Self::WarmOrgan,
        Self::Choir,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::GrandPiano => "Piano",
            Self::RhodesEp => "Rhodes",
            Self::ClassicSynth => "Synth",
            Self::WarmOrgan => "Organ",
            Self::Choir => "Choir",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::GrandPiano => Self::RhodesEp,
            Self::RhodesEp => Self::ClassicSynth,
            Self::ClassicSynth => Self::WarmOrgan,
            Self::WarmOrgan => Self::Choir,
            Self::Choir => Self::GrandPiano,
        }
    }

    pub const fn envelope(self) -> EnvelopeParams {
        match self {
            Self::GrandPiano => EnvelopeParams {
                attack_secs: 0.0015,
                decay_secs: 1.9,
                sustain_level: 0.14,
                release_secs: 0.22,
                pitch_scaled_decay: true,
                voice_gain: 0.36,
            },
            Self::RhodesEp => EnvelopeParams {
                attack_secs: 0.003,
                decay_secs: 1.35,
                sustain_level: 0.28,
                release_secs: 0.25,
                pitch_scaled_decay: true,
                voice_gain: 0.34,
            },
            Self::ClassicSynth => EnvelopeParams {
                attack_secs: 0.008,
                decay_secs: 0.20,
                sustain_level: 0.65,
                release_secs: 0.18,
                pitch_scaled_decay: false,
                voice_gain: 0.28,
            },
            Self::WarmOrgan => EnvelopeParams {
                attack_secs: 0.006,
                decay_secs: 0.08,
                sustain_level: 0.88,
                release_secs: 0.08,
                pitch_scaled_decay: false,
                voice_gain: 0.24,
            },
            Self::Choir => EnvelopeParams {
                attack_secs: 0.028,
                decay_secs: 0.30,
                sustain_level: 0.84,
                release_secs: 0.44,
                pitch_scaled_decay: false,
                voice_gain: 0.29,
            },
        }
    }

    /// Synthesize one raw mono waveform sample in approximately `[-1.0, 1.0]`.
    #[inline]
    pub fn sample(
        self,
        phase: f32,
        phase_detune: f32,
        phase_detune2: f32,
        age_secs: f32,
        frequency: f32,
        choir_weights: &[f32; CHOIR_HARMONICS],
    ) -> f32 {
        match self {
            Self::GrandPiano => sample_grand_piano(phase, phase_detune, age_secs, frequency),
            Self::RhodesEp => sample_rhodes_ep(phase, phase_detune, age_secs),
            Self::ClassicSynth => sample_classic_synth(phase, phase_detune),
            Self::WarmOrgan => sample_warm_organ(phase, phase_detune),
            Self::Choir => {
                sample_choir_formant(phase, phase_detune, phase_detune2, age_secs, choir_weights)
            }
        }
    }
}

/// Precompute normalized harmonic weights for a vocal formant choir voice on note trigger.
pub fn compute_choir_formant_weights(
    fundamental_hz: f32,
    vowel: ChoirVowel,
    part: ChoirPart,
) -> [f32; CHOIR_HARMONICS] {
    let formants = vowel.formants();
    let shift = part.formant_scale();
    let mut weights = [0.0_f32; CHOIR_HARMONICS];
    let mut energy = 0.0_f32;

    for (idx, weight_slot) in weights.iter_mut().enumerate() {
        let harmonic = (idx + 1) as f32;
        let freq = fundamental_hz * harmonic;
        if freq > 9_500.0 {
            continue;
        }

        let glottal = 1.0 / harmonic.powf(0.75);
        let mut formant_gain = 0.08;
        for &(center, bw, peak_w) in &formants {
            let shifted_center = center * shift;
            let shifted_bw = bw * shift;
            let diff = (freq - shifted_center) / shifted_bw;
            formant_gain += peak_w * (-0.5 * diff * diff).exp();
        }

        let w = glottal * formant_gain;
        *weight_slot = w;
        energy += w * w;
    }

    let norm = if energy > 1e-6 {
        1.0 / energy.sqrt()
    } else {
        1.0
    };
    for w in &mut weights {
        *w *= norm;
    }
    weights
}

#[inline]
fn sample_choir_formant(
    phase: f32,
    phase_detune: f32,
    phase_detune2: f32,
    age_secs: f32,
    weights: &[f32; CHOIR_HARMONICS],
) -> f32 {
    let vib_depth = (age_secs * 1.4).min(1.0) * 0.0085;
    let vib = vib_depth * (age_secs * 5.2 * TAU).sin();

    let center = chebyshev_harmonic_sum((phase + vib) * TAU, weights);
    let left_singer = chebyshev_harmonic_sum((phase_detune - vib * 0.5) * TAU, weights);
    let right_singer = chebyshev_harmonic_sum((phase_detune2 + vib * 0.6) * TAU, weights);

    (0.46 * center + 0.27 * left_singer + 0.27 * right_singer) * 0.92
}

#[inline]
fn chebyshev_harmonic_sum(theta: f32, weights: &[f32; CHOIR_HARMONICS]) -> f32 {
    let (s1, c1) = theta.sin_cos();
    let two_cos = 2.0 * c1;
    let mut s_prev2 = 0.0_f32;
    let mut s_prev1 = s1;
    let mut sum = weights[0] * s1;

    for &w in &weights[1..] {
        let s_curr = two_cos * s_prev1 - s_prev2;
        sum += w * s_curr;
        s_prev2 = s_prev1;
        s_prev1 = s_curr;
    }
    sum
}

#[inline]
fn sample_grand_piano(phase: f32, phase_detune: f32, age_secs: f32, frequency: f32) -> f32 {
    let p = phase * TAU;
    let p2 = phase_detune * TAU;

    let d2 = (-age_secs * 1.4).exp();
    let d3 = (-age_secs * 2.8).exp();
    let d4 = (-age_secs * 4.8).exp();
    let d5 = (-age_secs * 7.5).exp();

    let high_rolloff = (1200.0 / (frequency + 600.0)).clamp(0.15, 1.0);

    let fundamental = 0.54 * p.sin() + 0.18 * p2.sin();
    let h2 = 0.28 * d2 * (2.0 * p).sin() + 0.08 * d2 * (2.0 * p2).sin();
    let h3 = 0.15 * d3 * high_rolloff * (3.004 * p).sin();
    let h4 = 0.09 * d4 * high_rolloff * (4.012 * p).sin();
    let h5 = 0.05 * d5 * high_rolloff * (5.025 * p).sin();

    let hammer = if age_secs < 0.015 {
        let env = (-age_secs * 260.0).exp();
        0.16 * env * (7.2 * p).sin()
    } else {
        0.0
    };

    (fundamental + h2 + h3 + h4 + h5 + hammer) * 0.88
}

#[inline]
fn sample_rhodes_ep(phase: f32, phase_detune: f32, age_secs: f32) -> f32 {
    let p = phase * TAU;
    let p2 = phase_detune * TAU;
    let tine_decay = (-age_secs * 6.5).exp();
    let body_decay = (-age_secs * 1.2).exp();

    let fm_mod = 0.35 * tine_decay * (2.0 * p).sin();
    let body = 0.65 * (p + fm_mod).sin() + 0.20 * p2.sin();
    let overtone = 0.18 * body_decay * (2.0 * p).sin() + 0.12 * tine_decay * (4.0 * p).sin();

    (body + overtone) * 0.85
}

#[inline]
fn sample_classic_synth(phase: f32, phase_detune: f32) -> f32 {
    let tri1 = triangle_wave(phase);
    let tri2 = triangle_wave(phase_detune);
    0.72 * tri1 + 0.28 * tri2
}

#[inline]
fn sample_warm_organ(phase: f32, phase_detune: f32) -> f32 {
    let p = phase * TAU;
    let p2 = phase_detune * TAU;
    let drawbars = 0.34 * (0.5 * p).sin()
        + 0.42 * p.sin()
        + 0.24 * (2.0 * p).sin()
        + 0.12 * (3.0 * p).sin()
        + 0.09 * (4.0 * p2).sin();
    drawbars * 0.78
}

#[inline]
fn triangle_wave(phase: f32) -> f32 {
    let wrapped = phase - phase.floor();
    4.0 * (wrapped - 0.5).abs() - 1.0
}
