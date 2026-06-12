mod crypto;
mod database;
mod error;
mod state;
mod commands;
mod password_gen;
mod auth;
mod system;

use state::AppState;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, Emitter};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--minimized"])))
        .manage(AppState::new())
        .setup(|app| {
            // 监听窗口事件用于空闲锁定
            if let Some(window) = app.get_webview_window("main") {
                let app_handle = app.handle().clone();
                window.on_window_event(move |event| {
                    use tauri::WindowEvent;
                    match event {
                        WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed => {
                            // 窗口关闭或最小化后启动5分钟计时器
                            let app = app_handle.clone();
                            std::thread::spawn(move || {
                                std::thread::sleep(std::time::Duration::from_secs(300));
                                if let Some(state) = app.try_state::<AppState>() {
                                    if state.is_unlocked() {
                                        state.lock();
                                        let _ = app.emit("vault-locked", ());
                                    }
                                }
                            });
                        }
                        _ => {}
                    }
                });
            }

            // Register global hotkey
            use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
            let shortcut: Shortcut = "CmdOrCtrl+Shift+P".parse().unwrap();

            let _ = app.global_shortcut().on_shortcut(shortcut, move |app, _shortcut, _event| {
                if let Some(window) = app.get_webview_window("main") {
                    if window.is_visible().unwrap_or(false) {
                        let _ = window.hide();
                    } else {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            });

            // System tray menu
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let show = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let lock = MenuItem::with_id(app, "lock", "Lock Vault", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&show, &lock, &quit])?;

            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Passkey Manager")
                .on_menu_event(|app, event| {
                    match event.id.as_ref() {
                        "quit" => {
                            app.exit(0);
                        }
                        "show" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        "lock" => {
                            if let Some(state) = app.try_state::<AppState>() {
                                state.lock();
                            }
                            let _ = app.emit("vault-locked", ());
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: tauri::tray::MouseButton::Left, .. } = event {
                        if let Some(app) = tray.app_handle().get_webview_window("main") {
                            let _ = app.show();
                            let _ = app.set_focus();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::create_vault,
            commands::unlock_vault,
            commands::lock_vault,
            commands::is_unlocked,
            commands::create_group,
            commands::update_group,
            commands::delete_group,
            commands::list_groups,
            commands::create_entry,
            commands::list_entries,
            commands::search_entries,
            commands::save_vault,
            commands::update_entry,
            commands::delete_entry,
            commands::list_trash,
            commands::restore_entry,
            commands::permanent_delete_entry,
            commands::cleanup_trash,
            commands::generate_password,
            commands::calculate_password_strength,
            commands::is_windows_hello_available,
            commands::authenticate_windows_hello,
            commands::store_windows_hello_key,
            commands::unlock_vault_with_windows_hello,
            commands::remove_windows_hello_key,
            commands::copy_password_with_timeout,
            commands::auto_fill_password,
            commands::fetch_website_icon,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
