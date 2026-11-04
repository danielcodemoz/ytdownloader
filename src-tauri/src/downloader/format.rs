use crate::binaries::detect_js_runtime;
use crate::errors::AppError;

/// YouTube's highest-quality streams are AV1/VP9 video and Opus audio, which an
/// `.mp4` container carries badly: Windows' built-in player needs a separate AV1
/// extension, and Opus-in-MP4 is unsupported by many TVs, phones and editors.
/// Sorting prefers the widely playable H.264 + AAC pair, but only as a
/// tie-breaker after resolution and fps, so a 1440p request is not quietly
/// served the 1080p H.264 stream (YouTube caps H.264 at 1080p) and a 720p60
/// stream is not replaced by 720p30 H.264.
const MP4_TIEBREAK_SORT: &str = "fps,hdr:12,vcodec:h264,acodec:aac";

#[allow(dead_code)]
pub fn build_format_selector(
    format: &str,
    quality: &str,
    audio_language: Option<&str>,
) -> Result<Vec<String>, AppError> {
    build_format_selector_with_audio(format, quality, audio_language, "mp3")
}

/// `format == "mp3"` is the app's "audio only" mode; `audio_codec` picks the
/// final file type (MP3 or M4A).
pub fn build_format_selector_with_audio(
    format: &str,
    quality: &str,
    audio_language: Option<&str>,
    audio_codec: &str,
) -> Result<Vec<String>, AppError> {
    let audio = audio_candidates(audio_language);
    match format {
        "mp3" => {
            let codec = if audio_codec == "m4a" { "m4a" } else { "mp3" };
            let selector = if codec == "m4a" {
                format!("ba[ext=m4a]/{}/b", audio.join("/"))
            } else {
                format!("{}/b", audio.join("/"))
            };
            Ok(vec![
                "-f".into(),
                selector,
                "-x".into(),
                "--audio-format".into(),
                codec.into(),
                "--audio-quality".into(),
                "0".into(),
            ])
        }
        "mp4" => {
            let capped = match quality {
                "best" => None,
                "2160" | "1440" | "1080" | "720" | "480" | "360" => Some(quality),
                _ => {
                    return Err(AppError::Message(
                        "Requested quality is unavailable".into(),
                    ));
                }
            };
            let sort = match capped {
                Some(height) => format!("res:{height},{MP4_TIEBREAK_SORT}"),
                None => format!("res,{MP4_TIEBREAK_SORT}"),
            };
            Ok(vec![
                "-f".into(),
                mp4_alternatives(capped, &audio).join("/"),
                "-S".into(),
                sort,
                "--format-sort-force".into(),
                "--check-formats".into(),
                "--merge-output-format".into(),
                "mp4".into(),
            ])
        }
        _ => Err(AppError::Message("Unsupported format".into())),
    }
}

/// Prefer the requested picture size, then the next one above it, and only
/// then a smaller stream. `height<=720` alone is wrong in two common cases:
/// missing 720p would settle on 360p/480p even when 1080p exists, and a
/// vertical 720p file is 720x1280 so a bare `height=720` would match the
/// 360p 406x720 stream instead.
fn mp4_alternatives(height: Option<&str>, audio: &[String]) -> Vec<String> {
    let mut alternatives = Vec::new();
    let Some(h) = height else {
        push_video_audio(&mut alternatives, "bv*", audio);
        alternatives.push("b".into());
        return alternatives;
    };
    push_video_audio(
        &mut alternatives,
        &format!("bv*[height={h}][width>={h}]"),
        audio,
    );
    push_video_audio(
        &mut alternatives,
        &format!("bv*[width={h}][height>={h}]"),
        audio,
    );
    alternatives.push(format!("b[height={h}][width>={h}]"));
    alternatives.push(format!("b[width={h}][height>={h}]"));
    push_video_audio(
        &mut alternatives,
        &format!("bv*[height>={h}][width>={h}]"),
        audio,
    );
    alternatives.push(format!("b[height>={h}][width>={h}]"));
    push_video_audio(&mut alternatives, &format!("bv*[height<={h}]"), audio);
    push_video_audio(&mut alternatives, &format!("bv*[width<={h}]"), audio);
    alternatives.push(format!("b[height<={h}]"));
    alternatives.push(format!("b[width<={h}]"));
    alternatives
}

