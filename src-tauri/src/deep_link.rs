//! Browser deep links: `ytdownloader://add?url=<percent-encoded http(s) URL>`.
//!
//! MediaPulse (and anything else) opens that URL. This module only decodes and
//! checks it. The page address is data: it is handed to the paste box and is
//! never interpolated into a shell command or passed to yt-dlp from here.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_deep_link::DeepLinkExt;
use url::Url;

use crate::logging;
use crate::sites::{self, is_blocked_url, is_supported_url};
use crate::url_safety::canonical_youtube_url;

/// Encoded deep links are larger than the page URL they carry.
pub const MAX_RAW_BYTES: usize = 8 * 1024;
/// Page URL after decoding. Long enough for a playlist link, short enough to reject abuse.
pub const MAX_URL_CHARS: usize = 2048;
const DEDUP_WINDOW: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeepLinkReason {
    TooLong,
    Malformed,
    MissingUrl,
    NotHttp,
    Blocked,
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepLinkResult {
    pub id: u64,
    pub accepted: bool,
    pub url: Option<String>,
    pub reason: Option<DeepLinkReason>,
}

/// Decode `ytdownloader://add?url=...` into one supported http(s) page URL.
pub fn parse_add_link(raw: &str) -> Result<String, DeepLinkReason> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('|') || trimmed.contains('\0') {
        return Err(DeepLinkReason::Malformed);
    }
    if trimmed.len() > MAX_RAW_BYTES {
        return Err(DeepLinkReason::TooLong);
    }
    let parsed = Url::parse(trimmed).map_err(|_| DeepLinkReason::Malformed)?;
    if !parsed.scheme().eq_ignore_ascii_case("ytdownloader") {
        return Err(DeepLinkReason::Malformed);
    }
    if !is_add_action(&parsed) {
        return Err(DeepLinkReason::Malformed);
    }
    let mut page: Option<String> = None;
    for (key, value) in parsed.query_pairs() {
        if key.eq_ignore_ascii_case("url") {
            // The first `url` wins. A second parameter cannot override a rejection.
            page = Some(value.into_owned());
            break;
        }
    }
    let Some(page) = page else {
        return Err(DeepLinkReason::MissingUrl);
    };
    if page.chars().count() > MAX_URL_CHARS {
        return Err(DeepLinkReason::TooLong);
    }
    validate_page_url(&page)
}

fn is_add_action(parsed: &Url) -> bool {
    if let Some(host) = parsed.host_str() {
        if host.eq_ignore_ascii_case("add") {
            return true;
        }
        if !host.is_empty() {
            return false;
        }
    }
    parsed
        .path_segments()
        .and_then(|mut segments| segments.find(|segment| !segment.is_empty()))
        .is_some_and(|segment| segment.eq_ignore_ascii_case("add"))
}

fn validate_page_url(raw: &str) -> Result<String, DeepLinkReason> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(DeepLinkReason::MissingUrl);
    }
    if trimmed.chars().count() > MAX_URL_CHARS {
        return Err(DeepLinkReason::TooLong);
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) || trimmed.contains('\\') {
        return Err(DeepLinkReason::Malformed);
    }
    let parsed = Url::parse(trimmed).map_err(|_| DeepLinkReason::Malformed)?;
    if parsed.scheme() != "https" && parsed.scheme() != "http" {
        return Err(DeepLinkReason::NotHttp);
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(DeepLinkReason::Malformed);
    }
    if parsed.host_str().is_none() {
        return Err(DeepLinkReason::Malformed);
    }
    let normalized = parsed.as_str();
    if is_blocked_url(normalized) {
        return Err(DeepLinkReason::Blocked);
    }
    if !is_supported_url(normalized) {
        return Err(DeepLinkReason::Unsupported);
    }
    let canonical = if sites::is_youtube(normalized) {
        canonical_youtube_url(normalized)
    } else {
        normalized.to_string()
    };
    if canonical.chars().count() > MAX_URL_CHARS
        || canonical
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
        || !is_supported_url(&canonical)
    {
        return Err(DeepLinkReason::Unsupported);
    }
    Ok(canonical)
}

pub struct DeepLinkInbox {
    next_id: AtomicU64,
    pending: Mutex<Vec<DeepLinkResult>>,
    recent: Mutex<VecDeque<(String, Instant)>>,
}

impl DeepLinkInbox {
    pub fn new() -> Self {
        Self {
            next_id: AtomicU64::new(1),
            pending: Mutex::new(Vec::new()),
            recent: Mutex::new(VecDeque::new()),
        }
    }

    pub fn peek(&self) -> Vec<DeepLinkResult> {
        self.pending
            .lock()
            .map(|pending| pending.clone())
            .unwrap_or_default()
    }

