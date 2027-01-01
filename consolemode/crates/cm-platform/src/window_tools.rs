//! Two things the controller does to another program's window: make it full screen (no border,
//! the whole screen it is on) and back, and end a program that ignores "close" (a game that hangs).

use std::{collections::HashMap, sync::Mutex};

use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, RECT},
        Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
        System::Threading::{GetCurrentProcessId, OpenProcess, PROCESS_TERMINATE, TerminateProcess},
        UI::{
            Shell::ShellExecuteW,
            WindowsAndMessaging::{
                GWL_EXSTYLE, GWL_STYLE, GetClassNameW, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, HWND_TOP, IsIconic, IsWindow, IsZoomed,
                SW_HIDE, SW_RESTORE, SWP_FRAMECHANGED, SWP_NOOWNERZORDER, SetWindowLongPtrW, SetWindowPos, ShowWindow, WS_CAPTION, WS_EX_CLIENTEDGE,
                WS_EX_DLGMODALFRAME, WS_EX_STATICEDGE, WS_EX_WINDOWEDGE, WS_MAXIMIZE, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU, WS_THICKFRAME,
            },
        },
    },
    core::{PCWSTR, w},
};

/// Windows made full screen here: their style, extended style and rectangle before, to put back.
static SAVED: Mutex<Option<HashMap<isize, (isize, isize, RECT, bool)>>> = Mutex::new(None);

fn class_of(h: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn pid_of(h: HWND) -> u32 {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    pid
}

/// The desktop, the taskbar and this app's own windows are left alone.
fn is_shell(h: HWND) -> bool {
    matches!(class_of(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "XamlExplorerHostIslandWindow")
        || pid_of(h) == unsafe { GetCurrentProcessId() }
}

/// What `toggle_fullscreen` did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fullscreen { Entered, Left, Skipped }

/// The window goes full screen without a border on the screen it is on, or back to how it was
/// when it was made full screen here.
pub fn toggle_fullscreen(hwnd: isize) -> Fullscreen {
    let h = HWND(hwnd as *mut _);
    if hwnd == 0 || !unsafe { IsWindow(Some(h)) }.as_bool() || is_shell(h) { return Fullscreen::Skipped; }
    let mut saved = SAVED.lock().unwrap_or_else(|e| e.into_inner());
    let map = saved.get_or_insert_with(HashMap::new);
    map.retain(|k, _| unsafe { IsWindow(Some(HWND(*k as *mut _))) }.as_bool());
    unsafe {
        if let Some((style, ex, rc, zoomed)) = map.remove(&hwnd) {
            SetWindowLongPtrW(h, GWL_STYLE, style);
            SetWindowLongPtrW(h, GWL_EXSTYLE, ex);
            let _ = SetWindowPos(h, Some(HWND_TOP), rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top, SWP_FRAMECHANGED | SWP_NOOWNERZORDER);
            if zoomed { let _ = ShowWindow(h, windows::Win32::UI::WindowsAndMessaging::SW_MAXIMIZE); }
            return Fullscreen::Left;
        }
        if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); }
        let zoomed = IsZoomed(h).as_bool();
        if zoomed { let _ = ShowWindow(h, SW_RESTORE); }
        let style = GetWindowLongPtrW(h, GWL_STYLE);
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let mut rc = RECT::default();
        let _ = GetWindowRect(h, &mut rc);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() { return Fullscreen::Skipped; }
        let m = mi.rcMonitor;
        map.insert(hwnd, (style, ex, rc, zoomed));
        let frame = (WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MAXIMIZEBOX | WS_MINIMIZEBOX | WS_MAXIMIZE).0 as isize;
        let ex_frame = (WS_EX_DLGMODALFRAME | WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE).0 as isize;
        SetWindowLongPtrW(h, GWL_STYLE, style & !frame);
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex & !ex_frame);
        let _ = SetWindowPos(h, Some(HWND_TOP), m.left, m.top, m.right - m.left, m.bottom - m.top, SWP_FRAMECHANGED | SWP_NOOWNERZORDER);
        Fullscreen::Entered
    }
}

/// How a program was ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended { Now, AskedAdmin, Refused }

/// Ends the program that owns the window at once, like "End task" in Task Manager. A program running
/// as administrator can't be ended from here: Windows is asked (its UAC prompt) to end it and its child processes.
pub fn force_close(hwnd: isize) -> Ended {
    let h = HWND(hwnd as *mut _);
    if hwnd == 0 || !unsafe { IsWindow(Some(h)) }.as_bool() || is_shell(h) { return Ended::Refused; }
    let pid = pid_of(h);
    if pid == 0 || pid == 4 { return Ended::Refused; }
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, pid) {
            let ok = TerminateProcess(p, 1).is_ok();
            let _ = CloseHandle(p);
            if ok { return Ended::Now; }
        }
        let args: Vec<u16> = format!("/F /T /PID {pid}").encode_utf16().chain([0]).collect();
        let r = ShellExecuteW(None, w!("runas"), w!("taskkill.exe"), PCWSTR(args.as_ptr()), PCWSTR::null(), SW_HIDE);
        if r.0 as isize > 32 { Ended::AskedAdmin } else { Ended::Refused }
    }
}
