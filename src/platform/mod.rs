//! Everything that differs between Windows, macOS and Linux, behind one interface.
//!
//! GPUI draws the same everywhere, but it cannot keep a window on the desktop (below every app
//! window, out of the taskbar and Alt+Tab / Cmd+Tab, never focused), let clicks through to the
//! desktop, move a window, read the pointer anywhere on the screen or list the monitors' work
//! areas; and installing, autostart and saving the tree's place are different on every system.
//! Each system has exactly one file implementing [`Platform`]; the rest of the program only
//! talks to this trait.
//!
//! Every position here is in logical pixels with a top-left origin, like GPUI's.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::Desktop;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::Desktop;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::Desktop;

/// The native window behind one of GPUI's windows.
pub type NativeWindow = <Desktop as Platform>::Window;

pub trait Platform: Sized {
    /// Handle of a native window.
    type Window;
    /// Held while the program runs: only one tree at a time.
    type Lock;

    fn connect() -> Option<Self>;

    // ---- windows

    /// The native window of a GPUI window; None until it is on screen.
    fn find_window(&self, window: &gpui::Window, title: &str) -> Option<Self::Window>;
    /// Desktop level: below every window, on every workspace, out of the taskbar, never
    /// focused, every click going through to the desktop (on Linux: except inside `clickable`).
    fn prepare(&self, w: &Self::Window, clickable: Option<Area>, scale: f32);
    /// Lets the window take clicks for a moment (the pointer is on the drag handle), or gives
    /// every click back to the desktop. Linux keeps the shape set in `prepare` instead.
    fn set_click_through(&self, w: &Self::Window, on: bool);
    fn move_to(&self, w: &Self::Window, x: f32, y: f32, scale: f32);

    // ---- screen

    fn pointer(&self, scale: f32) -> Option<Pointer>;
    /// Work areas of the monitors (without panels, taskbar, Dock or menu bar), main one first.
    fn work_areas(&self, scale: f32) -> Vec<Area>;
    /// Width of the main monitor in device pixels, to work out the scale factor before any
    /// window is open. None where the system already counts in logical pixels.
    fn physical_width(&self) -> Option<f32>;

    // ---- install

    /// Copies the program to the user's folder and starts it at login (no admin rights).
    fn install();
    fn uninstall();
    /// Closes trees already on screen, earlier versions too.
    fn close_other_trees();
    fn single_instance() -> Option<Self::Lock>;
    fn load_place() -> Option<SavedPlace>;
    fn save_place(x: f32, y: f32);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Work area of the monitor at a point, or the main one.
pub fn area_at(areas: &[Area], x: f32, y: f32) -> Option<Area> {
    areas.iter().find(|a| a.contains(x, y)).or(areas.first()).copied()
}

#[derive(Clone, Copy, Debug)]
pub struct Pointer {
    pub x: f32,
    pub y: f32,
    /// left button held down
    pub left: bool,
}

/// Where the user left the tree: the middle of the tree window on the screen, which also tells
/// the monitor. Earlier versions saved one number, the distance from the right edge of the
/// main screen.
pub enum SavedPlace {
    At(f32, f32),
    FromRight(f32),
}

/// Shared by Linux and macOS: lock file and place file.
#[cfg(unix)]
mod unix {
    use super::SavedPlace;
    use std::fs;
    use std::os::unix::io::AsRawFd;
    use std::path::Path;

    pub struct FileLock(#[allow(dead_code)] fs::File);

    pub fn lock_file(path: &Path) -> Option<FileLock> {
        let f = fs::OpenOptions::new().create(true).truncate(false).write(true).open(path).ok()?;
        for _ in 0..20 {
            // a tree that was just told to close needs a moment
            if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
                return Some(FileLock(f));
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        None
    }

    pub fn read_place(path: &Path) -> Option<SavedPlace> {
        let text = fs::read_to_string(path).ok()?;
        let v: Vec<f32> = text.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        match v.as_slice() {
            [x, y] => Some(SavedPlace::At(*x, *y)),
            [o] => Some(SavedPlace::FromRight(*o)),
            _ => None,
        }
    }

    pub fn write_place(path: &Path, x: f32, y: f32) {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(path, format!("{} {}\n", x.round() as i64, y.round() as i64));
    }

    pub fn uid() -> u32 {
        unsafe { libc::getuid() }
    }

    pub fn home() -> std::path::PathBuf {
        std::env::var_os("HOME").map(Into::into).unwrap_or_else(|| "/tmp".into())
    }
}
