//! Minimalist modern 37-key piano keybed with acoustic black-key offsets,
//! clean matte surfaces, optional scale dots, contextual SATB part tags, and mouse glissando.

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, MouseButton, MouseMoveEvent, div, prelude::*, px,
};

use super::piano_app::{LabelMode, PianoApp};
use super::theme::{KeybedMetrics, Palette};
use crate::music::{MidiNote, PitchClass, chromatic_range, visible_note_bounds};

fn is_reserved_chord_keycap(cap: &str) -> bool {
    matches!(cap, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8")
}

pub fn render_keyboard(view: &PianoApp, cx: &mut Context<PianoApp>) -> impl IntoElement {
    let (start_note, end_note) = visible_note_bounds(view.base_octave());
    let all_notes = chromatic_range(start_note, end_note);

    let white_notes: Vec<MidiNote> = all_notes
        .iter()
        .copied()
        .filter(|n| !n.is_black_key())
        .collect();

    let mut black_keys: Vec<(MidiNote, f32)> = Vec::new();
    let mut white_count_so_far: usize = 0;
    for &note in &all_notes {
        if note.is_black_key() {
            let seam_x = white_count_so_far as f32 * KeybedMetrics::WHITE_KEY_WIDTH;
            let acoustic_nudge = match note.pitch_class() {
                PitchClass::CSharp => -2.0,
                PitchClass::DSharp => 2.0,
                PitchClass::FSharp => -2.5,
                PitchClass::GSharp => 0.0,
                PitchClass::ASharp => 2.5,
                _ => 0.0,
            };
            let left_x = seam_x - (KeybedMetrics::BLACK_KEY_WIDTH * 0.5) + acoustic_nudge;
            black_keys.push((note, left_x));
        } else {
            white_count_so_far += 1;
        }
    }

    let white_count = white_notes.len();
    let keybed_width = KeybedMetrics::total_width(white_count);

    let mut white_els: Vec<AnyElement> = Vec::with_capacity(white_count);
    for (idx, note) in white_notes.into_iter().enumerate() {
        let is_last = idx + 1 == white_count;
        white_els.push(render_white_key(view, note, is_last, cx).into_any_element());
    }

    let mut black_els: Vec<AnyElement> = Vec::with_capacity(black_keys.len());
    for (note, left_x) in black_keys {
        black_els.push(render_black_key(view, note, left_x, cx).into_any_element());
    }

    div()
        .flex()
        .flex_col()
        .p(px(KeybedMetrics::FRAME_PADDING))
        .bg(Palette::bg_surface())
        .rounded(px(12.0))
        .border_1()
        .border_color(Palette::border_default())
        .child(
            div()
                .relative()
                .w(keybed_width)
                .h(px(KeybedMetrics::WHITE_KEY_HEIGHT))
                .rounded(px(6.0))
                .overflow_hidden()
                .bg(Palette::bg_root())
                .child(div().flex().flex_row().size_full().children(white_els))
                .children(black_els),
        )
}

fn render_white_key(
    view: &PianoApp,
    note: MidiNote,
    is_last: bool,
    cx: &mut Context<PianoApp>,
) -> impl IntoElement {
    let active = view.is_note_held(note);
    let choir_part = view.active_choir_part_for_note(note);
    let raw_keycap = view.keymap().keycap_for_note(note, view.base_octave());
    let keycap =
        raw_keycap.filter(|cap| !(view.chord_keys_enabled() && is_reserved_chord_keycap(cap)));
    let label_mode = view.label_mode();
    let is_middle_c = note.is_middle_c();
    let is_octave_c = note.pitch_class() == PitchClass::C;
    let in_scale_guide = view.show_scale_guide() && view.is_note_in_selected_scale(note);
    let is_scale_root = in_scale_guide && note.pitch_class() == view.chord_root();

    let show_keycap =
        matches!(label_mode, LabelMode::Both | LabelMode::KeycapsOnly) && keycap.is_some();
    let show_note = match label_mode {
        LabelMode::Both | LabelMode::NotesOnly => true,
        LabelMode::KeycapsOnly | LabelMode::Minimal => is_octave_c,
    };

    let active_accent = choir_part
        .map(Palette::choir_part_color)
        .unwrap_or_else(Palette::accent);

    let note_text = if is_octave_c {
        note.label()
    } else {
        note.pitch_class().name().to_string()
    };

    div()
        .id(("white-key", note.raw() as usize))
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .justify_end()
        .w(px(KeybedMetrics::WHITE_KEY_WIDTH))
        .h_full()
        .pb(px(10.0))
        .gap(px(3.0))
        .cursor_pointer()
        .bg(if active {
            Palette::white_key_active()
        } else {
            Palette::white_key_bg()
        })
        .when(!is_last, |el| {
            el.border_r_1().border_color(Palette::white_key_divider())
        })
        .when(!active, |el| {
            el.hover(|s| s.bg(Palette::white_key_hover()))
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, window, cx| {
                this.press_mouse_note(note, window, cx);
                cx.stop_propagation();
            }),
        )
        .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, window, cx| {
            if event.dragging() {
                this.drag_mouse_note(note, window, cx);
            }
        }))
        // Subtle Choir SATB tag only while Choir is singing this key
        .when_some(choir_part.filter(|_| active), |el, part| {
            el.child(
                div()
                    .text_size(px(10.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(Palette::choir_part_color(part))
                    .child(part.short_label()),
            )
        })
        // Optional Scale Guide dot
        .when(in_scale_guide && !active, |el| {
            el.child(
                div()
                    .w(px(if is_scale_root { 6.0 } else { 4.0 }))
                    .h(px(if is_scale_root { 6.0 } else { 4.0 }))
                    .rounded(px(3.0))
                    .mb(px(2.0))
                    .bg(if is_scale_root {
                        Palette::accent()
                    } else {
                        Palette::white_key_note()
                    }),
            )
        })
        // Middle C indicator dot (when idle & scale guide off)
        .when(is_middle_c && !in_scale_guide && !active, |el| {
            el.child(
                div()
                    .w(px(4.0))
                    .h(px(4.0))
                    .rounded(px(2.0))
                    .mb(px(2.0))
                    .bg(Palette::accent()),
            )
        })
        // Clean direct keycap label (no fake plastic box)
        .when(show_keycap, |el| {
            el.child(
                div()
                    .text_size(px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if active {
                        Palette::white_key_label_active()
                    } else {
                        Palette::white_key_label()
                    })
                    .child(keycap.unwrap_or("")),
            )
        })
        // Clean note name
        .when(show_note, |el| {
            el.child(
                div()
                    .text_size(px(9.5))
                    .font_weight(if is_middle_c {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if active {
                        Palette::white_key_label_active()
                    } else if is_middle_c {
                        Palette::accent()
                    } else {
                        Palette::white_key_note()
                    })
                    .child(note_text),
            )
        })
        // Crisp 3px bottom accent strip when key is held
        .when(active, |el| {
            el.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(3.0))
                    .bg(active_accent),
            )
        })
}

