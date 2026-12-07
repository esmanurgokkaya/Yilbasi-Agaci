//! macOS: the same Cocoa settings, folders and LaunchAgent as the earlier Mac version, so this
//! version replaces it cleanly. Cocoa counts from the bottom-left of the main screen; here
//! everything is turned around to GPUI's top-left.

use super::unix::{self, FileLock};
use super::{Area, Platform, Pointer, SavedPlace};
use cocoa::base::{BOOL, NO, YES, id, nil};
use cocoa::foundation::{NSPoint, NSRect};
use objc::{class, msg_send, sel, sel_impl};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGWindowLevelForKey(key: i32) -> i32;
}
// kCGDesktopIconWindowLevelKey: Finder's desktop icons. Below them, Finder's full-screen icon
// window would take the clicks meant for the countdown box and draw a selection box.
const DESKTOP_ICON_WINDOW_LEVEL_KEY: i32 = 18;
// NSWindowCollectionBehavior: CanJoinAllSpaces | Stationary | IgnoresCycle
const COLLECTION_BEHAVIOR: u64 = 1 | 16 | 64;
const LABEL: &str = "com.yilbasiagaci.tree";

pub struct Desktop;

pub struct NsWindow {
    win: id,
    click_through: Cell<bool>,
}

fn main_screen_height() -> f64 {
    unsafe {
        let screens: id = msg_send![class!(NSScreen), screens];
        let count: u64 = msg_send![screens, count];
        if count == 0 {
            return 0.0;
        }
        let main: id = msg_send![screens, objectAtIndex: 0u64];
        let f: NSRect = msg_send![main, frame];
        f.size.height
    }
}

fn support_dir() -> PathBuf {
    unix::home().join("Library/Application Support/YilbasiAgaci")
}

fn launch_agent() -> PathBuf {
    unix::home().join(format!("Library/LaunchAgents/{LABEL}.plist"))
}

fn place_file() -> PathBuf {
    support_dir().join("konum")
}

fn exe_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "yilbasi-agaci".into())
}

/// The .app this program runs from (…/X.app/Contents/MacOS/program).
fn bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    let app = exe.ancestors().nth(3)?;
    (app.extension()? == "app").then(|| app.to_path_buf())
}

