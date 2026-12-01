//! Proposes a log definition from the first lines of a log and previews it (#79).
//!
//! `generate` is a heuristic: a W3C `#Fields:` header gives `format = w3c`; lines with a stable
//! separator (tab, `|`, `;`, `,`) become columns; lines that start with a known date / time
//! become a `pattern` with the date, an optional UTC offset, bracketed fields, a severity word
//! and the rest as the message. The result is only a proposal – the editor shows it with a live
//! `preview`.

use crate::logdef::{ColumnKind, DefLine, DefState, LogDef, Role, Schema};
use crate::parser::Severity;
use crate::unknown::{SEPARATORS, field_count};
use chrono::NaiveDateTime;
use regex::Regex;
use std::sync::Arc;

/// Share of the lines a field has to fit (percent).
const SHARE: usize = 70;
/// Share of the lines that has to start with a date / time (percent).
const STAMP_SHARE: usize = 40;
/// Lines used for the proposal.
pub const SAMPLE_LINES: usize = 40;

fn share_ok(count: usize, total: usize) -> bool {
    total > 0 && count * 100 >= total * SHARE
}

/// A known timestamp: regex (no groups) and chrono format.
struct Stamp {
    re: String,
    fmt: &'static str,
}

const FRAC: &str = r"(?:\.\d+)?";

fn stamps() -> Vec<Stamp> {
    let s = |re: &str, fmt: &'static str| Stamp {
        re: re.to_owned(),
        fmt,
    };
    vec![
        s(
            &format!(r"\d{{4}}-\d{{2}}-\d{{2}} \d{{2}}:\d{{2}}:\d{{2}}{FRAC}"),
            "%Y-%m-%d %H:%M:%S%.f",
        ),
        s(
            &format!(r"\d{{4}}-\d{{2}}-\d{{2}}T\d{{2}}:\d{{2}}:\d{{2}}{FRAC}"),
            "%Y-%m-%dT%H:%M:%S%.f",
        ),
        s(
            r"\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2},\d{3}",
            "%Y-%m-%d %H:%M:%S,%3f",
        ),
        s(
            &format!(r"\d{{4}}/\d{{2}}/\d{{2}} \d{{2}}:\d{{2}}:\d{{2}}{FRAC}"),
            "%Y/%m/%d %H:%M:%S%.f",
        ),
        s(
            &format!(r"\d{{1,2}}\.\d{{1,2}}\.\d{{4}} \d{{1,2}}:\d{{2}}:\d{{2}}{FRAC}"),
            "%d.%m.%Y %H:%M:%S%.f",
        ),
        s(
            &format!(r"\d{{1,2}}/\d{{1,2}}/\d{{4}} \d{{1,2}}:\d{{2}}:\d{{2}}{FRAC}"),
            "%m/%d/%Y %H:%M:%S%.f",
        ),
        s(
            &format!(r"\d{{1,2}}/\d{{1,2}}/\d{{4}} \d{{1,2}}:\d{{2}}:\d{{2}}{FRAC}"),
            "%d/%m/%Y %H:%M:%S%.f",
        ),
        s(
            r"\d{1,2}/\d{1,2}/\d{4} \d{1,2}:\d{2}:\d{2} [AP]M",
            "%m/%d/%Y %I:%M:%S %p",
        ),
    ]
}

fn parses(fmt: &str, text: &str) -> bool {
    NaiveDateTime::parse_from_str(text.trim(), fmt).is_ok()
}

/// A format that parses every value (`None` = no known one).
fn column_format(values: &[&str]) -> Option<&'static str> {
    if values.is_empty() {
        return None;
    }
    stamps()
        .iter()
        .map(|s| s.fmt)
        .find(|f| values.iter().all(|v| parses(f, v)))
}

const ERRORS: &[&str] = &[
    "ERROR", "ERR", "FATAL", "FTL", "CRITICAL", "CRIT", "SEVERE", "E", "F", "C", "FAIL", "FAILURE",
];
const WARNINGS: &[&str] = &["WARN", "WARNING", "WRN", "WAR", "W"];
const OTHERS: &[&str] = &[
    "INFO",
    "INFORMATION",
    "INF",
    "I",
    "DEBUG",
    "DBG",
    "D",
    "TRACE",
    "TRC",
    "T",
    "VERBOSE",
    "V",
    "NOTICE",
    "NOTE",
    "N",
    "STATUS",
    "SUCCESS",
    "OK",
];

