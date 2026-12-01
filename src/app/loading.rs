//! Opening files, background reading, auto refresh, rotation and memory limits.

use crate::app::*;

impl App {
    /// Protection of a long-watched log against filling the memory:
    /// 1. message text that grew past the temp file threshold moves to the temporary file,
    /// 2. above the size limit the oldest entries are removed (down to ¾ of the limit, so this
    ///    happens rarely and in one go).
    pub(in crate::app) fn enforce_memory_limits(&mut self) {
        // A table export reads the entries in its thread; the limits apply after it (#32).
        if self.table_export_running() {
            return;
        }
        let mb = |v: u32| (v as usize) << 20;
        if self.cfg.temp_file_enabled
            && !self.entries.is_mapped()
            && self.entries.text_len() >= mb(self.cfg.temp_file_threshold_mb)
        {
            self.entries_mut().move_text_to_temp_file();
        }
        if !self.cfg.max_log_enabled {
            return;
        }
        let limit = mb(self.cfg.max_log_mb.max(1));
        let len = self.entries.text_len();
        if len <= limit {
            return;
        }
        let k = self
            .entries
            .first_at_or_after(len - limit / 4 * 3)
            .min(self.committed_len);
        if k == 0 {
            return;
        }
        let pos_selected = self.selected.and_then(|s| self.row_of(s).ok());
        self.bookmarks_drop_front(k);
        self.entries_mut().drop_front(k);
        self.committed_len -= k;
        self.dropped += k;
        self.data_gen += 1;
        // Shift every entry index by k; indexes of removed entries disappear.
        let gone = self.rows_before(k);
        self.filtered.drain(..gone);
        // k <= the number of entries, which fits in u32 (`filtered` holds u32 indexes).
        let k32 = k as u32;
        for i in &mut self.filtered {
            *i -= k32;
        }
        self.is_match.drain_front(k);
        self.overview_changed_from(0);
        self.selected = self.selected.and_then(|s| s.checked_sub(k));
        self.selection_drop_front(k);
        self.code_cache = None;
        // Keep the selected row in view (the rows above it disappeared).
        if !self.following()
            && let Some(p) = pos_selected.and_then(|p| p.checked_sub(gone))
        {
            self.scroll_to = Some(p);
        }
        // A background re-filter was stopped for the change – start it again.
        if self.filter_restart {
            self.refilter_from(0);
        }
    }

    /// The columns shown in the table (#49): `columns` without the standard columns (Component,
    /// Date/time, Thread) that no entry has a value in, when every log of the view is read by the
    /// built-in parser (plain text). Log definitions keep all their columns.
    pub(in crate::app) fn table_columns(&self) -> Vec<LogColumn> {
        let builtin = self.source_defs.iter().all(Option::is_none);
        visible_columns(self.columns(), self.std_filled, builtin)
    }

    /// Notes which standard columns have a value, from entry `from` on (0 = all entries again).
    pub(in crate::app) fn update_filled_columns(&mut self, from: usize) {
        let known = if from == 0 {
            [false; 3]
        } else {
            self.std_filled
        };
        self.std_filled = filled_columns(&self.entries, from, known);
    }

    /// Table columns: the columns of the log type, plus the File column first when the log is
    /// merged from several files (rotated parts) and the Δ time column after the date/time.
    pub(in crate::app) fn columns(&self) -> Vec<LogColumn> {
        let mut cols = self.schema.columns.clone();
        if self.cfg.delta_column {
            let at = cols
                .iter()
                .position(|c| c.kind == ColumnKind::Role(Role::DateTime))
                .map_or(0, |p| p + 1);
            cols.insert(
                at,
                LogColumn {
                    kind: ColumnKind::Delta,
                    title: None,
                    width: None,
                },
            );
        }
        if self.files.len() > 1 {
            cols.insert(
                0,
                LogColumn {
                    kind: ColumnKind::File,
                    title: Some(t!("column.file")),
                    width: None,
                },
            );
        }
        cols
    }

