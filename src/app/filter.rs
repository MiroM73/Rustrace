//! Search, filter mode, severity toggles, time range and column filters.

use crate::app::*;

impl App {
    pub(in crate::app) fn recompile_rules(&mut self) {
        self.rules_gen += 1;
        self.rules.clear();
        self.rule_errors.clear();
        for set in &self.cfg.rule_sets {
            // Every pattern is checked (the rules window shows the errors of inactive sets
            // too), only those of the active sets are used.
            let active = set.is_active(&self.rule_def_ids);
            let mut errors = Vec::with_capacity(set.rules.len());
            for r in &set.rules {
                if r.pattern.is_empty() {
                    errors.push(None);
                    continue;
                }
                match compile_pattern(&r.pattern, r.is_regex, r.case_sensitive) {
                    Ok(re) => {
                        errors.push(None);
                        if active && r.enabled {
                            self.rules.push(CompiledRule {
                                regex: re,
                                rule: r.clone(),
                            });
                        }
                    }
                    Err(e) => errors.push(Some(e)),
                }
            }
            self.rule_errors.push(errors);
        }
        self.update_severity_rules();
        if self.rules_only {
            self.refilter_from(0);
        }
    }

    /// After a log was read: the rule sets bound to log definitions follow the open logs (#70).
    pub(in crate::app) fn rules_for_open_logs(&mut self) {
        let ids = crate::config::def_ids(&self.source_defs);
        if ids == self.rule_def_ids {
            return;
        }
        self.rule_def_ids = ids;
        if self.cfg.rule_sets.iter().any(|s| !s.logdefs.is_empty()) {
            self.recompile_rules();
        }
    }

    /// Rebuilds the rules that set a severity (#50); when they differ from the applied ones the
    /// severity of every entry is set again and the view is re-filtered.
    fn update_severity_rules(&mut self) {
        let active: Vec<HighlightRule> = self
            .cfg
            .active_rules(&self.rule_def_ids)
            .into_iter()
            .cloned()
            .collect();
        let new = SevRules::from_config(&active);
        if new == *self.sev_rules {
            return;
        }
        self.sev_rules = Arc::new(new);
        self.sev_reapply = !self.entries.is_empty();
        self.reapply_severity();
    }

    /// Sets the severity of every entry by the current rules (waits while a table export reads
    /// the entries). Rows that are not in the store yet (a read in progress) get the rules when
    /// they arrive.
    pub(in crate::app) fn reapply_severity(&mut self) {
        if !self.sev_reapply || self.table_export_running() {
            return;
        }
        self.sev_reapply = false;
        let rules = self.sev_rules.clone();
        rules.apply(self.entries_mut(), 0);
        self.data_gen += 1;
        self.code_cache = None;
        self.overview_changed_from(0);
        self.refilter_from(0);
    }

    pub(in crate::app) fn recompile_search(&mut self) {
        self.search_gen += 1;
        self.search_err = None;
        self.search_re = None;
        let prev = self.search_key.take();
        if self.search_active() {
            match compile_pattern(&self.search_text, self.search_regex, self.search_case) {
                Ok(re) => {
                    self.search_re = Some(re);
                    self.search_key = Some(SearchKey {
                        text: self.search_text.clone(),
                        regex: self.search_regex,
                        case: self.search_case,
                    });
                }
                Err(e) => self.search_err = Some(e),
            }
        }
        if !self.cached_search() && !self.narrow_search(prev.as_ref()) {
            self.refilter_from(0);
        }
    }

    /// The entry shown in table row `pos` (`filtered` holds `u32` indexes, #33).
    pub(in crate::app) fn row_entry(&self, pos: usize) -> usize {
        self.filtered[pos] as usize
    }

    /// The table row of entry `idx`: `Ok(row)` when it is shown, else `Err(where it would be)`.
    pub(in crate::app) fn row_of(&self, idx: usize) -> Result<usize, usize> {
        match u32::try_from(idx) {
            Ok(i) => self.filtered.binary_search(&i),
            Err(_) => Err(self.filtered.len()),
        }
    }

    /// Number of table rows showing entries before `idx`.
    pub(in crate::app) fn rows_before(&self, idx: usize) -> usize {
        self.filtered.partition_point(|&i| (i as usize) < idx)
    }

    /// Whether the full current result can be replaced by another search result right away:
    /// nothing is being re-filtered and the result covers all entries.
    fn result_complete(&self) -> bool {
        self.filter_job.is_none()
            && !self.filter_restart
            && self.is_match.len() == self.entries.len()
    }

