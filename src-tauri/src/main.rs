// Desk Cat: a transparent, always-on-top window that sits on the taskbar
// and plays a real kitten. Clicks pass through everywhere except the cat
// and its little panels.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod browser;
mod grab;

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Deserialize;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, Wry, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

/// Rectangles (CSS px, relative to the window) that should catch the mouse.
#[derive(Clone, Debug, Default, Deserialize)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Default)]
struct HitRects(Mutex<Vec<Rect>>);

#[tauri::command]
fn set_hit_rects(state: tauri::State<HitRects>, rects: Vec<Rect>) {
    *state.0.lock().unwrap() = rects;
}

/// Puts the window in the bottom-right corner, its bottom edge on the taskbar.
#[tauri::command]
fn snap_to_taskbar(window: WebviewWindow) {
    place_on_taskbar(&window);
}

fn place_on_taskbar(win: &WebviewWindow) {
    let monitor = match win.current_monitor() {
        Ok(Some(m)) => m,
        _ => match win.primary_monitor() {
            Ok(Some(m)) => m,
            _ => return,
        },
    };
    let area = monitor.work_area();
    let Ok(size) = win.outer_size() else { return };
    let margin = (24.0 * monitor.scale_factor()) as i32;
    let x = area.position.x + area.size.width as i32 - size.width as i32 - margin;
    let y = area.position.y + area.size.height as i32 - size.height as i32;
    let _ = win.set_position(PhysicalPosition::new(x, y));
}

/// Where the cat sat before it went off to a browser window.
#[derive(Default)]
struct Home(Mutex<Option<PhysicalPosition<i32>>>);

/// The tray's "close the browser when a focus session starts" tick box.
struct CloseOnFocusItem(CheckMenuItem<Wry>);

#[tauri::command]
fn find_browser(window: WebviewWindow) -> Option<browser::Target> {
    browser::find(window.scale_factor().unwrap_or(1.0))
}

/// Moves the cat window so the cat stands on top of the browser window, its
/// middle `from_left` logical px in from the window's left side (else
/// `from_right` px in from its right side). The page keeps `pad` logical px
/// of room under the cat's feet, so the paw can reach the close button.
/// Returns true when it had to stand on the tab bar instead (Windows, a
/// window at the very top of the screen).
#[tauri::command]
fn perch_on(
    window: WebviewWindow,
    home: tauri::State<Home>,
    target: browser::Target,
    from_right: Option<f64>,
    from_left: Option<f64>,
    pad: Option<f64>,
    cat_h: Option<f64>,
) -> i32 {
    if let Ok(pos) = window.outer_position() {
        home.0.lock().unwrap().get_or_insert(pos);
    }
    let (Ok(size), Ok(scale)) = (window.outer_size(), window.scale_factor()) else { return 0 };
    // Top of the screen the cat can stand on (macOS: it is lifted over the menu bar).
    let screen_top = window
        .current_monitor()
        .ok()
        .flatten()
        .map(|m| if cfg!(target_os = "macos") { m.position().y } else { m.work_area().position.y })
        .unwrap_or(0);
    let px = |v: f64| (v * scale) as i32;
    if cfg!(target_os = "macos") {
        set_level(&window, ABOVE_MENU_BAR);
    }
    // Room for the whole cat (and its bubble) above the browser's top edge?
    let need = px(cat_h.unwrap_or(170.0));
    // 0 = stands on the browser's top edge.
    // 1 = no room above: stands on its tab bar, so the paw still reaches the button.
    // 2 = full screen / a window at the very top: the cat stands lower, on the page,
    //     so it is not pushed off the screen (the button is not in reach then).
    let (feet_y, mode) = if target.y - need >= screen_top {
        (target.y + px(1.0), 0)
    } else if target.y + px(BAR_FEET) - need >= screen_top {
        (target.y + px(BAR_FEET), 1)
    } else {
        (screen_top + need, 2)
    };
    let cat_center_x = match from_left {
        Some(l) => target.x + px(l),
        None => target.x + target.w - px(from_right.unwrap_or(190.0)),
    };
    let x = cat_center_x - size.width as i32 / 2;
    let y = feet_y - size.height as i32 + px(pad.unwrap_or(0.0));
    let _ = window.set_position(PhysicalPosition::new(x, y));
    if debug() {
        let w = window.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            eprintln!("[deskcat] perch_on asked y={y} (target y={}) got {:?}", target.y, w.outer_position());
        });
    }
    mode
}

