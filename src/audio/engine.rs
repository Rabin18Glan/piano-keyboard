//! Native cross-platform ultra-low-latency audio output facade backed by `cpal`.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, SampleFormat, Stream, StreamConfig, SupportedBufferSize};
use crossbeam_channel::{Receiver, Sender, bounded};

use super::instrument::InstrumentPreset;
use super::synth::{SynthCommand, Synthesizer};
use crate::music::{ChoirPart, ChoirVowel, MidiNote};

/// Preferred audio buffer size in frames (~2.7 ms at 48 kHz) for instant key-to-ear response.
const TARGET_BUFFER_FRAMES: u32 = 128;

/// Human-readable status of the native audio output device.
#[derive(Debug, Clone)]
pub struct AudioStatus {
    pub connected: bool,
    pub summary: String,
}

/// Thread-safe handle to the background real-time audio synthesizer stream.
pub struct AudioEngine {
    sender: Sender<SynthCommand>,
    _stream: Option<Stream>,
    active_voices: Arc<AtomicUsize>,
    peak_level_bits: Arc<AtomicU32>,
    status: AudioStatus,
}

impl AudioEngine {
    /// Initialize the default audio output device with the lowest supported buffer latency.
    pub fn start() -> Self {
        let (sender, receiver) = bounded::<SynthCommand>(256);
        let active_voices = Arc::new(AtomicUsize::new(0));
        let peak_level_bits = Arc::new(AtomicU32::new(0.0_f32.to_bits()));

        match init_cpal_stream(
            receiver,
            Arc::clone(&active_voices),
            Arc::clone(&peak_level_bits),
        ) {
            Ok((stream, summary)) => Self {
                sender,
                _stream: Some(stream),
                active_voices,
                peak_level_bits,
                status: AudioStatus {
                    connected: true,
                    summary,
                },
            },
            Err(err) => Self {
                sender,
                _stream: None,
                active_voices,
                peak_level_bits,
                status: AudioStatus {
                    connected: false,
                    summary: format!("Audio offline ({err})"),
                },
            },
        }
    }

    pub fn status(&self) -> &AudioStatus {
        &self.status
    }

    #[allow(dead_code)]
    pub fn active_voices(&self) -> usize {
        self.active_voices.load(Ordering::Relaxed)
    }

    #[allow(dead_code)]
    pub fn peak_level(&self) -> f32 {
        f32::from_bits(self.peak_level_bits.load(Ordering::Relaxed))
    }

    pub fn note_on(&self, note: MidiNote, velocity: f32, part: Option<ChoirPart>) {
        let _ = self.sender.try_send(SynthCommand::NoteOn {
            note,
            velocity,
            part,
        });
    }

    pub fn note_off(&self, note: MidiNote) {
        let _ = self.sender.try_send(SynthCommand::NoteOff { note });
    }

    pub fn set_sustain(&self, engaged: bool) {
        let _ = self.sender.try_send(SynthCommand::SetSustain(engaged));
    }

    pub fn set_volume(&self, volume: f32) {
        let _ = self.sender.try_send(SynthCommand::SetVolume(volume));
    }

    pub fn set_instrument(&self, preset: InstrumentPreset) {
        let _ = self.sender.try_send(SynthCommand::SetInstrument(preset));
    }

    pub fn set_choir_vowel(&self, vowel: ChoirVowel) {
        let _ = self.sender.try_send(SynthCommand::SetChoirVowel(vowel));
    }

    pub fn all_notes_off(&self) {
        let _ = self.sender.try_send(SynthCommand::AllNotesOff);
    }
}

