//! Finding the browser window the cat should sit on, and closing it.
//! Windows only; on other systems no browser is ever found.

use serde::{Deserialize, Serialize};

/// A browser window in physical screen pixels.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Target {
    pub hwnd: isize,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[cfg(windows)]
mod imp {
    use super::Target;
    use std::ffi::c_void;
    use windows::core::{BOOL, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowRect, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
        PostMessageW, WM_CLOSE,
    };

    const BROWSERS: &[&str] = &[
        "chrome.exe",
        "msedge.exe",
        "firefox.exe",
        "brave.exe",
        "opera.exe",
        "vivaldi.exe",
        "arc.exe",
        "zen.exe",
    ];

    fn exe_name(hwnd: HWND) -> Option<String> {
        unsafe {
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == 0 {
                return None;
            }
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
            let _ = CloseHandle(process);
            ok.ok()?;
            let path = String::from_utf16_lossy(&buf[..len as usize]);
            path.rsplit('\\').next().map(|s| s.to_lowercase())
        }
    }

    // EnumWindows walks top-level windows front to back, so the first browser
    // window that passes these checks is the one on top.
    unsafe extern "system" fn visit(hwnd: HWND, out: LPARAM) -> BOOL {
        let found = &mut *(out.0 as *mut Option<Target>);
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() || GetWindowTextLengthW(hwnd) == 0 {
            return true.into();
        }
        let mut cloaked = 0u32;
        let cloak_read = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        );
        if cloak_read.is_ok() && cloaked != 0 {
            return true.into();
        }
        match exe_name(hwnd) {
            Some(name) if BROWSERS.contains(&name.as_str()) => {}
            _ => return true.into(),
        }
        // The extended frame bounds leave out the invisible resize border.
        let mut r = RECT::default();
        let bounds = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut c_void,
            std::mem::size_of::<RECT>() as u32,
        );
        if bounds.is_err() && GetWindowRect(hwnd, &mut r).is_err() {
            return true.into();
        }
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w < 300 || h < 200 {
            return true.into();
        }
        *found = Some(Target { hwnd: hwnd.0 as isize, x: r.left, y: r.top, w, h });
        false.into()
    }

    pub fn find() -> Option<Target> {
        let mut found: Option<Target> = None;
        unsafe {
            let _ = EnumWindows(Some(visit), LPARAM(&mut found as *mut Option<Target> as isize));
        }
        found
    }

    /// Asks the window to close, as clicking its X would. The browser can
    /// still ask "close all tabs?" and restores the tabs next time.
    pub fn close(hwnd: isize) {
        unsafe {
            let _ = PostMessageW(Some(HWND(hwnd as *mut c_void)), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Target;
    pub fn find() -> Option<Target> {
        None
    }
    pub fn close(_hwnd: isize) {}
}

pub use imp::{close, find};
