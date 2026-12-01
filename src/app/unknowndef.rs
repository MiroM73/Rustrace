//! Offer to create a log definition for an unknown, but structured log (#79, step 1).
//!
//! The parser sets `unknown_format` when no definition and no built-in format recognizes the
//! file and its first lines look like a log (`unknown::looks_structured`). A non-modal bar above
//! the table then offers to create a definition: *Create definition…* writes a template
//! `<file name>.log.def` into the user's definitions folder (an existing file is never
//! overwritten) and opens it in the editor; *Not now* hides the bar for this file.
//! No offer for merged views and log sets.

use crate::app::*;
use std::path::Path;

impl App {
    /// The bar is shown for the current log.
    fn unknown_offer(&self) -> bool {
        self.unknown_format
            && !self.unknown_dismissed
            && !self.is_merged()
            && self.set_name.is_none()
            && self.cur_path.is_some()
            && matches!(self.format_choice, FormatChoice::Auto)
    }

    /// The info bar above the table (nothing when there is no offer).
    pub(in crate::app) fn unknown_bar(&mut self, ui: &mut egui::Ui) {
        if !self.unknown_offer() {
            return;
        }
        let (mut create, mut hide) = (false, false);
        egui::Panel::top("unknown_format").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("ℹ {}", t!("unknown.text")));
                create = ui.button(t!("unknown.create")).clicked();
                hide = ui.button(t!("unknown.later")).clicked();
            });
        });
        if create {
            self.create_def_template();
        }
        if create || hide {
            self.unknown_dismissed = true;
        }
    }

    /// Writes the template for the current file and opens it.
    fn create_def_template(&mut self) {
        let (Some(path), Some(dir)) = (self.cur_path.clone(), logdef::user_def_dir()) else {
            return;
        };
        let file = dir.join(format!("{}.log.def", def_file_stem(&path)));
        let res = std::fs::create_dir_all(&dir)
            .and_then(|_| {
                if file.exists() {
                    return Ok(());
                }
                std::fs::write(&file, def_template(&path))
            })
            .and_then(|_| open::that_detached(&file));
        match res {
            Ok(()) => self.info(t!("unknown.created", file = file.display())),
            Err(e) => self.status_error = Some(t!("unknown.error", error = e)),
        }
    }
}

/// File name (without extension) of the definition for `path`: letters, digits, `-` and `_`,
/// a trailing date / number part removed (`MyApp_20261129.log` → `myapp`).
pub(in crate::app) fn def_file_stem(path: &Path) -> String {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();
    let base = stem.trim_end_matches(|c: char| c.is_ascii_digit() || "-_. ".contains(c));
    let base = if base.is_empty() { &*stem } else { base };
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

/// The `files` wildcard for `path`: `MyApp_20261129.log` → `myapp_*.log`.
fn def_files_mask(path: &Path) -> String {
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) => (s.to_string(), format!(".{e}")),
        None => (name.to_string(), String::new()),
    };
    let base = stem.trim_end_matches(|c: char| c.is_ascii_digit() || "-_. ".contains(c));
    if base.len() == stem.len() || base.is_empty() {
        return name.to_lowercase();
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

/// Text of a new definition: the first lines of the log as a comment and a working catch-all
/// pattern to start from.
fn def_template(path: &Path) -> String {
    let sample = crate::parser::sample_lines(path, 8);
    let name = def_file_stem(path);
    let mut s = format!(
        "# RusTrace log definition for {}\n# Reference: docs/log-definitions.md\n#\n# Example lines:\n",
        path.file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default()
    );
    for l in &sample {
        s.push_str(&format!("#   {l}\n"));
    }
    s.push_str(&format!(
        "\nname = {name}\nfiles = {}\n\n\
         # Replace the pattern by one with named groups (datetime, severity, component, thread,\n\
         # message, any other name = an extra column), then View → Log format → Reload.\n\
         pattern = ^(?P<message>.*)$\n\
         # datetime.format = %Y-%m-%d %H:%M:%S\n\
         # severity.error = ^(ERR|ERROR)$\n\
         # severity.warning = ^(WARN|WARNING)$\n\
         # unmatched = append\n",
        def_files_mask(path)
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_definitions_and_masks() {
        let p = Path::new(r"C:\logs\MyApp_20261129.log");
        assert_eq!(def_file_stem(p), "myapp");
        assert_eq!(def_files_mask(p), "myapp_*.log");
        let p = Path::new("service.log");
        assert_eq!(def_file_stem(p), "service");
        assert_eq!(def_files_mask(p), "service.log");
        assert_eq!(def_files_mask(Path::new("app-2026-11-29.txt")), "app-*.txt");
        assert_eq!(def_file_stem(Path::new("20261129.log")), "20261129");
        assert_eq!(def_file_stem(Path::new("!!!.log")), "mylog");
    }

    #[test]
    fn template_is_a_valid_definition() {
        let dir = std::env::temp_dir().join(format!("rustrace_unk_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("MyApp_20261129.log");
        std::fs::write(
            &log,
            "2026-11-29 08:56:25 INFO a
2026-11-29 08:56:26 ERROR b
",
        )
        .unwrap();
        let text = def_template(&log);
        assert!(text.contains("#   2026-11-29 08:56:25 INFO a"));
        let def = crate::logdef::LogDef::parse("myapp.log.def", &text, None);
        std::fs::remove_dir_all(&dir).ok();
        assert!(def.is_ok(), "{:?}", def.err());
    }
}
