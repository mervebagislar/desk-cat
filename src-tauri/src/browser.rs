//! Finding the browser window the cat should sit on, and closing it.
//! Windows: EnumWindows + WM_CLOSE. macOS: the window list + the window's
//! own close button through Accessibility (the permission the cat already
//! has for fetching files).

use serde::{Deserialize, Serialize};

/// A browser window in physical screen pixels. `hwnd` is the window handle
/// on Windows and the owning process id on macOS.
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

    pub fn find(_scale: f64) -> Option<Target> {
        let mut found: Option<Target> = None;
        unsafe {
            let _ = EnumWindows(Some(visit), LPARAM(&mut found as *mut Option<Target> as isize));
        }
        found
    }

    /// Asks the window to close, as clicking its X would. The browser can
    /// still ask "close all tabs?" and restores the tabs next time.
    pub fn close(t: &Target, _scale: f64) -> bool {
        unsafe { PostMessageW(Some(HWND(t.hwnd as *mut c_void)), WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok() }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::Target;
    use core_foundation::array::{CFArray, CFArrayRef};
    use core_foundation::base::{CFRelease, CFType, CFTypeRef, TCFType};
    use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
    use core_foundation::number::CFNumber;
    use core_foundation::string::{CFString, CFStringRef};
    use std::ffi::c_void;

    const ON_SCREEN_ONLY: u32 = 1 << 0;
    const EXCLUDE_DESKTOP: u32 = 1 << 4;
    const AX_VALUE_CGPOINT: u32 = 1;
    const AX_VALUE_CGSIZE: u32 = 2;

    #[repr(C)]
    #[derive(Default)]
    struct Pair(f64, f64);

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> CFArrayRef;
        fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
        fn AXUIElementCopyAttributeValue(el: CFTypeRef, attr: CFStringRef, value: *mut CFTypeRef) -> i32;
        fn AXUIElementPerformAction(el: CFTypeRef, action: CFStringRef) -> i32;
        fn AXValueGetValue(v: CFTypeRef, kind: u32, out: *mut c_void) -> bool;
    }

    const BROWSERS: &[&str] = &[
        "Safari",
        "Safari Technology Preview",
        "Google Chrome",
        "Google Chrome Canary",
        "Chromium",
        "Firefox",
        "Firefox Developer Edition",
        "Microsoft Edge",
        "Brave Browser",
        "Arc",
        "Opera",
        "Vivaldi",
        "Zen",
        "Zen Browser",
        "Orion",
        "DuckDuckGo",
    ];

    fn num(d: &CFDictionary<CFString, CFType>, key: &'static str) -> Option<f64> {
        d.find(CFString::from_static_string(key))?.downcast::<CFNumber>()?.to_f64()
    }

    /// The window list runs front to back; the first ordinary browser window
    /// in it is the one on top. Window titles would need Screen Recording,
    /// but owner names and bounds do not.
    pub fn find(scale: f64) -> Option<Target> {
        unsafe {
            let list = CGWindowListCopyWindowInfo(ON_SCREEN_ONLY | EXCLUDE_DESKTOP, 0);
            if list.is_null() {
                return None;
            }
            let list: CFArray<CFDictionary> = CFArray::wrap_under_create_rule(list);
            for raw in list.iter() {
                let d: CFDictionary<CFString, CFType> =
                    CFDictionary::wrap_under_get_rule(raw.as_concrete_TypeRef() as CFDictionaryRef);
                if num(&d, "kCGWindowLayer") != Some(0.0) {
                    continue;
                }
                let Some(owner) = d
                    .find(CFString::from_static_string("kCGWindowOwnerName"))
                    .and_then(|v| v.downcast::<CFString>())
                    .map(|s| s.to_string())
                else {
                    continue;
                };
                if !BROWSERS.contains(&owner.as_str()) {
                    continue;
                }
                let Some(bounds) = d
                    .find(CFString::from_static_string("kCGWindowBounds"))
                    .and_then(|v| v.downcast::<CFDictionary>())
                else {
                    continue;
                };
                let b: CFDictionary<CFString, CFType> =
                    CFDictionary::wrap_under_get_rule(bounds.as_concrete_TypeRef());
                let (Some(x), Some(y), Some(w), Some(h)) =
                    (num(&b, "X"), num(&b, "Y"), num(&b, "Width"), num(&b, "Height"))
                else {
                    continue;
                };
                if w < 300.0 || h < 200.0 {
                    continue;
                }
                let pid = num(&d, "kCGWindowOwnerPID")? as isize;
                let px = |v: f64| (v * scale).round() as i32;
                return Some(Target { hwnd: pid, x: px(x), y: px(y), w: px(w), h: px(h) });
            }
            None
        }
    }

    unsafe fn attr(el: CFTypeRef, name: &str) -> Option<CFTypeRef> {
        let a = CFString::new(name);
        let mut out: CFTypeRef = std::ptr::null();
        (AXUIElementCopyAttributeValue(el, a.as_concrete_TypeRef(), &mut out) == 0 && !out.is_null()).then_some(out)
    }

    unsafe fn pair(el: CFTypeRef, name: &str, kind: u32) -> Option<Pair> {
        let v = attr(el, name)?;
        let mut p = Pair::default();
        AXValueGetValue(v, kind, &mut p as *mut Pair as *mut c_void);
        CFRelease(v);
        Some(p)
    }

    /// Presses the red close button of the browser window that matches the
    /// target's place and size, as a click on it would.
    /// Notes what happened, in ~/Library/Logs/Desk Cat/desk-cat.log, so a
    /// close that did nothing can be looked into.
    fn log(msg: &str) {
        use std::io::Write;
        let Some(home) = std::env::var_os("HOME") else { return };
        let dir = std::path::Path::new(&home).join("Library/Logs/Desk Cat");
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("desk-cat.log")) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let _ = writeln!(f, "{now} {msg}");
        }
    }

    unsafe fn press_close(w: CFTypeRef, what: &str) -> bool {
        let mut out: CFTypeRef = std::ptr::null();
        let a = CFString::from_static_string("AXCloseButton");
        let err = AXUIElementCopyAttributeValue(w, a.as_concrete_TypeRef(), &mut out);
        if err != 0 || out.is_null() {
            log(&format!("close: {what}: no close button (AX error {err})"));
            return false;
        }
        let press = CFString::from_static_string("AXPress");
        let err = AXUIElementPerformAction(out, press.as_concrete_TypeRef());
        CFRelease(out);
        log(&format!("close: {what}: pressed the close button (AX error {err})"));
        err == 0
    }

    /// Presses the red close button of the browser window: the one whose
    /// place and size are closest to the target's, else the app's front one.
    pub fn close(t: &Target, scale: f64) -> bool {
        let want = [t.x, t.y, t.w, t.h].map(|v| v as f64 / scale);
        log(&format!("close: pid {} target {:?} (points)", t.hwnd, want));
        unsafe {
            let app = AXUIElementCreateApplication(t.hwnd as i32);
            if app.is_null() {
                log("close: no app element");
                return false;
            }
            let mut pressed = false;
            let mut out: CFTypeRef = std::ptr::null();
            let a = CFString::from_static_string("AXWindows");
            let err = AXUIElementCopyAttributeValue(app, a.as_concrete_TypeRef(), &mut out);
            if err != 0 || out.is_null() {
                log(&format!("close: cannot list windows (AX error {err}; -25211 = no Accessibility permission)"));
            } else {
                let wins: CFArray<CFType> = CFArray::wrap_under_create_rule(out as CFArrayRef);
                let mut best: Option<(f64, CFTypeRef)> = None;
                for w in wins.iter() {
                    let w = w.as_CFTypeRef();
                    let (Some(p), Some(s)) =
                        (pair(w, "AXPosition", AX_VALUE_CGPOINT), pair(w, "AXSize", AX_VALUE_CGSIZE))
                    else {
                        continue;
                    };
                    let off = (p.0 - want[0]).abs() + (p.1 - want[1]).abs() + (s.0 - want[2]).abs() + (s.1 - want[3]).abs();
                    log(&format!("close: window at {:?} size {:?}, off by {off}", (p.0, p.1), (s.0, s.1)));
                    if best.map_or(true, |(b, _)| off < b) {
                        best = Some((off, w));
                    }
                }
                if let Some((off, w)) = best.filter(|(off, _)| *off < 60.0) {
                    pressed = press_close(w, &format!("closest window (off by {off})"));
                }
            }
            if !pressed {
                for name in ["AXFocusedWindow", "AXMainWindow"] {
                    if let Some(w) = attr(app, name) {
                        pressed = press_close(w, name);
                        CFRelease(w);
                        if pressed {
                            break;
                        }
                    }
                }
            }
            CFRelease(app);
            pressed
        }
    }
}

#[cfg(all(not(windows), not(target_os = "macos")))]
mod imp {
    use super::Target;
    pub fn find(_scale: f64) -> Option<Target> {
        None
    }
    pub fn close(_t: &Target, _scale: f64) -> bool {
        false
    }
}

pub use imp::{close, find};
