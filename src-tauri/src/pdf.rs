use crate::errors::AppError;
use crate::models::{DownloadStatus, HistoryItem};

const PAGE_W: f32 = 595.0;
const PAGE_H: f32 = 842.0;
const MARGIN: f32 = 36.0;
const COL_NUM: f32 = 28.0;
const COL_TITLE: f32 = 268.0;
const COL_STATUS: f32 = 92.0;
const COL_DATE: f32 = 135.0;
const TABLE_W: f32 = COL_NUM + COL_TITLE + COL_STATUS + COL_DATE;

pub fn render_history_pdf(items: &[HistoryItem]) -> Result<Vec<u8>, AppError> {
    let mut pages: Vec<Vec<u8>> = Vec::new();
    let mut ops = Vec::new();
    let exported = format_display_date(&chrono::Local::now().to_rfc3339());
    let mut y = draw_page_chrome(&mut ops, 1, items.len(), &exported);

    if items.is_empty() {
        fill_rect(&mut ops, MARGIN, y - 40.0, TABLE_W, 40.0, 0.98, 0.96, 0.93);
        text_colored(
            &mut ops,
            "F1",
            11.0,
            MARGIN + 12.0,
            y - 24.0,
            "No downloads in history.",
            0.35,
            0.32,
            0.28,
        );
        pages.push(ops);
        return Ok(assemble_pdf(&pages));
    }

    let mut page = 1;
    for (index, item) in items.iter().enumerate() {
        let title = if item.title.trim().is_empty() {
            "Untitled video"
        } else {
            item.title.trim()
        };
        let title_lines = wrap_text(title, 42);
        let row_h = (title_lines.len() as f32 * 12.0 + 16.0).max(28.0);
        if y - row_h < 48.0 {
            pages.push(std::mem::take(&mut ops));
            page += 1;
            y = draw_page_chrome(&mut ops, page, items.len(), &exported);
        }

        let alt = index % 2 == 1;
        if alt {
            fill_rect(&mut ops, MARGIN, y - row_h, TABLE_W, row_h, 0.98, 0.94, 0.91);
        } else {
            fill_rect(&mut ops, MARGIN, y - row_h, TABLE_W, row_h, 1.0, 1.0, 1.0);
        }

        let baseline = y - 16.0;
        text_colored(
            &mut ops,
            "F1",
            9.0,
            MARGIN + 8.0,
            baseline,
            &format!("{}", index + 1),
            0.35,
            0.32,
            0.28,
        );
        for (line_index, line) in title_lines.iter().enumerate() {
            text_colored(
                &mut ops,
                "F2",
                10.0,
                MARGIN + COL_NUM + 8.0,
                baseline - line_index as f32 * 12.0,
                line,
                0.17,
                0.15,
                0.13,
            );
        }
        let (label, sr, sg, sb) = status_style(&item.status);
        fill_rect(
            &mut ops,
            MARGIN + COL_NUM + COL_TITLE + 8.0,
            y - row_h + 7.0,
            COL_STATUS - 16.0,
            16.0,
            sr,
            sg,
            sb,
        );
        text_colored(
            &mut ops,
            "F2",
            8.0,
            MARGIN + COL_NUM + COL_TITLE + 14.0,
            y - row_h + 12.0,
            label,
            1.0,
            1.0,
            1.0,
        );
        text_colored(
            &mut ops,
            "F1",
            9.0,
            MARGIN + COL_NUM + COL_TITLE + COL_STATUS + 8.0,
            baseline,
            &format_display_date(&item.date),
            0.28,
            0.26,
            0.24,
        );
        stroke_rect(
            &mut ops,
            MARGIN,
            y - row_h,
            TABLE_W,
            row_h,
            0.86,
            0.81,
            0.76,
        );
        y -= row_h;
    }

    pages.push(ops);
    Ok(assemble_pdf(&pages))
}

