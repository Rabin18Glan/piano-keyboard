//! Contextual SATB Choir bar — rendered ONLY when the Choir instrument is selected.

use gpui::{AnyElement, Context, FontWeight, IntoElement, MouseButton, div, prelude::*, px};

use super::piano_app::PianoApp;
use super::theme::{KeybedMetrics, Palette};
use crate::music::{ChoirPart, ChoirVowel};

const ALL_VOWELS: [ChoirVowel; 3] = [ChoirVowel::Aah, ChoirVowel::Ooh, ChoirVowel::Ohh];

pub fn render_choir_deck(view: &PianoApp, cx: &mut Context<PianoApp>) -> impl IntoElement {
    let mask = view.satb_mask();
    let current_vowel = view.choir_vowel();
    let harmonize_keys = view.choir_harmonize_keys();

    let mut voice_chips: Vec<AnyElement> = Vec::with_capacity(ChoirPart::ALL.len());
    for part in ChoirPart::ALL {
        let enabled = mask.is_enabled(part);
        let active_note = view.active_note_for_choir_part(part);
        let singing = enabled && active_note.is_some();
        let part_color = Palette::choir_part_color(part);

        voice_chips.push(
            div()
                .id(("choir-voice", part as usize))
                .h(px(26.0))
                .px(px(9.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .border_1()
                .bg(if singing {
                    Palette::choir_part_soft(part)
                } else if enabled {
                    Palette::bg_elevated()
                } else {
                    Palette::bg_surface()
                })
                .border_color(if singing {
                    part_color
                } else if enabled {
                    Palette::border_default()
                } else {
                    Palette::border_subtle()
                })
                .hover(|s| s.border_color(Palette::border_hover()))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _event, window, cx| {
                        this.toggle_choir_part(part, window, cx);
                        cx.stop_propagation();
                    }),
                )
                .child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded(px(3.0))
                        .bg(if enabled {
                            part_color
                        } else {
                            Palette::text_muted()
                        }),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if enabled {
                            Palette::text_primary()
                        } else {
                            Palette::text_muted()
                        })
                        .child(part.name()),
                )
                .when_some(active_note.filter(|_| enabled), |el, note| {
                    el.child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(part_color)
                            .child(note.label()),
                    )
                })
                .into_any_element(),
        );
    }

    let mut vowel_pills: Vec<AnyElement> = Vec::with_capacity(ALL_VOWELS.len());
    for vowel in ALL_VOWELS {
        let selected = vowel == current_vowel;
        vowel_pills.push(
            div()
                .id(("choir-vowel", vowel as usize))
                .h(px(22.0))
                .px(px(8.0))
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
                    Palette::bg_elevated()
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
                        this.set_choir_vowel(vowel, window, cx);
                        cx.stop_propagation();
                    }),
                )
                .child(vowel.label())
                .into_any_element(),
        );
    }

    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w(px(KeybedMetrics::CONTENT_WIDTH))
        .h(px(40.0))
        .px(px(12.0))
        .rounded(px(8.0))
        .bg(Palette::bg_surface())
        .border_1()
        .border_color(Palette::border_default())
        // Left: SATB section toggles with live note pitch
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(Palette::text_muted())
                        .child("Voices"),
                )
                .children(voice_chips),
        )
        // Right: Vowel selector + Keys SATB harmonization toggle
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(Palette::text_muted())
                                .child("Vowel"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(2.0))
                                .p(px(2.0))
                                .rounded(px(6.0))
                                .bg(Palette::bg_elevated())
                                .border_1()
                                .border_color(Palette::border_default())
                                .children(vowel_pills),
                        ),
                )
                .child(
                    div()
                        .id("btn-choir-harmony")
                        .h(px(26.0))
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .border_1()
                        .bg(if harmonize_keys {
                            Palette::accent_soft()
                        } else {
                            Palette::bg_elevated()
                        })
                        .border_color(if harmonize_keys {
                            Palette::accent_border()
                        } else {
                            Palette::border_default()
                        })
                        .text_size(px(11.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if harmonize_keys {
                            Palette::accent_text()
                        } else {
                            Palette::text_secondary()
                        })
                        .hover(|s| {
                            if harmonize_keys {
                                s.border_color(Palette::accent())
                            } else {
                                s.bg(Palette::bg_hover())
                                    .text_color(Palette::text_primary())
                            }
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _event, window, cx| {
                                this.toggle_choir_harmonize_keys(window, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child(if harmonize_keys {
                            "Keys: Scale SATB"
                        } else {
                            "Keys: Solo"
                        }),
                ),
        )
}
