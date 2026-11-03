//! Which websites ytDownloader accepts, and which it refuses on purpose.
//!
//! YouTube keeps its own, richer path (playlists, oEmbed, audio tracks). The
//! other sites go straight to yt-dlp as single public videos. Paid-course
//! platforms are refused outright: downloading them breaks their terms and is
//! not something this app should help with.

use serde::Serialize;
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Site {
    Youtube,
    Vimeo,
    Tiktok,
    X,
    Instagram,
    Facebook,
}

impl Site {
    pub fn label(self) -> &'static str {
        match self {
            Site::Youtube => "YouTube",
            Site::Vimeo => "Vimeo",
            Site::Tiktok => "TikTok",
            Site::X => "X",
            Site::Instagram => "Instagram",
            Site::Facebook => "Facebook",
        }
    }
}

/// Host suffixes per site. A host matches when it equals the suffix or ends
/// with `.suffix`, so `youtube.com.evil.test` never matches.
const SITE_HOSTS: &[(Site, &[&str])] = &[
    (Site::Youtube, &["youtube.com", "youtu.be"]),
    (Site::Vimeo, &["vimeo.com"]),
    (Site::Tiktok, &["tiktok.com"]),
    (Site::X, &["x.com", "twitter.com"]),
    (Site::Instagram, &["instagram.com"]),
    (Site::Facebook, &["facebook.com", "fb.watch", "fb.com"]),
];

/// Paid-course and DRM-first platforms that are always refused.
const BLOCKED_HOSTS: &[&str] = &[
    "hotmart.com",
    "udemy.com",
    "kiwify.com.br",
    "kiwify.com",
    "coursera.org",
    "skillshare.com",
    "domestika.org",
    "teachable.com",
    "thinkific.com",
    "kajabi.com",
    "netflix.com",
    "disneyplus.com",
    "primevideo.com",
    "max.com",
    "hulu.com",
    "spotify.com",
];

fn host_matches(host: &str, suffix: &str) -> bool {
    host == suffix || host.ends_with(&format!(".{suffix}"))
}

fn parse_web_url(input: &str) -> Option<(Url, String)> {
    let parsed = Url::parse(input.trim()).ok()?;
    if parsed.scheme() != "https" && parsed.scheme() != "http" {
        return None;
    }
    let host = parsed
        .host_str()?
        .trim_end_matches('.')
        .to_ascii_lowercase();
    Some((parsed, host))
}

pub fn detect_site(input: &str) -> Option<Site> {
    let (_, host) = parse_web_url(input)?;
    SITE_HOSTS
        .iter()
        .find(|(_, hosts)| hosts.iter().any(|suffix| host_matches(&host, suffix)))
        .map(|(site, _)| *site)
}

pub fn is_blocked_url(input: &str) -> bool {
    let Some((_, host)) = parse_web_url(input) else {
        return false;
    };
    BLOCKED_HOSTS.iter().any(|suffix| host_matches(&host, suffix))
}

pub fn is_supported_url(input: &str) -> bool {
    !is_blocked_url(input) && detect_site(input).is_some()
}

pub fn is_youtube(input: &str) -> bool {
    detect_site(input) == Some(Site::Youtube)
}

/// Every supported link found in free text (clipboard, hotkeys). YouTube links
/// come back in canonical form; other sites keep their original link.
pub fn extract_supported_urls(text: &str) -> Vec<String> {
    let mut urls = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for raw in text.split(|c: char| c.is_whitespace() || "<>\"'".contains(c)) {
        let Some(start) = raw.find("http") else {
            continue;
        };
        let candidate = raw[start..].trim_end_matches(|c: char| ".,;)]}".contains(c));
        if !is_supported_url(candidate) {
            continue;
        }
        let value = if is_youtube(candidate) {
            crate::url_safety::canonical_youtube_url(candidate)
        } else {
            candidate.to_string()
        };
        if seen.insert(value.clone()) {
            urls.push(value);
        }
    }
    urls
}

/// A short, stable id for a non-YouTube link, used when yt-dlp gives none.
pub fn fallback_id(input: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    input.trim().hash(&mut hasher);
    format!("link-{:x}", hasher.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_supported_sites() {
        assert_eq!(detect_site("https://vimeo.com/76979871"), Some(Site::Vimeo));
        assert_eq!(detect_site("https://player.vimeo.com/video/1"), Some(Site::Vimeo));
        assert_eq!(
            detect_site("https://www.tiktok.com/@user/video/7300000000000000000"),
            Some(Site::Tiktok)
        );
        assert_eq!(detect_site("https://vm.tiktok.com/ZMabc/"), Some(Site::Tiktok));
        assert_eq!(detect_site("https://x.com/user/status/1"), Some(Site::X));
        assert_eq!(detect_site("https://twitter.com/user/status/1"), Some(Site::X));
        assert_eq!(detect_site("https://www.instagram.com/reel/Cabc/"), Some(Site::Instagram));
        assert_eq!(detect_site("https://www.facebook.com/watch/?v=1"), Some(Site::Facebook));
        assert_eq!(detect_site("https://fb.watch/abc/"), Some(Site::Facebook));
        assert_eq!(detect_site("https://youtu.be/dQw4w9WgXcQ"), Some(Site::Youtube));
    }

    #[test]
    fn rejects_lookalikes_and_other_schemes() {
        assert_eq!(detect_site("https://youtube.com.evil.test/x"), None);
        assert_eq!(detect_site("https://notvimeo.com/1"), None);
        assert_eq!(detect_site("https://xx.com/1"), None);
        assert_eq!(detect_site("file:///C:/x.mp4"), None);
        assert_eq!(detect_site("javascript:alert(1)"), None);
        assert!(!is_supported_url("https://example.com/video.mp4"));
    }

    #[test]
    fn blocks_paid_course_platforms() {
        assert!(is_blocked_url("https://www.udemy.com/course/rust/learn/lecture/1"));
        assert!(is_blocked_url("https://app.hotmart.com/club/x"));
        assert!(is_blocked_url("https://members.kiwify.com.br/abc"));
        assert!(!is_supported_url("https://www.udemy.com/course/rust/"));
        assert!(!is_blocked_url("https://vimeo.com/1"));
    }

    #[test]
    fn extracts_mixed_links() {
        let urls = extract_supported_urls(
            "a https://youtu.be/dQw4w9WgXcQ?si=x b https://vimeo.com/1. c https://udemy.com/x https://example.com",
        );
        assert_eq!(
            urls,
            vec![
                "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
                "https://vimeo.com/1".to_string()
            ]
        );
    }
}