fn draw_page_chrome(ops: &mut Vec<u8>, page: usize, total: usize, exported: &str) -> f32 {
    fill_rect(ops, 0.0, PAGE_H - 78.0, PAGE_W, 78.0, 0.77, 0.27, 0.24);
    fill_rect(ops, 0.0, PAGE_H - 82.0, PAGE_W, 4.0, 0.17, 0.15, 0.13);
    // Compact vector version of AppLogo's download mark; crisp at any PDF scale.
    fill_rect(ops, MARGIN, PAGE_H - 44.0, 28.0, 28.0, 0.91, 0.37, 0.33);
    ops.extend_from_slice(b"q 1 1 1 RG 2 w 1 J 1 j\n50 821 m 50 808 l\n45 813 m 50 808 l 55 813 l\n42 807 m 42 802 l 58 802 l 58 807 l S Q\n");
    text_colored(
        ops,
        "F2",
        20.0,
        MARGIN + 40.0,
        PAGE_H - 32.0,
        "ytDownloader Videos Report",
        1.0,
        1.0,
        1.0,
    );
    text_colored(
        ops,
        "F1",
        10.0,
        MARGIN,
        PAGE_H - 52.0,
        &format!("Download history  ·  Generated {exported}"),
        1.0,
        0.90,
        0.88,
    );
    text_colored(
        ops,
        "F1",
        9.0,
        PAGE_W - MARGIN - 70.0,
        PAGE_H - 52.0,
        &format!("Page {page}"),
        1.0,
        0.90,
        0.88,
    );

    let header_top = PAGE_H - 108.0;
    fill_rect(ops, MARGIN, header_top - 22.0, TABLE_W, 22.0, 0.17, 0.15, 0.13);
    text_colored(ops, "F2", 8.0, MARGIN + 8.0, header_top - 14.0, "#", 1.0, 1.0, 1.0);
    text_colored(
        ops,
        "F2",
        8.0,
        MARGIN + COL_NUM + 8.0,
        header_top - 14.0,
        "VIDEO TITLE",
        1.0,
        1.0,
        1.0,
    );
    text_colored(
        ops,
        "F2",
        8.0,
        MARGIN + COL_NUM + COL_TITLE + 8.0,
        header_top - 14.0,
        "STATUS",
        1.0,
        1.0,
        1.0,
    );
    text_colored(
        ops,
        "F2",
        8.0,
        MARGIN + COL_NUM + COL_TITLE + COL_STATUS + 8.0,
        header_top - 14.0,
        "DATE / TIME",
        1.0,
        1.0,
        1.0,
    );
    text_colored(
        ops,
        "F1",
        8.0,
        MARGIN,
        28.0,
        &format!("{total} video(s)  ·  ytDownloader"),
        0.45,
        0.42,
        0.38,
    );
    header_top - 22.0
}

fn status_style(status: &DownloadStatus) -> (&'static str, f32, f32, f32) {
    match status {
        DownloadStatus::Completed | DownloadStatus::Skipped => ("DOWNLOADED", 0.18, 0.49, 0.33),
        DownloadStatus::Failed => ("FAILED", 0.77, 0.27, 0.24),
        DownloadStatus::Cancelled => ("CANCELLED", 0.45, 0.42, 0.38),
        DownloadStatus::Paused => ("PAUSED", 0.79, 0.55, 0.08),
        _ => ("IN PROGRESS", 0.25, 0.40, 0.62),
    }
}

pub fn format_display_date(raw: &str) -> String {
    if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(raw) {
        return parsed.format("%d/%m/%Y %H:%M").to_string();
    }
    if let Ok(parsed) = chrono::NaiveDateTime::parse_from_str(&raw.replace('T', " "), "%Y-%m-%d %H:%M:%S") {
        return parsed.format("%d/%m/%Y %H:%M").to_string();
    }
    if raw.len() >= 16 && raw.as_bytes().get(4) == Some(&b'-') {
        let year = &raw[0..4];
        let month = &raw[5..7];
        let day = &raw[8..10];
        let time = raw.get(11..16).unwrap_or("00:00");
        return format!("{day}/{month}/{year} {time}");
    }
    raw.to_string()
}