fn is_severity(v: &str) -> bool {
    let u = v.trim().to_ascii_uppercase();
    [ERRORS, WARNINGS, OTHERS]
        .iter()
        .any(|g| g.contains(&u.as_str()))
}

/// `severity.error` / `severity.warning` lines from the values found.
fn severity_rules(values: &[&str]) -> String {
    let mut distinct: Vec<String> = values
        .iter()
        .map(|v| v.trim().to_ascii_uppercase())
        .collect();
    distinct.sort();
    distinct.dedup();
    let rule = |key: &str, group: &[&str]| {
        let found: Vec<String> = distinct
            .iter()
            .filter(|v| group.contains(&v.as_str()))
            .map(|v| regex::escape(v))
            .collect();
        if found.is_empty() {
            String::new()
        } else {
            format!("{key} = ^({})$\n", found.join("|"))
        }
    };
    format!(
        "{}{}",
        rule("severity.error", ERRORS),
        rule("severity.warning", WARNINGS)
    )
}

/// The definition's file name without the date / number part of the log's name and extension:
/// `MyApp_20261129.log` → `myapp`.
pub fn file_stem(file_name: &str) -> String {
    let stem = file_name.rsplit_once('.').map_or(file_name, |(s, _)| s);
    let base = stem.trim_end_matches(|c: char| c.is_ascii_digit() || "-_. ".contains(c));
    let base = if base.is_empty() { stem } else { base };
    let s: String = base
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let s = s.trim_matches('_');
    if s.is_empty() {
        "mylog".into()
    } else {
        s.to_string()
    }
}

/// The `files` wildcard: `MyApp_20261129.log` → `myapp_*.log`.
pub fn files_mask(file_name: &str) -> String {
    let (stem, ext) = match file_name.rsplit_once('.') {
        Some((s, e)) => (s, format!(".{e}")),
        None => (file_name, String::new()),
    };
    let base = stem.trim_end_matches(|c: char| c.is_ascii_digit() || "-_. ".contains(c));
    if base.len() == stem.len() || base.is_empty() {
        return file_name.to_lowercase();
    }
    // Keep the separator in front of the changing part: `myapp_*.log`.
    let sep = stem[base.len()..]
        .chars()
        .next()
        .filter(|c| "-_. ".contains(*c))
        .map(String::from)
        .unwrap_or_default();
    format!("{}{sep}*{}", base.to_lowercase(), ext.to_lowercase())
}

/// Name shown in the UI: the log's name without the date / number part.
fn display_name(file_name: &str) -> String {
    let stem = file_name.rsplit_once('.').map_or(file_name, |(s, _)| s);
    let base = stem.trim_end_matches(|c: char| c.is_ascii_digit() || "-_. ".contains(c));
    if base.is_empty() { stem } else { base }.to_string()
}

/// Text of a proposed definition for a log with this file name and these first lines.
pub fn generate(file_name: &str, lines: &[String]) -> String {
    let lines: Vec<String> = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .take(SAMPLE_LINES)
        .cloned()
        .collect();
    let mut s = format!(
        "# RusTrace log definition for {file_name}\n# Proposed from the first lines of the log – check the preview and adjust it.\n# Reference: docs/log-definitions.md\n#\n# Example lines:\n"
    );
    for l in lines.iter().take(6) {
        s.push_str(&format!(
            "#   {}\n",
            l.chars().take(160).collect::<String>()
        ));
    }
    s.push_str(&format!(
        "\nname = {}\nfiles = {}\n",
        display_name(file_name),
        files_mask(file_name)
    ));
    let stamp = find_timestamp(&lines);
    let delimited = SEPARATORS
        .iter()
        .find_map(|&sep| field_count(&lines, sep).map(|n| (sep, n)))
        .filter(|(sep, _)| {
            // A comma in "08:56:25,123" is not a separator.
            !(*sep == ',' && stamp.as_ref().is_some_and(|t| t.fmt.contains(",%3f")))
        });
    let body = w3c(&lines)
        .or_else(|| delimited.and_then(|(sep, n)| delimited_body(&lines, sep, n)))
        .or_else(|| stamp.and_then(|t| regex_body(&lines, &t)))
        .unwrap_or_else(|| "\npattern = ^(?P<message>.*)$\n".to_string());
    s.push_str(&body);
    s
}

