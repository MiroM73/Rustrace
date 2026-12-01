//! Is an unrecognized file a structured log (worth offering a log definition) or plain text?

/// Lines considered (the same first non-empty lines the format decision uses).
const MIN_LINES: usize = 3;
/// Share of the lines that has to start with a date / time (percent).
const DATE_SHARE: usize = 70;
/// Separators of delimited logs.
pub const SEPARATORS: [char; 4] = ['\t', '|', ';', ','];

/// `true` when the first lines look like a structured log: most of them start with a date / time,
/// they share a separator with a stable field count, or the file has a W3C `#Fields:` header.
pub fn looks_structured(lines: &[&str]) -> bool {
    if lines.iter().any(|l| l.starts_with("#Fields:")) {
        return true;
    }
    if lines.len() < MIN_LINES {
        return false;
    }
    let dated = lines.iter().filter(|l| starts_with_date(l)).count();
    if dated * 100 >= lines.len() * DATE_SHARE {
        return true;
    }
    SEPARATORS.iter().any(|&sep| consistent_fields(lines, sep))
}

/// The lines have the same field count (at least 3 fields) in most of the lines.
fn consistent_fields(lines: &[&str], sep: char) -> bool {
    let owned: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    field_count(&owned, sep).is_some()
}

/// The most common field count when it is at least 3 and at least 70 % of the lines have it.
/// `true` when the list of ignored logs (full paths or file-name masks) covers the file (#79).
pub fn ignored(list: &[String], path: &std::path::Path) -> bool {
    let full = path.to_string_lossy().to_lowercase();
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    list.iter().any(|e| {
        let e = e.to_lowercase();
        if e.contains(['\\', '/']) {
            e == full
        } else {
            crate::logdef::wildcard(&e, &name)
        }
    })
}

pub fn field_count(lines: &[String], sep: char) -> Option<usize> {
    let counts: Vec<usize> = lines.iter().map(|l| l.matches(sep).count() + 1).collect();
    let first = *counts.first()?;
    // The header or the first line may differ – take the most common count.
    let n = counts
        .iter()
        .copied()
        .max_by_key(|c| counts.iter().filter(|x| *x == c).count())
        .unwrap_or(first);
    let same = counts.iter().filter(|&&c| c == n).count();
    (n >= 3 && same * 100 >= lines.len() * DATE_SHARE).then_some(n)
}

/// The line starts (after optional `[`, `(` and blanks) with a date or a time:
/// `2026-11-29`, `29.11.2026`, `11/29/2026`, `20261129`, `Nov 29`, `08:56:25`.
fn starts_with_date(line: &str) -> bool {
    let s = line.trim_start().trim_start_matches(['[', '(']);
    let b = s.as_bytes();
    let digits = b.iter().take_while(|c| c.is_ascii_digit()).count();
    let sep = b.get(digits).copied();
    match (digits, sep) {
        // 2026-11-29, 2026/11/29, 2026.11.29
        (4, Some(b'-' | b'/' | b'.')) => b.get(5).is_some_and(u8::is_ascii_digit),
        // 29.11.2026, 11/29/2026, 29-11-2026
        (1 | 2, Some(b'.' | b'/' | b'-')) => b.get(digits + 1).is_some_and(u8::is_ascii_digit),
        // 08:56:25
        (2, Some(b':')) => b.get(3).is_some_and(u8::is_ascii_digit),
        // 20261129 or 20261129T085625
        (8 | 14, _) => true,
        _ => starts_with_month_name(s),
    }
}

/// `Nov 29 08:56:25` (syslog style).
fn starts_with_month_name(s: &str) -> bool {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let mut it = s.split_whitespace();
    let (Some(m), Some(d)) = (it.next(), it.next()) else {
        return false;
    };
    m.len() >= 3
        && m.is_char_boundary(3)
        && MONTHS.contains(&m[..3].to_ascii_lowercase().as_str())
        && d.bytes().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignore_list_matches_paths_and_masks() {
        let list = vec![r"C:\Logs\One.log".to_string(), "myapp_*.log".to_string()];
        let p = std::path::Path::new;
        assert!(ignored(&list, p(r"c:\logs\one.LOG")));
        assert!(!ignored(&list, p(r"c:\logs\two.log")));
        assert!(ignored(&list, p(r"D:\x\MyApp_20261201.log")));
        assert!(!ignored(&[], p(r"c:\a.log")));
    }

    #[test]
    fn plain_text_is_not_a_log() {
        let readme = [
            "RusTrace",
            "A log viewer.",
            "It reads big files, and it is fast.",
            "Build it with cargo build --release.",
            "License: Unlicense",
        ];
        assert!(!looks_structured(&readme));
        assert!(!looks_structured(&[]));
        assert!(!looks_structured(&["2026-11-29 only one line", "x"]));
    }

    #[test]
    fn dated_lines_are_a_log() {
        let iso = [
            "2026-11-29 08:56:25.771 INFO Started",
            "2026-11-29 08:56:26.002 ERROR Failed",
            "continuation of the message",
            "2026-11-29 08:56:27.100 INFO Done",
        ];
        assert!(looks_structured(&iso));
        let dotted = [
            "29.11.2026 08:56 a",
            "29.11.2026 08:57 b",
            "29.11.2026 08:58 c",
        ];
        assert!(looks_structured(&dotted));
        let us = [
            "[11/29/2026 08:56:25] a",
            "[11/29/2026 08:56:26] b",
            "[11/29/2026] c",
        ];
        assert!(looks_structured(&us));
        let syslog = [
            "Nov 29 08:56:25 host a",
            "Nov 29 08:56:26 host b",
            "Nov 29 08:56:27 c",
        ];
        assert!(looks_structured(&syslog));
    }

    #[test]
    fn mostly_undated_text_is_not_a_log() {
        let lines = [
            "2026-11-29 a note",
            "just text",
            "more text",
            "still text",
            "again text",
        ];
        assert!(!looks_structured(&lines));
    }

    #[test]
    fn delimited_lines_with_stable_field_count_are_a_log() {
        let tab = ["a\tb\tc", "d\te\tf", "g\th\ti"];
        assert!(looks_structured(&tab));
        let pipe = ["a|b|c|d", "e|f|g|h", "i|j|k|l", "m|n"];
        assert!(looks_structured(&pipe));
        // Two fields only, or a varying count, is ordinary prose with commas.
        assert!(!looks_structured(&["a, b", "c, d", "e, f"]));
        assert!(!looks_structured(&[
            "a, b, c",
            "d",
            "e, f, g, h, i",
            "j, k"
        ]));
    }

    #[test]
    fn w3c_header_is_a_log() {
        assert!(looks_structured(&["#Fields: date time c-ip"]));
    }
}
