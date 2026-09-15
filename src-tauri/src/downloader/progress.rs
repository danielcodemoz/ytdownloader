use serde::Deserialize;

#[derive(Debug, Clone, Default)]
pub struct ProgressUpdate {
    pub kind: ProgressKind,
    pub downloaded: u64,
    pub total: Option<u64>,
    pub speed: Option<f64>,
    pub eta: Option<u64>,
    pub percent: Option<f64>,
    pub filename: Option<String>,
    pub already_downloaded: bool,
    pub output_path: Option<String>,
    pub new_destination: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ProgressKind {
    #[default]
    Download,
    Merge,
    #[allow(dead_code)]
    Other,
}

#[derive(Debug, Deserialize)]
struct ProgressJson {
    d: Option<serde_json::Value>,
    t: Option<serde_json::Value>,
    te: Option<serde_json::Value>,
    s: Option<serde_json::Value>,
    e: Option<serde_json::Value>,
}

fn number(value: Option<serde_json::Value>) -> Option<f64> {
    match value {
        Some(serde_json::Value::Number(n)) => n.as_f64(),
        Some(serde_json::Value::String(s)) => s.parse().ok(),
        _ => None,
    }
}

pub struct ProgressMapper {
    is_audio: bool,
    stream: u32,
    last_raw: f64,
    mapped: f64,
}

impl ProgressMapper {
    pub fn new(format: &str) -> Self {
        Self {
            is_audio: format == "mp3",
            stream: 0,
            last_raw: 0.0,
            mapped: 0.0,
        }
    }

    pub fn on_new_file(&mut self) {
        if self.mapped > 1.0 {
            self.stream += 1;
        }
        self.last_raw = 0.0;
    }

    pub fn map_percent(&mut self, raw: f64) -> f64 {
        let raw = raw.clamp(0.0, 100.0);
        if raw + 8.0 < self.last_raw && raw < 15.0 {
            self.stream += 1;
            self.last_raw = raw;
        } else if raw < self.last_raw {
            return self.mapped;
        } else {
            self.last_raw = raw;
        }
        let next = if self.is_audio {
            raw * 0.92
        } else {
            let idx = self.stream.min(1);
            (idx as f64) * 46.0 + raw * 0.46
        };
        if next > self.mapped {
            self.mapped = next.min(94.0);
        }
        self.mapped
    }

    pub fn on_postprocess(&mut self) -> f64 {
        self.mapped = self.mapped.max(96.0).min(99.0);
        self.mapped
    }
}

pub fn parse_line(line: &str) -> Option<ProgressUpdate> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    if line.contains("has already been downloaded") {
        return Some(ProgressUpdate {
            already_downloaded: true,
            percent: Some(100.0),
            ..Default::default()
        });
    }
    if let Some(rest) = line.strip_prefix("PROGRESS::") {
        let sanitized = rest.replace("NA", "null").replace("None", "null");
        if let Ok(parsed) = serde_json::from_str::<ProgressJson>(&sanitized) {
            let downloaded = number(parsed.d).unwrap_or(0.0) as u64;
            let total = number(parsed.t)
                .or_else(|| number(parsed.te))
                .map(|v| v as u64)
                .filter(|v| *v > 0);
            let percent = total.map(|t| (downloaded as f64 / t as f64) * 100.0);
            return Some(ProgressUpdate {
                kind: ProgressKind::Download,
                downloaded,
                total,
                speed: number(parsed.s).filter(|v| *v > 0.0),
                eta: number(parsed.e).map(|v| v as u64),
                percent,
                ..Default::default()
            });
        }
    }
    if let Some(path) = line
        .strip_prefix("[ExtractAudio] Destination: ")
        .or_else(|| line.strip_prefix("[ExtractAudio] Destination:"))
    {
        let path = path.trim().trim_matches('"').to_string();
        return Some(ProgressUpdate {
            kind: ProgressKind::Merge,
            output_path: Some(path),
            ..Default::default()
        });
    }
    if let Some(rest) = line.strip_prefix("[Merger] Merging formats into ") {
        let path = rest.trim().trim_matches('"').to_string();
        return Some(ProgressUpdate {
            kind: ProgressKind::Merge,
            output_path: Some(path),
            ..Default::default()
        });
    }
    if let Some(path) = line.strip_prefix("FILE::") {
        return Some(ProgressUpdate {
            output_path: Some(path.trim().to_string()),
            ..Default::default()
        });
    }
    if line.starts_with("POST::")
        || line.contains("[ExtractAudio]")
        || line.contains("[EmbedThumbnail]")
        || line.contains("[Metadata]")
        || line.contains("[Fixup")
    {
        return Some(ProgressUpdate {
            kind: ProgressKind::Merge,
            ..Default::default()
        });
    }
    if let Some(path) = line.strip_prefix("[download] Destination: ") {
        return Some(ProgressUpdate {
            filename: Some(path.trim().to_string()),
            new_destination: true,
            ..Default::default()
        });
    }
    parse_classic_download(line)
}