fn wrap_text(input: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in input.split_whitespace() {
        if current.is_empty() {
            current = word.to_string();
            continue;
        }
        if current.len() + 1 + word.len() > width {
            lines.push(std::mem::take(&mut current));
            current = word.to_string();
        } else {
            current.push(' ');
            current.push_str(word);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn fill_rect(ops: &mut Vec<u8>, x: f32, y: f32, w: f32, h: f32, r: f32, g: f32, b: f32) {
    ops.extend_from_slice(format!("{r:.3} {g:.3} {b:.3} rg\n").as_bytes());
    ops.extend_from_slice(format!("{x:.1} {y:.1} {w:.1} {h:.1} re f\n").as_bytes());
}

fn stroke_rect(ops: &mut Vec<u8>, x: f32, y: f32, w: f32, h: f32, r: f32, g: f32, b: f32) {
    ops.extend_from_slice(format!("{r:.3} {g:.3} {b:.3} RG\n0.4 w\n").as_bytes());
    ops.extend_from_slice(format!("{x:.1} {y:.1} {w:.1} {h:.1} re S\n").as_bytes());
}

fn text_colored(
    ops: &mut Vec<u8>,
    font: &str,
    size: f32,
    x: f32,
    y: f32,
    value: &str,
    r: f32,
    g: f32,
    b: f32,
) {
    ops.extend_from_slice(format!("{r:.3} {g:.3} {b:.3} rg\n").as_bytes());
    ops.extend_from_slice(b"BT\n");
    ops.extend_from_slice(format!("/{font} {size:.1} Tf\n").as_bytes());
    ops.extend_from_slice(format!("{x:.1} {y:.1} Td\n").as_bytes());
    ops.push(b'(');
    ops.extend(winansi_bytes(value));
    ops.extend_from_slice(b") Tj\nET\n");
}

fn winansi_bytes(input: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for ch in input.chars() {
        let byte = winansi_byte(ch).unwrap_or(b'?');
        match byte {
            b'\\' => out.extend_from_slice(br"\\"),
            b'(' => out.extend_from_slice(br"\("),
            b')' => out.extend_from_slice(br"\)"),
            other => out.push(other),
        }
    }
    out
}

fn winansi_byte(ch: char) -> Option<u8> {
    if ch == '\u{007f}' {
        return None;
    }
    if (ch as u32) <= 127 {
        let byte = ch as u8;
        return (byte >= 32).then_some(byte);
    }
    Some(match ch {
        '€' => 0x80,
        '‚' => 0x82,
        'ƒ' => 0x83,
        '„' => 0x84,
        '…' => 0x85,
        '†' => 0x86,
        '‡' => 0x87,
        'ˆ' => 0x88,
        '‰' => 0x89,
        'Š' => 0x8A,
        '‹' => 0x8B,
        'Œ' => 0x8C,
        'Ž' => 0x8E,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '˜' => 0x98,
        '™' => 0x99,
        'š' => 0x9A,
        '›' => 0x9B,
        'œ' => 0x9C,
        'ž' => 0x9E,
        'Ÿ' => 0x9F,
        '¡' => 0xA1,
        '¢' => 0xA2,
        '£' => 0xA3,
        '¤' => 0xA4,
        '¥' => 0xA5,
        '¦' => 0xA6,
        '§' => 0xA7,
        '¨' => 0xA8,
        '©' => 0xA9,
        'ª' => 0xAA,
        '«' => 0xAB,
        '¬' => 0xAC,
        '®' => 0xAE,
        '¯' => 0xAF,
        '°' => 0xB0,
        '±' => 0xB1,
        '²' => 0xB2,
        '³' => 0xB3,
        '´' => 0xB4,
        'µ' => 0xB5,
        '¶' => 0xB6,
        '·' => 0xB7,
        '¸' => 0xB8,
        '¹' => 0xB9,
        'º' => 0xBA,
        '»' => 0xBB,
        '¼' => 0xBC,
        '½' => 0xBD,
        '¾' => 0xBE,
        '¿' => 0xBF,
        'À' => 0xC0,
        'Á' => 0xC1,
        'Â' => 0xC2,
        'Ã' => 0xC3,
        'Ä' => 0xC4,
        'Å' => 0xC5,
        'Æ' => 0xC6,
        'Ç' => 0xC7,
        'È' => 0xC8,
        'É' => 0xC9,
        'Ê' => 0xCA,
        'Ë' => 0xCB,
        'Ì' => 0xCC,
        'Í' => 0xCD,
        'Î' => 0xCE,
        'Ï' => 0xCF,
        'Ð' => 0xD0,
        'Ñ' => 0xD1,
        'Ò' => 0xD2,
        'Ó' => 0xD3,
        'Ô' => 0xD4,
        'Õ' => 0xD5,
        'Ö' => 0xD6,
        '×' => 0xD7,
        'Ø' => 0xD8,
        'Ù' => 0xD9,
        'Ú' => 0xDA,
        'Û' => 0xDB,
        'Ü' => 0xDC,
        'Ý' => 0xDD,
        'Þ' => 0xDE,
        'ß' => 0xDF,
        'à' => 0xE0,
        'á' => 0xE1,
        'â' => 0xE2,
        'ã' => 0xE3,
        'ä' => 0xE4,
        'å' => 0xE5,
        'æ' => 0xE6,
        'ç' => 0xE7,
        'è' => 0xE8,
        'é' => 0xE9,
        'ê' => 0xEA,
        'ë' => 0xEB,
        'ì' => 0xEC,
        'í' => 0xED,
        'î' => 0xEE,
        'ï' => 0xEF,
        'ð' => 0xF0,
        'ñ' => 0xF1,
        'ò' => 0xF2,
        'ó' => 0xF3,
        'ô' => 0xF4,
        'õ' => 0xF5,
        'ö' => 0xF6,
        '÷' => 0xF7,
        'ø' => 0xF8,
        'ù' => 0xF9,
        'ú' => 0xFA,
        'û' => 0xFB,
        'ü' => 0xFC,
        'ý' => 0xFD,
        'þ' => 0xFE,
        'ÿ' => 0xFF,
        _ => return None,
    })
}

fn assemble_pdf(pages: &[Vec<u8>]) -> Vec<u8> {
    let mut objects: Vec<Vec<u8>> = Vec::new();
    objects.push(Vec::new());
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let page_count = pages.len().max(1);
    let first_page_id = 3;
    let kids: String = (0..page_count)
        .map(|i| format!("{} 0 R", first_page_id + i * 2))
        .collect::<Vec<_>>()
        .join(" ");
    objects.push(format!("<< /Type /Pages /Kids [{kids}] /Count {page_count} >>").into_bytes());

    let font_regular_id = first_page_id + page_count * 2;
    let font_bold_id = font_regular_id + 1;

    for (index, content) in pages.iter().enumerate() {
        let page_id = first_page_id + index * 2;
        let content_id = page_id + 1;
        while objects.len() <= page_id {
            objects.push(Vec::new());
        }
        objects[page_id] = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_W:.0} {PAGE_H:.0}] /Contents {content_id} 0 R /Resources << /Font << /F1 {font_regular_id} 0 R /F2 {font_bold_id} 0 R >> >> >>"
        )
        .into_bytes();
        while objects.len() <= content_id {
            objects.push(Vec::new());
        }
        let mut block = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
        block.extend_from_slice(content);
        block.extend_from_slice(b"\nendstream");
        objects[content_id] = block;
    }

    while objects.len() <= font_regular_id {
        objects.push(Vec::new());
    }
    objects[font_regular_id] =
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec();
    while objects.len() <= font_bold_id {
        objects.push(Vec::new());
    }
    objects[font_bold_id] =
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .to_vec();

    let mut pdf = b"%PDF-1.4\n".to_vec();
    let mut offsets = vec![0usize; objects.len()];
    for id in 1..objects.len() {
        offsets[id] = pdf.len();
        pdf.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        pdf.extend_from_slice(&objects[id]);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len()).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for id in 1..objects.len() {
        pdf.extend_from_slice(format!("{:010} 00000 n \n", offsets[id]).as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            objects.len(),
            xref
        )
        .as_bytes(),
    );
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_portuguese_titles() {
        let encoded = winansi_bytes("Visões de São Paulo — Açúcar");
        assert!(encoded.starts_with(b"Vis"));
        assert!(!encoded.contains(&b'?'));
        let pdf = render_history_pdf(&[HistoryItem {
            id: "1".into(),
            title: "A Divorce Judge's Thoughts On Love".into(),
            url: "https://www.youtube.com/watch?v=abc".into(),
            date: "2026-08-15T10:00:00".into(),
            status: DownloadStatus::Completed,
            file_path: None,
            thumbnail: None,
        }])
        .unwrap();
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("DOWNLOADED"));
        assert!(text.contains("ytDownloader Videos Report"));
        assert!(text.contains("50 821 m 50 808 l")); // AppLogo download mark
        assert!(text.contains("15/08/2026 10:00"));
        assert!(text.contains("%PDF-1.4"));
    }

    #[test]
    fn formats_day_month_year_and_time() {
        assert_eq!(
            format_display_date("2026-08-15T10:17:00+02:00"),
            "15/08/2026 10:17"
        );
        assert_eq!(format_display_date("2026-08-15T10:17:00"), "15/08/2026 10:17");
    }
}
