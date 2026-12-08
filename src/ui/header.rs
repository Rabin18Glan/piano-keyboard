//! Minimal top control bar: instrument switcher, live chord readout,
//! octave stepper, volume meter, sustain, and chords toggle.

use gpui::{AnyElement, Context, FontWeight, IntoElement, MouseButton, div, prelude::*, px};

use super::piano_app::PianoApp;
use super::theme::Palette;
use crate::audio::InstrumentPreset;
use crate::music::{
    MAX_BASE_OCTAVE, MIN_BASE_OCTAVE, detect_chord, visible_note_bounds,
};

const VOLUME_STEPS: usize = 10;

pub fn render_header(view: &PianoApp, cx: &mut Context<PianoApp>) -> impl IntoElement {
    let current_instrument = view.instrument();
    let held_notes = view.held_notes_sorted();
    let chord_label = detect_chord(&held_notes);
    let (low_note, high_note) = visible_note_bounds(view.base_octave());
    let range_text = format!("{}–{}", low_note.label(), high_note.label());
    let can_down = view.base_octave() > MIN_BASE_OCTAVE;
    let can_up = view.base_octave() < MAX_BASE_OCTAVE;
    let sustain_on = view.is_sustain_engaged();
    let chords_open = view.chord_deck_open();
    let volume = view.volume();
    let volume_pct = (volume * 100.0).round() as u8;

    let mut preset_pills: Vec<AnyElement> = Vec::with_capacity(InstrumentPreset::ALL.len());
    for preset in InstrumentPreset::ALL {
        let selected = preset == current_instrument;
        preset_pills.push(
            div()
                .id(("preset-pill", preset as usize))
                .px(px(10.0))
                .h(px(26.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .cursor_pointer()
                .text_size(px(12.0))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .bg(if selected {
                    Palette::text_primary()
                } else {
                    Palette::bg_elevated()
                })
                .text_color(if selected {
                    Palette::text_on_light()
                } else {
                    Palette::text_secondary()
                })
                .when(!selected, |el| {
                    el.hover(|s| s.bg(Palette::bg_hover()).text_color(Palette::text_primary()))
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _event, window, cx| {
                        this.set_instrument(preset, window, cx);
                        cx.stop_propagation();
                    }),
                )
                .child(preset.name())
                .into_any_element(),
        );
    }

    let mut vol_bars: Vec<AnyElement> = Vec::with_capacity(VOLUME_STEPS);
    for step in 1..=VOLUME_STEPS {
        let target = step as f32 / VOLUME_STEPS as f32;
        let filled = volume + 0.01 >= target;
        vol_bars.push(
            div()
                .id(("vol-step", step))
                .w(px(4.0))
                .h(px(14.0))
                .rounded(px(1.5))
                .cursor_pointer()
                .bg(if filled {
                    Palette::text_primary()
                } else {
                    Palette::border_default()
                })
                .hover(|s| s.bg(Palette::accent()))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _event, window, cx| {
                        this.set_volume(target, window, cx);
                        cx.stop_propagation();
                    }),
                )
                .into_any_element(),
        );
    }

    let (primary_readout, secondary_readout) = if !held_notes.is_empty() {
        let primary = if let Some(chord) = chord_label {
            chord
        } else if held_notes.len() == 1 {
            held_notes[0].label()
        } else {
            format!("{} notes", held_notes.len())
        };
        let notes_list: Vec<String> = held_notes.iter().take(5).map(|n| n.label()).collect();
        let secondary = if held_notes.len() > 1 {
            notes_list.join(" ")
        } else {
            String::new()
        };
        (primary, secondary)
    } else if let Some(last) = view.last_played_note() {
        (last.label(), String::new())
    } else {
        ("—".to_string(), String::new())
    };

    let readout_is_active = !held_notes.is_empty();

    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .h(px(52.0))
        .px(px(20.0))
        .bg(Palette::bg_surface())
        .border_b_1()
        .border_color(Palette::border_subtle())
        // Left: Segmented instrument switcher
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(2.0))
                .p(px(3.0))
                .rounded(px(8.0))
                .bg(Palette::bg_elevated())
                .border_1()
                .border_color(Palette::border_default())
                .children(preset_pills),
        )
        // Center: Quiet live chord / note readout (no fake LCD box)
        .child(
            div()
                .flex()
                .flex_row()
                .items_baseline()
                .justify_center()
                .flex_1()
                .gap(px(8.0))
                .px(px(12.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if readout_is_active {
                            Palette::text_primary()
                        } else {
                            Palette::text_muted()
                        })
                        .child(primary_readout),
                )
                .when(!secondary_readout.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(px(11.0))
                            .text_color(Palette::text_secondary())
                            .child(secondary_readout),
                    )
                }),
        )
        // Right: Octave, Volume, Sustain, Chords
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                // Octave stepper
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .h(px(28.0))
                        .rounded(px(7.0))
                        .bg(Palette::bg_elevated())
                        .border_1()
                        .border_color(Palette::border_default())
                        .child(
                            div()
                                .id("oct-down")
                                .w(px(24.0))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_l(px(6.0))
                                .text_size(px(13.0))
                                .text_color(if can_down {
                                    Palette::text_secondary()
                                } else {
                                    Palette::text_muted()
                                })
                                .when(can_down, |el| {
                                    el.cursor_pointer()
                                        .hover(|s| {
                                            s.bg(Palette::bg_hover())
                                                .text_color(Palette::text_primary())
                                        })
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _event, window, cx| {
                                                this.shift_octave(-1, window, cx);
                                                cx.stop_propagation();
                                            }),
                                        )
                                })
                                .child("−"),
                        )
                        .child(
                            div()
                                .px(px(6.0))
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(Palette::text_primary())
                                .child(range_text),
                        )
                        .child(
                            div()
                                .id("oct-up")
                                .w(px(24.0))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_r(px(6.0))
                                .text_size(px(13.0))
                                .text_color(if can_up {
                                    Palette::text_secondary()
                                } else {
                                    Palette::text_muted()
                                })
                                .when(can_up, |el| {
                                    el.cursor_pointer()
                                        .hover(|s| {
                                            s.bg(Palette::bg_hover())
                                                .text_color(Palette::text_primary())
                                        })
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _event, window, cx| {
                                                this.shift_octave(1, window, cx);
                                                cx.stop_propagation();
                                            }),
                                        )
                                })
                                .child("+"),
                        ),
                )
                // Volume bars + percentage
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .h(px(28.0))
                        .px(px(8.0))
                        .rounded(px(7.0))
                        .bg(Palette::bg_elevated())
                        .border_1()
                        .border_color(Palette::border_default())
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(2.0))
                                .children(vol_bars),
                        )
                        .child(
                            div()
                                .w(px(28.0))
                                .text_right()
                                .text_size(px(11.0))
                                .text_color(Palette::text_secondary())
                                .child(format!("{volume_pct}%")),
                        ),
                )
                // Sustain toggle
                .child(
                    div()
                        .id("btn-sustain")
                        .h(px(28.0))
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .rounded(px(7.0))
                        .cursor_pointer()
                        .border_1()
                        .bg(if sustain_on {
                            Palette::accent_soft()
                        } else {
                            Palette::bg_elevated()
                        })
                        .border_color(if sustain_on {
                            Palette::accent_border()
                        } else {
                            Palette::border_default()
                        })
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if sustain_on {
                            Palette::accent_text()
                        } else {
                            Palette::text_secondary()
                        })
                        .hover(|s| {
                            if sustain_on {
                                s.border_color(Palette::accent())
                            } else {
                                s.bg(Palette::bg_hover())
                                    .text_color(Palette::text_primary())
                            }
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _event, window, cx| {
                                this.toggle_sustain_latch(window, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child("Sustain"),
                )
                // Relative Chords section toggle
                .child(
                    div()
                        .id("btn-chords-toggle")
                        .h(px(28.0))
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .rounded(px(7.0))
                        .cursor_pointer()
                        .border_1()
                        .bg(if chords_open {
                            Palette::accent_soft()
                        } else {
                            Palette::bg_elevated()
                        })
                        .border_color(if chords_open {
                            Palette::accent_border()
                        } else {
                            Palette::border_default()
                        })
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if chords_open {
                            Palette::accent_text()
                        } else {
                            Palette::text_secondary()
                        })
                        .hover(|s| {
                            if chords_open {
                                s.border_color(Palette::accent())
                            } else {
                                s.bg(Palette::bg_hover())
                                    .text_color(Palette::text_primary())
                            }
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _event, window, cx| {
                                this.toggle_chord_deck(window, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child("Chords"),
                ),
        )
}
