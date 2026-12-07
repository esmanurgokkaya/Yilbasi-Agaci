//! Yılbaşı Ağacı: a Christmas tree on the desktop, snow falling over the whole screen with
//! Santa's snowplough, and a New Year countdown. One program for Windows, macOS and Linux,
//! drawn with GPUI; what differs between the systems is in `platform`.
//!
//!   (no argument)  asks: Dene (try, installs nothing) / Kur (install) / Kaldır (remove)
//!   --test         15 second countdown, installs nothing
//!   --install      installs (or updates) and shows the tree, without asking
//!   --auto         started at login; outside the season it removes itself silently
//!   --uninstall    removes everything, without asking
//! /test, /install, /auto and /uninstall work too, as in the earlier Windows version.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod dialog;
mod draw;
mod images;
mod layout;
mod platform;
mod snow;
mod tree;

use chrono::{Datelike, Local, NaiveDate, NaiveDateTime, TimeDelta};
use gpui::{
    App, AppContext, Application, Bounds, Pixels, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowKind, WindowOptions, point, px, size,
};
use platform::{Desktop, Platform};
use std::borrow::Cow;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Try,     // 15 second trial, installs nothing
    Install, // install and show
    Auto,    // started at login
}

/// The season runs from December until 8 January 18:00: a countdown to 1 January, then
/// "Mutlu Yıllar!" until the end, when the tree closes and removes itself.
fn season(now: NaiveDateTime) -> Option<(NaiveDateTime, NaiveDateTime)> {
    let year = coming_year(now);
    let target = NaiveDate::from_ymd_opt(year, 1, 1)?.and_hms_opt(0, 0, 0)?;
    let end = NaiveDate::from_ymd_opt(year, 1, 8)?.and_hms_opt(18, 0, 0)?;
    (now.month() == 12 || now < end).then_some((target, end))
}

/// The New Year of the season: next year in December, this year in early January. The trial,
/// whose countdown is only seconds long, shows this year too.
fn coming_year(now: NaiveDateTime) -> i32 {
    if now.month() == 12 { now.year() + 1 } else { now.year() }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| {
        args.iter()
            .any(|a| a.trim_start_matches(['-', '/']).eq_ignore_ascii_case(name))
    };
    if has("uninstall") {
        Desktop::close_other_trees();
        Desktop::uninstall();
        return;
    }
    let mode = if has("test") {
        Some(Mode::Try)
    } else if has("auto") {
        Some(Mode::Auto)
    } else if has("install") {
        Some(Mode::Install)
    } else {
        None
    };
    // Outside the season a start at login ends here, before any window is opened.
    if mode == Some(Mode::Auto) && season(Local::now().naive_local()).is_none() {
        Desktop::uninstall();
        return;
    }

    Application::new().run(move |cx: &mut App| {
        let _ = cx
            .text_system()
            .add_fonts(vec![Cow::Borrowed(images::FONT), Cow::Borrowed(images::FONT_BOLD)]);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        match mode {
            Some(m) => start(m, cx),
            None => dialog::ask(cx),
        }
    });
}

pub fn uninstall_and_tell(cx: &mut App) {
    Desktop::close_other_trees();
    Desktop::uninstall();
    dialog::message(cx, "Yılbaşı Ağacı kaldırıldı.");
}

/// Shows the tree, and installs it unless it is the trial.
pub fn start(mode: Mode, cx: &mut App) {
    let now = Local::now().naive_local();
    let (target, end) = if mode == Mode::Try {
        let target = now + TimeDelta::seconds(15);
        (target, target + TimeDelta::seconds(15))
    } else {
        match season(now) {
            Some(s) => s,
            None => {
                // Outside the season: clean up and never show again.
                Desktop::uninstall();
                if mode == Mode::Install {
                    dialog::message(cx, "Yılbaşı Ağacı 1 Aralık ile 8 Ocak 18:00 arasında çalışır.");
                } else {
                    cx.quit();
                }
                return;
            }
        }
    };
    if mode != Mode::Auto {
        Desktop::close_other_trees(); // "Dene" or "Kur" replaces a tree that is already open
    }
    if mode != Mode::Try {
        Desktop::install();
    }
    let Some(lock) = Desktop::single_instance() else {
        cx.quit();
        return;
    };
    Box::leak(Box::new(lock)); // held until the program ends

    let Some(desktop) = Desktop::connect() else {
        cx.quit();
        return;
    };
    let desktop = Rc::new(desktop);

    // GPUI counts in logical pixels; until a window is open its scale factor is worked out
    // from the main screen's width in both units.
    let scale = match (desktop.physical_width(), cx.primary_display()) {
        (Some(w), Some(d)) if f32::from(d.bounds().size.width) > 0.0 => w / f32::from(d.bounds().size.width),
        _ => 1.0,
    };
    let areas = desktop.work_areas(scale);
    let Some(&main) = areas.first() else {
        cx.quit();
        return;
    };
    let pid = std::process::id();

    // Snow first, so the tree ends up above it.
    let snow_title = format!("Yilbasi Agaci Kar {pid}");
    let snow_desktop = desktop.clone();
    let _ = cx.open_window(
        desktop_window(Bounds::new(point(px(main.x), px(main.y)), size(px(main.w), px(main.h))), &snow_title),
        move |window, cx| {
            cx.new(|cx| snow::Snow::new(snow_desktop, snow_title, main.w, main.h, mode == Mode::Try, window, cx))
        },
    );

    let installed = mode != Mode::Try;
    let position = tree::start_position(&areas, installed);
    let tree_title = format!("Yilbasi Agaci {pid}");
    let year = coming_year(now);
    let _ = cx.open_window(
        desktop_window(
            Bounds::new(point(px(position.0), px(position.1)), size(px(layout::W), px(layout::H))),
            &tree_title,
        ),
        move |window, cx| {
            cx.new(|cx| tree::Tree::new(desktop, tree_title, year, target, end, installed, position, window, cx))
        },
    );
}

/// A transparent window without a frame that does not take the focus. Linux needs the title to
/// find the window (see platform/linux.rs).
fn desktop_window(bounds: Bounds<Pixels>, title: &str) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: cfg!(target_os = "linux").then(|| TitlebarOptions {
            title: Some(title.to_string().into()),
            appears_transparent: true,
            traffic_light_position: None,
        }),
        focus: false,
        show: true,
        kind: if cfg!(target_os = "linux") { WindowKind::Normal } else { WindowKind::PopUp },
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        display_id: None,
        window_background: WindowBackgroundAppearance::Transparent,
        app_id: Some("yilbasi-agaci".into()),
        window_min_size: None,
        window_decorations: Some(WindowDecorations::Client),
        tabbing_identifier: None,
    }
}
