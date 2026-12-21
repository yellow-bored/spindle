#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bilibili;
mod commands;
mod library;
mod proxy;
mod state;

use axum::Router;
use library::{LibraryStore, SettingsStore};
use proxy::{bind_browser_safe_loopback, build_router, ProxyState};
use state::AppState;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

fn boxed_error(message: String) -> Box<dyn std::error::Error> {
    Box::new(std::io::Error::new(std::io::ErrorKind::Other, message))
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "显示 Spindle", true, None::<&str>)?;
    let lock_item = MenuItem::with_id(app, "lock", "切换鼠标穿透（Ctrl+Alt+L）", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出 Spindle", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &lock_item, &quit_item])?;
    TrayIconBuilder::with_id("spindle-tray")
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("Spindle")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                let _ = commands::show_main(app);
            }
            "lock" => {
                if let Err(error) = commands::toggle_click_through(app) {
                    eprintln!("[tray] {error}");
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = commands::show_main(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(tauri_plugin_window_state::StateFlags::POSITION)
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        if let Err(error) = commands::toggle_click_through(app) {
                            eprintln!("[shortcut] {error}");
                        }
                    }
                })
                .build(),
        )
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| boxed_error(format!("无法定位应用数据目录：{error}")))?;
            let library = Arc::new(
                LibraryStore::open(&data_dir)
                    .map_err(boxed_error)?,
            );
            let settings = Arc::new(
                SettingsStore::open(&data_dir)
                    .map_err(boxed_error)?,
            );

            let listener = bind_browser_safe_loopback()
                .map_err(|error| boxed_error(format!("无法启动本地音频代理：{error}")))?;
            let port = listener
                .local_addr()
                .map_err(|error| boxed_error(format!("无法读取代理端口：{error}")))?
                .port();
            let proxy_state = ProxyState::new(library.covers_dir().to_path_buf())
                .map_err(boxed_error)?;
            let server_state = proxy_state.clone();

            app.manage(AppState {
                bili: Arc::new(bilibili::BiliClient::new().map_err(boxed_error)?),
                library,
                settings,
                proxy: proxy_state,
                proxy_base_url: format!("http://127.0.0.1:{port}"),
                click_through: AtomicBool::new(false),
            });

            tauri::async_runtime::spawn(async move {
                match tokio::net::TcpListener::from_std(listener) {
                    Ok(listener) => {
                        let router: Router = build_router(server_state);
                        if let Err(error) = axum::serve(listener, router).await {
                            eprintln!("[proxy] local server stopped: {error}");
                        }
                    }
                    Err(error) => eprintln!("[proxy] failed to start: {error}"),
                }
            });

            let initial_settings = app.state::<AppState>().settings.get();
            if let Some(window) = app.get_webview_window("main") {
                window
                    .set_always_on_top(initial_settings.always_on_top)
                    .map_err(|error| boxed_error(format!("无法设置窗口置顶：{error}")))?;
                let _ = window.set_ignore_cursor_events(false);
                if let Err(error) = commands::apply_pet_window_mode(&window, "pet") {
                    eprintln!("[window] initial region failed: {error}");
                }
            }

            setup_tray(app)?;

            let shortcut = Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::KeyL,
            );
            if let Err(error) = app.global_shortcut().register(shortcut) {
                eprintln!("[shortcut] Ctrl+Alt+L is unavailable: {error}");
            }

            // Let the webview paint its transparent scene before the window is
            // revealed from the frontend. This fallback guarantees the window
            // can still appear if the page is slow.
            let handle: AppHandle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(1600)).await;
                if let Some(window) = handle.get_webview_window("main") {
                    if !window.is_visible().unwrap_or(false) {
                        let _ = window.show();
                    }
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::import_bv,
            commands::import_bv_into,
            commands::create_release,
            commands::update_release,
            commands::delete_release,
            commands::remove_track,
            commands::reorder_tracks,
            commands::resolve_audio,
            commands::save_settings,
            commands::set_always_on_top,
            commands::set_click_through,
            commands::get_click_through,
            commands::show_window,
            commands::hide_window,
            commands::quit_app,
            commands::start_drag,
            commands::set_pet_window_mode,
            commands::is_cursor_inside_window,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Spindle");
}