/// macOS window levels: floating (always on top) and just above the menu bar.
const FLOATING: isize = 3;
const ABOVE_MENU_BAR: isize = 26;

#[cfg(target_os = "macos")]
fn set_level(window: &WebviewWindow, level: isize) {
    use std::ffi::{c_char, c_void};
    #[link(name = "objc")]
    extern "C" {
        fn sel_registerName(name: *const c_char) -> *const c_void;
        fn objc_msgSend();
    }
    let Ok(ns) = window.ns_window() else { return };
    let w = window.clone();
    let ns = ns as usize;
    // AppKit wants the main thread.
    let _ = w.run_on_main_thread(move || unsafe {
        let send: extern "C" fn(*mut c_void, *const c_void, isize) = std::mem::transmute(objc_msgSend as *const ());
        send(ns as *mut c_void, sel_registerName(c"setLevel:".as_ptr()), level);
    });
}

#[cfg(not(target_os = "macos"))]
fn set_level(_window: &WebviewWindow, _level: isize) {}

/// How far below a browser window's top edge the cat stands on its tab bar
/// (logical px). The page uses the same number to find the close button.
const BAR_FEET: f64 = 36.0;

/// Bumped to stop a walk in progress.
#[derive(Default)]
struct WalkGen(Arc<AtomicU64>);

/// Slides the window `dx` physical px sideways over `ms`, as the cat walks.
/// Stays on the screen: returns how far it actually went.
#[tauri::command]
async fn walk_by(window: WebviewWindow, walk: tauri::State<'_, WalkGen>, dx: i32, ms: u64) -> Result<i32, ()> {
    let gen = walk.0.clone();
    let me = gen.fetch_add(1, Ordering::SeqCst) + 1;
    let (Ok(start), Ok(size)) = (window.outer_position(), window.outer_size()) else { return Ok(0) };
    let monitor = window.current_monitor().ok().flatten().or_else(|| window.primary_monitor().ok().flatten());
    let target = match monitor {
        Some(m) => {
            // Keep the cat (the middle of the window) on this screen.
            let a = m.work_area();
            let half = size.width as i32 / 2;
            let margin = (60.0 * m.scale_factor()) as i32;
            let lo = a.position.x - half + margin;
            let hi = a.position.x + a.size.width as i32 - half - margin;
            (start.x + dx).clamp(lo.min(start.x), hi.max(start.x))
        }
        None => start.x + dx,
    };
    let dist = target - start.x;
    if dist == 0 {
        return Ok(0);
    }
    let ms = ((ms as f64) * (dist.abs() as f64 / dx.abs().max(1) as f64)).max(1.0);
    let mover = window.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let window = mover;
        let t0 = std::time::Instant::now();
        loop {
            if gen.load(Ordering::SeqCst) != me {
                break;
            }
            let t = (t0.elapsed().as_millis() as f64 / ms).min(1.0);
            let x = start.x + (dist as f64 * t).round() as i32;
            let _ = window.set_position(PhysicalPosition::new(x, start.y));
            if t >= 1.0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    })
    .await
    .map_err(|_| ())?;
    if debug() {
        let now = window.outer_position().map(|p| p.x).unwrap_or(-1);
        eprintln!("[deskcat] walk_by dx={dx} went={dist} window x {} -> {now}", start.x);
    }
    Ok(dist)
}

#[tauri::command]
fn stop_walk(walk: tauri::State<'_, WalkGen>) {
    walk.0.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
fn close_browser(window: WebviewWindow, target: browser::Target) -> bool {
    let closed = browser::close(&target, window.scale_factor().unwrap_or(1.0));
    if debug() {
        eprintln!("[deskcat] close_browser {target:?} closed={closed}");
    }
    closed
}

/// Back to where the cat was before perching (or the taskbar corner).
#[tauri::command]
fn go_home(window: WebviewWindow, home: tauri::State<Home>) {
    if cfg!(target_os = "macos") {
        set_level(&window, FLOATING);
    }
    match home.0.lock().unwrap().take() {
        Some(pos) => {
            let _ = window.set_position(pos);
        }
        None => place_on_taskbar(&window),
    }
}

#[tauri::command]
async fn pick_folder(app: AppHandle) -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().pick_folder(move |picked| {
        let _ = tx.send(picked.map(|p| p.to_string()));
    });
    rx.recv().ok().flatten()
}

