//! Windows: the same Win32 settings, install folder, registry keys and mutex as the earlier C#
//! version, so this version replaces it cleanly.

use super::{Area, Platform, Pointer, SavedPlace};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::cell::Cell;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use windows_sys::Win32::Foundation::{
    BOOL, CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, POINT,
    RECT, TRUE, WAIT_ABANDONED, WAIT_OBJECT_0, WPARAM,
};
use windows_sys::Win32::Graphics::Dwm::{
    DWMNCRP_DISABLED, DWMWA_BORDER_COLOR, DWMWA_NCRENDERING_POLICY, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_DONOTROUND, DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, OpenProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, TerminateProcess,
    WaitForSingleObject,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetCursorPos, GetSystemMetrics, GetWindowLongPtrW, HWND_BOTTOM, LWA_ALPHA,
    MA_NOACTIVATE, SM_CXSCREEN, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, WINDOWPOS, WM_MOUSEACTIVATE,
    WM_NCCALCSIZE, WM_WINDOWPOSCHANGING, WS_BORDER, WS_DLGFRAME, WS_EX_CLIENTEDGE,
    WS_EX_DLGMODALFRAME, WS_EX_LAYERED, WS_EX_STATICEDGE, WS_EX_WINDOWEDGE, WS_POPUP, WS_THICKFRAME, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};

const APP: &str = "YilbasiAgaci";
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const SETTINGS_KEY: &str = r"Software\YilbasiAgaci";
const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;
const MONITORINFOF_PRIMARY: u32 = 1;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct Desktop;

pub struct Win32Window {
    hwnd: HWND,
    click_through: Cell<bool>,
}

pub struct MutexLock(#[allow(dead_code)] HANDLE);

fn install_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join(APP)
}

fn set_ex_style(hwnd: HWND, f: impl FnOnce(u32) -> u32) {
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, f(ex) as isize);
    }
}

/// GPUI leaves the pop-up window with the caption Windows adds by default, and Windows 11 draws
/// a border and rounded corners of its own: all of it would show as a box around the tree.
fn remove_frame(hwnd: HWND) {
    set_ex_style(hwnd, |ex| {
        ex & !(WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE | WS_EX_DLGMODALFRAME)
    });
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let style = style & !(WS_BORDER | WS_DLGFRAME | WS_THICKFRAME) | WS_POPUP;
        SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
        // Windows 10 does not know the last two and just returns an error.
        for (attribute, value) in [
            (DWMWA_NCRENDERING_POLICY, DWMNCRP_DISABLED as u32),
            (DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND as u32),
            (DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE),
        ] {
            DwmSetWindowAttribute(hwnd, attribute as _, (&raw const value).cast(), 4);
        }
    }
}

impl Platform for Desktop {
    type Window = Win32Window;
    type Lock = MutexLock;

    fn connect() -> Option<Self> {
        Some(Desktop)
    }