    pub fn ack(&self, ids: &[u64]) {
        if let Ok(mut pending) = self.pending.lock() {
            pending.retain(|item| !ids.contains(&item.id));
        }
    }

    fn push(
        &self,
        accepted: bool,
        url: Option<String>,
        reason: Option<DeepLinkReason>,
    ) -> DeepLinkResult {
        let result = DeepLinkResult {
            id: self.next_id.fetch_add(1, Ordering::Relaxed),
            accepted,
            url,
            reason,
        };
        if let Ok(mut pending) = self.pending.lock() {
            pending.push(result.clone());
            if pending.len() > 20 {
                let extra = pending.len() - 20;
                pending.drain(0..extra);
            }
        }
        result
    }

    /// Returns false when this exact outcome was just delivered (plugin event + argv scan).
    fn remember(&self, key: &str) -> bool {
        let Ok(mut recent) = self.recent.lock() else {
            return true;
        };
        let now = Instant::now();
        recent.retain(|(_, at)| now.duration_since(*at) < DEDUP_WINDOW);
        if recent.iter().any(|(seen, _)| seen == key) {
            return false;
        }
        recent.push_back((key.to_string(), now));
        if recent.len() > 32 {
            recent.pop_front();
        }
        true
    }
}

pub fn install(app: &tauri::App) {
    app.manage(DeepLinkInbox::new());
    {
        let handle = app.handle().clone();
        app.deep_link().on_open_url(move |event| {
            let raws: Vec<String> = event
                .urls()
                .into_iter()
                .map(|url| url.to_string())
                .collect();
            deliver(&handle, &raws);
        });
    }
    if let Ok(Some(urls)) = app.deep_link().get_current() {
        let raws: Vec<String> = urls.into_iter().map(|url| url.to_string()).collect();
        deliver(app.handle(), &raws);
    }
    // The NSIS installer registers the scheme for release builds. Dev builds
    // (and Linux) have no installer, so register against the current executable.
    #[cfg(any(target_os = "linux", all(debug_assertions, windows)))]
    {
        if let Err(error) = app.deep_link().register_all() {
            logging::log(
                app.handle(),
                "warn",
                &format!("Could not register the ytdownloader:// protocol: {error}"),
            );
        }
    }
}

/// Second-instance argv. The deep-link plugin also receives this list; duplicates are ignored.
pub fn deliver_argv(app: &AppHandle, argv: &[String]) {
    let raws: Vec<String> = argv
        .iter()
        .filter(|arg| arg.to_ascii_lowercase().contains("ytdownloader:"))
        .cloned()
        .collect();
    if !raws.is_empty() {
        deliver(app, &raws);
    }
}

