#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use gpui::{prelude::*, *};

struct Siftory;

impl Render for Siftory {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_2()
            .bg(rgb(0x171b22))
            .text_color(rgb(0xe8edf4))
            .child(div().text_3xl().child("Siftory · 寻藏"))
            .child(
                div()
                    .text_color(rgb(0xa8b5c7))
                    .child("Rust + GPUI 开发预览"),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(960.), px(640.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Siftory · 寻藏 (Rust)".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Siftory),
        )
        .expect("failed to open the Siftory window");
        cx.activate(true);
    });
}