    /// The new search was one of the last few on the same data (#33): its match bits come from
    /// the cache. Only without the filter mode, where the displayed rows do not depend on the
    /// search.
    fn cached_search(&mut self) -> bool {
        let Some(key) = &self.search_key else {
            return false;
        };
        if self.filter_mode || !self.result_complete() {
            return false;
        }
        let Some(bits) = self
            .search_cache
            .get(key, self.data_gen, self.entries.len())
            .cloned()
        else {
            return false;
        };
        let out = FilterOutput {
            filtered: std::mem::take(&mut self.filtered),
            is_match: bits,
        };
        self.overview_changed_from(0);
        self.filter_done(out);
        true
    }

    /// Keeps the match bits of the current search for `cached_search`.
    fn remember_search_result(&mut self) {
        if let Some(key) = &self.search_key {
            self.search_cache.put(key, self.data_gen, &self.is_match);
        }
    }

    /// The search text was extended (`acce` → `acces`, #33): only the rows that matched the
    /// previous text are searched again, right here. `false` when that is not possible (other
    /// search, a re-filter running or pending, too many previous matches) – then a full
    /// re-filter is needed.
    fn narrow_search(&mut self, prev: Option<&SearchKey>) -> bool {
        let (Some(prev), Some(new)) = (prev, &self.search_key) else {
            return false;
        };
        if !new.narrows(prev)
            || !self.result_complete()
            || self.is_match.count() > SYNC_FILTER_MAX_ENTRIES
        {
            return false;
        }
        let prev_out = FilterOutput {
            filtered: std::mem::take(&mut self.filtered),
            is_match: std::mem::take(&mut self.is_match),
        };
        let out = self.filter_spec().narrow(&self.entries, &prev_out);
        self.overview_changed_from(0);
        self.filter_done(out);
        if !self.following() && self.selected.is_some() {
            self.scroll_to_selected_after_filter();
        }
        true
    }

    /// The search text is searched: typed texts from `INSTANT_SEARCH_MIN_CHARS` characters on,
    /// shorter ones only after an explicit search (#4).
    pub(in crate::app) fn search_active(&self) -> bool {
        search_active(&self.search_text, self.search_confirmed)
    }

    /// Selects the first displayed row that matches the search (search as you type); while a
    /// background re-filter runs, once its result is there.
    pub(in crate::app) fn select_first_match(&mut self) {
        if self.filter_job.is_some() {
            self.after_filter.select_first = true;
            return;
        }
        let pos = self
            .filtered
            .iter()
            .position(|&i| self.is_match.get(i as usize));
        if let Some(pos) = pos {
            self.select_row(pos);
        }
        self.typed_search
            .first_selected(pos.map(|p| self.row_entry(p)));
    }

    /// Enter in the search field right after search as you type selected the first match, with
    /// that row still selected: the search is only confirmed, so the first match is not skipped
    /// (#47). Every further Enter / F3 moves on.
    pub(in crate::app) fn confirm_typed_search(&mut self) -> bool {
        if !self.typed_search.confirm(self.selected) {
            return false;
        }
        self.search_confirmed = true;
        self.remember_search();
        true
    }

    /// Follows the end of the log (now, or after the running background re-filter).
    pub(in crate::app) fn scroll_to_end_after_filter(&mut self) {
        if self.filter_job.is_some() {
            self.after_filter.scroll_end = true;
        } else if !self.filtered.is_empty() {
            self.scroll_to = Some(self.filtered.len() - 1);
        }
    }

    /// Scrolls to the selected row (now, or after the running background re-filter).
    pub(in crate::app) fn scroll_to_selected_after_filter(&mut self) {
        if self.filter_job.is_some() {
            self.after_filter.scroll_selected = true;
        } else if let Some(pos) = self.selected.and_then(|s| self.row_of(s).ok()) {
            self.scroll_to = Some(pos);
        }
    }

    /// Text of a column for an entry (date/time formatted for display).
    pub(in crate::app) fn cell_text(&self, e: &EntryRef, kind: ColumnKind) -> String {
        match kind {
            ColumnKind::Role(Role::Message) => e.message.to_owned(),
            ColumnKind::Role(Role::Component) => e.component.to_owned(),
            ColumnKind::Role(Role::DateTime) => self.display_dt(&e.datetime()),
            ColumnKind::Role(Role::Thread) => e.thread.to_owned(),
            ColumnKind::Extra(i) => e.extra(i).to_owned(),
            ColumnKind::File => self.file_label(e.file),
            // Needs the row position: `App::cell` / `App::delta_cell`.
            ColumnKind::Delta => String::new(),
        }
    }