    fn find_window(&self, window: &gpui::Window, _title: &str) -> Option<Win32Window> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(Win32Window {
                hwnd: h.hwnd.get() as HWND,
                click_through: Cell::new(false),
            }),
            _ => None,
        }
    }

    fn prepare(&self, w: &Win32Window, _clickable: Option<Area>, _scale: f32) {
        // WS_EX_TRANSPARENT on a layered window: every click goes through to the desktop.
        set_ex_style(w.hwnd, |ex| ex | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT);
        remove_frame(w.hwnd);
        unsafe {
            SetLayeredWindowAttributes(w.hwnd, 0, 255, LWA_ALPHA);
            SetWindowSubclass(w.hwnd, Some(stay_at_bottom), 1, 0);
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED;
            SetWindowPos(w.hwnd, HWND_BOTTOM, 0, 0, 0, 0, flags);
        }
        w.click_through.set(true);
    }

    fn set_click_through(&self, w: &Win32Window, on: bool) {
        if w.click_through.replace(on) != on {
            set_ex_style(w.hwnd, |ex| if on { ex | WS_EX_TRANSPARENT } else { ex & !WS_EX_TRANSPARENT });
        }
    }

    fn move_to(&self, w: &Win32Window, x: f32, y: f32, scale: f32) {
        unsafe {
            SetWindowPos(
                w.hwnd,
                HWND_BOTTOM,
                (x * scale).round() as i32,
                (y * scale).round() as i32,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    fn pointer(&self, scale: f32) -> Option<Pointer> {
        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            if GetCursorPos(&mut pt) == 0 {
                return None;
            }
            let left = (GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000) != 0;
            Some(Pointer { x: pt.x as f32 / scale, y: pt.y as f32 / scale, left })
        }
    }

    fn work_areas(&self, scale: f32) -> Vec<Area> {
        let mut list: Vec<(bool, RECT)> = Vec::new();
        unsafe {
            EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(monitor), &mut list as *mut _ as LPARAM);
        }
        list.sort_by_key(|m| !m.0);
        list.iter()
            .map(|(_, r)| Area {
                x: r.left as f32 / scale,
                y: r.top as f32 / scale,
                w: (r.right - r.left) as f32 / scale,
                h: (r.bottom - r.top) as f32 / scale,
            })
            .collect()
    }

    fn physical_width(&self) -> Option<f32> {
        let w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        (w > 0).then_some(w as f32)
    }

    fn install() {
        let dir = install_dir();
        let exe = dir.join(format!("{APP}.exe"));
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(me) = std::env::current_exe() {
            let same = exe.exists() && me.canonicalize().ok() == exe.canonicalize().ok();
            if !same {
                let _ = std::fs::copy(&me, &exe);
            }
        }
        if let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY) {
            // /auto: at login the tree starts straight away, without the question.
            let _ = key.set_value(APP, &format!("\"{}\" /auto", exe.display()));
        }
    }

    fn uninstall() {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(key) = hkcu.open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE) {
            let _ = key.delete_value(APP);
        }
        let _ = hkcu.delete_subkey_all(SETTINGS_KEY);
        let dir = install_dir();
        if dir.exists() {
            // The running exe may be the installed copy: delete after this process exits.
            let _ = std::process::Command::new("cmd.exe")
                .raw_arg(format!("/c ping 127.0.0.1 -n 4 >nul & rmdir /s /q \"{}\"", dir.display()))
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
    }

    fn close_other_trees() {
        let me = std::process::id();
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap.is_null() || snap as isize == -1 {
                return;
            }
            let mut e: PROCESSENTRY32W = std::mem::zeroed();
            e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut more = Process32FirstW(snap, &mut e) != 0;
            while more {
                let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
                let name = String::from_utf16_lossy(&e.szExeFile[..len]).to_lowercase();
                if e.th32ProcessID != me && (name == "yilbasiagaci.exe" || name == "yilbasi-agaci.exe") {
                    let h = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, e.th32ProcessID);
                    if !h.is_null() {
                        TerminateProcess(h, 0);
                        WaitForSingleObject(h, 2000);
                        CloseHandle(h);
                    }
                }
                more = Process32NextW(snap, &mut e) != 0;
            }
            CloseHandle(snap);
        }
    }

    fn single_instance() -> Option<MutexLock> {
        let name: Vec<u16> = format!("Local\\{APP}").encode_utf16().chain(Some(0)).collect();
        unsafe {
            let m = CreateMutexW(std::ptr::null(), 1, name.as_ptr());
            if m.is_null() {
                return None;
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                Self::close_other_trees();
                let r = WaitForSingleObject(m, 3000);
                if r != WAIT_OBJECT_0 && r != WAIT_ABANDONED {
                    CloseHandle(m);
                    return None;
                }
            }
            Some(MutexLock(m))
        }
    }

    fn load_place() -> Option<SavedPlace> {
        let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(SETTINGS_KEY).ok()?;
        if let Ok(v) = key.get_value::<String, _>("Konum") {
            let xy: Vec<f32> = v.split(';').filter_map(|s| s.trim().parse().ok()).collect();
            if let [x, y] = xy.as_slice() {
                return Some(SavedPlace::At(*x, *y));
            }
        }
        key.get_value::<u32, _>("SagdanUzaklik").ok().map(|o| SavedPlace::FromRight(o as i32 as f32))
    }

    fn save_place(x: f32, y: f32) {
        if let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(SETTINGS_KEY) {
            let _ = key.set_value("Konum", &format!("{};{}", x.round() as i64, y.round() as i64));
        }
    }
}

unsafe extern "system" fn monitor(m: HMONITOR, _dc: HDC, _r: *mut RECT, data: LPARAM) -> BOOL {
    let list = unsafe { &mut *(data as *mut Vec<(bool, RECT)>) };
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if unsafe { GetMonitorInfoW(m, &mut info) } != 0 {
        list.push((info.dwFlags & MONITORINFOF_PRIMARY != 0, info.rcWork));
    }
    TRUE
}

/// Never lets the window rise above other windows, and a click never activates it.
unsafe extern "system" fn stay_at_bottom(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if msg == WM_NCCALCSIZE {
        return 0; // the whole window is client area: nothing left for a frame
    }
    if msg == WM_WINDOWPOSCHANGING {
        let wp = unsafe { &mut *(lparam as *mut WINDOWPOS) };
        wp.hwndInsertAfter = HWND_BOTTOM;
        wp.flags &= !SWP_NOZORDER;
    } else if msg == WM_MOUSEACTIVATE {
        return MA_NOACTIVATE as LRESULT;
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
