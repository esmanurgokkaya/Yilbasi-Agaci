//! The question on a double-click (Dene / Kur / Kaldır) and short messages, drawn with GPUI so
//! they look the same on every system.

use crate::images;
use gpui::{
    App, Bounds, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    AppContext, SharedString, StatefulInteractiveElement, Styled, TitlebarOptions, Window, WindowBounds,
    WindowDecorations, WindowKind, WindowOptions, div, prelude::FluentBuilder, px, rgb, size,
};

const TITLE: &str = "Yılbaşı Ağacı";

fn window_options(cx: &App, w: f32, h: f32) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(w), px(h)), cx))),
        titlebar: Some(TitlebarOptions { title: Some(TITLE.into()), ..Default::default() }),
        focus: true,
        show: true,
        kind: WindowKind::Normal,
        is_resizable: false,
        is_minimizable: false,
        window_decorations: Some(WindowDecorations::Server),
        app_id: Some("yilbasi-agaci".into()),
        ..Default::default()
    }
}

/// On X11 GPUI writes the title given at creation only as WM_NAME (Latin-1), so a Turkish
/// title shows garbled; setting it again also writes _NET_WM_NAME in UTF-8.
fn set_title(window: &mut Window) {
    window.set_window_title(TITLE);
}

fn button(
    id: &'static str,
    primary: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(18.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .cursor_pointer()
        .when(primary, |d| d.bg(rgb(0xB3122A)).text_color(rgb(0xFFFFFF)).hover(|s| s.bg(rgb(0x8F0E21))))
        .when(!primary, |d| {
            d.bg(rgb(0xEDE6DA)).text_color(rgb(0x2B2B2B)).hover(|s| s.bg(rgb(0xE0D6C6)))
        })
        .font_weight(FontWeight::BOLD)
        .child(id)
        .on_click(move |_, window, cx| on_click(window, cx))
}

fn page() -> gpui::Div {
    div()
        .size_full()
        .bg(rgb(0xFBF7F0))
        .p(px(22.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .font_family(images::FONT_FAMILY)
        .text_size(px(14.0))
        .text_color(rgb(0x2B2B2B))
}

// ---------------------------------------------------------------- the question

struct Question;

impl Render for Question {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let row = |name: &'static str, text: &'static str| {
            div()
                .flex()
                .gap(px(6.0))
                .child(div().flex_none().w(px(60.0)).font_weight(FontWeight::BOLD).child(name))
                .child(div().flex_1().min_w_0().child(text))
        };
        page()
            .child(div().text_size(px(20.0)).font_weight(FontWeight::BOLD).text_color(rgb(0xB3122A)).child(TITLE))
            .child(row("Dene", "kurmadan 15 saniyelik deneme."))
            .child(row(
                "Kur",
                "ağaç masaüstünde durur, 8 Ocak 18:00'e kadar her açılışta başlar, sonra kendini kaldırır.",
            ))
            .child(row("Kaldır", "ağacı tamamen kaldırır."))
            .child(
                div()
                    .mt_auto()
                    .flex()
                    .justify_end()
                    .gap(px(10.0))
                    .child(button("Kaldır", false, |window, cx| {
                        crate::uninstall_and_tell(cx);
                        window.remove_window();
                    }))
                    .child(button("Dene", false, |window, cx| {
                        crate::start(crate::Mode::Try, cx);
                        window.remove_window();
                    }))
                    .child(button("Kur", true, |window, cx| {
                        crate::start(crate::Mode::Install, cx);
                        window.remove_window();
                    })),
            )
    }
}

pub fn ask(cx: &mut App) {
    let _ = cx.open_window(window_options(cx, 540.0, 270.0), |window, cx| {
        set_title(window);
        cx.new(|_| Question)
    });
    cx.activate(true);
}

// ---------------------------------------------------------------- a message

struct Message(SharedString);

impl Render for Message {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page()
            .child(div().text_size(px(16.0)).child(self.0.clone()))
            .child(
                div()
                    .mt_auto()
                    .flex()
                    .justify_end()
                    .child(button("Tamam", true, |_, cx| cx.quit())),
            )
    }
}

/// Shows a message; the program ends when it is closed.
pub fn message(cx: &mut App, text: &str) {
    let text: SharedString = text.to_string().into();
    let _ = cx.open_window(window_options(cx, 440.0, 150.0), move |window, cx| {
        set_title(window);
        cx.new(|_| Message(text))
    });
    cx.activate(true);
}
