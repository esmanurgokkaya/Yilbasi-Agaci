//! Linux: X11 (on Wayland sessions through XWayland), with an X connection of our own next to
//! GPUI's. GPUI does not hand out the X window id, so each window carries a unique title and is
//! looked up by it. Installs into ~/.local/share/yilbasi-agaci with an autostart entry, the
//! same places the earlier Python version used.

use super::unix::{self, FileLock};
use super::{Area, Platform, Pointer, SavedPlace};
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::PathBuf;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{self, AtomEnum, ConnectionExt as _, EventMask};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

const APP: &str = "yilbasi-agaci";

pub struct Desktop {
    conn: RustConnection,
    root: xproto::Window,
}

pub struct XWindow(xproto::Window);

impl Desktop {
    fn atom(&self, name: &str) -> u32 {
        self.conn
            .intern_atom(false, name.as_bytes())
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| r.atom)
            .unwrap_or(0)
    }

    fn cardinals(&self, win: xproto::Window, name: &str) -> Vec<u32> {
        let atom = self.atom(name);
        self.conn
            .get_property(false, win, atom, AtomEnum::CARDINAL, 0, 4096)
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|r| r.value32().map(|v| v.collect()))
            .unwrap_or_default()
    }

    fn title_of(&self, win: xproto::Window) -> Option<Vec<u8>> {
        let r = self
            .conn
            .get_property(false, win, AtomEnum::WM_NAME, AtomEnum::STRING, 0, 256)
            .ok()?
            .reply()
            .ok()?;
        (!r.value.is_empty()).then_some(r.value)
    }

    /// Searches the window tree; window managers put each window into a frame of their own.
    fn search(&self, win: xproto::Window, title: &[u8], depth: u32) -> Option<xproto::Window> {
        if self.title_of(win).as_deref() == Some(title) {
            return Some(win);
        }
        if depth == 0 {
            return None;
        }
        let tree = self.conn.query_tree(win).ok()?.reply().ok()?;
        tree.children.iter().rev().find_map(|&c| self.search(c, title, depth - 1))
    }

    fn client_message(&self, win: xproto::Window, kind: u32, data: [u32; 5]) {
        let ev = xproto::ClientMessageEvent::new(32, win, kind, data);
        let _ = self.conn.send_event(
            false,
            self.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        );
    }
}

fn data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| unix::home().join(".local/share"))
        .join(APP)
}

fn autostart_file() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| unix::home().join(".config"))
        .join("autostart")
        .join(format!("{APP}.desktop"))
}

fn place_file() -> PathBuf {
    data_dir().join("konum")
}

impl Platform for Desktop {
    type Window = XWindow;
    type Lock = FileLock;

    fn connect() -> Option<Self> {
        let (conn, screen) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots.get(screen)?.root;
        Some(Desktop { conn, root })
    }

    fn find_window(&self, _window: &gpui::Window, title: &str) -> Option<XWindow> {
        self.search(self.root, title.as_bytes(), 3).map(XWindow)
    }

    fn prepare(&self, w: &XWindow, clickable: Option<Area>, scale: f32) {
        // WM_HINTS with input = false: never takes the keyboard focus
        let hints: [u32; 9] = [1, 0, 0, 0, 0, 0, 0, 0, 0];
        let _ = self.conn.change_property32(
            xproto::PropMode::REPLACE,
            w.0,
            AtomEnum::WM_HINTS,
            AtomEnum::WM_HINTS,
            &hints,
        );
        let state = self.atom("_NET_WM_STATE");
        for (a, b) in [
            ("_NET_WM_STATE_BELOW", "_NET_WM_STATE_STICKY"),
            ("_NET_WM_STATE_SKIP_TASKBAR", "_NET_WM_STATE_SKIP_PAGER"),
        ] {
            self.client_message(w.0, state, [1, self.atom(a), self.atom(b), 1, 0]);
        }
        // on every workspace
        self.client_message(w.0, self.atom("_NET_WM_DESKTOP"), [0xFFFF_FFFF, 1, 0, 0, 0]);

        // Only the input shape takes clicks: empty means every click goes to the desktop.
        let rects: Vec<xproto::Rectangle> = clickable
            .map(|k| xproto::Rectangle {
                x: (k.x * scale).round() as i16,
                y: (k.y * scale).round() as i16,
                width: (k.w * scale).round() as u16,
                height: (k.h * scale).round() as u16,
            })
            .into_iter()
            .collect();
        let _ = self.conn.shape_rectangles(
            shape::SO::SET,
            shape::SK::INPUT,
            xproto::ClipOrdering::UNSORTED,
            w.0,
            0,
            0,
            &rects,
        );
        let _ = self.conn.flush();
    }

    fn set_click_through(&self, _w: &XWindow, _on: bool) {}

    fn move_to(&self, w: &XWindow, x: f32, y: f32, scale: f32) {
        let aux = xproto::ConfigureWindowAux::new()
            .x((x * scale).round() as i32)
            .y((y * scale).round() as i32);
        let _ = self.conn.configure_window(w.0, &aux);
        let _ = self.conn.flush();
    }

    fn pointer(&self, scale: f32) -> Option<Pointer> {
        let r = self.conn.query_pointer(self.root).ok()?.reply().ok()?;
        Some(Pointer {
            x: r.root_x as f32 / scale,
            y: r.root_y as f32 / scale,
            left: u16::from(r.mask) & u16::from(xproto::KeyButMask::BUTTON1) != 0,
        })
    }

