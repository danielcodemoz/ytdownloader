mod binaries;
mod clipboard;
mod commands;
mod deep_link;
mod downloader;
mod errors;
mod history;
mod hotkeys;
mod logging;
mod media;
mod models;
mod notify;
mod pdf;
mod schedule;
mod settings;
mod sites;
mod tools_manager;
mod url_safety;
mod watch;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use commands::AppState;
use logging::LogStore;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    load_dev_env();
    notify::register_app_identity();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            show_main_window(app);
            // The deep-link feature already forwards a matching URL. Scan argv
            // as well so a runtime-registered scheme is not dropped, and so a
            // second Windows instance still delivers ytdownloader://add?url=.
            deep_link::deliver_argv(app, &argv);
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .setup(|app| {
            app.manage(LogStore::new());
            // Consolidate a split yt-dlp install (updated file in the identifier
            // folder, old bundled file next to the exe) before the window opens.
            if let Err(error) = binaries::resolve_ytdlp(app.handle()) {
                logging::log(app.handle(), "warn", &error.user_message());
            }
            let settings = settings::load_settings(app.handle());
            let manager = downloader::queue::DownloadManager::new(
                app.handle().clone(),
                settings.parallel_downloads,
            );
            let tools = Arc::new(tools_manager::ToolsManager::new());
            watch::spawn_watch_loop(app.handle().clone(), manager.clone());
            schedule::spawn_schedule_loop(app.handle().clone(), manager.clone());
            clipboard::spawn_clipboard_watcher(app.handle().clone());
            app.manage(AppState { manager, tools });
            let _ = settings::app_temp_dir(app.handle());
            setup_tray(app.handle())?;
            notify::apply_window_icon(app.handle());
            sync_autostart(app.handle(), settings.launch_at_startup);
            if std::env::args().any(|arg| arg == "--autostart") {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            if let Err(error) = hotkeys::apply(app.handle(), &settings) {
                logging::log(app.handle(), "warn", &error);
            }
            deep_link::install(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::analyze_urls,
            commands::probe_audio_languages,
            commands::start_downloads,
            commands::cancel_download,
            commands::cancel_all,
            commands::retry_download,
            commands::retry_failed,
            commands::pause_download,
            commands::resume_download,
            commands::reorder_queue,
            commands::remove_download,
            commands::clear_completed,
            commands::get_queue,
            commands::choose_download_directory,
            commands::get_settings,
            commands::save_settings,
            commands::get_binary_versions,
            commands::get_diagnostics,
            commands::check_ytdlp_update,
            commands::update_ytdlp,
            commands::clear_ytdlp_cache,
            commands::get_history,
            commands::clear_history,
            commands::export_history_pdf,
            commands::list_watched_playlists,
            commands::watch_playlist,
            commands::unwatch_playlist,
            commands::set_watch_auto_download,
            commands::get_watch_paused,
            commands::set_watch_paused,
            commands::set_watch_global_paused,
            commands::check_watched_playlists,
            commands::list_schedules,
            commands::create_schedule,
            commands::cancel_schedule,
            commands::remove_schedule,
            commands::export_link_list,
            commands::copy_text,
            commands::open_file,
            commands::open_folder,
            commands::open_app_data_folder,
            commands::get_logs,
            commands::ffmpeg_get_media_info,
            commands::tools_start_job,
            commands::tools_cancel_job,
            commands::choose_file,
            commands::choose_files,
            commands::save_file,
            commands::app_check_update,
            commands::app_install_update,
            commands::get_download_stats,
            commands::ffmpeg_list_jobs,
            commands::ffmpeg_clear_jobs,
            commands::ffmpeg_remove_job,
            commands::peek_deep_link_results,
            commands::ack_deep_link_results,
        ])
        .build(tauri::generate_context!())
        .expect("error while running ytDownloader")
        .run(|app, event| {
            if matches!(
                event,
                tauri::RunEvent::Exit | tauri::RunEvent::ExitRequested { .. }
            ) {
                notify::hide_tray(app);
            }
        });
}

fn setup_tray(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    if app.tray_by_id("main-tray").is_some() {
        return Ok(());
    }
    let show = MenuItem::with_id(app, "show", "Show ytDownloader", true, None::<&str>)?;
    let hide = MenuItem::with_id(app, "hide", "Hide", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &hide, &quit])?;
    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or("missing window icon")?;

    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .menu(&menu)
        .tooltip("ytDownloader")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main_window(app),
            "hide" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            "quit" => {
                notify::hide_tray(app);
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
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    let warned = Arc::new(AtomicBool::new(false));
    if let Some(window) = app.get_webview_window("main") {
        let warned = Arc::clone(&warned);
        let handle = app.clone();
        window.on_window_event(move |event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if let Some(window) = handle.get_webview_window("main") {
                    let _ = window.hide();
                }
                if !warned.swap(true, Ordering::Relaxed) {
                    show_notification(
                        &handle,
                        "ytDownloader",
                        "Still running in the system tray. Click the icon to open it again.",
                    );
                }
            }
        });
    }
    Ok(())
}

pub(crate) fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn show_notification(app: &tauri::AppHandle, title: &str, body: &str) {
    notify::show_notification(app, title, body);
}

pub(crate) fn sync_autostart(app: &tauri::AppHandle, enabled: bool) {
    use tauri_plugin_autostart::ManagerExt;
    let auto = app.autolaunch();
    let result = if enabled { auto.enable() } else { auto.disable() };
    if let Err(error) = result {
        logging::log(app, "warn", &format!("autostart: {error}"));
    }
}

/// Keep the process alive across sign-out: tray on close, and launch at startup.
pub(crate) fn enable_stay_alert(app: &tauri::AppHandle) {
    let mut settings = settings::load_settings(app);
    if !settings.launch_at_startup {
        settings.launch_at_startup = true;
        if let Err(error) = settings::save_settings(app, &settings) {
            logging::log(app, "warn", &error.user_message());
        }
    }
    sync_autostart(app, true);
}

fn load_dev_env() {
    let mut candidates = vec![
        std::path::PathBuf::from(".env"),
        std::path::PathBuf::from("../.env"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(".env"));
        }
    }
    for path in candidates {
        if path.exists() {
            let _ = dotenvy::from_path(&path);
            break;
        }
    }
}
