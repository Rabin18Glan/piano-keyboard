//! Root GPUI application view orchestrating low-latency keyboard input,
//! relative chords, contextual SATB choir voices, and real-time audio state.

use std::collections::{BTreeSet, HashMap};

use gpui::{
    App, Context, FocusHandle, Focusable, KeyDownEvent, KeyUpEvent, MouseButton, Render,
    Subscription, Window, div, prelude::*, px,
};

use super::choir_deck::render_choir_deck;
use super::chord_deck::render_chord_deck;
use super::footer::render_footer;
use super::header::render_header;
use super::keyboard::render_keyboard;
use super::theme::Palette;
use crate::audio::{AudioEngine, InstrumentPreset};
use crate::music::{
    ChoirPart, ChoirVowel, ChordVoicing, DEFAULT_BASE_OCTAVE, DiatonicChord, KeymapLayout,
    MAX_BASE_OCTAVE, MIN_BASE_OCTAVE, MidiNote, PitchClass, SatbMask, SatbVoicing, ScaleMode,
    build_relative_chords, harmonize_melody_satb, voice_degree_satb,
};

/// Controls what annotations are drawn on the piano keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelMode {
    Both,
    KeycapsOnly,
    NotesOnly,
    Minimal,
}

impl LabelMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Both => "Keys + Notes",
            Self::KeycapsOnly => "Keys",
            Self::NotesOnly => "Notes",
            Self::Minimal => "None",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Both => Self::KeycapsOnly,
            Self::KeycapsOnly => Self::NotesOnly,
            Self::NotesOnly => Self::Minimal,
            Self::Minimal => Self::Both,
        }
    }
}

/// Exact sounding notes triggered by a single physical computer key.
/// Stored at key-down time so octave/key/instrument changes never cause stuck notes.
#[derive(Debug, Clone)]
struct PressedKeyEntry {
    notes: Vec<(MidiNote, Option<ChoirPart>)>,
    chord_degree: Option<usize>,
}

/// Root GPUI view for the interactive piano application.
pub struct PianoApp {
    focus_handle: FocusHandle,
    _blur_subscription: Subscription,
    audio: AudioEngine,
    base_octave: i8,
    instrument: InstrumentPreset,
    keymap: KeymapLayout,
    label_mode: LabelMode,
    volume: f32,
    sustain_held_by_space: bool,
    sustain_latched: bool,

    // Relative Chords state
    chord_deck_open: bool,
    chord_keys_enabled: bool,
    chord_root: PitchClass,
    chord_scale: ScaleMode,
    chord_voicing: ChordVoicing,
    show_scale_guide: bool,

    // Contextual SATB Choir state (active ONLY when InstrumentPreset::Choir is selected)
    satb_mask: SatbMask,
    choir_vowel: ChoirVowel,
    choir_harmonize_keys: bool,
    last_satb_voicing: Option<SatbVoicing>,

    // Active input tracking (reference-counted across keyboard & mouse)
    keyboard_pressed: HashMap<String, PressedKeyEntry>,
    mouse_key_pressed: Option<(MidiNote, Vec<(MidiNote, Option<ChoirPart>)>)>,
    mouse_chord_pressed: Option<(usize, Vec<(MidiNote, Option<ChoirPart>)>)>,
    last_played_note: Option<MidiNote>,
}

