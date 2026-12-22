pub mod classifier;
pub mod commands;
pub mod crypto;
pub mod db;
mod screenshots;
pub mod watcher;

use commands::AppState;
use db::Database;
use tauri::Listener;
use tauri::{
    Emitter, Manager, PhysicalPosition, WindowEvent,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let quick_paste_shortcut =
        Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyV);

    let incognito = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyI);
    let chain = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyQ);
    let queue = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyV);
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        if shortcut == &incognito {
                            commands::toggle_monitoring(app.state(), app.clone());
                        } else if shortcut == &chain {
                            let enabled = !app
                                .state::<AppState>()
                                .stack
                                .load(std::sync::atomic::Ordering::SeqCst);
                            commands::set_stack_mode(enabled, app.state(), app.clone());
                        } else if shortcut == &queue {
                            let _ = app.emit_to("main", "paste-next", ());
                        }
                    }
                    if shortcut == &quick_paste_shortcut && event.state() == ShortcutState::Pressed
                    {
                        if app
                            .state::<AppState>()
                            .stack
                            .load(std::sync::atomic::Ordering::SeqCst)
                        {
                            let _ = app.emit_to("main", "paste-next", ());
                            return;
                        }
                        if let Some(win) = app.get_webview_window("quick-paste") {
                            if win.is_visible().unwrap_or(false) {
                                let _ = win.hide();
                            } else {
                                if let Ok(pos) = app.cursor_position() {
                                    let x = (pos.x as i32 - 120).max(20);
                                    let y = (pos.y as i32 + 12).max(20);
                                    let _ = win.set_position(PhysicalPosition::new(x, y));
                                }
                                let _ = win.show();
                                let _ = win.set_focus();
                                let _ = app.emit("quick-paste-opened", ());
                            }
                        }
                    }
                })
                .build(),
        )
        .setup(move |app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            let db_path = app_data_dir.join("\x63\x6c\x69\x70\x76\x61\x75\x6c\x74\x2e\x64\x62");

            let database =
                Database::init(&db_path).expect("failed to initialize ZyphClip SQLite DB");
            app.manage(AppState::new(database));

            // Register Ctrl+Shift+V global shortcut
            if let Err(err) = app.global_shortcut().register(quick_paste_shortcut) {
                eprintln!("[ZyphClip] Failed to register Ctrl+Shift+V shortcut: {err}");
            }

            for (shortcut, name) in [
                (incognito, "Ctrl+Alt+I"),
                (queue, "Ctrl+Alt+V"),
                (chain, "Ctrl+Shift+Q"),
            ] {
                if let Err(error) = app.global_shortcut().register(shortcut) {
                    eprintln!("[ZyphClip] Could not register {name}: {error}");
                }
            }

            // Build System Tray
            let open_item = MenuItem::with_id(app, "open", "Open ZyphClip", true, None::<&str>)?;
            let pause_item =
                MenuItem::with_id(app, "pause", "Pause Monitoring", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&open_item, &pause_item, &quit_item])?;

            let pause_item_clone = pause_item.clone();
            app.listen("monitoring-changed", move |e| {
                let _ = pause_item_clone.set_text(if e.payload() == "true" {
                    "Resume Monitoring"
                } else {
                    "Pause Monitoring"
                });
            });
            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .tooltip("ZyphClip")
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.unminimize();
                            let _ = win.set_focus();
                        }
                    }
                    "pause" => {
                        commands::toggle_monitoring(app.state(), app.clone());
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(win) = tray.app_handle().get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.unminimize();
                            let _ = win.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder.build(app)?;

            watcher::start_clipboard_watcher(app.handle().clone());
            watcher::start_self_destruct_worker(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| match (window.label(), event) {
            ("main", WindowEvent::CloseRequested { api, .. }) => {
                api.prevent_close();
                let state = window.state::<AppState>();
                let _ = commands::lock_vault(state);
                let _ = window.emit("vault-locked", ());
                let _ = window.hide();
            }
            ("quick-paste", WindowEvent::Focused(false)) => {
                let _ = window.hide();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::extract_text,
            commands::get_clips,
            commands::paste_queue_item,
            commands::export_history,
            commands::save_backup,
            commands::share_image,
            commands::stop_sharing,
            commands::restore_history,
            commands::get_folder_counts,
            commands::set_stack_mode,
            commands::get_stack_mode,
            commands::get_screenshots,
            commands::get_vault_auto_destruct,
            commands::set_vault_auto_destruct,
            commands::preview_file,
            commands::copy_file_clip,
            commands::copy_clip,
            commands::paste_clip,
            commands::hide_quick_paste,
            commands::is_monitoring_paused,
            commands::toggle_monitoring,
            commands::toggle_pin,
            commands::set_self_destruct,
            commands::delete_clip,
            commands::clear_history,
            commands::add_manual_clip,
            commands::has_vault_passphrase,
            commands::is_vault_unlocked,
            commands::setup_vault_passphrase,
            commands::unlock_vault,
            commands::lock_vault,
            commands::move_to_vault,
            commands::get_blacklist,
            commands::add_blacklist_app,
            commands::remove_blacklist_app,
            commands::get_active_app_name,
            commands::copy_image,
            commands::save_image_png,
            commands::reveal_in_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ZyphClip application");
}