fn init_cpal_stream(
    receiver: Receiver<SynthCommand>,
    active_voices: Arc<AtomicUsize>,
    peak_level_bits: Arc<AtomicU32>,
) -> Result<(Stream, String), String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "no default output device".to_string())?;

    let supported_config = device
        .default_output_config()
        .map_err(|e| format!("output config error: {e}"))?;

    let sample_format = supported_config.sample_format();
    let buffer_candidates = low_latency_buffer_candidates(supported_config.buffer_size());
    let base_config: StreamConfig = supported_config.into();
    let sample_rate = base_config.sample_rate;
    let channels = base_config.channels as usize;

    // Try progressively larger buffers (128 -> 256 -> Default) so we always get the lowest
    // latency the OS/driver supports without failing on restrictive hardware.
    let mut last_err = String::from("no buffer config succeeded");
    for candidate in buffer_candidates {
        let mut config = base_config.clone();
        config.buffer_size = candidate;

        let build_result = match sample_format {
            SampleFormat::F32 => build_typed_stream::<f32>(
                &device,
                config,
                receiver.clone(),
                Arc::clone(&active_voices),
                Arc::clone(&peak_level_bits),
                channels,
                |s| s,
            ),
            SampleFormat::I16 => build_typed_stream::<i16>(
                &device,
                config,
                receiver.clone(),
                Arc::clone(&active_voices),
                Arc::clone(&peak_level_bits),
                channels,
                |s| (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16,
            ),
            SampleFormat::U16 => build_typed_stream::<u16>(
                &device,
                config,
                receiver.clone(),
                Arc::clone(&active_voices),
                Arc::clone(&peak_level_bits),
                channels,
                |s| ((s.clamp(-1.0, 1.0) * 0.5 + 0.5) * u16::MAX as f32) as u16,
            ),
            other => return Err(format!("unsupported sample format: {other:?}")),
        };

        match build_result {
            Ok(stream) => {
                if let Err(err) = stream.play() {
                    last_err = format!("failed to start audio stream: {err}");
                    continue;
                }
                let khz = sample_rate as f32 / 1000.0;
                let latency_str = match candidate {
                    BufferSize::Fixed(frames) => {
                        let ms = (frames as f32 / sample_rate as f32) * 1000.0;
                        format!("{khz:.1} kHz · {ms:.1} ms")
                    }
                    BufferSize::Default => format!("{khz:.1} kHz"),
                };
                return Ok((stream, latency_str));
            }
            Err(err) => {
                last_err = err;
            }
        }
    }

    Err(last_err)
}

fn low_latency_buffer_candidates(supported: &SupportedBufferSize) -> Vec<BufferSize> {
    let mut candidates = Vec::with_capacity(3);
    if let SupportedBufferSize::Range { min, max } = *supported {
        let low = TARGET_BUFFER_FRAMES.clamp(min, max);
        candidates.push(BufferSize::Fixed(low));
        let medium = 256u32.clamp(min, max);
        if medium != low {
            candidates.push(BufferSize::Fixed(medium));
        }
    } else {
        candidates.push(BufferSize::Fixed(TARGET_BUFFER_FRAMES));
        candidates.push(BufferSize::Fixed(256));
    }
    candidates.push(BufferSize::Default);
    candidates
}

fn build_typed_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    receiver: Receiver<SynthCommand>,
    active_voices: Arc<AtomicUsize>,
    peak_level_bits: Arc<AtomicU32>,
    channels: usize,
    convert: impl Fn(f32) -> T + Send + 'static,
) -> Result<Stream, String>
where
    T: cpal::SizedSample,
{
    let mut synth = Synthesizer::new(config.sample_rate as f32);
    let channels = channels.max(1);

    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                while let Ok(cmd) = receiver.try_recv() {
                    synth.handle_command(cmd);
                }

                let mut block_peak = 0.0_f32;
                for frame in data.chunks_mut(channels) {
                    let (left, right) = synth.next_stereo_frame();
                    block_peak = block_peak.max(left.abs()).max(right.abs());

                    if channels == 1 {
                        frame[0] = convert((left + right) * 0.5);
                    } else {
                        frame[0] = convert(left);
                        frame[1] = convert(right);
                        for extra in frame.iter_mut().skip(2) {
                            *extra = convert(0.0);
                        }
                    }
                }

                active_voices.store(synth.active_voice_count(), Ordering::Relaxed);
                peak_level_bits.store(block_peak.to_bits(), Ordering::Relaxed);
            },
            |err| eprintln!("[audio-engine] stream error: {err}"),
            None,
        )
        .map_err(|e| format!("failed to build stream: {e}"))
}