    pub(in crate::app) fn set_files(&mut self, files: Vec<SourceFile>) {
        self.files = files;
        self.file_labels = (0..self.files.len() as u16)
            .map(|i| self.file_label(i))
            .collect();
    }

    /// Several logs merged into one view (#21).
    pub(in crate::app) fn is_merged(&self) -> bool {
        self.paths.len() > 1
    }

    /// Name of a file of the log ("(overwritten)" when a later rotation replaced it).
    pub(in crate::app) fn file_label(&self, id: u16) -> String {
        match self.files.get(id as usize) {
            Some(f) if f.path.is_some() => f.name.clone(),
            Some(f) => t!("file.overwritten", name = f.name),
            None => String::new(),
        }
    }

    pub(in crate::app) fn open_dialog(&mut self) {
        // Several files chosen: one view interleaved by time (#21).
        if let Some(paths) = self.pick_logs() {
            self.open_files(paths);
        }
    }

    /// File → Add log to view: the chosen logs are merged with the open ones.
    pub(in crate::app) fn add_dialog(&mut self) {
        if let Some(new) = self.pick_logs() {
            let mut paths = self.paths.clone();
            for p in new {
                if !paths.contains(&p) {
                    paths.push(p);
                }
            }
            self.open_files(paths);
        }
    }

    /// Removes a log from a merged view (the others are read again).
    pub(in crate::app) fn remove_log(&mut self, i: usize) {
        let mut paths = self.paths.clone();
        if i < paths.len() && paths.len() > 1 {
            paths.remove(i);
            self.open_files(paths);
        }
    }

    /// File dialog for one or more logs.
    fn pick_logs(&self) -> Option<Vec<PathBuf>> {
        let mut dlg = rfd::FileDialog::new()
            .add_filter(t!("dialog.filter.logs"), &["log", "lo_", "txt"])
            .add_filter(t!("dialog.filter.all"), &["*"]);
        if let Some(dir) = self
            .cur_path
            .as_ref()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        {
            dlg = dlg.set_directory(dir);
        } else if cfg!(windows) && std::path::Path::new(r"C:\Windows\CCM\Logs").exists() {
            dlg = dlg.set_directory(r"C:\Windows\CCM\Logs");
        }
        dlg.pick_files().filter(|p| !p.is_empty())
    }

    pub(in crate::app) fn open_file(&mut self, path: &str) {
        self.open_files(vec![PathBuf::from(path)]);
    }

    /// Opens one log, or several logs as one view interleaved by time (#21).
    pub(in crate::app) fn open_files(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        self.cancel_loading();
        self.cancel_filter_job();
        self.data_gen += 1;
        // A row asked for by the command line belongs to the logs opened from it.
        self.cli_select = None;
        self.set_name = None;
        self.cur_path = paths.first().cloned();
        self.source = Some(LogSet::new(&paths, self.cfg.keyword_severity));
        // Recent files remember single logs.
        self.pending_recent = (paths.len() == 1).then(|| paths[0].to_string_lossy().into_owned());
        self.paths = paths;
        self.file_sources.clear();
        self.source_defs.clear();
        self.mixed_formats = false;
        self.format_choice = FormatChoice::Auto;
        self.active_def = None;
        self.unknown_format = false;
        self.unknown_dismissed = false;
        self.schema = Schema::default();
        // The bookmarks stay with the files that are opened again (e.g. a log added to the view).
        if self.bookmark_files.is_none() {
            self.bookmark_files = Some(self.files.clone());
        }
        self.bookmark_rows.clear();
        self.set_files(Vec::new());
        self.dropped = 0;
        self.entries = Arc::new(LogStore::new());
        self.filtered.clear();
        self.is_match.clear();
        self.committed_len = 0;
        self.select_only(None);
        self.follow.resume();
        self.time_ref = None;
        self.code_cache = None;
        self.last_refresh = None;
        self.last_refresh_wall = None;
        self.file_size = 0;
        self.status_error = None;
        self.start_poll();
    }