/// `format = w3c` from a `#Fields:` header.
fn w3c(lines: &[String]) -> Option<String> {
    let header = lines.iter().find(|l| l.starts_with("#Fields:"))?;
    let rest = &header["#Fields:".len()..];
    let data = lines.iter().find(|l| !l.starts_with('#'));
    let n = rest.split_whitespace().count();
    // The whole header: a bare `^#Fields:` would claim every W3C log of the machine.
    let mut s = format!(
        "detect = ^{}\nformat = w3c\n",
        regex::escape(header.trim_end())
    );
    if let Some(d) = data {
        if d.contains('\t') && d.split('\t').count() == n {
            s.push_str("separator = tab\n");
        } else if d.split_whitespace().count() != n && d.split(',').count() == n {
            s.push_str("separator = ,\n");
        }
    }
    Some(s)
}

/// A date / time at the start of the lines: how it is written around it and its format.
struct Timestamp {
    /// Regex of the start of the line up to and including the date / time (and UTC offset),
    /// with the named group `datetime`.
    head: String,
    /// The same without named groups (for `detect`).
    plain: String,
    fmt: &'static str,
    re: Regex,
}

fn find_timestamp(lines: &[String]) -> Option<Timestamp> {
    type Best<'a> = ((usize, usize), String, &'a Stamp, Regex, bool);
    let mut best: Option<Best> = None;
    let all = stamps();
    for (open, close) in [("", ""), (r"\[", r"\]"), (r"\(", r"\)")] {
        for st in &all {
            let re = Regex::new(&format!("^{open}({}){close}", st.re)).ok()?;
            // Lines that fit and the length of what fits: `…:25,123` beats `…:25`.
            let score = lines
                .iter()
                .filter_map(|l| re.captures(l).filter(|c| parses(st.fmt, &c[1])))
                .fold((0, 0), |(n, len), c| (n + 1, len + c[0].len()));
            if score.0 > 0 && best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, format!("{open}|{close}"), st, re, open.is_empty()));
            }
        }
    }
    let ((n, _), brackets, st, re, plain) = best?;
    // Multi-line entries (stack traces) leave many lines without a date.
    if n < 2.min(lines.len()) || n * 100 < lines.len() * STAMP_SHARE {
        return None;
    }
    let (open, close) = brackets.split_once('|')?;
    let mut tz = String::new();
    if plain {
        let matched: Vec<&String> = lines.iter().filter(|l| re.is_match(l)).collect();
        let rest = |l: &&String| {
            re.find(l)
                .map(|m| l[m.end()..].to_owned())
                .unwrap_or_default()
        };
        let bare = Regex::new(r"^(?:Z|[+-]\d{2}:?\d{2})").ok()?;
        let paren = Regex::new(r"^\([+-]\d{2}:?\d{2}\)").ok()?;
        let nb = matched.iter().filter(|l| bare.is_match(&rest(l))).count();
        let np = matched.iter().filter(|l| paren.is_match(&rest(l))).count();
        let opt = |n: usize| if n < matched.len() { "?" } else { "" };
        if share_ok(nb, matched.len()) && nb >= np {
            tz = format!(r"(?:(?P<utc_offset>Z|[+-]\d{{2}}:?\d{{2}})){}", opt(nb));
        } else if share_ok(np, matched.len()) {
            tz = format!(r"(?:\((?P<utc_offset>[+-]\d{{2}}:?\d{{2}})\)){}", opt(np));
        }
    }
    let plain_tz = tz.replace("(?P<utc_offset>", "(?:");
    let head = format!("^{open}(?P<datetime>{}){close}{tz}", st.re);
    let plain = format!("^{open}{}{close}{plain_tz}", st.re);
    let re = Regex::new(&head).ok()?;
    Some(Timestamp {
        head,
        plain,
        fmt: st.fmt,
        re,
    })
}

#[derive(PartialEq, Clone, Copy)]
enum Kind {
    Word,
    Bracket,
}

/// The next field of the rest of a line: the gap before it, its kind, content and end offset.
struct Tok<'a> {
    gap: &'a str,
    kind: Kind,
    inner: &'a str,
    end: usize,
}

fn skip_blanks(r: &str, from: usize) -> usize {
    from + r[from..].len() - r[from..].trim_start_matches([' ', '\t']).len()
}

/// The blanks and one separator (`,` `;` `|` or ` - `) at the start of `r`.
fn gap_len(r: &str) -> usize {
    let ws = skip_blanks(r, 0);
    match r[ws..].chars().next() {
        Some(',' | ';' | '|') => skip_blanks(r, ws + 1),
        Some('-') if r[ws + 1..].starts_with([' ', '\t']) => skip_blanks(r, ws + 1),
        _ => ws,
    }
}