    /// "Rule colors only" (#82) applies in this window.
    pub(in crate::app) fn rule_colors_only(&self) -> bool {
        self.cfg.rule_colors_only && !self.rule_colors_suspended
    }

    /// "Rule colors only" switched by the user (toolbar, View menu): saved.
    pub(in crate::app) fn set_rule_colors_only(&mut self, on: bool) {
        self.cfg.rule_colors_only = on;
        self.rule_colors_suspended = false;
        self.cfg_dirty = true;
        self.rule_colors_changed();
    }

    /// Updates what a change of "Rule colors only" affects besides the colors drawn every
    /// frame.
    pub(in crate::app) fn rule_colors_changed(&mut self) {
        self.overview_changed_from(0);
        // The rows change only when a severity is hidden and the toggles are in use. Otherwise
        // the table stays as it is (no jump back to the selected row).
        if self.show_sev != [true; 3] && !self.rules_only {
            self.refilter_from(0);
        }
    }

    /// Info, warning, error as the filter uses them: everything while "Rule colors only" is on
    /// (the toggles keep their state for later).
    pub(in crate::app) fn shown_severities(&self) -> [bool; 3] {
        if self.rule_colors_only() {
            [true; 3]
        } else {
            self.show_sev
        }
    }

    /// Everything the filter depends on, for the filter run.
    fn filter_spec(&self) -> FilterSpec {
        FilterSpec {
            search: self.search_re.clone(),
            filter_mode: self.filter_mode,
            show_sev: self.shown_severities(),
            time_range: self.time_range,
            columns: self.col_filters.clone(),
            file_labels: self.file_labels.clone(),
            bookmarks: self.bookmark_filter(),
            rules: self.rule_filter(),
        }
    }

    /// The enabled rules for the "only highlighted rows" filter (#71); `None` = filter off.
    fn rule_filter(&self) -> Option<Arc<RuleMatcher>> {
        self.rules_only.then(|| {
            Arc::new(RuleMatcher::new(
                self.rules
                    .iter()
                    .map(|r| {
                        let other = r.rule.scope == HighlightScope::Row && r.rule.match_component;
                        (r.regex.clone(), other)
                    })
                    .collect(),
            ))
        })
    }

    /// Recomputes the filter from entry `start` on (earlier entries stay). A full re-filter of a
    /// big log runs in a background thread (#16); until its result is there the previous one
    /// stays displayed. Appended rows and small logs are filtered right away.
    pub(in crate::app) fn refilter_from(&mut self, start: usize) {
        // A running full re-filter is outdated now – start over from the beginning.
        let restart = self.cancel_filter_job() | std::mem::take(&mut self.filter_restart);
        let start = if restart { 0 } else { start };
        let spec = self.filter_spec();
        if start == 0 && self.entries.len() > SYNC_FILTER_MAX_ENTRIES {
            self.start_filter_job(spec);
        } else {
            self.refilter_here(start, &spec);
        }
        // Changed filters (severity toggles, search, column filters, time range) keep the
        // selected row in view while not following the end (#37).
        if start == 0 && !self.following() && self.selected.is_some() {
            self.scroll_to_selected_after_filter();
        }
    }

    /// Filters the entries from `start` on this thread.
    fn refilter_here(&mut self, start: usize, spec: &FilterSpec) {
        let pos = self.rows_before(start);
        self.overview_changed_from(pos);
        while self.filtered.last().is_some_and(|&i| i as usize >= start) {
            self.filtered.pop();
        }
        self.is_match.truncate(start);
        let mut out = FilterOutput {
            filtered: std::mem::take(&mut self.filtered),
            is_match: std::mem::take(&mut self.is_match),
        };
        spec.run(&self.entries, start..self.entries.len(), &mut out);
        self.filter_done(out);
    }

    /// Starts the full re-filter in a background thread.
    fn start_filter_job(&mut self, spec: FilterSpec) {
        let entries = self.entries.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let ctx = self.ctx.clone();
        let flag = cancel.clone();
        let spawned = std::thread::Builder::new()
            .name("rustrace-filter".into())
            .spawn(move || {
                let out = spec.run_parallel(&entries, &flag);
                // Released before the UI hears about it: it may need the store to itself.
                drop(entries);
                if out.is_some() {
                    let _ = tx.send(out);
                    ctx.request_repaint();
                }
            });
        match spawned {
            Ok(handle) => {
                self.filter_job = Some(FilterJob {
                    rx,
                    cancel,
                    handle,
                    started: Instant::now(),
                });
            }
            Err(_) => self.refilter_here(0, &self.filter_spec()),
        }
    }

