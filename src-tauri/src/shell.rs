use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    App, AppHandle, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, Window, WindowEvent,
};

use crate::locale::prefers_chinese;

static COMPACT_HIDDEN_AT: Mutex<Option<Instant>> = Mutex::new(None);
static COMPACT_SHOWN_AT: Mutex<Option<Instant>> = Mutex::new(None);

pub fn install(app: &App) -> tauri::Result<()> {
    create_app_menu(app)?;
    create_compact(app.handle())?;
    create_about(app.handle())?;
    create_tray(app.handle())?;
    Ok(())
}

fn create_app_menu(app: &App) -> tauri::Result<()> {
    let about = MenuItem::with_id(app, "about", "About AccountHub", true, None::<&str>)?;
    let services = PredefinedMenuItem::services(app, None)?;
    let hide = PredefinedMenuItem::hide(app, None)?;
    let hide_others = PredefinedMenuItem::hide_others(app, None)?;
    let show_all = PredefinedMenuItem::show_all(app, None)?;
    let quit = PredefinedMenuItem::quit(app, None)?;
    let separator_one = PredefinedMenuItem::separator(app)?;
    let separator_two = PredefinedMenuItem::separator(app)?;
    let separator_three = PredefinedMenuItem::separator(app)?;
    let app_submenu = Submenu::with_items(
        app,
        "AccountHub",
        true,
        &[
            &about,
            &separator_one,
            &services,
            &separator_two,
            &hide,
            &hide_others,
            &show_all,
            &separator_three,
            &quit,
        ],
    )?;
    let file_submenu = Submenu::with_items(
        app,
        "File",
        true,
        &[&PredefinedMenuItem::close_window(app, None)?],
    )?;
    let menu = Menu::with_items(app, &[&app_submenu, &file_submenu])?;
    app.set_menu(menu)?;
    Ok(())
}

pub fn on_menu_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    if event.id().as_ref() == "about" {
        show_about(app);
    }
}

pub fn on_window_event(window: &Window, event: &WindowEvent) {
    match (window.label(), event) {
        ("compact", WindowEvent::Focused(false)) => {
            let just_shown = COMPACT_SHOWN_AT
                .lock()
                .ok()
                .and_then(|shown| *shown)
                .is_some_and(|at| at.elapsed() < Duration::from_millis(400));
            if !just_shown {
                hide_compact(window.app_handle());
            }
        }
        ("compact", WindowEvent::CloseRequested { api, .. }) => {
            api.prevent_close();
            hide_compact(window.app_handle());
        }
        ("main", WindowEvent::CloseRequested { api, .. }) => {
            api.prevent_close();
            let _ = window.hide();
        }
        ("about", WindowEvent::CloseRequested { api, .. }) => {
            api.prevent_close();
            let _ = window.hide();
        }
        _ => {}
    }
}