#[tauri::command]
async fn pick_file(app: AppHandle) -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().pick_file(move |picked| {
        let _ = tx.send(picked.map(|p| p.to_string()));
    });
    rx.recv().ok().flatten()
}

/// Programs and scripts: the cat opens documents and folders, never these.
fn is_runnable(p: &Path) -> bool {
    const RUNNABLE: &[&str] = &[
        "exe", "msi", "bat", "cmd", "com", "ps1", "vbs", "js", "jse", "wsf", "scr", "lnk", "reg", "app", "command",
        "sh", "pkg", "dmg", "jar",
    ];
    if p.is_dir() {
        // An .app bundle is a folder on macOS.
        return p.extension().is_some_and(|e| e.eq_ignore_ascii_case("app"));
    }
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| RUNNABLE.iter().any(|r| r.eq_ignore_ascii_case(e)))
}

/// Something dropped on the cat that it can fetch later.
#[tauri::command]
fn can_fetch(path: String) -> bool {
    let p = Path::new(&path);
    p.exists() && !is_runnable(p)
}

fn open_path(path: &str) -> Result<(), String> {
    #[cfg(windows)]
    let program = "explorer";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let program = "xdg-open";
    std::process::Command::new(program).arg(path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

fn debug() -> bool {
    std::env::var_os("DESKCAT_DEMO").is_some()
}

/// Where the cat pulls a window from and to, in physical px.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Pull {
    from_x: f64,
    to_x: f64,
    y: f64,
    /// Where the cat stands: the window's left edge.
    cat_x: f64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Fetched {
    /// Set when the window was found and can be pulled.
    pull: Option<Pull>,
    /// macOS: the Accessibility permission is missing.
    needs_permission: bool,
}

/// Opens a document or folder, waits for its window to come up in front and
/// moves it just inside the right edge of the screen, ready to be pulled.
#[tauri::command]
async fn open_and_grab(window: WebviewWindow, path: String) -> Result<Fetched, String> {
    let p = Path::new(&path);
    if !p.exists() {
        return Err("missing".into());
    }
    if is_runnable(p) {
        return Err("runnable".into());
    }
    let trusted = grab::trusted(true);
    if debug() {
        eprintln!("[deskcat] open_and_grab trusted={trusted}");
    }
    let before = if trusted { grab::front() } else { None };
    open_path(&path)?;
    if !trusted {
        return Ok(Fetched { pull: None, needs_permission: cfg!(target_os = "macos") });
    }
    let scale = window.scale_factor().unwrap_or(1.0);
    let area = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())
        .map(|m| *m.work_area());
    let pull = tauri::async_runtime::spawn_blocking(move || {
        let area = area?;
        // macOS reports points; everything else here is physical px.
        let k = if cfg!(target_os = "macos") { scale } else { 1.0 };
        let ax = area.position.x as f64;
        let aw = area.size.width as f64;
        let ay = area.position.y as f64;
        // Where a window of width `w` (physical px) waits at the screen edge.
        let parked = |w: f64| (ax + aw - w * 0.22).max(ax + ((aw - w) / 2.0).max(0.0));

        // Watch closely for the new window and push it to the edge the moment
        // it shows up, so it is barely seen in the middle of the screen.
        let t0 = std::time::Instant::now();
        let mut found = None;
        let mut frame = None;
        while t0.elapsed() < Duration::from_secs(6) {
            std::thread::sleep(Duration::from_millis(15));
            match grab::front() {
                Some(f) if Some(f) != before => {
                    found = Some(f);
                    if let Some(fr) = grab::grab(f) {
                        grab::move_grabbed(parked(fr.w * k) / k, fr.y);
                        frame = Some(fr);
                        break;
                    }
                }
                _ => {}
            }
        }
        // The app may still place or resize its window as it finishes
        // opening: keep it parked for a moment.
        if let (Some(f), Some(_)) = (found, frame) {
            let hold = std::time::Instant::now();
            while hold.elapsed() < Duration::from_millis(500) {
                std::thread::sleep(Duration::from_millis(25));
                if let Some(fr) = grab::grab(f) {
                    let x = parked(fr.w * k) / k;
                    if (fr.x - x).abs() > 1.0 {
                        grab::move_grabbed(x, fr.y);
                    }
                    frame = Some(fr);
                }
            }
        }
        grab::forget_front();
        if debug() {
            eprintln!("[deskcat] open_and_grab found={found:?} frame={frame:?} after {:?}", t0.elapsed());
        }
        let frame = frame?;
        let (w, wy) = (frame.w * k, frame.y * k);
        let to_x = ax + ((aw - w) / 2.0).max(0.0);
        let from_x = parked(w);
        let y = wy.max(ay);
        grab::move_grabbed(from_x / k, y / k);
        Some(Pull { from_x, to_x, y, cat_x: from_x })
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(Fetched { pull, needs_permission: false })
}

/// Slides the grabbed window from `from_x` to `to_x` (physical px) over `ms`.
#[tauri::command]
async fn slide_grabbed(window: WebviewWindow, from_x: f64, to_x: f64, y: f64, ms: u64) -> Result<(), String> {
    let k = if cfg!(target_os = "macos") { window.scale_factor().unwrap_or(1.0) } else { 1.0 };
    tauri::async_runtime::spawn_blocking(move || {
        let t0 = std::time::Instant::now();
        let ms = ms.max(1) as f64;
        loop {
            let t = (t0.elapsed().as_millis() as f64 / ms).min(1.0);
            let x = from_x + (to_x - from_x) * t;
            grab::move_grabbed(x / k, y / k);
            if t >= 1.0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(16));
        }
        if debug() {
            eprintln!("[deskcat] slide_grabbed {from_x} -> {to_x} at y {y}");
        }
    })
    .await
    .map_err(|e| e.to_string())
}

/// Puts the cat (the middle of its window) at `x` physical px, same height.
#[tauri::command]
fn place_cat(window: WebviewWindow, x: f64) {
    let (Ok(pos), Ok(size)) = (window.outer_position(), window.outer_size()) else { return };
    let _ = window.set_position(PhysicalPosition::new(x as i32 - size.width as i32 / 2, pos.y));
}

/// The page owns the settings; it tells the tray what to show.
#[tauri::command]
fn sync_tray(item: tauri::State<CloseOnFocusItem>, close_on_focus: bool) {
    let _ = item.0.set_checked(close_on_focus);
}

/// Polls the cursor and lets clicks through unless it is over a hit rect.
fn start_click_through(app: &AppHandle, win: WebviewWindow) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut ignoring: Option<bool> = None;
        loop {
            std::thread::sleep(Duration::from_millis(40));
            if !win.is_visible().unwrap_or(false) {
                continue;
            }
            let (Ok(cursor), Ok(origin), Ok(scale)) =
                (win.cursor_position(), win.inner_position(), win.scale_factor())
            else {
                continue;
            };
            let lx = (cursor.x - origin.x as f64) / scale;
            let ly = (cursor.y - origin.y as f64) / scale;
            let over = app
                .state::<HitRects>()
                .0
                .lock()
                .unwrap()
                .iter()
                .any(|r| lx >= r.x && lx <= r.x + r.w && ly >= r.y && ly <= r.y + r.h);
            let want = !over;
            if ignoring != Some(want) && win.set_ignore_cursor_events(want).is_ok() {
                ignoring = Some(want);
            }
        }
    });
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    // Always Turkish (the English labels stay for later).
    let tr = true;
    let t = |tr_text: &'static str, en_text: &'static str| if tr { tr_text } else { en_text };

    let pet = MenuItem::with_id(app, "pet", t("Sev", "Pet"), true, None::<&str>)?;
    let play = MenuItem::with_id(app, "play", t("Oyna", "Play"), true, None::<&str>)?;
    let sound = MenuItem::with_id(app, "sound", t("Sesi aç / kapat", "Sound on / off"), true, None::<&str>)?;
    let close_browser = MenuItem::with_id(app, "close_browser", t("Tarayıcıyı kapat", "Close the browser"), true, None::<&str>)?;
    let walk = MenuItem::with_id(app, "walk", t("Yürü", "Walk"), true, None::<&str>)?;
    let sleep = MenuItem::with_id(app, "sleep", t("Uyu", "Sleep"), true, None::<&str>)?;
    let fetch_folder = MenuItem::with_id(app, "fetch_folder", t("Dosya getir…", "Fetch a file…"), true, None::<&str>)?;
    let change_folder = MenuItem::with_id(app, "change_folder", t("Klasör getir…", "Fetch a folder…"), true, None::<&str>)?;
    let close_on_focus = CheckMenuItem::with_id(
        app,
        "close_on_focus",
        t("Odak başlarken tarayıcıyı kapat", "Close the browser when focus starts"),
        true,
        false,
        None::<&str>,
    )?;
    app.manage(CloseOnFocusItem(close_on_focus.clone()));
    let focus25 =MenuItem::with_id(app, "focus:25", t("25 dk odaklan", "Focus 25 min"), true, None::<&str>)?;
    let focus50 = MenuItem::with_id(app, "focus:50", t("50 dk odaklan", "Focus 50 min"), true, None::<&str>)?;
    let break5 = MenuItem::with_id(app, "break:5", t("5 dk mola", "5 min break"), true, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", t("Durdur", "Stop"), true, None::<&str>)?;
    let size_s = MenuItem::with_id(app, "size:small", t("Küçük", "Small"), true, None::<&str>)?;
    let size_m = MenuItem::with_id(app, "size:medium", t("Orta", "Medium"), true, None::<&str>)?;
    let size_l = MenuItem::with_id(app, "size:large", t("Büyük", "Large"), true, None::<&str>)?;
    let size = Submenu::with_items(app, t("Boyut", "Size"), true, &[&size_s, &size_m, &size_l])?;
    let toggle = MenuItem::with_id(app, "toggle", t("Kediyi gizle / göster", "Hide / show cat"), true, None::<&str>)?;
    let home = MenuItem::with_id(app, "home", t("Köşeye geri koy", "Put back in the corner"), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", t("Çık", "Quit"), true, None::<&str>)?;
    let sep = || PredefinedMenuItem::separator(app);

    let menu = Menu::with_items(
        app,
        &[
            &pet, &play, &walk, &sleep, &sep()?, &close_browser, &fetch_folder, &change_folder, &sep()?, &focus25,
            &focus50, &break5, &stop, &sep()?, &close_on_focus, &size, &sound, &toggle, &home,
            &sep()?, &quit,
        ],
    )?;

    TrayIconBuilder::with_id("main")
        .icon(app.default_window_icon().cloned().expect("app icon"))
        .tooltip("Desk Cat")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            let Some(win) = app.get_webview_window("main") else { return };
            match id {
                "quit" => app.exit(0),
                "toggle" => {
                    if win.is_visible().unwrap_or(false) {
                        let _ = win.hide();
                    } else {
                        let _ = win.show();
                    }
                }
                "home" => place_on_taskbar(&win),
                other => {
                    let _ = win.show();
                    let _ = win.emit("tray", other.to_string());
                }
            }
        })
        .build(app)?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(HitRects::default())
        .manage(Home::default())
        .manage(WalkGen::default())
        .invoke_handler(tauri::generate_handler![
            set_hit_rects,
            snap_to_taskbar,
            find_browser,
            perch_on,
            close_browser,
            go_home,
            pick_folder,
            pick_file,
            can_fetch,
            open_and_grab,
            slide_grabbed,
            place_cat,
            walk_by,
            stop_walk,
            sync_tray
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let win = app.get_webview_window("main").expect("main window");
            place_on_taskbar(&win);
            win.show()?;
            start_click_through(app.handle(), win);
            build_tray(app.handle())?;

            // DESKCAT_DEMO=walk,fetch_folder runs those menu actions one after
            // another, for trying things out without clicking.
            if let Ok(steps) = std::env::var("DESKCAT_DEMO") {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(4));
                    for step in steps.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                        eprintln!("[deskcat] demo: {step}");
                        let _ = handle.emit("tray", step.to_string());
                        std::thread::sleep(Duration::from_secs(9));
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Desk Cat");
}
