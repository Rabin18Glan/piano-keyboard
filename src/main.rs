#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod music;
mod ui;

use gpui::{
    App, Bounds, Focusable, QuitMode, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px,
    size,
};

use ui::PianoApp;

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1100.0), px(556.0)), cx);

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(1072.0), px(524.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Piano".into()),
                    ..Default::default()
                }),
                focus: true,
                show: true,
                ..Default::default()
            };

            let window = cx
                .open_window(options, |window, cx| cx.new(|cx| PianoApp::new(window, cx)))
                .expect("failed to open piano window");

            window
                .update(cx, |view, window, cx| {
                    window.focus(&view.focus_handle(cx), cx);
                    cx.activate(true);
                })
                .expect("failed to focus piano view");
        });
}