pub fn show_main(app: &AppHandle) {
    hide_compact(app);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn hide_compact(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("compact")
        && window.is_visible().unwrap_or(false)
    {
        let _ = window.hide();
        if let Ok(mut hidden) = COMPACT_HIDDEN_AT.lock() {
            *hidden = Some(Instant::now());
        }
    }
}

fn create_compact(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, "compact", WebviewUrl::default())
        .title("AccountHub")
        .inner_size(374.0, 418.0)
        .resizable(false)
        .decorations(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .visible(false)
        .shadow(true)
        .initialization_script("window.__ACCOUNTHUB_VIEW__='compact';")
        .build()?;
    Ok(())
}

fn create_about(app: &AppHandle) -> tauri::Result<()> {
    let mut builder = WebviewWindowBuilder::new(app, "about", WebviewUrl::default())
        .title("About AccountHub")
        .inner_size(288.0, 266.0)
        .min_inner_size(288.0, 266.0)
        .max_inner_size(288.0, 266.0)
        .resizable(false)
        .decorations(true);
    #[cfg(target_os = "macos")]
    {
        builder = builder
            .title_bar_style(tauri::TitleBarStyle::Transparent)
            .hidden_title(true);
    }
    builder
        .visible(false)
        .initialization_script("window.__ACCOUNTHUB_VIEW__='about';")
        .build()?;
    Ok(())
}

pub fn show_about(app: &AppHandle) {
    let Some(window) = app.get_webview_window("about") else {
        return;
    };
    if let (Ok(Some(monitor)), Ok(window_size)) = (window.current_monitor(), window.outer_size()) {
        let monitor_size = monitor.size();
        let monitor_position = monitor.position();
        let x =
            monitor_position.x + monitor_size.width.saturating_sub(window_size.width) as i32 / 2;
        let y = monitor_position.y
            + monitor_size.height.saturating_sub(window_size.height) as i32 / 2
            - 36;
        let _ = window.set_position(PhysicalPosition::new(x, y.max(monitor_position.y)));
    }
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
}

fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let chinese = prefers_chinese();
    let show = MenuItem::with_id(
        app,
        "show",
        if chinese {
            "打开主窗口"
        } else {
            "Open Main Window"
        },
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(
        app,
        "quit",
        if chinese { "退出" } else { "Quit" },
        true,
        None::<&str>,
    )?;
    let menu = Menu::with_items(app, &[&show, &separator, &quit])?;
    let icon = tray_icon()?;
    let _tray = TrayIconBuilder::with_id("accounts")
        .menu(&menu)
        .icon(icon)
        .tooltip("AccountHub")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                toggle_compact(tray.app_handle(), rect);
            }
        })
        .build(app)?;
    Ok(())
}

fn tray_icon() -> tauri::Result<Image<'static>> {
    let bytes = include_bytes!("../icons/32x32.png");
    let image = image::load_from_memory(bytes)
        .map_err(|error| tauri::Error::InvalidIcon(std::io::Error::other(error.to_string())))?
        .to_rgba8();
    let (width, height) = image.dimensions();
    Ok(Image::new_owned(image.into_raw(), width, height))
}

fn toggle_compact(app: &AppHandle, rect: Rect) {
    let Some(window) = app.get_webview_window("compact") else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        hide_compact(app);
        return;
    }
    if let Ok(hidden) = COMPACT_HIDDEN_AT.lock()
        && hidden.is_some_and(|at| at.elapsed() < Duration::from_millis(250))
    {
        return;
    }
    place_compact(&window, rect);
    if let Ok(mut shown) = COMPACT_SHOWN_AT.lock() {
        *shown = Some(Instant::now());
    }
    let _ = window.show();
    let _ = window.set_focus();
}

fn place_compact(window: &WebviewWindow, rect: Rect) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let origin = rect.position.to_physical::<f64>(scale);
    let tray = rect.size.to_physical::<f64>(scale);
    let width = 374.0 * scale;
    let height = 418.0 * scale;
    let monitors = window.available_monitors().unwrap_or_default();
    let monitor = monitors.into_iter().find(|monitor| {
        let position = monitor.position();
        let size = monitor.size();
        origin.x >= position.x as f64
            && origin.y >= position.y as f64
            && origin.x < position.x as f64 + size.width as f64
            && origin.y < position.y as f64 + size.height as f64
    });
    let (left, top, right, bottom) = if let Some(monitor) = monitor {
        let work = monitor.work_area();
        (
            work.position.x as f64,
            work.position.y as f64,
            work.position.x as f64 + work.size.width as f64,
            work.position.y as f64 + work.size.height as f64,
        )
    } else {
        (0.0, 0.0, origin.x + width, origin.y + height + tray.height)
    };
    let mut x = origin.x + tray.width - width;
    let mut y = if origin.y < top + (bottom - top) / 2.0 {
        origin.y + tray.height + 4.0
    } else {
        origin.y - height - 4.0
    };
    x = x.clamp(left, (right - width).max(left));
    y = y.clamp(top, (bottom - height).max(top));
    let _ = window.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
}