pub fn deliver(app: &AppHandle, raw_links: &[String]) {
    crate::show_main_window(app);
    let Some(inbox) = app.try_state::<DeepLinkInbox>() else {
        return;
    };
    for raw in raw_links {
        let parsed = parse_add_link(raw);
        let key = match &parsed {
            Ok(url) => format!("ok:{url}"),
            Err(reason) => format!("err:{reason:?}:{raw}"),
        };
        if !inbox.remember(&key) {
            continue;
        }
        let result = match parsed {
            Ok(url) => {
                let site = sites::detect_site(&url)
                    .map(|site| site.label())
                    .unwrap_or("link");
                logging::log(
                    app,
                    "info",
                    &format!("Deep link added to the paste box ({site})"),
                );
                inbox.push(true, Some(url), None)
            }
            Err(reason) => {
                logging::log(app, "warn", &format!("Deep link rejected ({reason:?})"));
                inbox.push(false, None, Some(reason))
            }
        };
        let _ = app.emit("deeplink://result", &result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(page: &str) -> String {
        format!("ytdownloader://add?url={}", urlencoding_minimal(page))
    }

    fn urlencoding_minimal(value: &str) -> String {
        let mut out = String::new();
        for byte in value.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    out.push(byte as char);
                }
                _ => out.push_str(&format!("%{byte:02X}")),
            }
        }
        out
    }

    #[test]
    fn accepts_encoded_supported_sites_and_canonicalizes_youtube() {
        let url = parse_add_link(&encoded(
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ&pp=tracking",
        ))
        .unwrap();
        assert_eq!(url, "https://www.youtube.com/watch?v=dQw4w9WgXcQ");
        assert!(url.starts_with("https://"));
        assert!(!url.contains('\n') && !url.contains('\r'));

        assert_eq!(
            parse_add_link(&encoded("https://vimeo.com/76979871")).unwrap(),
            "https://vimeo.com/76979871"
        );
        assert_eq!(
            parse_add_link(&encoded(
                "https://www.tiktok.com/@user/video/7300000000000000000"
            ))
            .unwrap(),
            "https://www.tiktok.com/@user/video/7300000000000000000"
        );
        assert!(parse_add_link(&encoded("https://x.com/user/status/1")).is_ok());
        assert!(parse_add_link(&encoded("http://instagram.com/reel/Cabc/")).is_ok());
        assert!(parse_add_link(&encoded("https://fb.watch/abc/")).is_ok());
    }

    #[test]
    fn survives_the_url_crate_reserialization() {
        let raw = encoded("https://youtu.be/dQw4w9WgXcQ?si=abc");
        let again = Url::parse(&raw).unwrap().to_string();
        assert_eq!(
            parse_add_link(&again).unwrap(),
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
        );
    }

    #[test]
    fn accepts_add_with_a_trailing_slash() {
        let raw = format!(
            "ytdownloader://add/?url={}",
            urlencoding_minimal("https://youtu.be/dQw4w9WgXcQ")
        );
        assert_eq!(
            parse_add_link(&raw).unwrap(),
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
        );
    }

    #[test]
    fn rejects_other_schemes_lookalikes_and_blocked_sites() {
        assert_eq!(
            parse_add_link(&encoded("file:///C:/Windows/notepad.exe")),
            Err(DeepLinkReason::NotHttp)
        );
        assert_eq!(
            parse_add_link(&encoded("javascript:alert(1)")),
            Err(DeepLinkReason::NotHttp)
        );
        assert_eq!(
            parse_add_link(&encoded("https://example.com/watch?v=abc")),
            Err(DeepLinkReason::Unsupported)
        );
        assert_eq!(
            parse_add_link(&encoded("https://youtube.com.evil.test/watch?v=abc")),
            Err(DeepLinkReason::Unsupported)
        );
        assert_eq!(
            parse_add_link(&encoded("https://www.udemy.com/course/rust/")),
            Err(DeepLinkReason::Blocked)
        );
        assert_eq!(
            parse_add_link(&encoded("https://app.hotmart.com/club/x")),
            Err(DeepLinkReason::Blocked)
        );
    }

    #[test]
    fn rejects_credentials_controls_and_unknown_actions() {
        assert_eq!(
            parse_add_link(&encoded(
                "https://user:pass@www.youtube.com/watch?v=dQw4w9WgXcQ"
            )),
            Err(DeepLinkReason::Malformed)
        );
        assert_eq!(
            parse_add_link(&encoded(
                "https://www.youtube.com/watch?v=dQw4w9WgXcQ\ncalc"
            )),
            Err(DeepLinkReason::Malformed)
        );
        assert_eq!(
            parse_add_link("ytdownloader://open?url=https%3A%2F%2Fyoutu.be%2FdQw4w9WgXcQ"),
            Err(DeepLinkReason::Malformed)
        );
        assert_eq!(
            parse_add_link("https://youtu.be/dQw4w9WgXcQ"),
            Err(DeepLinkReason::Malformed)
        );
        assert_eq!(
            parse_add_link("ytdownloader://add"),
            Err(DeepLinkReason::MissingUrl)
        );
        assert_eq!(
            parse_add_link("ytdownloader://add?url="),
            Err(DeepLinkReason::MissingUrl)
        );
        assert_eq!(
            parse_add_link("ytdownloader://add?url=https%3A%2F%2Fyoutu.be%2FdQw4w9WgXcQ|calc"),
            Err(DeepLinkReason::Malformed)
        );
    }

    #[test]
    fn first_url_parameter_wins_so_a_later_one_cannot_bypass() {
        let raw = format!(
            "ytdownloader://add?url={}&url={}",
            urlencoding_minimal("https://example.com/video"),
            urlencoding_minimal("https://www.youtube.com/watch?v=dQw4w9WgXcQ")
        );
        assert_eq!(parse_add_link(&raw), Err(DeepLinkReason::Unsupported));
    }

    #[test]
    fn limits_raw_and_page_url_length() {
        let huge = "ytdownloader://add?url=".to_string() + &"a".repeat(MAX_RAW_BYTES);
        assert_eq!(parse_add_link(&huge), Err(DeepLinkReason::TooLong));

        let page = format!(
            "https://www.youtube.com/watch?v={}",
            "a".repeat(MAX_URL_CHARS)
        );
        assert_eq!(
            parse_add_link(&encoded(&page)),
            Err(DeepLinkReason::TooLong)
        );
    }

    #[test]
    fn returned_url_is_a_plain_http_address() {
        let url = parse_add_link(&encoded("https://www.youtube.com/shorts/abc123XYZ-_")).unwrap();
        assert!(url.starts_with("https://") || url.starts_with("http://"));
        assert!(!url.to_ascii_lowercase().starts_with("ytdownloader:"));
        assert!(!url.contains('|') && !url.contains('\n'));
    }
}
