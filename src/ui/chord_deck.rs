//! Clean, aligned Relative Chords deck (`C => C Dm Em F G Am Bdim C`).

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, MouseButton, MouseMoveEvent, div, prelude::*, px,
};

use super::piano_app::PianoApp;
use super::theme::{KeybedMetrics, Palette};
use crate::music::{ALL_PITCH_CLASSES, ScaleMode};

pub fn render_chord_deck(view: &PianoApp, cx: &mut Context<PianoApp>) -> impl IntoElement {
    let selected_root = view.chord_root();
    let scale = view.chord_scale();
    let voicing = view.chord_voicing();
    let chord_keys_on = view.chord_keys_enabled();
    let scale_guide_on = view.show_scale_guide();
    let chords = view.relative_chords();

    // 12 chromatic root buttons
    let mut root_pills: Vec<AnyElement> = Vec::with_capacity(ALL_PITCH_CLASSES.len());
    for pc in ALL_PITCH_CLASSES {
        let active = pc == selected_root;
        root_pills.push(
            div()
                .id(("chord-root", pc.semitone() as usize))
                .min_w(px(28.0))
                .h(px(24.0))
                .px(px(5.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(5.0))
                .cursor_pointer()
                .text_size(px(11.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .bg(if active {
                    Palette::text_primary()
                } else {
                    Palette::bg_surface()
                })
                .text_color(if active {
                    Palette::text_on_light()
                } else {
                    Palette::text_secondary()
                })
                .when(!active, |el| {
                    el.hover(|s| s.bg(Palette::bg_hover()).text_color(Palette::text_primary()))
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _event, window, cx| {
                        this.set_chord_root(pc, window, cx);
                        cx.stop_propagation();
                    }),
                )
                .child(pc.name())
                .into_any_element(),
        );
    }

    // 8 diatonic chord pads
    let mut chord_cards: Vec<AnyElement> = Vec::with_capacity(chords.len());
    for chord in chords {
        let degree = chord.degree;
        let active = view.is_chord_degree_active(degree);
        let key_hint = if chord_keys_on {
            format!("{}", degree + 1)
        } else {
            format!("F{}", degree + 1)
        };

        chord_cards.push(
            div()
                .id(("chord-pad", degree))
                .flex()
                .flex_col()
                .justify_between()
                .flex_1()
                .h(px(62.0))
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(8.0))
                .cursor_pointer()
                .border_1()
                .bg(if active {
                    Palette::accent_soft()
                } else {
                    Palette::bg_surface()
                })
                .border_color(if active {
                    Palette::accent()
                } else {
                    Palette::border_default()
                })
                .when(!active, |el| {
                    el.hover(|s| {
                        s.bg(Palette::bg_elevated())
                            .border_color(Palette::border_hover())
                    })
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _event, window, cx| {
                        this.press_mouse_chord(degree, window, cx);
                        cx.stop_propagation();
                    }),
                )
                .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, window, cx| {
                    if event.dragging() {
                        this.drag_mouse_chord(degree, window, cx);
                    }
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .child(
                            div()
                                .text_size(px(10.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if active {
                                    Palette::accent_text()
                                } else {
                                    Palette::text_muted()
                                })
                                .child(chord.roman),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(if active {
                                    Palette::accent_text()
                                } else {
                                    Palette::text_muted()
                                })
                                .child(key_hint),
                        ),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(Palette::text_primary())
                        .child(chord.symbol),
                )
                .child(
                    div()
                        .text_size(px(9.5))
                        .text_color(if active {
                            Palette::accent_text()
                        } else {
                            Palette::text_muted()
                        })
                        .child(chord.tone_summary),
                )
                .into_any_element(),
        );
    }

    div()
        .flex()
        .flex_col()
        .w(px(KeybedMetrics::CONTENT_WIDTH))
        .gap(px(8.0))
        // Row 1: Key selector + Scale + Voicing + Toggles
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .h(px(30.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(1.0))
                                .p(px(2.0))
                                .rounded(px(7.0))
                                .bg(Palette::bg_surface())
                                .border_1()
                                .border_color(Palette::border_default())
                                .children(root_pills),
                        )
                        // Major / Minor segmented toggle
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(2.0))
                                .p(px(2.0))
                                .rounded(px(7.0))
                                .bg(Palette::bg_surface())
                                .border_1()
                                .border_color(Palette::border_default())
                                .child(render_scale_segment(
                                    "scale-major",
                                    scale == ScaleMode::Major,
                                    ScaleMode::Major,
                                    cx,
                                ))
                                .child(render_scale_segment(
                                    "scale-minor",
                                    scale == ScaleMode::Minor,
                                    ScaleMode::Minor,
                                    cx,
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id("btn-voicing")
                                .h(px(28.0))
                                .px(px(10.0))
                                .flex()
                                .items_center()
                                .rounded(px(7.0))
                                .cursor_pointer()
                                .bg(Palette::bg_surface())
                                .border_1()
                                .border_color(Palette::border_default())
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(Palette::text_secondary())
                                .hover(|s| {
                                    s.bg(Palette::bg_elevated())
                                        .text_color(Palette::text_primary())
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _event, window, cx| {
                                        this.cycle_chord_voicing(window, cx);
                                        cx.stop_propagation();
                                    }),
                                )
                                .child(voicing.label()),
                        )
                        .child(
                            div()
                                .id("btn-chord-keys")
                                .h(px(28.0))
                                .px(px(10.0))
                                .flex()
                                .items_center()
                                .rounded(px(7.0))
                                .cursor_pointer()
                                .border_1()
                                .bg(if chord_keys_on {
                                    Palette::accent_soft()
                                } else {
                                    Palette::bg_surface()
                                })
                                .border_color(if chord_keys_on {
                                    Palette::accent_border()
                                } else {
                                    Palette::border_default()
                                })
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if chord_keys_on {
                                    Palette::accent_text()
                                } else {
                                    Palette::text_secondary()
                                })
                                .hover(|s| {
                                    if chord_keys_on {
                                        s.border_color(Palette::accent())
                                    } else {
                                        s.bg(Palette::bg_elevated())
                                            .text_color(Palette::text_primary())
                                    }
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _event, window, cx| {
                                        this.toggle_chord_keys_mode(window, cx);
                                        cx.stop_propagation();
                                    }),
                                )
                                .child("1–8 Keys"),
                        )
                        .child(
                            div()
                                .id("btn-scale-guide")
                                .h(px(28.0))
                                .px(px(10.0))
                                .flex()
                                .items_center()
                                .rounded(px(7.0))
                                .cursor_pointer()
                                .border_1()
                                .bg(if scale_guide_on {
                                    Palette::accent_soft()
                                } else {
                                    Palette::bg_surface()
                                })
                                .border_color(if scale_guide_on {
                                    Palette::accent_border()
                                } else {
                                    Palette::border_default()
                                })
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if scale_guide_on {
                                    Palette::accent_text()
                                } else {
                                    Palette::text_secondary()
                                })
                                .hover(|s| {
                                    if scale_guide_on {
                                        s.border_color(Palette::accent())
                                    } else {
                                        s.bg(Palette::bg_elevated())
                                            .text_color(Palette::text_primary())
                                    }
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _event, window, cx| {
                                        this.toggle_scale_guide(window, cx);
                                        cx.stop_propagation();
                                    }),
                                )
                                .child("Scale Guide"),
                        ),
                ),
        )
        // Row 2: 8 Relative Chord Cards
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .w_full()
                .gap(px(6.0))
                .children(chord_cards),
        )
}

fn render_scale_segment(
    id: &'static str,
    selected: bool,
    mode: ScaleMode,
    cx: &mut Context<PianoApp>,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(24.0))
        .px(px(9.0))
        .flex()
        .items_center()
        .rounded(px(5.0))
        .cursor_pointer()
        .text_size(px(11.0))
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .bg(if selected {
            Palette::bg_hover()
        } else {
            Palette::bg_surface()
        })
        .text_color(if selected {
            Palette::text_primary()
        } else {
            Palette::text_secondary()
        })
        .when(!selected, |el| {
            el.hover(|s| s.text_color(Palette::text_primary()))
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, window, cx| {
                this.set_chord_scale(mode, window, cx);
                cx.stop_propagation();
            }),
        )
        .child(mode.label())
}
