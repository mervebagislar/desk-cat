//! Finding the window that opened in front (after the cat opens a file or
//! folder) and moving it, so the cat can pull it onto the screen.
//! Windows: Win32. macOS: the Accessibility API, which needs the user's OK
//! once (System Settings > Privacy & Security > Accessibility).
//! Positions and sizes are in physical pixels on Windows and in points on
//! macOS; main.rs converts.

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[cfg(windows)]
mod imp {
    use super::Frame;
    use std::ffi::c_void;
    use std::sync::Mutex;
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsZoomed, SetWindowPos, ShowWindow,
        SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SW_RESTORE,
    };

    static GRABBED: Mutex<Option<isize>> = Mutex::new(None);

    pub fn trusted(_prompt: bool) -> bool {
        true
    }

    /// An opaque id for the window in front, if it is not ours.
    pub fn front() -> Option<isize> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return None;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == std::process::id() {
                return None;
            }
            Some(hwnd.0 as isize)
        }
    }

    pub fn grab(id: isize) -> Option<Frame> {
        unsafe {
            let hwnd = HWND(id as *mut c_void);
            if IsZoomed(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let mut r = RECT::default();
            GetWindowRect(hwnd, &mut r).ok()?;
            *GRABBED.lock().unwrap() = Some(id);
            Some(Frame { x: r.left as f64, y: r.top as f64, w: (r.right - r.left) as f64, h: (r.bottom - r.top) as f64 })
        }
    }

    pub fn move_grabbed(x: f64, y: f64) -> bool {
        let Some(id) = *GRABBED.lock().unwrap() else { return false };
        unsafe {
            SetWindowPos(
                HWND(id as *mut c_void),
                None,
                x.round() as i32,
                y.round() as i32,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
            .is_ok()
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::Frame;
    use core_foundation::base::{CFEqual, CFRelease, CFRetain, CFTypeRef, TCFType};
    use core_foundation::boolean::CFBoolean;
    use core_foundation::dictionary::CFDictionary;
    use core_foundation::string::{CFString, CFStringRef};
    use std::ffi::c_void;
    use std::sync::Mutex;

    type AXUIElementRef = CFTypeRef;
    const AX_VALUE_CGPOINT: u32 = 1;
    const AX_VALUE_CGSIZE: u32 = 2;

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct CGSize {
        w: f64,
        h: f64,
    }

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        static kAXTrustedCheckOptionPrompt: CFStringRef;
        fn AXIsProcessTrustedWithOptions(options: CFTypeRef) -> bool;
        fn AXUIElementCreateSystemWide() -> AXUIElementRef;
        fn AXUIElementCopyAttributeValue(el: AXUIElementRef, attr: CFStringRef, value: *mut CFTypeRef) -> i32;
        fn AXUIElementSetAttributeValue(el: AXUIElementRef, attr: CFStringRef, value: CFTypeRef) -> i32;
        fn AXUIElementGetPid(el: AXUIElementRef, pid: *mut i32) -> i32;
        fn AXValueCreate(kind: u32, value: *const c_void) -> CFTypeRef;
        fn AXValueGetValue(v: CFTypeRef, kind: u32, out: *mut c_void) -> bool;
    }

    // Retained AXUIElementRefs, stored as usize so the statics are Send.
    static FRONT: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static GRABBED: Mutex<Option<usize>> = Mutex::new(None);

    pub fn trusted(prompt: bool) -> bool {
        unsafe {
            let key = CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt);
            let opts = CFDictionary::from_CFType_pairs(&[(key, CFBoolean::from(prompt))]);
            AXIsProcessTrustedWithOptions(opts.as_CFTypeRef())
        }
    }

    unsafe fn copy_attr(el: AXUIElementRef, name: &str) -> Option<CFTypeRef> {
        let attr = CFString::new(name);
        let mut out: CFTypeRef = std::ptr::null();
        if AXUIElementCopyAttributeValue(el, attr.as_concrete_TypeRef(), &mut out) == 0 && !out.is_null() {
            Some(out)
        } else {
            None
        }
    }

    /// The focused window of the frontmost app, if that app is not us.
    /// Returns an index into FRONT (which keeps the element alive).
    pub fn front() -> Option<isize> {
        unsafe {
            let system = AXUIElementCreateSystemWide();
            let app = copy_attr(system, "AXFocusedApplication");
            CFRelease(system);
            let app = app?;
            let mut pid = 0;
            AXUIElementGetPid(app, &mut pid);
            let win = if pid as u32 == std::process::id() { None } else { copy_attr(app, "AXFocusedWindow") };
            CFRelease(app);
            let win = win?;
            let mut list = FRONT.lock().unwrap();
            // Same window as one seen before: reuse its index.
            for (i, &w) in list.iter().enumerate() {
                if CFEqual(w as CFTypeRef, win) != 0 {
                    CFRelease(win);
                    return Some(i as isize);
                }
            }
            list.push(win as usize);
            Some((list.len() - 1) as isize)
        }
    }

    pub fn grab(id: isize) -> Option<Frame> {
        unsafe {
            let win = *FRONT.lock().unwrap().get(id as usize)? as CFTypeRef;
            // Full-screen windows cannot be moved; leave those alone.
            if let Some(fs) = copy_attr(win, "AXFullScreen") {
                let on = CFBoolean::wrap_under_create_rule(fs as _);
                if bool::from(on) {
                    return None;
                }
            }
            let pos = copy_attr(win, "AXPosition")?;
            let size = copy_attr(win, "AXSize")?;
            let (mut p, mut s) = (CGPoint::default(), CGSize::default());
            AXValueGetValue(pos, AX_VALUE_CGPOINT, &mut p as *mut _ as *mut c_void);
            AXValueGetValue(size, AX_VALUE_CGSIZE, &mut s as *mut _ as *mut c_void);
            CFRelease(pos);
            CFRelease(size);
            let mut grabbed = GRABBED.lock().unwrap();
            if let Some(old) = grabbed.take() {
                CFRelease(old as CFTypeRef);
            }
            CFRetain(win);
            *grabbed = Some(win as usize);
            Some(Frame { x: p.x, y: p.y, w: s.w, h: s.h })
        }
    }

    pub fn move_grabbed(x: f64, y: f64) -> bool {
        let Some(win) = *GRABBED.lock().unwrap() else { return false };
        unsafe {
            let p = CGPoint { x, y };
            let v = AXValueCreate(AX_VALUE_CGPOINT, &p as *const _ as *const c_void);
            let attr = CFString::new("AXPosition");
            let ok = AXUIElementSetAttributeValue(win as CFTypeRef, attr.as_concrete_TypeRef(), v) == 0;
            CFRelease(v);
            ok
        }
    }

    /// Forgets the windows seen while waiting.
    pub fn forget_front() {
        let mut list = FRONT.lock().unwrap();
        for w in list.drain(..) {
            unsafe { CFRelease(w as CFTypeRef) };
        }
    }
}

#[cfg(all(not(windows), not(target_os = "macos")))]
mod imp {
    use super::Frame;
    pub fn trusted(_prompt: bool) -> bool {
        false
    }
    pub fn front() -> Option<isize> {
        None
    }
    pub fn grab(_id: isize) -> Option<Frame> {
        None
    }
    pub fn move_grabbed(_x: f64, _y: f64) -> bool {
        false
    }
}

pub use imp::{front, grab, move_grabbed, trusted};

pub fn forget_front() {
    #[cfg(target_os = "macos")]
    imp::forget_front();
}
