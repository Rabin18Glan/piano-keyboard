//! Quiet utility footer: secondary preferences, plain shortcut hints, and audio latency.

use gpui::{Context, FontWeight, IntoElement, MouseButton, div, prelude::*, px};

use super::piano_app::PianoApp;
use super::theme::Palette;
pub fn render_footer(
    view: &PianoApp,
    is_focused: bool,
    cx: &mut Context<PianoApp>,
) -> impl IntoElement {
    let map_short = view.keymap().label();
    let label_text = view.label_mode().label();
    let audio_status = view.audio().status();

    let center_hint = if !is_focused {
        "Click window to focus keyboard"
    } else if view.chord_keys_enabled() {
        "1–8 Chords  ·  Space Sustain  ·  ← → Octave  ·  Tab Sound"
    } else {
        "F1–F8 Chords  ·  Space Sustain  ·  ← → Octave  ·  Tab Sound"
    };

    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .h(px(34.0))
        .px(px(20.0))
        .bg(Palette::bg_root())
        .border_t_1()
        .border_color(Palette::border_subtle())
        // Left: subtle utility toggles
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(14.0))
                .child(
                    div()
                        .id("footer-keymap")
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(Palette::text_muted())
                        .hover(|s| s.text_color(Palette::text_primary()))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _event, window, cx| {
                                this.toggle_keymap(window, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child(format!("Map: {map_short}")),
                )
                .child(
                    div()
                        .id("footer-labels")
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(Palette::text_muted())
                        .hover(|s| s.text_color(Palette::text_primary()))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _event, window, cx| {
                                this.cycle_label_mode(window, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child(format!("Labels: {label_text}")),
                )
                .child(
                    div()
                        .id("footer-silence")
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(Palette::text_muted())
                        .hover(|s| s.text_color(Palette::text_primary()))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _event, window, cx| {
                                this.panic_all_notes_off(window, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child("Silence"),
                ),
        )
        // Center: quiet keyboard hint
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(if is_focused {
                    FontWeight::NORMAL
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if is_focused {
                    Palette::text_muted()
                } else {
                    Palette::accent_text()
                })
                .child(center_hint),
        )
        // Right: audio engine latency status
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded(px(3.0))
                        .bg(if audio_status.connected {
                            Palette::status_online()
                        } else {
                            Palette::status_offline()
                        }),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(Palette::text_muted())
                        .child(audio_status.summary.clone()),
                ),
        )
}