    /// Starts reading the file in a background thread (unless one is already running).
    pub(in crate::app) fn start_poll(&mut self) {
        if self.loading.is_some() {
            return;
        }
        let Some(mut src) = self.source.take() else {
            return;
        };
        src.keyword_severity = self.cfg.keyword_severity;
        src.defs = self.defs.clone();
        src.format = self.format_choice.clone();
        src.merge_rotated = self.cfg.merge_rotated;
        src.temp_file_threshold = self
            .cfg
            .temp_file_enabled
            .then(|| u64::from(self.cfg.temp_file_threshold_mb) << 20);
        let full = !src.has_read();
        let progress = Arc::new(Progress::default());
        let (tx, rx) = mpsc::channel();
        let prog = progress.clone();
        let ctx = self.ctx.clone();
        let sev = self.sev_rules.clone();
        let thread_sev = sev.clone();
        let sets = self.cfg.rule_sets.clone();
        let ids_now = self.rule_def_ids.clone();
        let spawned = std::thread::Builder::new()
            .name("rustrace-reader".into())
            .spawn(move || {
                let mut res = src.poll(&prog);
                let mut applied = None;
                if let Ok(r) = &mut res {
                    let mut sev = thread_sev;
                    // A rule set bound to the log definition of this log becomes (in)active:
                    // apply the rules that now count right here, on the reader thread.
                    if !matches!(r, ReadResult::Unchanged) {
                        let ids = crate::config::def_ids(&src.source_defs());
                        if let Some(new) = SevRules::for_new_defs(&sets, &ids_now, &ids) {
                            sev = Arc::new(new);
                            applied = Some((ids, sev.clone()));
                        }
                    }
                    sev.apply_to_result(r);
                }
                // Nothing new: no extra frame, the next scheduled refresh picks the result up.
                let changed = !matches!(res, Ok(ReadResult::Unchanged));
                // If the UI no longer waits for the result (other file, cancelled), send fails – that's fine.
                let _ = tx.send((src, res, applied));
                if changed {
                    ctx.request_repaint();
                }
            });
        match spawned {
            Ok(_) => {
                self.loading = Some(Loading {
                    rx,
                    progress,
                    started: Instant::now(),
                    full,
                    sev,
                });
            }
            Err(e) => {
                self.status_error = Some(t!("error.thread", error = e));
                self.recreate_source();
            }
        }
    }