fn parse_classic_download(line: &str) -> Option<ProgressUpdate> {
    if !line.contains("[download]") || !line.contains('%') {
        return None;
    }
    let percent = line.split('%').next().and_then(|part| {
        part.split_whitespace()
            .last()
            .and_then(|value| value.parse::<f64>().ok())
    })?;
    let total = parse_of_size(line);
    let speed = parse_speed(line);
    let eta = parse_eta_field(line);
    Some(ProgressUpdate {
        kind: ProgressKind::Download,
        percent: Some(percent),
        downloaded: total
            .map(|bytes| ((percent / 100.0) * bytes as f64) as u64)
            .unwrap_or(0),
        total,
        speed,
        eta,
        ..Default::default()
    })
}

fn parse_of_size(line: &str) -> Option<u64> {
    let after = line.split(" of ").nth(1)?;
    let token = after.split_whitespace().next()?.trim_start_matches('~');
    parse_byte_token(token)
}

fn parse_speed(line: &str) -> Option<f64> {
    let after = line.split(" at ").nth(1)?;
    let token = after.split_whitespace().next()?;
    if token.eq_ignore_ascii_case("Unknown") {
        return None;
    }
    parse_byte_token(token.trim_end_matches("/s")).map(|bytes| bytes as f64)
}

fn parse_eta_field(line: &str) -> Option<u64> {
    let after = line.split("ETA ").nth(1)?;
    let token = after.split_whitespace().next()?;
    if token.eq_ignore_ascii_case("Unknown") {
        return None;
    }
    let parts: Vec<u64> = token.split(':').filter_map(|part| part.parse().ok()).collect();
    match parts.as_slice() {
        [minutes, seconds] => Some(minutes * 60 + seconds),
        [hours, minutes, seconds] => Some(hours * 3600 + minutes * 60 + seconds),
        _ => None,
    }
}

fn parse_byte_token(token: &str) -> Option<u64> {
    let token = token.trim();
    let (number, multiplier) = if let Some(value) = token.strip_suffix("GiB") {
        (value, 1024.0 * 1024.0 * 1024.0)
    } else if let Some(value) = token.strip_suffix("MiB") {
        (value, 1024.0 * 1024.0)
    } else if let Some(value) = token.strip_suffix("KiB") {
        (value, 1024.0)
    } else if let Some(value) = token.strip_suffix('B') {
        (value, 1.0)
    } else {
        return None;
    };
    Some((number.parse::<f64>().ok()? * multiplier) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_structured_progress() {
        let update = parse_line(r#"PROGRESS::{"d":8400000,"t":12000000,"s":2100000,"e":31}"#).unwrap();
        assert_eq!(update.downloaded, 8_400_000);
        assert_eq!(update.total, Some(12_000_000));
        assert!(update.percent.unwrap() > 69.0);
        assert_eq!(update.eta, Some(31));
    }

    #[test]
    fn parses_classic_progress_with_speed() {
        let update = parse_line(
            "[download]  45.2% of  12.34MiB at    2.10MiB/s ETA 00:12",
        )
        .unwrap();
        assert!((update.percent.unwrap() - 45.2).abs() < 0.01);
        assert!(update.total.unwrap() > 12_000_000);
        assert!(update.speed.unwrap() > 2_000_000.0);
        assert_eq!(update.eta, Some(12));
    }

    #[test]
    fn detects_merge_and_skip() {
        let merge = parse_line("[Merger] Merging formats into file.mp4").unwrap();
        assert_eq!(merge.kind, ProgressKind::Merge);
        assert_eq!(merge.output_path.as_deref(), Some("file.mp4"));
        assert!(
            parse_line("[download] video has already been downloaded")
                .unwrap()
                .already_downloaded
        );
    }

    #[test]
    fn captures_mp3_extract_destination() {
        let update =
            parse_line("[ExtractAudio] Destination: C:\\dl\\Ketha Son 2\\01 - Track [abc].mp3")
                .unwrap();
        assert_eq!(update.kind, ProgressKind::Merge);
        assert!(update
            .output_path
            .as_ref()
            .unwrap()
            .ends_with("01 - Track [abc].mp3"));
    }

    #[test]
    fn progress_mapper_never_jumps_backwards() {
        let mut mapper = ProgressMapper::new("mp4");
        let first = mapper.map_percent(100.0);
        mapper.on_new_file();
        let second_start = mapper.map_percent(0.0);
        assert!(second_start >= first - 0.01);
        let second = mapper.map_percent(100.0);
        assert!(second > first);
        let merged = mapper.on_postprocess();
        assert!(merged >= 96.0);
        assert!(merged < 100.0);
    }

    #[test]
    fn audio_mapper_covers_single_stream() {
        let mut mapper = ProgressMapper::new("mp3");
        assert!((mapper.map_percent(0.0) - 0.0).abs() < 0.01);
        assert!(mapper.map_percent(50.0) > 40.0);
        assert!(mapper.map_percent(100.0) < 95.0);
        assert!(mapper.on_postprocess() >= 96.0);
    }
}
