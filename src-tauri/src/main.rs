// Desk Cat: a transparent, always-on-top window that sits on the taskbar
// and plays a real kitten. Clicks pass through everywhere except the cat
// and its little panels.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;
use std::time::Duration;

use serde::Deserialize;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow};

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
            &pet, &play, &sep()?, &focus25, &focus50, &break5, &stop, &sep()?, &size, &sound, &toggle, &home,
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
        .manage(HitRects::default())
        .invoke_handler(tauri::generate_handler![set_hit_rects, snap_to_taskbar])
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
