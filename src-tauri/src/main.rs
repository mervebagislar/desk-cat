// Desk Cat: a transparent, always-on-top window that sits on the taskbar
// and plays a real kitten. Clicks pass through everywhere except the cat
// and its little panels.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod browser;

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
fn find_browser() -> Option<browser::Target> {
    browser::find()
}

/// Moves the cat window so the cat sits on the browser window's top edge,
/// `from_right` logical px left of the window's right side (the close
/// button is about 190 px in).
#[tauri::command]
fn perch_on(window: WebviewWindow, home: tauri::State<Home>, target: browser::Target, from_right: Option<f64>) {
    if let Ok(pos) = window.outer_position() {
        home.0.lock().unwrap().get_or_insert(pos);
    }
    let (Ok(size), Ok(scale)) = (window.outer_size(), window.scale_factor()) else { return };
    let area_top = window
        .current_monitor()
        .ok()
        .flatten()
        .map(|m| m.work_area().position.y)
        .unwrap_or(0);
    let px = |v: f64| (v * scale) as i32;
    // Not enough room above a maximised window: sit on its tab bar instead.
    let feet_y = if target.y - px(170.0) < area_top { target.y + px(44.0) } else { target.y + px(4.0) };
    let cat_center_x = target.x + target.w - px(from_right.unwrap_or(190.0));
    let x = cat_center_x - size.width as i32 / 2;
    let y = feet_y - size.height as i32;
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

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
    tauri::async_runtime::spawn_blocking(move || {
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
    Ok(dist)
}

#[tauri::command]
fn stop_walk(walk: tauri::State<'_, WalkGen>) {
    walk.0.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
fn close_browser(hwnd: isize) {
    browser::close(hwnd);
}

/// Back to where the cat was before perching (or the taskbar corner).
#[tauri::command]
fn go_home(window: WebviewWindow, home: tauri::State<Home>) {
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

/// A dropped path as a folder: the folder itself, or a file's folder.
#[tauri::command]
fn as_folder(path: String) -> Option<String> {
    let p = Path::new(&path);
    if p.is_dir() {
        Some(path)
    } else {
        p.parent().filter(|d| d.is_dir()).map(|d| d.to_string_lossy().into_owned())
    }
}

/// Opens a folder in Explorer (Finder on macOS). Only folders, never files,
/// so nothing gets run.
#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    if !Path::new(&path).is_dir() {
        return Err("not a folder".into());
    }
    #[cfg(windows)]
    let program = "explorer";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let program = "xdg-open";
    std::process::Command::new(program).arg(&path).spawn().map(|_| ()).map_err(|e| e.to_string())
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
    let tr = sys_lang_is_turkish();
    let t = |tr_text: &'static str, en_text: &'static str| if tr { tr_text } else { en_text };

    let pet = MenuItem::with_id(app, "pet", t("Sev", "Pet"), true, None::<&str>)?;
    let play = MenuItem::with_id(app, "play", t("Oyna", "Play"), true, None::<&str>)?;
    let sound = MenuItem::with_id(app, "sound", t("Sesi aç / kapat", "Sound on / off"), true, None::<&str>)?;
    let close_browser = MenuItem::with_id(app, "close_browser", t("Tarayıcıyı kapat", "Close the browser"), true, None::<&str>)?;
    let fetch_folder = MenuItem::with_id(app, "fetch_folder", t("Klasörü getir", "Fetch my folder"), true, None::<&str>)?;
    let change_folder = MenuItem::with_id(app, "change_folder", t("Klasörü değiştir…", "Change folder…"), true, None::<&str>)?;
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
            &pet, &play, &close_browser, &fetch_folder, &sep()?, &focus25, &focus50, &break5, &stop, &sep()?,
            &close_on_focus, &change_folder, &size, &sound, &toggle, &home,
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

fn sys_lang_is_turkish() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .any(|v| v.to_lowercase().starts_with("tr"))
        || cfg!(target_os = "windows") && windows_ui_is_turkish()
}

#[cfg(target_os = "windows")]
fn windows_ui_is_turkish() -> bool {
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // Primary language id for Turkish is 0x1F.
    unsafe { GetUserDefaultUILanguage() & 0x3FF == 0x1F }
}

#[cfg(not(target_os = "windows"))]
fn windows_ui_is_turkish() -> bool {
    false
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
            as_folder,
            open_folder,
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
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Desk Cat");
}