fn token(r: &str) -> Option<Tok<'_>> {
    let g = gap_len(r);
    let rest = &r[g..];
    if rest.is_empty() {
        return None;
    }
    if rest.starts_with('[')
        && let Some(i) = rest.find(']')
    {
        return Some(Tok {
            gap: &r[..g],
            kind: Kind::Bracket,
            inner: &rest[1..i],
            end: g + i + 1,
        });
    }
    let len = rest.find([' ', '\t']).unwrap_or(rest.len());
    Some(Tok {
        gap: &r[..g],
        kind: Kind::Word,
        inner: &rest[..len],
        end: g + len,
    })
}

/// Regex between two fields from the gaps seen in the lines.
fn gap_pattern(gaps: &[&str]) -> String {
    let trimmed: Vec<&str> = gaps.iter().map(|g| g.trim()).collect();
    match trimmed.first() {
        None => r"\s+".into(),
        Some(first) if trimmed.iter().all(|t| t == first) && !first.is_empty() => {
            format!(r"\s*{}\s*", regex::escape(first))
        }
        Some(_) if trimmed.iter().any(|t| !t.is_empty()) => r"\s*".into(),
        Some(_) if gaps.iter().all(|g| g.is_empty()) => String::new(),
        Some(_) if gaps.iter().all(|g| !g.is_empty()) => r"\s+".into(),
        Some(_) => r"\s*".into(),
    }
}

fn distinct_count(values: &[&str]) -> usize {
    let mut v: Vec<&str> = values.to_vec();
    v.sort_unstable();
    v.dedup();
    v.len()
}

/// A `pattern` for lines that start with a date / time.
fn regex_body(lines: &[String], ts: &Timestamp) -> Option<String> {
    let rests: Vec<&str> = lines
        .iter()
        .filter_map(|l| ts.re.find(l).map(|m| &l[m.end()..]))
        .collect();
    let total = rests.len();
    let mut rem = rests;
    // (gap, pattern, plain pattern for `detect`)
    let mut parts: Vec<(String, String, String)> = Vec::new();
    let (mut sev, mut comp, mut thread) = (false, false, false);
    let mut sev_values: Vec<String> = Vec::new();
    let mut sev_part: Option<usize> = None;
    for n in 0..4 {
        let toks: Vec<Option<Tok>> = rem.iter().map(|&r| token(r)).collect();
        let of = |k: Kind| -> Vec<&Tok> { toks.iter().flatten().filter(|t| t.kind == k).collect() };
        let (brackets, words) = (of(Kind::Bracket), of(Kind::Word));
        let (kind, pattern, plain) = if share_ok(brackets.len(), total) {
            let vals: Vec<&str> = brackets.iter().map(|t| t.inner).collect();
            let all = |re: &str| Regex::new(re).is_ok_and(|re| vals.iter().all(|v| re.is_match(v)));
            if !sev && vals.iter().all(|v| is_severity(v)) && distinct_count(&vals) <= 10 {
                sev = true;
                sev_values = vals.iter().map(|v| v.to_string()).collect();
                (
                    Kind::Bracket,
                    r"\[(?P<severity>[^\]]*)\]".to_string(),
                    r"\[(?:SEV)\]".to_string(),
                )
            } else if !thread && all(r"^\d+:\d+$") {
                thread = true;
                (
                    Kind::Bracket,
                    r"\[(?P<process>\d+):(?P<thread>\d+)\]".into(),
                    r"\[\d+:\d+\]".into(),
                )
            } else if !thread && all(r"^\d+$") {
                thread = true;
                (
                    Kind::Bracket,
                    r"\[(?P<thread>\d+)\]".into(),
                    r"\[\d+\]".into(),
                )
            } else {
                let name = if comp {
                    format!("field{}", n + 1)
                } else {
                    "component".into()
                };
                comp = true;
                (
                    Kind::Bracket,
                    format!(r"\[(?P<{name}>[^\]]*)\]"),
                    r"\[[^\]]*\]".into(),
                )
            }
        } else {
            let sevs: Vec<&str> = words
                .iter()
                .map(|t| t.inner)
                .filter(|v| is_severity(v))
                .collect();
            if !sev && share_ok(sevs.len(), total) && distinct_count(&sevs) <= 10 {
                sev = true;
                sev_values = sevs.iter().map(|v| v.to_string()).collect();
                (
                    Kind::Word,
                    r"(?P<severity>\w+)".to_string(),
                    "(?:SEV)".to_string(),
                )
            } else {
                break;
            }
        };
        let gaps: Vec<&str> = toks
            .iter()
            .flatten()
            .filter(|t| t.kind == kind)
            .map(|t| t.gap)
            .collect();
        if pattern.contains("(?P<severity>") {
            sev_part = Some(parts.len());
        }
        parts.push((gap_pattern(&gaps), pattern, plain));
        for (r, t) in rem.iter_mut().zip(&toks) {
            if let Some(t) = t.as_ref().filter(|t| t.kind == kind) {
                *r = &r[t.end..];
            }
        }
    }
    // The message: the rest of the line.
    let gaps: Vec<&str> = rem.iter().map(|r| &r[..gap_len(r)]).collect();
    let sep = gap_pattern(&gaps);
    let mut pattern = ts.head.clone();
    for (g, p, _) in &parts {
        pattern.push_str(g);
        pattern.push_str(p);
    }
    if sep.is_empty() {
        pattern.push_str("(?P<message>.*)$");
    } else {
        pattern.push_str(&format!("(?:{sep}(?P<message>.*))?$"));
    }
    let re = Regex::new(&pattern).ok()?;
    let sev_alt = {
        let mut v: Vec<String> = sev_values.iter().map(|v| regex::escape(v.trim())).collect();
        v.sort();
        v.dedup();
        v.join("|")
    };
    let mut detect = ts.plain.clone();
    if let Some(last) = sev_part {
        for (g, _, plain) in &parts[..=last] {
            detect.push_str(g);
            detect.push_str(&plain.replace("SEV", &sev_alt));
        }
    }
    let mut s = format!(
        "# A date and generic tokens also match other logs, so `detect` is off. Turn it on only\n# with a token that is typical of this log:\n# detect = {detect}\n\npattern = {pattern}\ndatetime.format = {}\n",
        ts.fmt
    );
    if appends_unmatched(lines, &re) {
        s.push_str("unmatched = append\n");
    }
    if sev {
        s.push('\n');
        s.push_str(&severity_rules(
            &sev_values.iter().map(String::as_str).collect::<Vec<_>>(),
        ));
    }
    Some(s)
}