    /// Takes over the result from the background thread when it is ready.
    pub(in crate::app) fn check_loading(&mut self) {
        self.reapply_severity();
        // While a background re-filter uses the entries the result waits (only a moment), so
        // appending does not have to stop the re-filter.
        // The same for a table export (#32): its thread reads the entries.
        if self.filter_job.is_some() || self.table_export_running() {
            return;
        }
        let Some(l) = &self.loading else { return };
        let started = l.started;
        match l.rx.try_recv() {
            Ok((src, mut res, applied)) => {
                // The thread applied the rules of the rule sets bound to the log definitions:
                // they are the current ones now (equal to what a recompile builds, so the
                // severities are not set again).
                let mut used = l.sev.clone();
                if let Some((ids, sev)) = applied {
                    used = sev.clone();
                    self.rule_def_ids = ids;
                    self.sev_rules = sev;
                    self.recompile_rules();
                }
                // The rules changed while the thread was reading: apply the current ones.
                if !Arc::ptr_eq(&used, &self.sev_rules)
                    && let Ok(r) = &mut res
                {
                    self.sev_rules.apply_to_result(r);
                }
                self.loading = None;
                self.encoding_name = src.encoding_name();
                self.file_size = src.file_size();
                self.file_sources = src.file_sources().to_vec();
                self.source_defs = src.source_defs();
                self.mixed_formats = src.mixed_formats();
                let read_errors = src.errors().join("\n");
                if self.schema != *src.schema() {
                    // Other columns (another log type): the column filters no longer apply.
                    // Changed default widths (#75) alone keep them.
                    let (old, new) = (&self.schema.columns, &src.schema().columns);
                    let same = old.len() == new.len()
                        && old
                            .iter()
                            .zip(new)
                            .all(|(a, b)| a.kind == b.kind && a.title == b.title);
                    if !same {
                        self.col_filter_text.clear();
                        self.col_filters.clear();
                    }
                    self.schema = src.schema().clone();
                }
                self.active_def = src.active_def();
                self.unknown_format = src.unknown_format();
                let reset = matches!(res, Ok(ReadResult::Reset { .. }));
                let old_files = reset.then(|| {
                    self.bookmark_files
                        .take()
                        .unwrap_or_else(|| self.files.clone())
                });
                if self.files != src.files() {
                    self.set_files(src.files().to_vec());
                }
                self.source = Some(src);
                self.apply_result(res, old_files.as_deref());
                self.rules_for_open_logs();
                // A log of a merged view that could not be read (the others are shown).
                if !read_errors.is_empty() {
                    self.status_error = Some(t!("error.read", error = read_errors));
                }
                self.enforce_memory_limits();
                if let Some(state) = self.pending_restore.take() {
                    self.restore_view(state);
                }
                // The whole log is read now (a full read returns everything at once).
                if reset && let Some(sel) = self.cli_select.take() {
                    self.apply_cli_select(sel);
                }
                // The interval counts from the start of the read: an unchanged result is only picked
                // up by the next scheduled frame, which must already start the next read.
                self.last_refresh = Some(started);
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                // The thread crashed – start over with the next refresh.
                self.loading = None;
                self.status_error = Some(t!("error.read_internal"));
                self.recreate_source();
                self.last_refresh = Some(Instant::now());
            }
        }
    }

