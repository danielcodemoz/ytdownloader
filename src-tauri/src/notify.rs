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

pub fn apply_window_icon(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if let Some(icon) = app.default_window_icon() {
        let _ = window.set_icon(icon.clone());
    }
    #[cfg(windows)]
    if let Some(hwnd) = window_hwnd(&window) {
        pin_taskbar_icon(hwnd);
    }
}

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

#[cfg(windows)]
fn window_hwnd(window: &tauri::WebviewWindow) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = window.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win) => Some(win.hwnd.get() as isize),
        _ => None,
    }
}

/// An explicit AppUserModelID makes Windows take the taskbar icon from a
/// shortcut. Point that shortcut at the exe icon so the button is not blank.
#[cfg(windows)]
fn pin_taskbar_icon(hwnd: isize) {
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }
    #[repr(C)]
    struct PropertyKey {
        fmtid: Guid,
        pid: u32,
    }
    #[repr(C)]
    struct PropVariant {
        vt: u16,
        reserved1: u16,
        reserved2: u16,
        reserved3: u16,
        data: *const u16,
        rest: u64,
    }

    #[link(name = "shell32")]
    extern "system" {
        fn SHGetPropertyStoreForWindow(
            hwnd: isize,
            riid: *const Guid,
            ppv: *mut *mut c_void,
        ) -> i32;
    }

    type SetValue =
        unsafe extern "system" fn(*mut c_void, *const PropertyKey, *const PropVariant) -> i32;
    type Commit = unsafe extern "system" fn(*mut c_void) -> i32;
    type Release = unsafe extern "system" fn(*mut c_void) -> u32;

    let iid = Guid {
        data1: 0x886D_8EEB,
        data2: 0x8CF2,
        data3: 0x4446,
        data4: [0x8D, 0x02, 0xCD, 0xBA, 0x1D, 0xBD, 0xCF, 0x99],
    };
    let mut store: *mut c_void = std::ptr::null_mut();
    let hr = unsafe { SHGetPropertyStoreForWindow(hwnd, &iid, &mut store) };
    if hr < 0 || store.is_null() {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        unsafe {
            let release: Release = std::mem::transmute(*(*(store as *const *const usize)).add(2));
            release(store);
        }
        return;
    };
    let icon = format!("{},0", exe.display());
    let wide: Vec<u16> = OsStr::new(&icon)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let key = PropertyKey {
        fmtid: Guid {
            data1: 0x9F4C_2855,
            data2: 0x9F79,
            data3: 0x4B39,
            data4: [0xA8, 0xD0, 0xE1, 0xD4, 0x2D, 0xE1, 0xD5, 0xF3],
        },
        pid: 3,
    };
    let value = PropVariant {
        vt: 31,
        reserved1: 0,
        reserved2: 0,
        reserved3: 0,
        data: wide.as_ptr(),
        rest: 0,
    };
    unsafe {
        let vtable = *(store as *const *const usize);
        let set_value: SetValue = std::mem::transmute(*vtable.add(6));
        let commit: Commit = std::mem::transmute(*vtable.add(7));
        let release: Release = std::mem::transmute(*vtable.add(2));
        let _ = set_value(store, &key, &value);
        let _ = commit(store);
        release(store);
    }
}
