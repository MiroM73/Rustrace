//! Offer to create a log definition for an unknown, but structured log (#79, step 1).
//!
//! The parser sets `unknown_format` when no definition and no built-in format recognizes the
//! file and its first lines look like a log (`unknown::looks_structured`). A non-modal bar above
//! the table then offers to create a definition: *Create definition…* opens the generator
//! (`dialogs/defgen.rs`, step 2) with a proposal made from the first lines; *Not now* hides the
//! bar for this file, *Don't ask* (for the file or its mask) is saved in `Config::unknown_ignore`.
//! No offer for merged views and log sets.

use crate::app::*;

impl App {
    /// The bar is shown for the current log.
    fn unknown_offer(&self) -> bool {
        self.unknown_format
            && !self.unknown_dismissed
            && !self.is_merged()
            && self.set_name.is_none()
            && self
                .cur_path
                .as_deref()
                .is_some_and(|p| !crate::unknown::ignored(&self.cfg.unknown_ignore, p))
            && matches!(self.format_choice, FormatChoice::Auto)
    }

    /// The info bar above the table (nothing when there is no offer).
    pub(in crate::app) fn unknown_bar(&mut self, ui: &mut egui::Ui) {
        if !self.unknown_offer() {
            return;
        }
        let (mut create, mut hide) = (false, false);
        let mut ignore: Option<String> = None;
        let path = self.cur_path.clone().unwrap_or_default();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mask = crate::defgen::files_mask(&name);
        egui::Panel::top("unknown_format").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("ℹ {}", t!("unknown.text")));
                create = ui.button(t!("unknown.create")).clicked();
                hide = ui.button(t!("unknown.later")).clicked();
                if ui.button(t!("unknown.never_file")).clicked() {
                    ignore = Some(path.to_string_lossy().to_lowercase());
                }
                if mask != name.to_lowercase()
                    && ui
                        .button(t!("unknown.never_mask", mask = mask.as_str()))
                        .clicked()
                {
                    ignore = Some(mask.clone());
                }
            });
        });
        if create {
            self.open_defgen();
        }
        if let Some(entry) = ignore
            && !self.cfg.unknown_ignore.contains(&entry)
        {
            self.cfg.unknown_ignore.push(entry);
            self.cfg_dirty = true;
        }
        if create || hide {
            self.unknown_dismissed = true;
        }
    }
}