    /// Takes over the result of the background re-filter when it is ready.
    pub(in crate::app) fn check_filter_job(&mut self) {
        self.stale_filter_jobs.retain(|h| !h.is_finished());
        let Some(job) = &self.filter_job else { return };
        match job.rx.try_recv() {
            Ok(Some(out)) => {
                self.filter_job = None;
                self.overview_changed_from(0);
                self.filter_done(out);
            }
            Ok(None) | Err(mpsc::TryRecvError::Disconnected) => {
                // The thread crashed – filter here instead.
                self.filter_job = None;
                self.refilter_here(0, &self.filter_spec());
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }

    /// Stops the running background re-filter; `true` when there was one.
    pub(in crate::app) fn cancel_filter_job(&mut self) -> bool {
        let Some(job) = self.filter_job.take() else {
            return false;
        };
        job.cancel.store(true, Ordering::Relaxed);
        // It stops at the next chunk; the store may be changed only after it let go of it.
        self.stale_filter_jobs.push(job.handle);
        true
    }

    /// The entries for changing them in place. A running background re-filter is stopped first
    /// (the next `refilter_from` starts it again from the beginning).
    pub(in crate::app) fn entries_mut(&mut self) -> &mut LogStore {
        if self.cancel_filter_job() {
            self.filter_restart = true;
        }
        for h in self.stale_filter_jobs.drain(..) {
            let _ = h.join();
        }
        Arc::get_mut(&mut self.entries).expect("no filter thread holds the entries")
    }

    /// How long the background re-filter has been running (`None` = none runs).
    pub(in crate::app) fn filter_running_for(&self) -> Option<Duration> {
        self.filter_job.as_ref().map(|j| j.started.elapsed())
    }

    /// Displays a filter result and does what waited for it.
    fn filter_done(&mut self, out: FilterOutput) {
        self.filtered = out.filtered;
        self.is_match = out.is_match;
        debug_assert_eq!(self.is_match.count(), self.is_match.recount());
        debug_assert_eq!(self.is_match.len(), self.entries.len());
        self.remember_search_result();
        if let Some(s) = self.selected
            && s >= self.entries.len()
        {
            self.selected = None;
        }
        self.sel.truncate(self.entries.len());
        let after = std::mem::take(&mut self.after_filter);
        // Following the end first: selecting the first match (which stops following) wins.
        if after.scroll_end {
            self.scroll_to_end_after_filter();
        }
        if after.select_first {
            self.select_first_match();
        }
        if after.scroll_selected && !self.following() {
            self.scroll_to_selected_after_filter();
        }
    }

    pub(in crate::app) fn time_range_active(&self) -> bool {
        self.time_range != (None, None)
    }

    /// Parses the from / to texts and filters the table again.
    pub(in crate::app) fn apply_time_range(&mut self) {
        let parse = |text: &str, end: bool| {
            if text.trim().is_empty() {
                (None, false)
            } else {
                let b = export::parse_range_bound(text, &self.date_format, end);
                (b, b.is_none())
            }
        };
        let (from, from_bad) = parse(&self.time_from, false);
        let (to, to_bad) = parse(&self.time_to, true);
        self.time_invalid = (from_bad, to_bad);
        if (from, to) != self.time_range {
            self.time_range = (from, to);
            self.refilter_from(0);
        }
    }

    /// Compiles the column filter texts and filters the table again. The date/time column is
    /// compared with the timestamps where possible (#17).
    pub(in crate::app) fn apply_column_filters(&mut self) {
        self.col_filters = self
            .columns()
            .iter()
            .filter_map(|c| {
                let text = self.col_filter_text.get(&c.kind)?;
                let f = match c.kind {
                    ColumnKind::Role(Role::DateTime) => {
                        CellFilter::Date(DateFilter::parse(text, &self.date_format)?)
                    }
                    _ => CellFilter::Text(ColumnFilter::parse(text)?),
                };
                Some((c.kind, f))
            })
            .collect();
        self.refilter_from(0);
    }

    /// Formats an ISO date-time ("2026-10-23 13:22:01.123") using the language pattern.
    pub(in crate::app) fn display_dt(&self, iso: &str) -> String {
        self.date_layout.format_iso(iso)
    }

    /// Adds the current search text to the search history.
    pub(in crate::app) fn remember_search(&mut self) {
        let text = self.search_text.clone();
        if self.cfg.push_search(&text) {
            self.cfg_dirty = true;
        }
    }

    pub(in crate::app) fn find(&mut self, forward: bool) {
        self.typed_search.navigated();
        self.remember_search();
        // A short text typed without searching yet is searched now.
        if self.search_re.is_none() && self.search_err.is_none() && !self.search_text.is_empty() {
            self.search_confirmed = true;
            self.recompile_search();
        }
        let Some(re) = self.search_re.clone() else {
            self.focus_search = true;
            return;
        };
        let n = self.filtered.len();
        if n == 0 {
            return;
        }
        let cur = self.selected.and_then(|s| self.row_of(s).ok());
        for k in 1..=n {
            let pos = match cur {
                Some(p) if forward => (p + k) % n,
                Some(p) => (p + n - (k % n)) % n,
                None if forward => k - 1,
                None => n - k,
            };
            let idx = self.row_entry(pos);
            if entry_matches(&re, &self.entries.at(idx)) {
                self.select_row(pos);
                return;
            }
        }
        self.info(t!("search.not_found"));
    }

    /// Selects a row by its position in the displayed (filtered) list.
    pub(in crate::app) fn select_row(&mut self, pos: usize) {
        if let Some(idx) = self.filtered.get(pos).map(|&i| i as usize) {
            self.select_only(Some(idx));
            self.scroll_to = Some(pos);
            // Manual navigation pauses following the end (the last row resumes it, #37).
            self.follow_row_selected(pos);
        }
    }
}

/// Search as you type selects the first match (#4); Enter pressed right after it (out of habit)
/// must not skip that match (#47). Remembers the entry selected automatically until the user
/// navigates, so the first Enter on it only confirms the search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::app) struct TypedSearch {
    /// The typed text is searched; the next selection of the first match is automatic.
    expecting: bool,
    /// The entry selected as the first match of the typed text.
    first: Option<usize>,
}

impl TypedSearch {
    /// The typed search text is searched; its first match is about to be selected (maybe once a
    /// background filter has finished).
    pub(in crate::app) fn expect_first(&mut self) {
        *self = TypedSearch {
            expecting: true,
            first: None,
        };
    }

