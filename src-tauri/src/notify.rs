use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

const TRAY_ID: &str = "main-tray";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppNotice {
    title: String,
    body: String,
}

#[derive(Default)]
struct Pending {
    completed: u32,
    failed: u32,
    last_ok: Option<String>,
    last_fail: Option<String>,
    flush_scheduled: bool,
}

static PENDING: Mutex<Pending> = Mutex::new(Pending {
    completed: 0,
    failed: 0,
    last_ok: None,
    last_fail: None,
    flush_scheduled: false,
});

pub fn register_app_identity() {
    #[cfg(windows)]
    {
        set_process_aumid("com.ytdownloader.app");
    }
}

pub fn hide_tray(app: &AppHandle) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_visible(false);
    }
}

pub fn show_notification(app: &AppHandle, title: &str, body: &str) {
    if title == "Download completed" || title == "Download failed" {
        queue_download_notice(app, title == "Download completed", body);
        return;
    }
    present(app, title, body);
}

fn queue_download_notice(app: &AppHandle, ok: bool, body: &str) {
    let should_flush = {
        let Ok(mut pending) = PENDING.lock() else {
            present(
                app,
                if ok {
                    "Download completed"
                } else {
                    "Download failed"
                },
                body,
            );
            return;
        };
        if ok {
            pending.completed = pending.completed.saturating_add(1);
            pending.last_ok = Some(body.to_string());
        } else {
            pending.failed = pending.failed.saturating_add(1);
            pending.last_fail = Some(body.to_string());
        }
        if pending.flush_scheduled {
            false
        } else {
            pending.flush_scheduled = true;
            true
        }
    };
    if should_flush {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(1800)).await;
            flush_download_notices(&app);
        });
    }
}

fn flush_download_notices(app: &AppHandle) {
    let snapshot = {
        let Ok(mut pending) = PENDING.lock() else {
            return;
        };
        let snapshot = (
            pending.completed,
            pending.failed,
            pending.last_ok.take(),
            pending.last_fail.take(),
        );
        *pending = Pending::default();
        snapshot
    };
    let (completed, failed, last_ok, last_fail) = snapshot;
    if completed == 0 && failed == 0 {
        return;
    }
    let (title, body) = match (completed, failed) {
        (1, 0) => (
            "Download completed".to_string(),
            last_ok.unwrap_or_else(|| "Video downloaded".into()),
        ),
        (n, 0) if n > 1 => (
            "Downloads completed".to_string(),
            format!("{n} videos downloaded"),
        ),
        (0, 1) => (
            "Download failed".to_string(),
            last_fail.unwrap_or_else(|| "A download failed".into()),
        ),
        (0, n) => (
            "Downloads failed".to_string(),
            format!("{n} downloads failed"),
        ),
        (ok, bad) => (
            "Downloads finished".to_string(),
            format!("{ok} completed, {bad} failed"),
        ),
    };
    present(app, &title, &body);
}

fn present(app: &AppHandle, title: &str, body: &str) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(&format!("ytDownloader — {title}")));
    }
    let _ = app.emit(
        "app://notice",
        AppNotice {
            title: title.to_string(),
            body: body.to_string(),
        },
    );
}

#[cfg(windows)]
fn set_process_aumid(id: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "shell32")]
    extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    }

    let wide: Vec<u16> = OsStr::new(id)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
    }
}
