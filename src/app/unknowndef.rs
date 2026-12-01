//! Offer to create a log definition for an unknown, but structured log (#79, step 1).
//!
//! The parser sets `unknown_format` when no definition and no built-in format recognizes the
//! file and its first lines look like a log (`unknown::looks_structured`). A non-modal bar above
//! the table then offers to create a definition: *Create definition…* opens the generator
//! (`dialogs/defgen.rs`, step 2) with a proposal made from the first lines; *Not now* hides the
//! bar for this file.
//! No offer for merged views and log sets.

use crate::app::*;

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
            self.open_defgen();
        }
        if create || hide {
            self.unknown_dismissed = true;
        }
    }
}
