use url::Url;

const ALLOWED_HOSTS: &[&str] = &[
    "youtube.com",
    "www.youtube.com",
    "m.youtube.com",
    "music.youtube.com",
    "youtu.be",
    "www.youtu.be",
];

pub fn is_allowed_youtube_url(input: &str) -> bool {
    let Ok(parsed) = Url::parse(input.trim()) else {
        return false;
    };
    if parsed.scheme() != "https" && parsed.scheme() != "http" {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    ALLOWED_HOSTS
        .iter()
        .any(|allowed| host.eq_ignore_ascii_case(allowed))
}

pub fn canonical_youtube_url(input: &str) -> String {
    let trimmed = input.trim();
    let Ok(parsed) = Url::parse(trimmed) else {
        return trimmed.to_string();
    };
    if !is_allowed_youtube_url(trimmed) {
        // Other supported sites keep the exact link the user pasted.
        return trimmed.to_string();
    }
    if parsed.path().to_ascii_lowercase().contains("/watch_videos") {
        let ids = watch_videos_ids(trimmed);
        if !ids.is_empty() {
            return format!(
                "https://www.youtube.com/watch_videos?video_ids={}",
                ids.join(",")
            );
        }
    }
    if let Some(list) = playlist_list_id(trimmed) {
        let path = parsed.path().to_ascii_lowercase();
        if path.contains("/playlist") || is_enumerable_playlist_id(&list) {
            return format!("https://www.youtube.com/playlist?list={list}");
        }
    }
    if let Some(id) = extract_video_id(&parsed) {
        return format!("https://www.youtube.com/watch?v={id}");
    }
    trimmed.to_string()
}

pub fn is_enumerable_playlist_id(list: &str) -> bool {
    let id = list.trim();
    if id.is_empty() {
        return false;
    }
    let upper = id.to_ascii_uppercase();
    if upper == "WL"
        || upper == "LL"
        || upper.starts_with("RD")
        || upper.starts_with("UL")
        || upper.starts_with("TL")
    {
        return false;
    }
    upper.starts_with("PL")
        || upper.starts_with("UU")
        || upper.starts_with("FL")
        || upper.starts_with("OLAK")
}

pub fn playlist_list_id(input: &str) -> Option<String> {
    let parsed = Url::parse(input.trim()).ok()?;
    parsed
        .query_pairs()
        .find(|(key, _)| key == "list")
        .map(|(_, value)| value.into_owned())
        .filter(|value| !value.trim().is_empty())
}

pub fn watch_videos_ids(input: &str) -> Vec<String> {
    let Ok(parsed) = Url::parse(input.trim()) else {
        return Vec::new();
    };
    if !parsed.path().to_ascii_lowercase().contains("/watch_videos") {
        return Vec::new();
    }
    let Some((_, raw)) = parsed
        .query_pairs()
        .find(|(key, _)| key == "video_ids")
    else {
        return Vec::new();
    };
    let mut ids = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for token in raw.split(',') {
        let id = token.trim();
        if id.is_empty() || !seen.insert(id.to_string()) {
            continue;
        }
        ids.push(id.to_string());
        if ids.len() >= 50 {
            break;
        }
    }
    ids
}

pub fn extract_video_id_str(input: &str) -> Option<String> {
    Url::parse(input.trim()).ok().and_then(|parsed| extract_video_id(&parsed))
}

pub fn yt_search_url(query: &str) -> String {
    let cleaned = query
        .replace(['\n', '\r', '\0'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    format!("ytsearch10:{cleaned}")
}

pub fn extract_video_id(parsed: &Url) -> Option<String> {
    let host = parsed.host_str()?.to_ascii_lowercase();
    if host.ends_with("youtu.be") {
        return parsed
            .path_segments()?
            .next()
            .filter(|id| !id.is_empty())
            .map(ToString::to_string);
    }
    let segments: Vec<&str> = parsed.path_segments()?.collect();
    match segments.as_slice() {
        ["watch_videos", ..] => None,
        ["watch", ..] => parsed
            .query_pairs()
            .find(|(key, _)| key == "v")
            .map(|(_, value)| value.into_owned()),
        ["shorts", id, ..] | ["embed", id, ..] | ["live", id, ..] => Some((*id).to_string()),
        _ => parsed
            .query_pairs()
            .find(|(key, _)| key == "v")
            .map(|(_, value)| value.into_owned()),
    }
}

pub fn is_playlist_url(input: &str) -> bool {
    let Ok(parsed) = Url::parse(input.trim()) else {
        return false;
    };
    let path = parsed.path().to_ascii_lowercase();
    if path.contains("/playlist")
        || path.contains("/watch_videos")
        || path.contains("/channel/")
        || path.contains("/c/")
        || path.contains("/user/")
        || path.starts_with("/@")
    {
        return true;
    }
    playlist_list_id(input)
        .is_some_and(|list| is_enumerable_playlist_id(&list))
}

#[allow(dead_code)]
pub fn build_watch_videos_url(ids: &[String]) -> Option<String> {
    let mut unique = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for id in ids {
        let id = id.trim();
        if id.is_empty() || !seen.insert(id.to_string()) {
            continue;
        }
        unique.push(id.to_string());
        if unique.len() >= 50 {
            break;
        }
    }
    if unique.len() < 2 {
        return None;
    }
    Some(format!(
        "https://www.youtube.com/watch_videos?video_ids={}",
        unique.join(",")
    ))
}

#[allow(dead_code)]
pub fn sanitize_filename_component(input: &str) -> String {
    let invalid = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
    let mut out: String = input
        .chars()
        .map(|c| {
            if invalid.contains(&c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    if out.chars().count() > 180 {
        out = out.chars().take(180).collect();
    }
    out.trim_matches([' ', '.'].as_slice()).to_string()
}

#[allow(dead_code)]
pub fn extract_youtube_urls(text: &str) -> Vec<String> {
    let mut urls = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut rest = text;
    while let Some(start) = next_url_start(rest) {
        let candidate = &rest[start..];
        let end = candidate
            .find(|c: char| c.is_whitespace() || "<>\"'".contains(c))
            .unwrap_or(candidate.len());
        let raw = candidate[..end].trim_end_matches(|c: char| ".,;)]}".contains(c));
        if is_allowed_youtube_url(raw) {
            let canon = canonical_youtube_url(raw);
            if seen.insert(canon.clone()) {
                urls.push(canon);
            }
        }
        rest = &candidate[end.max(1)..];
    }
    urls
}

fn next_url_start(text: &str) -> Option<usize> {
    let https = text.find("https://");
    let http = text.find("http://");
    match (https, http) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) | (None, Some(a)) => Some(a),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_common_youtube_urls() {
        assert!(is_allowed_youtube_url(
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
        ));
        assert!(is_allowed_youtube_url("https://youtu.be/dQw4w9WgXcQ"));
        assert!(is_allowed_youtube_url(
            "https://www.youtube.com/shorts/abc123XYZ-_"
        ));
        assert!(is_allowed_youtube_url(
            "https://www.youtube.com/playlist?list=PLtest"
        ));
        assert!(is_allowed_youtube_url(
            "https://m.youtube.com/watch?v=dQw4w9WgXcQ"
        ));
        assert!(is_allowed_youtube_url(
            "https://music.youtube.com/watch?v=dQw4w9WgXcQ"
        ));
    }

    #[test]
    fn rejects_non_youtube_and_dangerous_urls() {
        assert!(!is_allowed_youtube_url("https://example.com/watch?v=abc"));
        assert!(!is_allowed_youtube_url("file:///C:/Windows/notepad.exe"));
        assert!(!is_allowed_youtube_url("javascript:alert(1)"));
        assert!(!is_allowed_youtube_url("https://youtube.com.evil.test/x"));
    }

    #[test]
    fn canonicalizes_watch_urls_and_strips_tracking() {
        assert_eq!(
            canonical_youtube_url(
                "https://www.youtube.com/watch?v=ckVLwNjTilM&pp=ugUEEgJlbg%3D%3D"
            ),
            "https://www.youtube.com/watch?v=ckVLwNjTilM"
        );
        assert_eq!(
            canonical_youtube_url("https://youtu.be/dQw4w9WgXcQ?si=abc"),
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
        );
    }

    #[test]
    fn detects_playlists() {
        assert!(is_playlist_url(
            "https://www.youtube.com/playlist?list=PLtest"
        ));
        assert!(is_playlist_url(
            "https://www.youtube.com/watch_videos?video_ids=aaa11111111,bbb22222222"
        ));
        assert!(is_playlist_url(
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=PLtest"
        ));
        assert!(!is_playlist_url(
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=RDmix"
        ));
        assert!(is_playlist_url("https://www.youtube.com/@SomeChannel"));
        assert!(is_playlist_url(
            "https://www.youtube.com/@SomeChannel/videos"
        ));
        assert!(is_playlist_url(
            "https://www.youtube.com/channel/UCxxxxxxxxxxxxxxxxxxxxxx"
        ));
        assert!(is_playlist_url(
            "https://www.youtube.com/user/SomeUser/videos"
        ));
        assert_eq!(
            canonical_youtube_url("https://www.youtube.com/@SomeChannel/videos"),
            "https://www.youtube.com/@SomeChannel/videos"
        );
        assert_eq!(
            canonical_youtube_url(
                "https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=PLtest&index=3"
            ),
            "https://www.youtube.com/playlist?list=PLtest"
        );
        assert_eq!(
            watch_videos_ids(
                "https://www.youtube.com/watch_videos?video_ids=aaa11111111,bbb22222222,aaa11111111"
            ),
            vec!["aaa11111111", "bbb22222222"]
        );
    }

    #[test]
    fn builds_watch_videos_playlist_url() {
        let url = build_watch_videos_url(&[
            "aaa11111111".into(),
            "aaa11111111".into(),
            "bbb22222222".into(),
        ])
        .unwrap();
        assert_eq!(
            url,
            "https://www.youtube.com/watch_videos?video_ids=aaa11111111,bbb22222222"
        );
        assert!(canonical_youtube_url(&url).contains("watch_videos"));
        assert!(build_watch_videos_url(&["onlyone".into()]).is_none());
    }

    #[test]
    fn extracts_youtube_urls_from_mixed_text() {
        let urls = extract_youtube_urls(
            "see https://youtu.be/dQw4w9WgXcQ and also https://www.youtube.com/watch?v=ckVLwNjTilM extra",
        );
        assert_eq!(urls.len(), 2);
        assert!(urls.iter().any(|u| u.contains("dQw4w9WgXcQ")));
        assert!(extract_youtube_urls("https://example.com/x").is_empty());
    }

    #[test]
    fn builds_search_term() {
        assert_eq!(yt_search_url("  lo-fi  hip hop\n"), "ytsearch10:lo-fi hip hop");
    }

    #[test]
    fn sanitizes_windows_invalid_characters_and_keeps_unicode() {
        let cleaned = sanitize_filename_component(r#"A<B>C:D"E/F\G|H?I*J 🎵 visões"#);
        assert!(!cleaned.contains('<') && !cleaned.contains(':') && !cleaned.contains('|'));
        assert!(cleaned.contains('🎵'));
        assert!(cleaned.contains('õ'));
        let long = "🎬".repeat(400);
        assert!(sanitize_filename_component(&long).chars().count() <= 180);
    }
}