fn render_black_key(
    view: &PianoApp,
    note: MidiNote,
    left_x: f32,
    cx: &mut Context<PianoApp>,
) -> impl IntoElement {
    let active = view.is_note_held(note);
    let choir_part = view.active_choir_part_for_note(note);
    let raw_keycap = view.keymap().keycap_for_note(note, view.base_octave());
    let keycap =
        raw_keycap.filter(|cap| !(view.chord_keys_enabled() && is_reserved_chord_keycap(cap)));
    let label_mode = view.label_mode();
    let in_scale_guide = view.show_scale_guide() && view.is_note_in_selected_scale(note);
    let is_scale_root = in_scale_guide && note.pitch_class() == view.chord_root();

    let show_keycap =
        matches!(label_mode, LabelMode::Both | LabelMode::KeycapsOnly) && keycap.is_some();
    let show_note = matches!(label_mode, LabelMode::NotesOnly);

    let active_bg = choir_part
        .map(Palette::choir_part_color)
        .unwrap_or_else(Palette::black_key_active);

    div()
        .id(("black-key", note.raw() as usize))
        .absolute()
        .top_0()
        .left(px(left_x))
        .w(px(KeybedMetrics::BLACK_KEY_WIDTH))
        .h(px(KeybedMetrics::BLACK_KEY_HEIGHT))
        .flex()
        .flex_col()
        .items_center()
        .justify_end()
        .pb(px(9.0))
        .gap(px(3.0))
        .rounded_b(px(5.0))
        .cursor_pointer()
        .bg(if active {
            active_bg
        } else {
            Palette::black_key_bg()
        })
        .border_x_1()
        .border_b_1()
        .border_color(if active {
            active_bg
        } else {
            Palette::black_key_border()
        })
        .when(!active, |el| {
            el.shadow(Palette::shadow_black_key())
                .hover(|s| s.bg(Palette::black_key_hover()))
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, window, cx| {
                this.press_mouse_note(note, window, cx);
                cx.stop_propagation();
            }),
        )
        .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, window, cx| {
            if event.dragging() {
                this.drag_mouse_note(note, window, cx);
            }
        }))
        .when_some(choir_part.filter(|_| active), |el, part| {
            el.child(
                div()
                    .text_size(px(9.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(Palette::text_on_light())
                    .child(part.short_label()),
            )
        })
        .when(in_scale_guide && !active, |el| {
            el.child(
                div()
                    .w(px(if is_scale_root { 5.0 } else { 4.0 }))
                    .h(px(if is_scale_root { 5.0 } else { 4.0 }))
                    .rounded(px(2.5))
                    .mb(px(2.0))
                    .bg(if is_scale_root {
                        Palette::accent_text()
                    } else {
                        Palette::text_secondary()
                    }),
            )
        })
        .when(show_keycap, |el| {
            el.child(
                div()
                    .text_size(px(10.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if active {
                        Palette::black_key_label_active()
                    } else {
                        Palette::black_key_label()
                    })
                    .child(keycap.unwrap_or("")),
            )
        })
        .when(show_note, |el| {
            el.child(
                div()
                    .text_size(px(9.0))
                    .text_color(if active {
                        Palette::black_key_label_active()
                    } else {
                        Palette::black_key_label()
                    })
                    .child(note.pitch_class().name()),
            )
        })
}
