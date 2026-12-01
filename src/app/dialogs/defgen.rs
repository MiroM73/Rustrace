//! Create log definition (#79, step 2): the proposal made from the first lines of the open log
//! (`defgen::generate`) in an editor with a live preview – the sample parsed with the text as it
//! is now, lines that do not match highlighted. *Save and use* writes `<name>.log.def` into the
//! user's definitions folder, reloads the definitions and reads the log with the new one.

use crate::app::*;
use crate::defgen::{self, Preview, PreviewRow};

/// State of the open "Create log definition" window.
pub(in crate::app) struct DefGenDialog {
    /// File name of the log and its first lines.
    file_name: String,
    sample: Vec<String>,
    /// Name of the definition file without `.log.def`.
    stem: String,
    text: String,
    /// The text the preview was made from.
    shown: String,
    preview: Preview,
    dir: Option<PathBuf>,
    error: Option<String>,
    focus: bool,
}

/// Characters allowed in the name of the definition file.
fn valid_stem(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || "-_.".contains(c))
}

impl DefGenDialog {
    fn path(&self) -> Option<PathBuf> {
        let dir = self.dir.as_ref()?;
        valid_stem(&self.stem).then(|| dir.join(format!("{}.log.def", self.stem)))
    }
}

impl App {
    /// Opens the generator for the current log.
    pub(in crate::app) fn open_defgen(&mut self) {
        let Some(path) = self.cur_path.clone() else {
            return;
        };
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let sample = crate::parser::sample_lines(&path, defgen::SAMPLE_LINES);
        let text = defgen::generate(&file_name, &sample);
        self.defgen = Some(DefGenDialog {
            stem: defgen::file_stem(&file_name),
            preview: defgen::preview(&text, &sample),
            shown: text.clone(),
            file_name,
            sample,
            text,
            dir: logdef::user_def_dir(),
            error: None,
            focus: true,
        });
        self.defgen_win.open();
    }

    /// Writes the definition, reloads the definitions and reads the log with it.
    fn save_defgen(&mut self, dlg: &mut DefGenDialog) -> bool {
        let (Some(path), Some(dir)) = (dlg.path(), dlg.dir.clone()) else {
            return false;
        };
        let res = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, &dlg.text));
        if let Err(e) = res {
            dlg.error = Some(t!("defgen.error", error = e));
            return false;
        }
        self.load_defs();
        let id = path.file_name().map(|n| n.to_string_lossy().to_lowercase());
        let new = self
            .defs
            .iter()
            .find(|d| d.is_own() && Some(d.id.to_lowercase()) == id)
            .cloned();
        self.info(t!("defgen.saved", file = path.display()));
        match new {
            Some(d) => self.set_format(FormatChoice::Def(d)),
            None => self.set_format(FormatChoice::Auto),
        }
        true
    }

    pub(in crate::app) fn defgen_window(&mut self, ctx: &egui::Context) {
        let Some(mut dlg) = self.defgen.take() else {
            self.defgen_win.close();
            return;
        };
        let (mut save, mut close) = (false, false);
        let spec = ToolSpec::new(
            format!("📐 {}", t!("defgen.title")),
            [900.0, 700.0],
            [560.0, 420.0],
        );
        let open = self.show_tool(
            ctx,
            |a| &mut a.defgen_win,
            spec,
            |_app, ui, _keep| {
                ui.horizontal(|ui| {
                    ui.label(t!("defgen.name"));
                    let r = ui.add(egui::TextEdit::singleline(&mut dlg.stem).desired_width(220.0));
                    if dlg.focus {
                        r.request_focus();
                        dlg.focus = !ui.input(|i| i.focused);
                    }
                    ui.label(".log.def");
                });
                ui.weak(t!("defgen.hint", file = &dlg.file_name));
                egui::ScrollArea::vertical()
                    .id_salt("defgen_editor")
                    .max_height(250.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut dlg.text)
                                .code_editor()
                                .desired_rows(12)
                                .desired_width(f32::INFINITY),
                        );
                    });
                if dlg.text != dlg.shown {
                    dlg.preview = defgen::preview(&dlg.text, &dlg.sample);
                    dlg.shown = dlg.text.clone();
                }
                ui.separator();
                let p = &dlg.preview;
                match &p.error {
                    Some(e) => {
                        ui.colored_label(RED, t!("defgen.invalid", error = e));
                    }
                    None => {
                        ui.label(t!(
                            "defgen.matched",
                            matched = p.matched,
                            total = dlg.sample.len()
                        ));
                    }
                }
                egui::ScrollArea::both()
                    .id_salt("defgen_preview")
                    .auto_shrink([false, false])
                    .max_height((ui.available_height() - 90.0).max(80.0))
                    .show(ui, |ui| {
                        egui::Grid::new("defgen_grid")
                            .striped(true)
                            .spacing([12.0, 2.0])
                            .show(ui, |ui| {
                                for c in &p.columns {
                                    ui.label(RichText::new(c).strong());
                                }
                                ui.end_row();
                                for row in &p.rows {
                                    match row {
                                        PreviewRow::Entry { cells, severity } => {
                                            let color = match severity {
                                                Severity::Error => Some(RED),
                                                Severity::Warning => Some(ORANGE),
                                                Severity::Info => None,
                                            };
                                            for c in cells {
                                                let shown: String = c.chars().take(160).collect();
                                                let mut text = RichText::new(shown).monospace();
                                                if let Some(col) = color {
                                                    text = text.color(col);
                                                }
                                                ui.label(text);
                                            }
                                        }
                                        PreviewRow::Unmatched(l) => {
                                            let shown: String = l.chars().take(160).collect();
                                            ui.label(
                                                RichText::new(format!("⚠ {shown}"))
                                                    .monospace()
                                                    .color(ORANGE),
                                            );
                                        }
                                        PreviewRow::Skipped(l) => {
                                            let shown: String = l.chars().take(160).collect();
                                            ui.label(RichText::new(shown).monospace().weak());
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                    });
                ui.separator();
                if let Some(dir) = &dlg.dir {
                    ui.weak(t!("logset.save.folder", path = dir.display()));
                }
                let path = dlg.path();
                let exists = path.as_ref().is_some_and(|p| p.exists());
                if let (true, Some(p)) = (exists, &path) {
                    ui.colored_label(ORANGE, t!("defgen.exists", file = p.display()));
                }
                if let Some(e) = &dlg.error {
                    ui.colored_label(RED, e);
                }
                let ok = path.is_some() && dlg.preview.error.is_none();
                ui.horizontal(|ui| {
                    let key = if exists {
                        "defgen.overwrite"
                    } else {
                        "defgen.save"
                    };
                    if ui
                        .add_enabled(ok, egui::Button::new(format!("💾 {}", t!(key))))
                        .clicked()
                    {
                        save = true;
                    }
                    if ui.button(t!("progress.cancel")).clicked() {
                        close = true;
                    }
                });
            },
        );
        if save && self.save_defgen(&mut dlg) {
            close = true;
        }
        if open && !close {
            self.defgen = Some(dlg);
        } else {
            self.defgen_win.close();
        }
    }
}