/// Some line that does not match follows a matching one (a multi-line entry).
fn appends_unmatched(lines: &[String], re: &Regex) -> bool {
    let mut seen = false;
    for l in lines {
        if re.is_match(l) {
            seen = true;
        } else if seen {
            return true;
        }
    }
    false
}

/// Lowercase identifier of a header text (`Log Level` → `log_level`).
fn identifier(text: &str) -> String {
    let s: String = text
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    s.trim_matches('_').to_string()
}

/// Lines split by a separator into columns.
fn delimited_body(lines: &[String], sep: char, n: usize) -> Option<String> {
    let rows: Vec<Vec<&str>> = lines.iter().map(|l| l.split(sep).collect()).collect();
    let text_like = Regex::new(r"^[A-Za-z_@][\w .@/-]*$").ok()?;
    let data_rows = |from: usize| {
        rows[from..]
            .iter()
            .filter(|r| r.len() == n)
            .collect::<Vec<_>>()
    };
    let col = |from: usize, j: usize| -> Vec<&str> {
        data_rows(from).iter().map(|r| r[j].trim()).collect()
    };
    let numeric_or_date = |v: &[&str]| {
        !v.is_empty() && (v.iter().all(|x| x.parse::<f64>().is_ok()) || column_format(v).is_some())
    };
    let header = rows.len() > 1
        && rows[0].len() == n
        && rows[0].iter().all(|f| text_like.is_match(f.trim()))
        && (0..n).any(|j| numeric_or_date(&col(1, j)));
    let first = usize::from(header);
    let mut names: Vec<String> = vec![String::new(); n];
    if header {
        for (j, f) in rows[0].iter().enumerate() {
            names[j] = identifier(f);
        }
    }
    let by_name = |wanted: &[&str]| names.iter().position(|x| wanted.contains(&x.as_str()));
    let mut dt = by_name(&[
        "datetime",
        "timestamp",
        "time",
        "date",
        "date_time",
        "logtime",
    ]);
    let mut sv = by_name(&["severity", "level", "loglevel", "log_level", "priority"]);
    let mut msg = by_name(&["message", "msg", "text", "description", "details"]);
    let mut comp = by_name(&["component", "source", "logger", "category"]);
    let thr = by_name(&["thread", "threadid", "thread_id"]);
    for j in 0..n {
        let v = col(first, j);
        if dt.is_none() && column_format(&v).is_some() {
            dt = Some(j);
        } else if sv.is_none()
            && !v.is_empty()
            && v.iter().all(|x| is_severity(x))
            && distinct_count(&v) <= 10
        {
            sv = Some(j);
        }
    }
    if msg.is_none() {
        msg = (0..n)
            .filter(|j| Some(*j) != dt && Some(*j) != sv && Some(*j) != comp && Some(*j) != thr)
            .max_by_key(|&j| {
                let v = col(first, j);
                (v.iter().map(|x| x.len()).sum::<usize>() / v.len().max(1), j)
            });
    }
    comp = comp.filter(|c| Some(*c) != msg);
    let mut used: Vec<String> = Vec::new();
    let mut final_names = Vec::new();
    for (j, orig) in names.iter().enumerate() {
        let base = if Some(j) == dt {
            "datetime".to_string()
        } else if Some(j) == sv {
            "severity".into()
        } else if Some(j) == msg {
            "message".into()
        } else if Some(j) == comp {
            "component".into()
        } else if Some(j) == thr {
            "thread".into()
        } else if orig.is_empty()
            || ["datetime", "severity", "message", "component", "thread"].contains(&orig.as_str())
        {
            format!("field{}", j + 1)
        } else {
            orig.clone()
        };
        let mut name = base.clone();
        let mut k = 2;
        while used.contains(&name) {
            name = format!("{base}_{k}");
            k += 1;
        }
        used.push(name.clone());
        final_names.push(name);
    }
    let sep_re = regex::escape(&sep.to_string());
    let parts: Vec<String> = final_names
        .iter()
        .enumerate()
        .map(|(j, name)| {
            if j + 1 == n {
                format!("(?P<{name}>.*)")
            } else {
                format!("(?P<{name}>[^{sep_re}]*)")
            }
        })
        .collect();
    let pattern = format!("^{}$", parts.join(&sep_re));
    let re = Regex::new(&pattern).ok()?;
    let mut s = String::new();
    if header {
        let h = regex::escape(&lines[0]);
        s.push_str(&format!("detect = ^{h}\nskip = ^{h}$\n"));
    }
    s.push_str(&format!("\npattern = {pattern}\n"));
    if let Some(d) = dt
        && let Some(f) = column_format(&col(first, d))
    {
        s.push_str(&format!("datetime.format = {f}\n"));
    }
    if appends_unmatched(&lines[first..], &re) {
        s.push_str("unmatched = append\n");
    }
    if let Some(v) = sv {
        s.push('\n');
        s.push_str(&severity_rules(&col(first, v)));
    }
    Some(s)
}