    fn work_areas(&self, scale: f32) -> Vec<Area> {
        let mut monitors: Vec<(bool, [i32; 4])> = self
            .conn
            .randr_get_monitors(self.root, true)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| {
                r.monitors
                    .iter()
                    .map(|m| (m.primary, [m.x as i32, m.y as i32, m.width as i32, m.height as i32]))
                    .collect()
            })
            .unwrap_or_default();
        if monitors.is_empty() {
            if let Ok(Ok(g)) = self.conn.get_geometry(self.root).map(|c| c.reply()) {
                monitors.push((true, [0, 0, g.width as i32, g.height as i32]));
            }
        }
        monitors.sort_by_key(|m| !m.0);

        // Mutter keeps one work area per monitor; other window managers one for the whole
        // screen, which is then cut to each monitor.
        let gtk: Vec<[i32; 4]> = self
            .cardinals(self.root, "_GTK_WORKAREAS_D0")
            .chunks_exact(4)
            .map(|c| [c[0] as i32, c[1] as i32, c[2] as i32, c[3] as i32])
            .collect();
        let net = self.cardinals(self.root, "_NET_WORKAREA");

        monitors
            .iter()
            .map(|(_, m)| {
                let inside = |r: &[i32; 4]| {
                    r[0] >= m[0] && r[1] >= m[1] && r[0] + r[2] <= m[0] + m[2] && r[1] + r[3] <= m[1] + m[3]
                };
                let r = if let Some(g) = gtk.iter().find(|g| inside(g)) {
                    *g
                } else if net.len() >= 4 {
                    let n = [net[0] as i32, net[1] as i32, net[2] as i32, net[3] as i32];
                    let (x0, y0) = (m[0].max(n[0]), m[1].max(n[1]));
                    let (x1, y1) = ((m[0] + m[2]).min(n[0] + n[2]), (m[1] + m[3]).min(n[1] + n[3]));
                    if x1 > x0 && y1 > y0 { [x0, y0, x1 - x0, y1 - y0] } else { *m }
                } else {
                    *m
                };
                Area {
                    x: r[0] as f32 / scale,
                    y: r[1] as f32 / scale,
                    w: r[2] as f32 / scale,
                    h: r[3] as f32 / scale,
                }
            })
            .collect()
    }

    fn physical_width(&self) -> Option<f32> {
        let r = self.conn.randr_get_monitors(self.root, true).ok()?.reply().ok()?;
        let m = r.monitors.iter().find(|m| m.primary).or(r.monitors.first())?;
        Some(m.width as f32)
    }

    fn install() {
        let dir = data_dir();
        let installed = dir.join(APP);
        let _ = fs::create_dir_all(&dir);
        if let Ok(me) = std::env::current_exe().and_then(|p| p.canonicalize()) {
            if installed.canonicalize().ok().as_ref() != Some(&me) {
                // Copy, then rename over the old one: works even while an old copy is running.
                let tmp = dir.join(format!(".{APP}.new"));
                if fs::copy(&me, &tmp).is_ok() {
                    let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755));
                    let _ = fs::rename(&tmp, &installed);
                }
            }
        }
        // the earlier Python version's files
        for old in ["yilbasi-agaci.py", "agac.png", "kurek.png", "zil.png", "logo-susu.png", "hediyeler.png", "kureme.png", "kizak.png"] {
            let _ = fs::remove_file(dir.join(old));
        }
        let entry = autostart_file();
        if let Some(parent) = entry.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(
            &entry,
            format!(
                "[Desktop Entry]\nType=Application\nName=Yılbaşı Ağacı\nExec=\"{}\" --auto\nNoDisplay=true\nX-GNOME-Autostart-enabled=true\n",
                installed.display()
            ),
        );
    }

    fn uninstall() {
        let _ = fs::remove_file(autostart_file());
        let _ = fs::remove_dir_all(data_dir());
    }

    fn close_other_trees() {
        let me = std::process::id();
        let uid = unix::uid();
        let Ok(dir) = fs::read_dir("/proc") else { return };
        for e in dir.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
            if pid == me || e.metadata().map(|m| m.uid() != uid).unwrap_or(true) {
                continue;
            }
            let exe = fs::read_link(format!("/proc/{pid}/exe"))
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                .unwrap_or_default();
            let args: Vec<String> = fs::read(format!("/proc/{pid}/cmdline"))
                .map(|b| b.split(|&c| c == 0).map(|s| String::from_utf8_lossy(s).into_owned()).collect())
                .unwrap_or_default();
            // a replaced binary shows as "yilbasi-agaci (deleted)"
            let ours = exe == APP || exe.starts_with(&format!("{APP} "));
            let old_python = args.len() > 1
                && args[0].rsplit('/').next().unwrap_or("").starts_with("python")
                && args[1].ends_with(&format!("{APP}.py"));
            if ours || old_python {
                unsafe { libc::kill(pid as i32, libc::SIGTERM) };
            }
        }
    }

    fn single_instance() -> Option<FileLock> {
        // the same lock file as the earlier Python version
        let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(|| "/tmp".into());
        unix::lock_file(&dir.join(format!("{APP}-{}.lock", unix::uid())))
    }

    fn load_place() -> Option<SavedPlace> {
        unix::read_place(&place_file())
    }

    fn save_place(x: f32, y: f32) {
        unix::write_place(&place_file(), x, y)
    }
}
