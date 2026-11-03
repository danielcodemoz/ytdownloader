use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Message(String),
    #[error("Required component unavailable")]
    MissingBinary(String),
    #[error("Invalid URL")]
    #[allow(dead_code)]
    InvalidUrl(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
}

impl AppError {
    pub fn user_message(&self) -> String {
        match self {
            AppError::Message(msg) => msg.clone(),
            AppError::MissingBinary(name) => {
                format!("{name} is missing or unavailable")
            }
            AppError::InvalidUrl(_) => "This link is not from a supported site.".into(),
            AppError::Io(err) => format!("File system error: {err}"),
            AppError::Json(_) => "Could not read video information.".into(),
            AppError::Tauri(_) => "Application error.".into(),
        }
    }
}

pub fn map_ytdlp_error(stderr: &str, cancelled: bool) -> String {
    if cancelled {
        return "Download was cancelled".into();
    }
    let lower = stderr.to_lowercase();
    if lower.contains("private video") {
        return "Private video".into();
    }
    if lower.contains("video unavailable")
        || lower.contains("video is unavailable")
        || lower.contains("this video is not available")
        || lower.contains("has been removed")
    {
        return "Video unavailable".into();
    }
    if lower.contains("sign in to confirm your age")
        || lower.contains("age-restricted")
        || lower.contains("confirm your age")
    {
        return "Age-restricted content requires authentication".into();
    }
    if lower.contains("login required")
        || lower.contains("log in")
        || lower.contains("login to")
        || lower.contains("requires authentication")
        || lower.contains("you need to log in")
        || lower.contains("use --cookies")
        || lower.contains("cookies-from-browser")
        || lower.contains("this content isn't available")
        || lower.contains("not available to everyone")
    {
        return "This post is private or needs a login. Only public videos can be downloaded; for your own account, turn on browser cookies in Settings.".into();
    }
    if lower.contains("drm") {
        return "This video is DRM-protected and cannot be downloaded.".into();
    }
    if lower.contains("unsupported url") {
        return "This link is not a video ytDownloader can read.".into();
    }
    if lower.contains("members-only") || lower.contains("join this channel") {
        return "This video requires channel membership or authentication".into();
    }
    if lower.contains("http error 429") || lower.contains("too many requests") {
        return "YouTube temporarily rejected the request".into();
    }
    if lower.contains("unable to download webpage")
        || lower.contains("urlopen error")
        || lower.contains("network is unreachable")
        || lower.contains("timed out")
        || lower.contains("temporary failure in name resolution")
    {
        return "Network connection failed".into();
    }
    if lower.contains("requested format is not available")
        || lower.contains("requested format not available")
    {
        return "Requested quality is unavailable".into();
    }
    if lower.contains("ffmpeg") && (lower.contains("not found") || lower.contains("is not installed"))
    {
        return "FFmpeg is missing or unavailable".into();
    }
    if lower.contains("signature") && lower.contains("n challenge")
        || lower.contains("only images")
        || lower.contains("po token")
        || lower.contains("gvs po token")
    {
        return "yt-dlp needs to be updated".into();
    }
    if lower.contains("unavailable videos") {
        return "Playlist contains unavailable videos".into();
    }
    if lower.contains("http error 403") {
        return "YouTube temporarily rejected the request".into();
    }
    "The download could not be completed.".into()
}

pub fn truncate_log(text: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if out.len() >= max_chars {
            out.push_str("\n…");
            break;
        }
        out.push(ch);
    }
    out
}