fn xml_escape(p: &Path) -> String {
    p.display().to_string().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

impl Platform for Desktop {
    type Window = NsWindow;
    type Lock = FileLock;

    fn connect() -> Option<Self> {
        Some(Desktop)
    }

    fn find_window(&self, window: &gpui::Window, _title: &str) -> Option<NsWindow> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::AppKit(h) => {
                let view = h.ns_view.as_ptr() as id;
                let win: id = unsafe { msg_send![view, window] };
                (win != nil).then_some(NsWindow { win, click_through: Cell::new(false) })
            }
            _ => None,
        }
    }

    /// Just above the desktop icons, below every app window, on every Space, out of
    /// Cmd+Tab and Mission Control; clicks go through to the desktop.
    fn prepare(&self, w: &NsWindow, _clickable: Option<Area>, _scale: f32) {
        unsafe {
            let level = CGWindowLevelForKey(DESKTOP_ICON_WINDOW_LEVEL_KEY) + 1;
            let _: () = msg_send![w.win, setLevel: level as i64];
            let _: () = msg_send![w.win, setCollectionBehavior: COLLECTION_BEHAVIOR];
            let _: () = msg_send![w.win, setHasShadow: NO];
            let _: () = msg_send![w.win, setOpaque: NO];
            for kind in 0u64..3 {
                let button: id = msg_send![w.win, standardWindowButton: kind];
                if button != nil {
                    let _: () = msg_send![button, setHidden: YES];
                }
            }
            let _: () = msg_send![w.win, setIgnoresMouseEvents: YES];
        }
        w.click_through.set(true);
    }

    fn set_click_through(&self, w: &NsWindow, on: bool) {
        if w.click_through.replace(on) != on {
            let v: BOOL = if on { YES } else { NO };
            unsafe {
                let _: () = msg_send![w.win, setIgnoresMouseEvents: v];
            }
        }
    }

    fn move_to(&self, w: &NsWindow, x: f32, y: f32, _scale: f32) {
        unsafe {
            let f: NSRect = msg_send![w.win, frame];
            let origin = NSPoint::new(x as f64, main_screen_height() - y as f64 - f.size.height);
            let _: () = msg_send![w.win, setFrameOrigin: origin];
        }
    }

    fn pointer(&self, _scale: f32) -> Option<Pointer> {
        unsafe {
            let m: NSPoint = msg_send![class!(NSEvent), mouseLocation];
            let buttons: u64 = msg_send![class!(NSEvent), pressedMouseButtons];
            Some(Pointer { x: m.x as f32, y: (main_screen_height() - m.y) as f32, left: buttons & 1 != 0 })
        }
    }

    fn work_areas(&self, _scale: f32) -> Vec<Area> {
        let top = main_screen_height();
        let mut out = Vec::new();
        unsafe {
            let screens: id = msg_send![class!(NSScreen), screens];
            let count: u64 = msg_send![screens, count];
            for i in 0..count {
                let s: id = msg_send![screens, objectAtIndex: i];
                let v: NSRect = msg_send![s, visibleFrame];
                out.push(Area {
                    x: v.origin.x as f32,
                    y: (top - v.origin.y - v.size.height) as f32,
                    w: v.size.width as f32,
                    h: v.size.height as f32,
                });
            }
        }
        out
    }

    /// Cocoa and GPUI both count in points: nothing to convert.
    fn physical_width(&self) -> Option<f32> {
        None
    }

    fn install() {
        let dir = support_dir();
        let _ = fs::create_dir_all(&dir);
        let target = dir.join("Yilbasi Agaci.app");
        let installed = match bundle() {
            Some(app) if app == target => target.join("Contents/MacOS").join(exe_name()),
            Some(app) => {
                // the earlier version's files go; the saved place stays
                if let Ok(entries) = fs::read_dir(&dir) {
                    for e in entries.flatten().filter(|e| e.file_name() != "konum") {
                        let p = e.path();
                        let _ = if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
                    }
                }
                let _ = Command::new("/usr/bin/ditto").arg(&app).arg(&target).status();
                target.join("Contents/MacOS").join(exe_name())
            }
            None => match std::env::current_exe() {
                Ok(me) => {
                    let to = dir.join(exe_name());
                    if me != to {
                        let _ = fs::copy(&me, &to);
                    }
                    to
                }
                Err(_) => return,
            },
        };
        let _ = fs::create_dir_all(unix::home().join("Library/LaunchAgents"));
        let _ = fs::write(
            launch_agent(),
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{LABEL}</string>
  <key>ProgramArguments</key>
  <array><string>{}</string><string>--auto</string></array>
  <key>RunAtLoad</key><true/>
  <key>ProcessType</key><string>Interactive</string>
</dict>
</plist>
"#,
                xml_escape(&installed)
            ),
        );
    }

    fn uninstall() {
        let _ = fs::remove_file(launch_agent());
        let _ = fs::remove_dir_all(support_dir());
    }

    /// pkill never signals itself.
    fn close_other_trees() {
        let _ = Command::new("/usr/bin/pkill").arg("-x").arg(exe_name()).status();
        // the earlier osascript version
        let _ = Command::new("/usr/bin/pkill").arg("-f").arg("osascript -l JavaScript .*agac.js").status();
    }

    fn single_instance() -> Option<FileLock> {
        let dir = std::env::var_os("TMPDIR").map(PathBuf::from).unwrap_or_else(|| "/tmp".into());
        unix::lock_file(&dir.join(format!("yilbasi-agaci-{}.lock", unix::uid())))
    }

    fn load_place() -> Option<SavedPlace> {
        unix::read_place(&place_file())
    }

    fn save_place(x: f32, y: f32) {
        unix::write_place(&place_file(), x, y)
    }
}