impl PianoApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();

        let blur_subscription = cx.on_blur(&focus_handle, window, |this, _window, cx| {
            this.release_all_input_notes(cx);
        });

        let audio = AudioEngine::start();
        let initial_volume = 0.80;
        let initial_instrument = InstrumentPreset::GrandPiano;
        let initial_vowel = ChoirVowel::Aah;
        audio.set_volume(initial_volume);
        audio.set_instrument(initial_instrument);
        audio.set_choir_vowel(initial_vowel);

        Self {
            focus_handle,
            _blur_subscription: blur_subscription,
            audio,
            base_octave: DEFAULT_BASE_OCTAVE,
            instrument: initial_instrument,
            keymap: KeymapLayout::StudioDaw,
            label_mode: LabelMode::Both,
            volume: initial_volume,
            sustain_held_by_space: false,
            sustain_latched: false,
            chord_deck_open: true,
            chord_keys_enabled: true,
            chord_root: PitchClass::C,
            chord_scale: ScaleMode::Major,
            chord_voicing: ChordVoicing::Triad,
            show_scale_guide: false,
            satb_mask: SatbMask::ALL_ON,
            choir_vowel: initial_vowel,
            choir_harmonize_keys: true,
            last_satb_voicing: None,
            keyboard_pressed: HashMap::new(),
            mouse_key_pressed: None,
            mouse_chord_pressed: None,
            last_played_note: None,
        }
    }

    // --- Read-only accessors for sub-components ---

    pub fn audio(&self) -> &AudioEngine {
        &self.audio
    }

    pub fn base_octave(&self) -> i8 {
        self.base_octave
    }

    pub fn instrument(&self) -> InstrumentPreset {
        self.instrument
    }

    /// True only when the Choir instrument is selected — SATB voices & UI engage exclusively here.
    pub fn is_choir_selected(&self) -> bool {
        self.instrument == InstrumentPreset::Choir
    }

    pub fn keymap(&self) -> KeymapLayout {
        self.keymap
    }

    pub fn label_mode(&self) -> LabelMode {
        self.label_mode
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn is_sustain_engaged(&self) -> bool {
        self.sustain_held_by_space || self.sustain_latched
    }

    pub fn last_played_note(&self) -> Option<MidiNote> {
        self.last_played_note
    }

    pub fn chord_deck_open(&self) -> bool {
        self.chord_deck_open
    }

    pub fn chord_keys_enabled(&self) -> bool {
        self.chord_deck_open && self.chord_keys_enabled
    }

    pub fn chord_root(&self) -> PitchClass {
        self.chord_root
    }

    pub fn chord_scale(&self) -> ScaleMode {
        self.chord_scale
    }

    pub fn chord_voicing(&self) -> ChordVoicing {
        self.chord_voicing
    }

    pub fn show_scale_guide(&self) -> bool {
        self.chord_deck_open && self.show_scale_guide
    }

    pub fn satb_mask(&self) -> SatbMask {
        self.satb_mask
    }

    pub fn choir_vowel(&self) -> ChoirVowel {
        self.choir_vowel
    }

    pub fn choir_harmonize_keys(&self) -> bool {
        self.is_choir_selected() && self.choir_harmonize_keys
    }

    pub fn relative_chords(&self) -> Vec<DiatonicChord> {
        build_relative_chords(
            self.chord_root,
            self.chord_scale,
            self.chord_voicing,
            self.base_octave,
        )
    }

    pub fn is_note_in_selected_scale(&self, note: MidiNote) -> bool {
        self.chord_scale
            .contains_pitch(self.chord_root, note.pitch_class())
    }

    pub fn is_chord_degree_active(&self, degree: usize) -> bool {
        self.mouse_chord_pressed
            .as_ref()
            .is_some_and(|(d, _)| *d == degree)
            || self
                .keyboard_pressed
                .values()
                .any(|entry| entry.chord_degree == Some(degree))
    }

    pub fn is_note_held(&self, note: MidiNote) -> bool {
        self.iter_active_entries().any(|(n, _)| n == note)
    }

    pub fn active_choir_part_for_note(&self, note: MidiNote) -> Option<ChoirPart> {
        if !self.is_choir_selected() {
            return None;
        }
        self.iter_active_entries()
            .find_map(|(n, part)| if n == note { part } else { None })
    }

    pub fn active_note_for_choir_part(&self, target: ChoirPart) -> Option<MidiNote> {
        if !self.is_choir_selected() {
            return None;
        }
        self.iter_active_entries()
            .find_map(|(n, part)| if part == Some(target) { Some(n) } else { None })
    }

    pub fn held_notes_sorted(&self) -> Vec<MidiNote> {
        let mut set = BTreeSet::new();
        for (n, _) in self.iter_active_entries() {
            set.insert(n);
        }
        set.into_iter().collect()
    }

    fn iter_active_entries(&self) -> impl Iterator<Item = (MidiNote, Option<ChoirPart>)> + '_ {
        let kb = self
            .keyboard_pressed
            .values()
            .flat_map(|e| e.notes.iter().copied());
        let mouse_chord = self
            .mouse_chord_pressed
            .iter()
            .flat_map(|(_, notes)| notes.iter().copied());
        let mouse_key = self
            .mouse_key_pressed
            .iter()
            .flat_map(|(_, notes)| notes.iter().copied());
        kb.chain(mouse_chord).chain(mouse_key)
    }

    // --- Controls & State Mutations ---

    pub fn set_instrument(
        &mut self,
        preset: InstrumentPreset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.instrument != preset {
            self.instrument = preset;
            self.last_satb_voicing = None;
            self.audio.set_instrument(preset);
        }
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn shift_octave(&mut self, delta: i8, window: &mut Window, cx: &mut Context<Self>) {
        let next = (self.base_octave + delta).clamp(MIN_BASE_OCTAVE, MAX_BASE_OCTAVE);
        if next != self.base_octave {
            self.base_octave = next;
            self.last_satb_voicing = None;
            cx.notify();
        }
        self.ensure_focused(window, cx);
    }

    pub fn set_volume(&mut self, volume: f32, window: &mut Window, cx: &mut Context<Self>) {
        self.volume = volume.clamp(0.0, 1.0);
        self.audio.set_volume(self.volume);
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn adjust_volume(&mut self, delta: f32, window: &mut Window, cx: &mut Context<Self>) {
        self.set_volume(self.volume + delta, window, cx);
    }

    pub fn toggle_sustain_latch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sustain_latched = !self.sustain_latched;
        self.sync_sustain_pedal();
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn toggle_keymap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.keymap = self.keymap.toggle();
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn cycle_label_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.label_mode = self.label_mode.next();
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn toggle_chord_deck(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chord_deck_open = !self.chord_deck_open;
        if !self.chord_deck_open {
            self.release_mouse_chord(cx);
        }
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn set_chord_root(
        &mut self,
        root: PitchClass,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.chord_root = root;
        self.last_satb_voicing = None;
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn set_chord_scale(
        &mut self,
        scale: ScaleMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.chord_scale != scale {
            self.chord_scale = scale;
            self.last_satb_voicing = None;
        }
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn cycle_chord_voicing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chord_voicing = self.chord_voicing.next();
        self.last_satb_voicing = None;
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn toggle_chord_keys_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chord_keys_enabled = !self.chord_keys_enabled;
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn toggle_scale_guide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_scale_guide = !self.show_scale_guide;
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn toggle_choir_part(
        &mut self,
        part: ChoirPart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Keep at least one choral voice active so playing never goes silent.
        if self.satb_mask.is_enabled(part) && self.satb_mask.enabled_count() <= 1 {
            self.ensure_focused(window, cx);
            return;
        }
        self.satb_mask.toggle(part);
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn set_choir_vowel(
        &mut self,
        vowel: ChoirVowel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.choir_vowel != vowel {
            self.choir_vowel = vowel;
            self.audio.set_choir_vowel(vowel);
        }
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn toggle_choir_harmonize_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.choir_harmonize_keys = !self.choir_harmonize_keys;
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn panic_all_notes_off(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.audio.all_notes_off();
        self.keyboard_pressed.clear();
        self.mouse_key_pressed = None;
        self.mouse_chord_pressed = None;
        self.sustain_held_by_space = false;
        self.sustain_latched = false;
        self.last_satb_voicing = None;
        self.ensure_focused(window, cx);
        cx.notify();
    }

    fn release_all_input_notes(&mut self, cx: &mut Context<Self>) {
        let notes: Vec<MidiNote> = self.held_notes_sorted();
        self.keyboard_pressed.clear();
        self.mouse_key_pressed = None;
        self.mouse_chord_pressed = None;
        self.sustain_held_by_space = false;
        self.sync_sustain_pedal();
        for note in notes {
            self.audio.note_off(note);
        }
        cx.notify();
    }

    fn release_unheld_entries(&self, released: &[(MidiNote, Option<ChoirPart>)]) {
        for &(note, _) in released {
            if !self.is_note_held(note) {
                self.audio.note_off(note);
            }
        }
    }

    // --- Voicing Builders (SATB active ONLY when Choir is selected) ---

    fn build_degree_notes(&mut self, degree: usize) -> Vec<(MidiNote, Option<ChoirPart>)> {
        if self.is_choir_selected() {
            let use_seventh = self.chord_voicing == ChordVoicing::Seventh;
            let satb = voice_degree_satb(
                self.chord_root,
                self.chord_scale,
                degree,
                use_seventh,
                self.base_octave,
                self.last_satb_voicing,
            );
            self.last_satb_voicing = Some(satb);
            satb.active_parts(self.satb_mask)
                .into_iter()
                .map(|(note, part)| (note, Some(part)))
                .collect()
        } else {
            let chords = self.relative_chords();
            chords
                .get(degree)
                .map(|c| c.notes.iter().map(|&n| (n, None)).collect())
                .unwrap_or_default()
        }
    }

    fn build_single_key_notes(&mut self, note: MidiNote) -> Vec<(MidiNote, Option<ChoirPart>)> {
        if self.choir_harmonize_keys() {
            let use_seventh = self.chord_voicing == ChordVoicing::Seventh;
            let satb = harmonize_melody_satb(
                note,
                self.chord_root,
                self.chord_scale,
                use_seventh,
                self.base_octave,
            );
            self.last_satb_voicing = Some(satb);
            satb.active_parts(self.satb_mask)
                .into_iter()
                .map(|(n, part)| (n, Some(part)))
                .collect()
        } else if self.is_choir_selected() {
            vec![(note, Some(ChoirPart::infer_from_note(note)))]
        } else {
            vec![(note, None)]
        }
    }

    // --- Mouse Interaction: Piano Keys (Click + Glissando Drag) ---

    pub fn press_mouse_note(
        &mut self,
        note: MidiNote,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .mouse_key_pressed
            .as_ref()
            .is_some_and(|(anchor, _)| *anchor == note)
        {
            return;
        }
        if let Some((_, prev_notes)) = self.mouse_key_pressed.take() {
            self.release_unheld_entries(&prev_notes);
        }

        let triggered = self.build_single_key_notes(note);
        let vel = if triggered.len() > 1 { 0.78 } else { 0.88 };
        // Dispatch to audio thread first for minimum latency.
        for &(n, part) in &triggered {
            self.audio.note_on(n, vel, part);
        }

        self.last_played_note = Some(note);
        self.mouse_key_pressed = Some((note, triggered));
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn drag_mouse_note(&mut self, note: MidiNote, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .mouse_key_pressed
            .as_ref()
            .is_some_and(|(anchor, _)| *anchor != note)
        {
            self.press_mouse_note(note, window, cx);
        }
    }

    // --- Mouse Interaction: Relative Chord Pads (Click + Smooth Drag) ---

    pub fn press_mouse_chord(
        &mut self,
        degree: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .mouse_chord_pressed
            .as_ref()
            .is_some_and(|(d, _)| *d == degree)
        {
            return;
        }

        if let Some((_, prev_notes)) = self.mouse_chord_pressed.take() {
            self.release_unheld_entries(&prev_notes);
        }

        let triggered = self.build_degree_notes(degree);
        for &(note, part) in &triggered {
            self.audio.note_on(note, 0.80, part);
        }

        if let Some(&(first_note, _)) = triggered.first() {
            self.last_played_note = Some(first_note);
        }
        self.mouse_chord_pressed = Some((degree, triggered));
        self.ensure_focused(window, cx);
        cx.notify();
    }

    pub fn drag_mouse_chord(&mut self, degree: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((current, _)) = &self.mouse_chord_pressed {
            if *current != degree {
                self.press_mouse_chord(degree, window, cx);
            }
        }
    }

    fn release_mouse_chord(&mut self, cx: &mut Context<Self>) {
        if let Some((_, notes)) = self.mouse_chord_pressed.take() {
            self.release_unheld_entries(&notes);
            cx.notify();
        }
    }

    fn release_all_mouse_inputs(&mut self, cx: &mut Context<Self>) {
        let mut changed = false;
        if let Some((_, notes)) = self.mouse_key_pressed.take() {
            self.release_unheld_entries(&notes);
            changed = true;
        }
        if let Some((_, notes)) = self.mouse_chord_pressed.take() {
            self.release_unheld_entries(&notes);
            changed = true;
        }
        if changed {
            cx.notify();
        }
    }

    // --- Keyboard Input Handlers ---

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        if ks.modifiers.control || ks.modifiers.alt || ks.modifiers.platform {
            return;
        }

        let key_id = ks.key.to_ascii_lowercase();

        match key_id.as_str() {
            "space" => {
                if !event.is_held && !self.sustain_held_by_space {
                    self.sustain_held_by_space = true;
                    self.sync_sustain_pedal();
                    cx.notify();
                }
                cx.stop_propagation();
                return;
            }
            "left" | "arrowleft" => {
                self.shift_octave(-1, window, cx);
                cx.stop_propagation();
                return;
            }
            "right" | "arrowright" => {
                self.shift_octave(1, window, cx);
                cx.stop_propagation();
                return;
            }
            "up" | "arrowup" => {
                self.adjust_volume(0.05, window, cx);
                cx.stop_propagation();
                return;
            }
            "down" | "arrowdown" => {
                self.adjust_volume(-0.05, window, cx);
                cx.stop_propagation();
                return;
            }
            "tab" => {
                if !event.is_held {
                    self.set_instrument(self.instrument.next(), window, cx);
                }
                cx.stop_propagation();
                return;
            }
            "`" | "backquote" => {
                if !event.is_held {
                    if !self.chord_deck_open {
                        self.chord_deck_open = true;
                        self.chord_keys_enabled = true;
                    } else {
                        self.chord_keys_enabled = !self.chord_keys_enabled;
                    }
                    cx.notify();
                }
                cx.stop_propagation();
                return;
            }
            "escape" => {
                self.panic_all_notes_off(window, cx);
                cx.stop_propagation();
                return;
            }
            _ => {}
        }

        if event.is_held || self.keyboard_pressed.contains_key(&key_id) {
            return;
        }

        // 1. Relative Chords triggers (F1–F8 always; 1–8 when Chord Keys mode is ON).
        if let Some(degree) = resolve_chord_degree_key(&key_id, self.chord_keys_enabled()) {
            let triggered = self.build_degree_notes(degree);
            if !triggered.is_empty() {
                let velocity = if ks.modifiers.shift { 0.96 } else { 0.78 };
                // Dispatch audio immediately before UI bookkeeping.
                for &(note, part) in &triggered {
                    self.audio.note_on(note, velocity, part);
                }
                if let Some(&(first_note, _)) = triggered.first() {
                    self.last_played_note = Some(first_note);
                }
                self.keyboard_pressed.insert(
                    key_id,
                    PressedKeyEntry {
                        notes: triggered,
                        chord_degree: Some(degree),
                    },
                );
                cx.stop_propagation();
                cx.notify();
                return;
            }
        }

        // 2. Individual piano key (SATB harmonized ONLY when Choir is selected & Scale SATB is ON).
        if let Some(note) = self.keymap.resolve_key(&key_id, self.base_octave) {
            let triggered = self.build_single_key_notes(note);
            let velocity = if ks.modifiers.shift {
                0.98
            } else if triggered.len() > 1 {
                0.78
            } else {
                0.84
            };
            // Dispatch audio immediately before UI bookkeeping.
            for &(n, part) in &triggered {
                self.audio.note_on(n, velocity, part);
            }
            self.last_played_note = Some(note);
            self.keyboard_pressed.insert(
                key_id,
                PressedKeyEntry {
                    notes: triggered,
                    chord_degree: None,
                },
            );
            cx.stop_propagation();
            cx.notify();
        }
    }

    fn handle_key_up(&mut self, event: &KeyUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key_id = event.keystroke.key.to_ascii_lowercase();

        if key_id == "space" {
            if self.sustain_held_by_space {
                self.sustain_held_by_space = false;
                self.sync_sustain_pedal();
                cx.notify();
            }
            return;
        }

        if let Some(entry) = self.keyboard_pressed.remove(&key_id) {
            self.release_unheld_entries(&entry.notes);
            cx.notify();
        }
    }

    fn sync_sustain_pedal(&self) {
        self.audio.set_sustain(self.is_sustain_engaged());
    }

    fn ensure_focused(&self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.focus_handle.is_focused(window) {
            window.focus(&self.focus_handle, cx);
        }
    }
}

fn resolve_chord_degree_key(key_id: &str, number_row_enabled: bool) -> Option<usize> {
    match key_id {
        "f1" => Some(0),
        "f2" => Some(1),
        "f3" => Some(2),
        "f4" => Some(3),
        "f5" => Some(4),
        "f6" => Some(5),
        "f7" => Some(6),
        "f8" => Some(7),
        "1" if number_row_enabled => Some(0),
        "2" if number_row_enabled => Some(1),
        "3" if number_row_enabled => Some(2),
        "4" if number_row_enabled => Some(3),
        "5" if number_row_enabled => Some(4),
        "6" if number_row_enabled => Some(5),
        "7" if number_row_enabled => Some(6),
        "8" if number_row_enabled => Some(7),
        _ => None,
    }
}

impl Focusable for PianoApp {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for PianoApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_focused = self.focus_handle.is_focused(window);
        let show_chord_deck = self.chord_deck_open;
        let show_choir_deck = self.is_choir_selected();

        div()
            .id("piano-app-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_key_up(cx.listener(Self::handle_key_up))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _event, window, cx| {
                    this.ensure_focused(window, cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _event, _window, cx| {
                    this.release_all_mouse_inputs(cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _event, _window, cx| {
                    this.release_all_mouse_inputs(cx);
                }),
            )
            .flex()
            .flex_col()
            .size_full()
            .bg(Palette::bg_root())
            .text_color(Palette::text_primary())
            .child(render_header(self, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .flex_1()
                    .w_full()
                    .gap(px(12.0))
                    .py(px(14.0))
                    .px(px(20.0))
                    .when(show_chord_deck, |el| el.child(render_chord_deck(self, cx)))
                    .when(show_choir_deck, |el| el.child(render_choir_deck(self, cx)))
                    .child(render_keyboard(self, cx)),
            )
            .child(render_footer(self, is_focused, cx))
    }
}