/// One sample line parsed with a definition.
pub enum PreviewRow {
    Entry {
        cells: Vec<String>,
        severity: Severity,
    },
    Unmatched(String),
    Skipped(String),
}

/// The sample parsed with a definition.
pub struct Preview {
    pub columns: Vec<String>,
    pub rows: Vec<PreviewRow>,
    pub matched: usize,
    /// The definition does not parse.
    pub error: Option<String>,
}

fn role_name(r: Role) -> &'static str {
    match r {
        Role::Message => "message",
        Role::Component => "component",
        Role::DateTime => "datetime",
        Role::Thread => "thread",
    }
}

/// Parses `lines` with the definition in `text`.
pub fn preview(text: &str, lines: &[String]) -> Preview {
    let mut p = Preview {
        columns: Vec::new(),
        rows: Vec::new(),
        matched: 0,
        error: None,
    };
    let def = match LogDef::parse("preview.log.def", text, None) {
        Ok(d) => Arc::new(d),
        Err(e) => {
            p.error = Some(e);
            return p;
        }
    };
    let mut schema = Schema::default();
    let mut state = DefState::new(def, &mut schema);
    let mut parsed = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        parsed.push((l, state.parse(l, i + 1, false, &mut schema)));
    }
    let columns = schema.columns.clone();
    p.columns = columns
        .iter()
        .map(|c| match (c.kind, &c.title) {
            (_, Some(t)) => t.clone(),
            (ColumnKind::Role(r), None) => role_name(r).to_string(),
            (ColumnKind::Extra(i), None) => schema.extra_names.get(i).cloned().unwrap_or_default(),
            _ => String::new(),
        })
        .collect();
    for (line, res) in parsed {
        p.rows.push(match res {
            DefLine::Skip => PreviewRow::Skipped(line.clone()),
            DefLine::Unmatched => PreviewRow::Unmatched(line.clone()),
            DefLine::Entry(e) => {
                p.matched += 1;
                let cells = columns
                    .iter()
                    .map(|c| match c.kind {
                        ColumnKind::Role(Role::Message) => e.message.clone(),
                        ColumnKind::Role(Role::Component) => e.component.clone(),
                        ColumnKind::Role(Role::DateTime) => e.datetime.clone(),
                        ColumnKind::Role(Role::Thread) => e.thread.clone(),
                        ColumnKind::Extra(i) => e.extra.get(i).cloned().unwrap_or_default(),
                        _ => String::new(),
                    })
                    .collect();
                PreviewRow::Entry {
                    cells,
                    severity: e.severity,
                }
            }
        });
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(String::from).collect()
    }

    fn entries(text: &str, lines: &[String]) -> Vec<Option<(String, Severity)>> {
        preview(text, lines)
            .rows
            .into_iter()
            .map(|r| match r {
                PreviewRow::Entry { cells, severity } => Some((cells[0].clone(), severity)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn names_of_definitions_and_masks() {
        assert_eq!(file_stem("MyApp_20261129.log"), "myapp");
        assert_eq!(files_mask("MyApp_20261129.log"), "myapp_*.log");
        assert_eq!(file_stem("service.log"), "service");
        assert_eq!(files_mask("service.log"), "service.log");
        assert_eq!(files_mask("app-2026-11-29.txt"), "app-*.txt");
        assert_eq!(file_stem("20261129.log"), "20261129");
        assert_eq!(file_stem("!!!.log"), "mylog");
    }

    #[test]
    fn app_log_with_brackets_severity_and_continuation() {
        let l = lines(
            "2026-11-29 08:56:25,123 [main] INFO  com.x.App - Started\n\
             2026-11-29 08:56:26,456 [worker-1] ERROR com.x.Job - Failed\n\
             java.lang.IllegalStateException: boom\n\
             \tat com.x.Job.run(Job.java:42)\n\
             2026-11-29 08:56:27,000 [main] WARN  com.x.App - Slow",
        );
        let text = generate("MyApp_20261129.log", &l);
        assert!(text.contains("files = myapp_*.log"), "{text}");
        assert!(text.contains("unmatched = append"), "{text}");
        assert!(text.contains("severity.error = ^(ERROR)$"), "{text}");
        let e = entries(&text, &l);
        assert_eq!(e[0].as_ref().unwrap().1, Severity::Info);
        assert_eq!(
            e[1].as_ref().unwrap(),
            &("2026-11-29 08:56:26.456".into(), Severity::Error)
        );
        assert!(e[2].is_none() && e[3].is_none());
        assert_eq!(e[4].as_ref().unwrap().1, Severity::Warning);
        let p = preview(&text, &l);
        assert!(
            p.columns.contains(&"component".to_string()),
            "{:?}",
            p.columns
        );
    }

    #[test]
    fn date_formats() {
        for (line, iso) in [
            ("29.11.2026 08:56:25 INFO a", "2026-11-29 08:56:25.000"),
            ("11/29/2026 08:56:25 INFO a", "2026-11-29 08:56:25.000"),
            ("29/11/2026 08:56:25 INFO a", "2026-11-29 08:56:25.000"),
            ("[2026-11-29T08:56:25.5] INFO a", "2026-11-29 08:56:25.500"),
            ("2026/11/29 08:56:25 INFO a", "2026-11-29 08:56:25.000"),
            ("11/29/2026 8:56:25 AM INFO a", "2026-11-29 08:56:25.000"),
        ] {
            let l = vec![line.to_string(); 3];
            let text = generate("x.log", &l);
            let e = entries(&text, &l);
            assert_eq!(
                e[0].as_ref().map(|x| x.0.as_str()),
                Some(iso),
                "{line}\n{text}"
            );
        }
    }

    #[test]
    fn delimited_with_header() {
        let l = lines(
            "Time;Level;Source;Text\n\
             2026-11-29 08:56:25;Info;core;Started, ok\n\
             2026-11-29 08:56:26;Error;core;Failed\n\
             2026-11-29 08:56:27;Warning;net;Slow",
        );
        let text = generate("trace.csv", &l);
        assert!(text.contains("skip = ^Time;Level;Source;Text$"), "{text}");
        let e = entries(&text, &l);
        assert!(e[0].is_none());
        assert_eq!(e[2].as_ref().unwrap().1, Severity::Error);
        assert_eq!(e[3].as_ref().unwrap().1, Severity::Warning);
    }

    #[test]
    fn pipe_delimited_without_header() {
        let l = lines(
            "2026-11-29 08:56:25|INFO|a|hello\n2026-11-29 08:56:26|ERROR|b|bad\n2026-11-29 08:56:27|INFO|c|x",
        );
        let text = generate("p.log", &l);
        let e = entries(&text, &l);
        assert_eq!(e[1].as_ref().unwrap().1, Severity::Error, "{text}");
    }

    #[test]
    fn w3c_header_gives_w3c() {
        let l = lines(
            "#Software: x\n#Fields: date time cs-method\n2026-11-29 08:56:25 GET\n2026-11-29 08:56:26 POST",
        );
        let text = generate("u_ex261129.log", &l);
        assert!(text.contains("format = w3c"), "{text}");
        assert!(LogDef::parse("a.log.def", &text, None).is_ok());
    }

    #[test]
    fn unknown_lines_fall_back_to_a_message_pattern() {
        let text = generate("notes.txt", &lines("hello\nworld"));
        assert!(LogDef::parse("a.log.def", &text, None).is_ok(), "{text}");
    }

    /// The example lines of the built-in definitions parse with the proposal like with the
    /// hand-written definition: the same date / time and severity.
    #[test]
    fn proposal_agrees_with_builtin_definitions() {
        let mut compared: Vec<&str> = Vec::new();
        for (name, text) in crate::logdef::BUILTIN {
            let examples: Vec<String> = text
                .lines()
                .skip_while(|l| !l.starts_with("# Example lines:"))
                .skip(1)
                .take_while(|l| l.starts_with("#   "))
                .map(|l| l[4..].to_string())
                .collect();
            // The date of an MSI log is in a header line – not found from the lines alone.
            // wu.log: the date separator follows the regional settings of the machine.
            if examples.len() < 2 || text.contains("header.date") || *name == "wu.log.def" {
                continue;
            }
            let own = entries(text, &examples);
            let file = name.trim_end_matches(".log.def");
            let generated = generate(&format!("{file}.log"), &examples);
            let got = entries(&generated, &examples);
            if own.iter().any(Option::is_none) {
                continue;
            }
            assert_eq!(own, got, "{name}\n{generated}");
            compared.push(file);
        }
        compared.sort();
        assert_eq!(
            compared,
            ["cbs", "dism", "zsatunnel"],
            "compared definitions"
        );
    }

    /// A saved proposal must not take over logs the built-in definitions know by content.
    #[test]
    fn proposal_does_not_claim_other_logs() {
        let l = lines(
            "2026-11-29 08:56:25,123 [main] INFO  com.x.App - Started
2026-11-29 08:56:26,456 [w] ERROR com.x.Job - Failed",
        );
        let own =
            Arc::new(LogDef::parse("myapp.log.def", &generate("MyApp.log", &l), None).unwrap());
        let mut defs = vec![own];
        defs.extend(
            crate::logdef::BUILTIN
                .iter()
                .map(|(id, t)| Arc::new(LogDef::parse(id, t, None).unwrap())),
        );
        for id in ["zsatunnel.log.def", "dism.log.def", "cbs.log.def"] {
            let text = crate::logdef::BUILTIN
                .iter()
                .find(|(i, _)| *i == id)
                .unwrap()
                .1;
            let ex: Vec<&str> = text
                .lines()
                .skip_while(|l| !l.starts_with("# Example lines:"))
                .skip(1)
                .take_while(|l| l.starts_with("#   "))
                .map(|l| &l[4..])
                .collect();
            let found = crate::logdef::by_content(&defs, &ex).expect(id);
            assert_ne!(found.id, "myapp.log.def", "{id}");
        }
        // A W3C proposal detects only the same header.
        let w = generate(
            "u_ex1.log",
            &lines(
                "#Fields: date time cs-method
2026-11-29 08:56:25 GET",
            ),
        );
        let d = LogDef::parse("w.log.def", &w, None).unwrap();
        assert!(d.detects(&["#Fields: date time cs-method"]));
        assert!(!d.detects(&["#Fields: date time s-ip cs-method"]));
    }
}