    /// Takes over a read result; `old_files` = the files of the view before a full read.
    pub(in crate::app) fn apply_result(
        &mut self,
        res: std::io::Result<ReadResult>,
        old_files: Option<&[SourceFile]>,
    ) {
        let before = self.filtered.len();
        if matches!(
            res,
            Ok(ReadResult::Reset { .. }) | Ok(ReadResult::Appended { .. })
        ) {
            self.data_gen += 1;
        }
        match res {
            Ok(ReadResult::Unchanged) => {
                self.status_error = None;
            }
            Ok(ReadResult::Reset {
                committed,
                provisional,
            }) => {
                self.status_error = None;
                let mut entries = committed;
                self.dropped = 0;
                self.committed_len = entries.len();
                entries.append(provisional);
                self.cancel_filter_job();
                self.entries = Arc::new(entries);
                self.select_only(None);
                self.follow.resume();
                self.code_cache = None;
                self.filtered.clear();
                self.is_match.clear();
                self.bookmarks_after_reset(old_files.unwrap_or_default());
                self.update_filled_columns(0);
                self.refilter_from(0);
                self.last_refresh_wall = Some(chrono::Local::now());
                if let Some(p) = self.pending_recent.take() {
                    self.cfg.push_recent(&p);
                    self.cfg_dirty = true;
                }
                if self.following() {
                    self.scroll_to_end_after_filter();
                }
            }
            Ok(ReadResult::Appended {
                committed,
                provisional,
                from_key,
            }) => {
                self.status_error = None;
                let start = self.committed_len;
                let file_sources = std::mem::take(&mut self.file_sources);
                // The selected entry by file and line: in a merged view older new entries can
                // be merged in before it.
                let sel_id = self
                    .selected
                    .filter(|&s| s < start)
                    .map(|s| (self.entries.file(s), self.entries.line_no(s)));
                let entries = self.entries_mut();
                let (committed_len, changed) = merge::apply_appended(
                    entries,
                    start,
                    committed,
                    provisional,
                    from_key,
                    &file_sources,
                );
                self.file_sources = file_sources;
                self.committed_len = committed_len;
                if self.selected.is_some_and(|s| s >= changed) {
                    self.code_cache = None;
                    let entries = &self.entries;
                    let sel = sel_id.and_then(|id| {
                        (changed..committed_len)
                            .find(|&i| (entries.file(i), entries.line_no(i)) == id)
                    });
                    // Rows merged in before the selection: only the cursor row is kept.
                    self.select_only(sel);
                    if sel.is_none() {
                        // The selected row is gone: nothing to stay at any more.
                        self.follow.resume();
                    }
                    if !self.following() {
                        self.scroll_to_selected_after_filter();
                    }
                }
                self.find_bookmarks_from(changed);
                self.update_filled_columns(changed);
                self.refilter_from(changed);
                self.last_refresh_wall = Some(chrono::Local::now());
                if self.following() && self.filtered.len() != before && !self.filtered.is_empty() {
                    self.scroll_to = Some(self.filtered.len() - 1);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => {
                self.status_error = Some(t!("error.read", error = e));
            }
        }
    }

    /// New source for the current logs (the next read starts from the beginning).
    pub(in crate::app) fn recreate_source(&mut self) {
        self.source =
            (!self.paths.is_empty()).then(|| LogSet::new(&self.paths, self.cfg.keyword_severity));
    }

    /// Cancels loading in progress (the thread stops at the next chunk).
    pub(in crate::app) fn cancel_loading(&mut self) {
        if let Some(l) = self.loading.take() {
            l.progress.cancel.store(true, Ordering::Relaxed);
            // The source stayed in the thread – create a new one, reading starts from the beginning.
            self.recreate_source();
        }
    }

    pub(in crate::app) fn refresh(&mut self) {
        self.start_poll();
    }

    pub(in crate::app) fn reload_full(&mut self) {
        self.cancel_loading();
        self.recreate_source();
        self.code_cache = None;
        self.start_poll();
    }

    pub(in crate::app) fn tick_auto_refresh(&mut self, ctx: &egui::Context) {
        if self.cur_path.is_none() {
            return;
        }
        if self.loading.is_some() {
            // Repaint while loading to show progress.
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }
        if !self.cfg.auto_refresh {
            return;
        }
        let interval = Duration::from_secs_f64(self.cfg.interval_ms() / 1000.0);
        let due = self.last_refresh.is_none_or(|t| t.elapsed() >= interval);
        if due {
            self.start_poll();
            ctx.request_repaint_after(interval);
            return;
        }
        let elapsed = self.last_refresh.map(|t| t.elapsed()).unwrap_or_default();
        ctx.request_repaint_after(
            interval
                .saturating_sub(elapsed)
                .max(Duration::from_millis(10)),
        );
    }

    /// Loading progress: big (middle of the window) or compact (status bar).
    pub(in crate::app) fn progress_ui(&mut self, ui: &mut egui::Ui, big: bool) {
        let Some(l) = &self.loading else { return };
        let total = l.progress.total.load(Ordering::Relaxed);
        let done = l.progress.done.load(Ordering::Relaxed).min(total);
        // Short refreshes (a few kB) are not shown, so the status bar does not flicker.
        if !big && (l.started.elapsed() < Duration::from_millis(300) || total < 4 * 1024 * 1024) {
            return;
        }
        let frac = if total > 0 {
            done as f32 / total as f32
        } else {
            0.0
        };
        let text = t!(
            "progress.text",
            percent = format!("{:.0}", frac * 100.0),
            done = format_size(done),
            total = format_size(total)
        );
        let cancel = if big {
            ui.heading(t!("progress.title"));
            ui.add_space(8.0);
            ui.add(egui::ProgressBar::new(frac).text(text).animate(true));
            ui.add_space(8.0);
            ui.button(t!("progress.cancel")).clicked()
        } else {
            // The separator only with the progress: a widget that appears for a moment on every
            // refresh would cost an extra frame each time.
            ui.separator();
            ui.spinner();
            ui.add(egui::ProgressBar::new(frac).text(text).desired_width(260.0));
            ui.small_button(t!("progress.cancel")).clicked()
        };
        if cancel {
            self.cancel_loading();
            self.cfg.auto_refresh = false;
            self.cfg_dirty = true;
            self.info(t!("progress.cancelled"));
        }
    }
}

/// `filled` plus the standard columns (Component, Date/time, Thread) that have a value in an
/// entry from `from` on; stops as soon as all of them have one (a CMTrace log: the first entry).
fn filled_columns(entries: &LogStore, from: usize, mut filled: [bool; 3]) -> [bool; 3] {
    for i in from..entries.len() {
        if filled == [true; 3] {
            break;
        }
        let e = entries.at(i);
        filled[0] |= !e.component.is_empty();
        filled[1] |= entries.has_datetime(i);
        filled[2] |= !e.thread.is_empty();
    }
    filled
}

/// `cols` without the standard columns that have no value in any entry (`filled` = Component,
/// Date/time, Thread), when `builtin` (every log read by the built-in parser, #49).
fn visible_columns(cols: Vec<LogColumn>, filled: [bool; 3], builtin: bool) -> Vec<LogColumn> {
    if !builtin {
        return cols;
    }
    cols.into_iter()
        .filter(|c| match c.kind {
            ColumnKind::Role(Role::Component) => filled[0],
            ColumnKind::Role(Role::DateTime) => filled[1],
            ColumnKind::Role(Role::Thread) => filled[2],
            _ => true,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(cols: &[LogColumn]) -> Vec<ColumnKind> {
        cols.iter().map(|c| c.kind).collect()
    }

    #[test]
    fn empty_standard_columns_are_hidden() {
        let cols = Schema::default().columns;
        let msg = ColumnKind::Role(Role::Message);
        // Plain text: only the message (the line number column is always there).
        assert_eq!(
            kinds(&visible_columns(cols.clone(), [false; 3], true)),
            [msg]
        );
        // CMTrace (or plain text merged with a CMTrace log): everything.
        assert_eq!(visible_columns(cols.clone(), [true; 3], true), cols);
        // A column appears as soon as one entry has a value.
        assert_eq!(
            kinds(&visible_columns(cols.clone(), [false, true, false], true)),
            [msg, ColumnKind::Role(Role::DateTime)]
        );
        // Log definitions keep their columns.
        assert_eq!(visible_columns(cols.clone(), [false; 3], false), cols);
    }

    #[test]
    fn filled_columns_of_plain_text_and_cmtrace() {
        let dir = std::env::temp_dir().join(format!("rustrace-filled-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let plain = dir.join("test.log");
        std::fs::write(&plain, "Setup started\nCopying files\nDone\n").unwrap();
        let cm = dir.join("cm.log");
        std::fs::write(
            &cm,
            "<![LOG[Hello]LOG]!><time=\"10:00:00.000+000\" date=\"10-27-2026\" \
             component=\"Comp\" context=\"\" type=\"1\" thread=\"42\" file=\"\">\n",
        )
        .unwrap();
        let read = |paths: &[PathBuf]| match LogSet::new(paths, false)
            .poll(&Progress::default())
            .unwrap()
        {
            ReadResult::Reset {
                mut committed,
                provisional,
            } => {
                committed.append(provisional);
                committed
            }
            _ => panic!("full read expected"),
        };
        let plain_only = read(std::slice::from_ref(&plain));
        assert_eq!(plain_only.len(), 3);
        assert_eq!(filled_columns(&plain_only, 0, [false; 3]), [false; 3]);
        // Merged with a CMTrace log: its values keep the columns.
        let merged = read(&[plain.clone(), cm.clone()]);
        assert_eq!(merged.len(), 4);
        assert_eq!(filled_columns(&merged, 0, [false; 3]), [true; 3]);
        // Appended rows: only the new ones are looked at, the known flags stay.
        assert_eq!(
            filled_columns(&plain_only, 3, [true, false, true]),
            [true, false, true]
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