fn push_video_audio(alternatives: &mut Vec<String>, video: &str, audio: &[String]) {
    for track in audio {
        alternatives.push(format!("{video}+{track}"));
    }
}

/// Audio terms ordered from most to least specific. Every term must stay free
/// of `/`, because `+` binds tighter than `/` in a yt-dlp format string: a
/// spliced-in alternative would escape the `video+audio` term and become a
/// top-level fallback that silently drops the requested height cap.
fn audio_candidates(language: Option<&str>) -> Vec<String> {
    let Some(code) = language
        .map(str::trim)
        .filter(|code| !code.is_empty() && *code != "default")
    else {
        return vec!["ba".into()];
    };
    let safe: String = code
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_')
        .collect();
    if safe.is_empty() {
        return vec!["ba".into()];
    }
    vec![format!("ba[language^={safe}]"), "ba".into()]
}

/// Only a few YouTube player clients still hand out usable adaptive
/// (video-only + audio-only) media URLs: the default `android_vr` returns URLs
/// that answer with HTTP 403, `web`/`web_safari` are held to SABR-only streams,
/// and `mweb`/`tv_simply` drop every adaptive format unless a GVS PO token is
/// supplied, leaving nothing above the 360p progressive stream. `web_embedded`
/// still serves working adaptive URLs, so pin it and keep `mweb` behind it as a
/// progressive last resort.
pub fn youtube_compat_args() -> Vec<String> {
    let mut args = vec![
        "--remote-components".into(),
        "ejs:github".into(),
        "--extractor-args".into(),
        "youtube:player_client=web_embedded,mweb".into(),
    ];
    if let Some((name, path)) = detect_js_runtime() {
        args.push("--js-runtimes".into());
        args.push(format!("{}:{}", name, path.display()));
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_only_can_be_m4a() {
        let args = build_format_selector_with_audio("mp3", "best", None, "m4a").unwrap();
        assert!(args.contains(&"m4a".to_string()));
        assert!(args[1].starts_with("ba[ext=m4a]"));
        let args = build_format_selector_with_audio("mp3", "best", None, "weird").unwrap();
        assert!(args.contains(&"mp3".to_string()));
    }

    fn selector(args: &[String]) -> &str {
        let index = args.iter().position(|arg| arg == "-f").unwrap();
        &args[index + 1]
    }

    #[test]
    fn best_mp4_uses_merge_compatible_selector() {
        let args = build_format_selector("mp4", "best", None).unwrap();
        assert!(args.contains(&"--merge-output-format".into()));
        assert!(args.iter().any(|a| a.contains("bv*")));
        assert!(!args.iter().any(|a| a.contains("137")));
    }

    #[test]
    fn height_selectors_are_generated_without_format_ids() {
        for quality in ["2160", "1440", "1080", "720", "480", "360"] {
            let args = build_format_selector("mp4", quality, None).unwrap();
            let selector = selector(&args);
            assert!(selector.contains(&format!("height={quality}")));
            assert!(selector.contains(&format!("height>={quality}")));
            assert!(selector.contains(&format!("height<={quality}")));
            assert!(selector.contains(&format!("width>={quality}")));
            assert!(!selector.contains("137"));
            assert!(args.contains(&"--format-sort-force".into()));
            assert!(args.contains(&"--check-formats".into()));
        }
    }

    #[test]
    fn mp3_extracts_audio_without_mp4_merge() {
        let args = build_format_selector("mp3", "best", None).unwrap();
        assert!(args.contains(&"-x".into()));
        assert!(args.contains(&"mp3".into()));
        assert!(!args.contains(&"--merge-output-format".into()));
        assert!(!args.contains(&"-S".into()));
    }

    /// Resolution must outrank the codec tie-breaker, otherwise a 1440p or 2160p
    /// request would settle for the 1080p H.264 stream.
    #[test]
    fn mp4_prefers_widely_playable_codecs_without_capping_resolution() {
        for quality in ["best", "2160", "1080", "720"] {
            let args = build_format_selector("mp4", quality, None).unwrap();
            let index = args.iter().position(|arg| arg == "-S").unwrap();
            let fields: Vec<&str> = args[index + 1].split(',').collect();
            assert!(fields[0] == "res" || fields[0].starts_with("res:"));
            assert!(fields.contains(&"fps"));
            assert!(fields.contains(&"vcodec:h264"));
            assert!(fields.contains(&"acodec:aac"));
            assert!(args.contains(&"--format-sort-force".into()));
        }
    }

    #[test]
    fn rejects_unknown_quality_and_format() {
        assert!(build_format_selector("mp4", "999", None).is_err());
        assert!(build_format_selector("avi", "1080", None).is_err());
    }

    #[test]
    fn prefers_selected_audio_language() {
        let args = build_format_selector("mp4", "1080", Some("pt-BR")).unwrap();
        let selector = args.iter().find(|a| a.contains("language^=")).unwrap();
        assert!(selector.contains("ba[language^=pt-BR]"));
        assert!(selector.contains("bv*[height=1080][width>=1080]"));
        let mp3 = build_format_selector("mp3", "best", Some("en")).unwrap();
        assert!(mp3.iter().any(|a| a == "ba[language^=en]/ba/b"));
    }

    #[test]
    fn pins_clients_that_serve_adaptive_formats_and_enables_challenge_solver() {
        let args = youtube_compat_args();
        assert!(args.contains(&"--remote-components".into()));
        assert!(args.contains(&"ejs:github".into()));
        let clients = args
            .iter()
            .find_map(|arg| arg.strip_prefix("youtube:player_client="))
            .expect("player client is pinned");
        assert!(clients.starts_with("web_embedded"));
        assert!(!clients.split(',').any(|client| client == "android_vr"));
        let runtime_flags = args.iter().filter(|a| *a == "--js-runtimes").count();
        assert_eq!(runtime_flags, usize::from(detect_js_runtime().is_some()));
    }

    /// Exact 720p must not match a vertical 360p file (406x720), and a missing
    /// 720p ladder step must try 1080p before dropping to 480p/360p.
    #[test]
    fn capped_quality_prefers_exact_then_above_then_below() {
        for quality in ["2160", "1440", "1080", "720", "480", "360"] {
            for language in [None, Some("pt-BR")] {
                let args = build_format_selector("mp4", quality, language).unwrap();
                let alternatives: Vec<&str> = selector(&args).split('/').collect();
                let exact_marker = format!("height={quality}][width>={quality}]");
                let above_marker = format!("height>={quality}][width>={quality}]");
                let below_marker = format!("height<={quality}");
                let exact = alternatives
                    .iter()
                    .position(|alt| alt.contains(&exact_marker))
                    .expect("exact landscape term");
                let above = alternatives
                    .iter()
                    .position(|alt| alt.contains(&above_marker))
                    .expect("at-or-above term");
                let below = alternatives
                    .iter()
                    .position(|alt| alt.contains(&below_marker))
                    .expect("at-or-below term");
                assert!(exact < above, "exact must outrank at-or-above");
                assert!(above < below, "at-or-above must outrank at-or-below");
                assert!(
                    !alternatives
                        .iter()
                        .any(|alt| *alt == "b" || *alt == "bv*+ba"),
                    "uncapped fallback would ignore the requested quality"
                );
            }
        }
    }

    #[test]
    fn video_downloads_never_degrade_to_audio_only() {
        for language in [None, Some("pt-BR")] {
            for quality in ["best", "720"] {
                let args = build_format_selector("mp4", quality, language).unwrap();
                for alt in selector(&args).split('/') {
                    assert!(!alt.starts_with("ba"), "{alt} would download audio only");
                }
            }
        }
    }
}