    /// The first match (entry index) was selected – automatically only when it was expected.
    pub(in crate::app) fn first_selected(&mut self, entry: Option<usize>) {
        self.first = entry.filter(|_| self.expecting);
        self.expecting = false;
    }

    /// The text changed again or the user moved to another match: Enter works as usual.
    pub(in crate::app) fn navigated(&mut self) {
        *self = TypedSearch::default();
    }

    /// Enter in the search field with `selected` selected: `true` = only confirm the search
    /// (the automatically selected first match is still selected). Works once.
    pub(in crate::app) fn confirm(&mut self, selected: Option<usize>) -> bool {
        let first = std::mem::take(self).first;
        first.is_some() && first == selected
    }
}

/// A search text is searched: non-empty and either long enough to search as you type or
/// searched explicitly.
fn search_active(text: &str, confirmed: bool) -> bool {
    !text.is_empty() && (confirmed || text.chars().count() >= INSTANT_SEARCH_MIN_CHARS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_after_typing_keeps_the_first_match() {
        // Type → the first match (entry 91) is selected → Enter only confirms; the next Enter
        // moves on.
        let mut t = TypedSearch::default();
        t.expect_first();
        t.first_selected(Some(91));
        assert!(t.confirm(Some(91)));
        assert!(!t.confirm(Some(91)));
        // Another row selected meanwhile (click, arrows): Enter moves on from there.
        t.expect_first();
        t.first_selected(Some(91));
        assert!(!t.confirm(Some(120)));
        // F3 / the arrows / a history entry / typing again: as before.
        t.expect_first();
        t.first_selected(Some(91));
        t.navigated();
        assert!(!t.confirm(Some(91)));
        // A first match selected without typing (a `--search` on the command line).
        t.first_selected(Some(91));
        assert!(!t.confirm(Some(91)));
        // No match.
        t.expect_first();
        t.first_selected(None);
        assert!(!t.confirm(None));
    }

    #[test]
    fn search_starts_from_three_characters() {
        assert!(!search_active("", false));
        assert!(!search_active("", true));
        assert!(!search_active("ab", false));
        assert!(search_active("ab", true));
        assert!(search_active("abc", false));
        // Characters, not bytes.
        assert!(!search_active("čš", false));
        assert!(search_active("čšž", false));
    }
}
