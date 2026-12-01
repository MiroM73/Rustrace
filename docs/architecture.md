# RusTrace – internals of the features

Notes for Claude: how every feature works inside (names of types, functions, settings,
measurements). Linked from `CLAUDE.md`; read the section of a feature before changing it.
User-facing descriptions are in `README.md` (overview, download, building) and the documents it
links in `docs/` (`features.md`, `export.md`, `log-definitions.md`, `log-sets.md`, `languages.md`,
`command-line.md`, `keyboard-shortcuts.md`, `source-layout.md`, `development.md`, `releasing.md`).

## Formats
- Formats: CMTrace `<![LOG[..]LOG]!><time="" date="" component="" type="" thread="">` incl. multi-line,
  old SMS format `msg $$<comp><date time><thread=..>`, plain text. Severity from `type` (1/2/3) or
  optional keywords error/fail/warn.

## Log definitions
- **Log definitions** (`logdef\*.def`, `src/logdef.rs`): regex with named groups or W3C (`#Fields:`)
  describe other layouts (w3c `separator`: space = IIS with `-` = empty, other = CSV-style values
  with quotes, `-` kept – Exchange); built-in `iisweb.log.def`, `exchconnect.log.def`,
  `dism.log.def`, `cbs.log.def`, `msi.log.def`, `reportingevents.log.def` (#63), `wu.log.def`
  (#81), `zsatunnel.log.def` (#72), external files
  from `logdef\` next to the exe or `%APPDATA%\RusTrace\logdef` (same name overrides built-in).
  Roles fill the standard columns (message/component/datetime/thread), `role.severity` + regexes give
  the severity, other groups are extra columns (`LogEntry::extra`, `Schema::extra_names`). The table
  columns come from `Schema` (`LogSource::schema()`); CMTrace = `Schema::default()`. Format choice:
  Groups: predefined = built-in, replaced by a same-named file in `logdef\` next to the exe
  (`PRIO_BUILTIN` 0 / `PRIO_PROGRAM` 1); own = user folder (`PRIO_USER` 2) – own files never
  replace predefined ones, both are offered (`LogDef::same_as` = id + priority identifies a
  definition, e.g. for the manual choice after reloading). `cfg.logdef_sources` = all /
  predefined / own (`SourceFilter`). `DefSet::defs` sorted by priority desc, then id;
  `logdef::matching_by_name`; the UI shows the active definition (`LogSource::active_def`, name –
  file in the status bar, ⚠ + list in the menu when several match).
  Update notice: `cfg.known_logdefs` (file → text of the predefined definitions seen; filled
  silently on the first start) vs `DefSet::predefined` → `logdef::definition_updates` (new /
  changed key by key with the own copy's value / removed) → window at start-up; "Got it" stores
  the current texts. `width.` keys are left out of the comparison (`compared_keys`, #75). The
  window's grid cells are `ui.vertical` with a maximum width, so they start at the top of the row
  (an `allocate_ui` of height 0 was centered in the row and sat lower than the key).
  View → Log format (Auto = file name → content `detect` → built-in; CMTrace content never uses
  `detect`), reset to Auto for every newly opened file. `unmatched = append` keeps the last entry
  provisional until the next one starts (`ParserState::pending_entry`).
- MSI verbose logs (#40, `msi.log.def`): `header.date` (regex, group `date` / first group) +
  `header.date.format` (default `DEFAULT_DATE_FORMATS`, first fitting wins) → `DefState::date`,
  set in `DefState::parse` before the line is parsed (resets `last_dt` = new session, no
  roll-over across it). `DefState::header_datetime`: the datetime role text = time only, parsed
  as `YYYY-MM-DD <time>` with `datetime.format`; empty → `last_dt`; earlier than `last_dt` by
  more than 12 h → + days, `date` moves on. Without a header line yet the time text stays as it
  is. `role.severity` is a list (`LogDef::severity_fields`, `Mapping::severity: Vec`): the values
  of the fields present in the line are joined; none present → keywords. The MSI pattern has one
  alternative per line kind (`MSI (s|c) (pid:tid) [time]:`, `Action start/ended H:MM:SS:`, the
  header, any other text) with own message / time groups joined by the roles; every line is an
  entry, so continuation lines (*Error 25150.*) get their own severity. `errcodes::find_codes`
  also reads `error status: N`. MSI message numbers in `Error NNNN.` are **not** looked up: they
  are Windows Installer message ids (1722 = custom action failed), not Win32 codes (1722 = RPC
  server unavailable) – the existing lookup would explain them wrongly.
- `columns` order (#41): role / field names; `*` = every column not named in the list, in the
  field order (`LogDef::mapping`; kinds of the named columns collected first so `*` skips them).
  Without `*` unlisted fields are hidden (still extra columns, searchable). The built-in IIS
  definition uses `… message *` (status columns first, no `#Fields:` field lost); a later
  `#Fields:` header (merge) appends its new columns at the end.
- Default column widths (#75): `width.<column>` (40–4000, other values are an error) →
  `LogDef::widths` → `Column::width`, looked up in `mapping` by the same names as `title.`
  (role key or field name). `LogSet::sync` takes the first width set for a column. A reload that
  changes only widths keeps the column filters (`loading.rs`). The test
  `builtin_column_widths_have_columns` catches misspelled names in the built-in definitions.
- Status columns (#28): optional keys `http_status` / `http_substatus` / `win32_status` →
  `LogDef::status` → `Schema::status` (`StatusFields`, column **names**); the UI resolves them to
  extra column indexes by name (`StatusFields::resolve` → `StatusColumns`, `App::status_columns`), so a
  later `#Fields:` header or a merged view (`LogSet::sync` takes the status fields of the first log
  that has them; extra columns are united by name) needs no remapping. A missing column = `None`.
- HRESULT column (#63): key `hresult` → `StatusFields::hresult` / `StatusColumns::hresult`;
  `httpstatus::hresult_from_cell` (hex with / without `0x`, at most 8 digits, or negative decimal);
  `App::selected_codes` puts a non-zero value first in `RowCodes::codes` (codes from the message
  after it, without duplicates), `status_tip` shows `0x… : description` or success for 0. Used by
  `reportingevents.log.def` (Windows Update, UTF-16, tab-separated, event names such as
  `(null)`, the `+0200` offset matched outside the `datetime` group, so the time stays as written).
- `wu.log.def` (#81, Get-WindowsUpdateLog): `role.severity = message`; the severity regexes are
  anchored on `*FAILED*` and on failure HRESULTs, because a bare `error` / `failed` hits hundreds
  of normal lines (`… and error 0`, `failed = 0`). The nested group `hresult` inside `message` takes
  the bare code of `*FAILED* [8xxxxxxx]` (`errcodes::find_codes` needs `0x`); it is an extra column
  that is not in `columns`, so only the details pane explains it. The date separator follows the
  regional settings. `files` must not be `wu*.log`: that would take `WUAHandler.log` of ConfigMgr.
- Unknown structured logs (#79): `LogSource::decide_format` (Auto) sets `unknown_format`
  when no definition matches by name or content, the lines are not CMTrace / SMS and
  `unknown::looks_structured` (first ≤ 30 non-empty lines: ≥ 70 % start with a date / time, or
  ≥ 70 % share a separator count ≥ 3 fields, or `#Fields:`) says yes. `LogSet::unknown_format` is
  true only for a single log. The UI (`app/unknowndef.rs`, `App::unknown_format` /
  `unknown_dismissed`, reset when a log is opened) shows a non-modal `Panel::top` above the table;
  *Create definition…* (and View → Log format → *Create log definition from this file…*) opens the
  generator window (`dialogs/defgen.rs`, `ToolWindow` `defgen_window`). *Don't ask* adds the lower-case
  path or `defgen::files_mask` to `Config::unknown_ignore`; `unknown::ignored` (full path if the entry
  has a separator, else `logdef::wildcard` on the file name) hides the bar.
- Generator (#79, `src/defgen.rs`, pure + tests): `generate(file_name, lines)` →
  definition text: `w3c` (`#Fields:`) → delimited (`unknown::field_count`, header row, roles from
  header names or values) → regex pattern from the leading timestamp. The timestamp is the
  candidate (`stamps()`: regex + chrono format, in `[]` / `()` or bare) that parses most lines
  (tie: the longer match, so `,123` beats a plain second); ≥ 40 % of the lines are enough
  (stack traces). After it an optional UTC offset group, then up to four fields per line
  (`token()`: gap = blanks + one `, ; |` or ` - `, then `[inner]` or a word): a bracket is severity /
  `process:thread` / `thread` / component / `fieldN`, a word only when it is a severity word of a
  small set (`ERRORS`, `WARNINGS`, `OTHERS`); the gap between fields is a regex made from the gaps
  of all lines (`gap_pattern`). The rest is `message`. A comma-separated split is not used when the
  timestamp itself has `,123`. `preview(text, lines)` parses the sample with `DefState` and
  returns the table cells / severity / unmatched lines for the window; the window re-parses when
  the text changes. Saving writes `user_def_dir()/<stem>.log.def`, `load_defs()` and
  `set_format(FormatChoice::Def(new))` (the own definition with the same file name). Test
  `proposal_agrees_with_builtin_definitions` generates a definition from the `# Example lines:` of
  every built-in definition and compares date / time and severity with the hand-written one
  (compared: cbs, dism, zsatunnel – only date / time and severity, not the column sets; skipped: `msi` – `header.date`, `wu` – regional date separator, and the ones whose example lines are not all entries – reportingevents, iisweb, exchconnect; W3C is covered by an own test only). The proposal's `detect` is a comment for regex logs (a date plus generic tokens would take other logs over – test `proposal_does_not_claim_other_logs`); W3C: the whole header line. Open: *Don't ask* in the
  config.
- `zsatunnel.log.def` (#72): `process` is an extra column and `thread` the thread role – two groups
  in one role would be one table column.

## Reading
- Encodings: UTF-8 (BOM or not), UTF-16 LE/BE (BOM), ANSI Windows-1250 fallback.
- Incremental reading in a **background thread** in 8 MB chunks with progress + cancel; truncation /
  rotation detection; provisional last line. 400 MB / 1.9 M entries ≈ 1.8 s in release (#33;
  4.4 s before).
- Load profile (#33, `bench_load_phases`): of the 4.3 s for the 400 MB CMTrace test log, parsing
  took ~3.4 s – mostly the five `attr` lookups (a `format!` pattern and a search from the start
  for each), `format_datetime` (a `Vec` and two `format!`) and `format_thread` (`format!`). Now
  `cm_attrs` reads the five attributes in one pass (`memmem` for `="`, the same first-match /
  boundary / closing-quote rules as `attr`, which stays as the test reference), the date and the
  thread are built into one `String` by hand, and a UTF-8 chunk is validated once and becomes the
  text without a copy (`String::from_utf8` of the drained bytes; `split_off` instead of
  `drain(..).collect()`). `faster_cmtrace_helpers_are_equivalent` compares them with the old code.
  Parsing directly into the store without `LogEntry` was not needed after that (push ≈ 0.3 s).

## Merged logs
- **Different logs merged by time** (#21, `src/merge.rs`): `LogSet` = one or more `LogSource`s
  (App holds `source: Option<LogSet>`, `paths`, `cur_path` = first path). One log: results of
  `LogSource` passed through unchanged (no reordering). Several: every source polled, new final
  entries merged with `interleave` (k-way heap on (merge key, log index), order inside a log
  kept); merge key = timestamp, undated = key of the previous entry of the same log
  (`last_key` per log, `KEY_MIN` at the start). Results are `ReadResult` (provisional entries
  as a `LogStore` with file ids); `Appended.from_key` = batch has a key older than `newest` →
  `merge::apply_appended` / `merge_tail` (split_off after the last entry dated ≤ key, re-interleave
  per log, `file_sources`). Files of the view: `map[log][local id]` → global id, `file_sources`;
  columns: `sync` unites the schemas (extra columns by name, `extra_map`); `LogStore::copy_entry`
  re-interns + maps extra columns. A source that was loaded and returns `Reset` (truncated /
  replaced) → the whole set is read again; a source that could not be read → `errors()` (status
  bar), others shown. Provisional entries cached per log (`provisional`), merged at the end.
  UI: Open with several files / drop several / command line `a.log b.log`, File → Add log to
  view…, File → Merged logs (✖ = `remove_log`, reopens the rest), File column color mark per log
  (`cfg.color_files`, `App::log_color`), status bar "📚 N logs merged" with a tooltip per log,
  `format.mixed` when the formats differ, `SessionState::extra_paths` for the update restart.
  Selection kept by (file, line) when older rows are merged in before it. Progress counters
  accumulate over the logs (`LogSource::progress_base`). Measured: 400 MB CMTrace + 100 MB CBS +
  100 MB IIS (3.7 M rows): separately ~9.2 s, merged ~9.3 s (`bench_merge`). First merge keeps
  the per-log stores and the merged store at once (temporary peak).

## Log sets
- **Log sets** (#27, `src/logset.rs` pure + tested, window `app/dialogs/logsets.rs`): `.set` files
  (`name` / `name.<lang>`, `description` / `description.<lang>`, repeated `file`; unknown keys and
  lines without `=` ignored, no `file` = error). Translations live **in the set file** (not in
  `.lang` keys) so own sets carry their own; `LogSetDef::name(code)` tries the code, its base
  language, then the default. Loading like the log definitions (`logset::load_from`, same
  `PRIO_*`): built-in (`BUILTIN`, `include_str!` of `logsets/*.set`) replaced by a same-named file in
  `logsets\` next to the exe; own = `%APPDATA%\RusTrace\logsets` (`user_set_dir`), both offered; no
  update notice. Loaded every time the window opens (`App::open_log_sets`), so edits need no reload.
  `LogSetDef::key` = `predefined/<id>` | `own/<id>` → `cfg.last_log_set`.
- Variables: `Vars` (windir, programdata, ccmlogs, systemdrive, `env` = other `%NAME%` from the
  environment); `local_vars(ccm)` – `%CCMLOGS%` from `HKLM\SOFTWARE\Microsoft\CCM\Logging\@Global`
  `LogDirectory` (`fileassoc::hklm_string`, Windows) else `%WINDIR%\CCM\Logs`; `resolve` →
  `Err("%NAME%")` for an unknown variable, a lone `%` stays.
- Window: `App::log_sets: Option<LogSetDialog>` (taken out and put back each frame). Choosing a set
  → `start_set_check`: rows resolved on the UI thread, `logset::check_file` (metadata → `FileState`
  Found { size, modified ISO, rotated = `parser::rotated_parts` count when `cfg.merge_rotated` } /
  NotFound / AccessDenied / NotAFile / Error) for all rows in one `rustrace-logset` thread, result
  over a channel + repaint; a newer check replaces the receiver (the old result is dropped). Found
  rows are ticked; Open → `App::open_files(ticked found paths)` = the merged view of #21 (one path =
  a normal single log).
- Saving (#76, pure + tested `src/logsetsave.rs`, window `app/dialogs/savelogset.rs`): File →
  Save as log set (enabled when `is_merged()`) takes `App::paths` (what was opened, not the
  rotated parts of `files`), made absolute. `set_lines` is the reverse of `resolve`: local paths →
  the longest of `%CCMLOGS%` / `%WINDIR%` / `%PROGRAMDATA%` (whole folder names only, no
  `%SYSTEMDRIVE%` – `resolve` already sends drive letters to the admin share); paths on the admin
  shares of **one** computer, with no local path among them → variables (also via
  `\\pc\c$\Windows`) or `D:\…`; mixed computers keep the remote paths; duplicate lines dropped.
  `same_name` = an own set with that name in any language (`LogSetDef::has_name` → its file is
  updated, `keep`); predefined sets never collide. Otherwise `new_path` takes the slug file name
  `file_name(name)`, numbered when taken, so a new set never replaces a file.
  The window shows *Overwrite*; Enter
  never overwrites, and a folder that changed since the window showed it is shown first.
  `update_text` edits a set file line by line: comments, `guide`, unknown keys, order and line
  endings stay; a name / description goes into the key the UI language **shows** (`name.sk` when
  that is shown, else plain), an empty description removes all `description*`. `save` writes a
  temporary file and renames it. Afterwards `set_name`, `cfg.last_log_set` and an open Open log
  set window (`reload_log_sets`) follow.
- Search and editing (#77): the window is `no_scroll` with a bottom panel (messages, buttons),
  a left panel (search field, `set_list`) and the chosen set in the centre. `chosen` indexes the
  whole list; the search (`LogSetDef::found_by`: every word in a name / description of any
  language or a `file` line) only hides entries – selection changes on a click only, so typing
  never starts file checks. The search field has a fixed `id_salt` (the ✖ button appearing
  before it would otherwise take its focus) and `desired_width(INFINITY)` after the button (a
  fixed rest width made the panel grow every frame). ✏ Edit (own sets) → `SetEdit`; ✔ writes
  only the changed name / description with `logsetsave::save(.., keep = true)`, the file name
  (and so `key()` and `--set <file>`) stays, `set_name` follows a rename.
- Remote computer (#27 part 2): `logset::computer_name` (trim, leading `\\` dropped; whitespace,
  `\ / $ % * ? " < > |` rejected) → `remote_vars(pc)`: `%WINDIR%` = `\\pc\admin$` (follows the
  real Windows folder), `%CCMLOGS%` = `\\pc\admin$\CCM\Logs` (default only – no remote registry),
  `%PROGRAMDATA%` = `\\pc\c$\ProgramData`, `%SYSTEMDRIVE%` = `\\pc\c$`, no environment;
  `resolve` maps a drive path `D:\x` to `\\pc\d$\x`. Check thread: distinct `share_root`s of the
  paths → `check_share` (`read_dir` of `\\pc\share\`) → `CheckMsg::Shares`, then
  `CheckMsg::Files` (rows of a failed share get its state without touching the files).
  `LogSetDialog::poll_check`: while `shares_pending`, `REMOTE_TIMEOUT` (10 s) from `started`
  (`request_repaint_after` the rest) → rows `TimedOut`, receiver dropped (the thread may hang in
  the SMB call and ends later; its sends fail). `io_state` maps Windows codes first (only
  `cfg!(windows)`): 2/3 not found, 5/86/1219/1326/1385/1272 access denied, 67 `NoShare`,
  51/53/59/64/121/1203/1222/1231/1232/1234 `Unreachable`; banner text per state
  (`share_problem_text`). `cfg.log_set_remote`, `cfg.remote_computers` (newest first, max
  `REMOTE_COMPUTERS_MAX` 15, `Config::push_computer` on Open). Measured: unknown name ≈ 2.5 s →
  *cannot be reached*; `10.255.255.1` → timeout after 10 s; `\\localhost\c$` / `admin$` work.
- UNC paths and the reader: `LogSource::poll` opens the file again for every read
  (`File::open` + `metadata()` on the handle – the size comes from the server, not from the SMB
  client's metadata cache of `std::fs::metadata(path)`), reads from the stored offset; rotation
  detection compares the first 4 KB and the size; `rotated_parts` lists the folder over SMB. Std's
  default share mode (read | write | delete) does not block the ConfigMgr client from appending /
  renaming. Tested over `\\localhost\c$`: appends every 250 ms and a rename to `.lo_` while
  watching – every entry once, the File column shows both parts. Known limit: the raw line of the
  details pane (`parser::read_raw`) is read on the UI thread – on a remote log that went offline
  it can wait for the SMB timeout.

## Rotated logs
- **Rotated logs merged** (`cfg.merge_rotated`, default on; `parser::rotated_parts`): opening
  `service.log` also reads `service.lo_` and `service-YYYYMMDD-HHMMSS.log` first (sorted by mtime,
  then name; only for the active file name, not when a part itself is opened). `LogSource::files`
  (`SourceFile { name, path: Option }`) = file id of every entry (`Rec::file: u16`, fits the
  32-byte record); line numbers are per file. Rotation/replacement detection: the first 4 KB of the
  active file (`head`) must still match and the file must not shrink; on a mismatch with merging the
  older part starting with `head` (and ≥ offset) is the renamed active file → its unread rest is
  read, the file id is retagged to the new name, files with that path before are marked overwritten
  (`path = None`), the new active file is read from 0 – an `Appended` result, nothing is lost.
  Otherwise (or without merging) a full reset. UI: `App::columns()` adds `ColumnKind::File` first
  when `files.len() > 1`; status bar 📚 with the list. Export: `export::segments` splits blocks by
  file; original lines are read per file, overwritten parts fall back to the message texts.

## Memory limits
- **Memory limits for long-watched logs** (`App::enforce_memory_limits`, after every poll):
  text in memory ≥ temp file threshold → `LogStore::move_text_to_temp_file`; text >
  `cfg.max_log_mb` (default 1000, `cfg.max_log_enabled`) → `LogStore::drop_front(k)` down to ¾ of
  the limit (never provisional rows), interner rebuilt; App shifts `filtered`, `is_match`,
  `selected`, `committed_len` by k, bumps `data_gen`, counts `dropped` (✂ in the status bar, reset
  by a full read). Known limit: the first read of a huge file still loads it whole before trimming.

## Raw line
- **Raw line in the details pane** (#29): `cfg.details_view` (`DetailsView::Message | Raw`),
  toggle in the details header + View menu. `LogEntry::raw` = byte range of the entry in its file
  (start of the first line .. after the line break of the last; set by `parse_line` /
  `parse_def_line`, extended for multi-line CMTrace and `unmatched = append`, line positions from
  the raw bytes by `line_ends` – memchr for UTF-8/ANSI, 2-byte units for UTF-16), packed into
  `Rec::raw` (40-bit offset, 24-bit length, 0 = unknown). `SourceFile::encoding` per file;
  `parser::read_raw` reads + decodes the range; `App::raw_cache` (entry, `data_gen`). Measured
  400 MB: load 3.98 → 4.07 s, 223 → 237 MB.

## Compact storage
- **Compact storage** (`src/store.rs`, `LogStore`): the parser still produces `LogEntry` (Strings)
  per line, but they go straight into a `LogStore` – 40-byte `Rec` (message start in the text arena,
  `i64` ms timestamp or tagged interned raw text, raw byte range, line, interned component/thread, severity), one
  text arena in entry order (message `i` ends where `i + 1` starts), interner (id 0 = ""), extra
  columns column-major as interned ids. `PollResult` carries a `LogStore`; appends are merged with
  `LogStore::append` (re-interning). The parser reserves capacity after the first chunk (estimate).
  Text arena = `String` or a **memory-mapped temp file** (`memmap2`, `FILE_ATTRIBUTE_TEMPORARY` +
  `FILE_FLAG_DELETE_ON_CLOSE`, share mode 0, grows by doubling from 64 MB, falls back to memory on
  error) for reads ≥ `cfg.temp_file_threshold_mb` (default 100, `cfg.temp_file_enabled`). Never map
  the original log (blocks the writer from truncating / rotating it on Windows).

## Renderer and refresh frames
- **Renderer** (`main.rs`, issue #6): **OpenGL (glow) by default** – with wgpu (DX12 and Vulkan
  alike) a thread of the AMD driver (`amdxc64.dll` / `amdvlk64.dll`) spun at 100 % of a core while
  the window was idle (it only stopped after ~2.5 s of continuous rendering; present mode / frame
  latency did not help). Glow: idle ~0 %, empty window 284 MB private vs 323 MB DX12. If glow fails
  before the app is created (error **or panic**, caught with `catch_unwind`; e.g. RDP / VM with GL
  1.1) → wgpu on the reused event loop. `RUSTRACE_RENDERER=wgpu|glow` forces one (no fallback).
  wgpu fallback (`prefer_dx12`): instance limited to DX12 when a non-CPU DX12 adapter exists,
  unless `WGPU_BACKEND` is set (default wgpu loads Vulkan + DX12 + GL drivers: 516 MB vs 325 MB).
  Idle CPU is measured from `Process.TotalProcessorTime` over a few seconds; per-thread start
  address (`NtQueryInformationThread` class 9) → module found the driver thread.
- Auto refresh frames: the reader thread requests a repaint only when the result is not
  `Unchanged`; `last_refresh` = start of the read (otherwise the delayed pick-up would double the
  interval); the status-bar separator belongs to the progress (a widget appearing for a moment
  costs an extra frame, egui `theme/mod.rs` repaint for unknown widget ids).
- Measured (400 MB CMTrace, GUI private bytes): v0.2.0 1231 MB → 421 MB (temp file) / 582 MB (memory);
  benchmark without GUI: 695 → 76 / 239 MB, load same, search 157 → 138 ms.

## UI basics
- Window title (#65, `app/title.rs`): the pure `window_title(base, paths, set_name, count_text)`:
  nothing open → `RusTrace x`, one log → `RusTrace x – <full path>`, several →
  `RusTrace x – [N logs] a.log + b.log`, or `[set name / N logs]` when opened as a log set
  (`App::set_name`, set by File → Open log set after `open_files`, cleared by every other open;
  `count_text` = `t!("title.logs")`; file names split
  at the last `\` / `/` by hand, so Windows paths behave the same on Linux CI). The title does
  not follow the selection. `update_title` sends the viewport command only when the text
  changed. The splash / start-up title (`base_title()`) is unchanged. In the status bar of a
  merged view `selection_source()` gives the log all selected rows belong to (early exit at the
  second log; selections above 100 000 rows are not scanned) and its full path replaces
  "N logs merged".
- Auto refresh: interval in ms / s / min, pause/resume (Ctrl+P), presets, "follow end".
- Follow end paused (#37, `app/follow.rs`): `cfg.auto_scroll` = the user's setting (checkbox,
  `--tail` / `--no-follow`, saved); `App::follow: Follow` = runtime pause (not saved, but handed
  over in `SessionState::follow_paused` after an update). `following()` = setting && !paused is
  what `stick_to_bottom`, appended rows (`check_loading`), the full reload, the memory-limit drop
  and the after-filter scrolling use. Pausing: every selection path calls
  `follow_row_selected(pos)` / `follow_entry_selected(i)` (`select_row` – keyboard, F3, F2,
  search as you type, bookmarks list; `extend_selection`; `click_row`; right click; overview strip;
  `--line`; a hidden row pauses) – a row above the last one pauses, the last row resumes.
  Resuming: `clear_selection` (Esc in `input.rs` unless a popup is open, Ctrl+click on the only
  selected row, a click below the last drawn row in `table.rs`), the last row, scrolling the table
  to the bottom with the wheel / a drag (`table.rs`, only when the content is taller than the
  view), the status bar button, the checkbox (`follow_setting_changed`, ticking scrolls to the
  end), opening / reloading a log, a selected row that disappears. `refilter_from(0)` scrolls to
  the selected row when not following, so filter changes keep it in view. Paused is shown by the
  orange checkbox text (same width – the toolbar must not move under the pointer), "(paused)" in
  the View menu and the status bar button.
- Highlight rules: text or regex, case, scope whole row / text only, also-component, order = priority,
  JSON import/export, **separate colors for light and dark theme**; severity + search colors per theme.
  Rules window (`dialogs/rules.rs`, #48): name / pattern fields have fixed widths (`NAME_W`,
  `PATTERN_W`, full text in the tooltip), default width `default_window_width` = `WINDOW_W` (fits
  the table in all four languages) limited by the main window; `ScrollStyle::solid()` so the
  horizontal bar is visible when needed (floating bars only appear on hover); the horizontal offset
  is reset to 0 when the window opens (`rules_was_open`).
  Import / export (#51): `config::import_rules` (pure, tested with
  `docs/guides/rules/msi-verbose-log.json`) matches by name + pattern; an equal rule (after
  `fill_missing_dark`, ignoring `enabled`) is skipped, a different one replaced in place keeping
  `enabled`, others appended → `RuleImport { added, updated, skipped }` shown in `App::rules_msg`
  (cleared when the window closes). Export… toggles `App::rules_export_pick: Option<Vec<bool>>`
  (one flag per rule, resized to the rule count, moved with ⬆ ⬇ 🗑 via `move_rule`, reset by
  Restore defaults); `picked_rules` writes only the ticked ones.
- **Rule sets** (#70): `Config::rule_sets: Vec<RuleSet { name, enabled, logdefs, rules }>`
  (nested, so renaming a set or merging the settings of two running instances – per top-level key –
  cannot orphan rules). The old flat `Config::rules` is read only for the migration
  (`normalize_rule_sets` in `parse` / `from_value`: an empty `rule_sets` gets one set "Default" with
  the old rules; the legacy key is `skip_serializing_if = Vec::is_empty`, so it is never written
  again, except by `Config::to_value`, which adds `rules` = the rules of the active unbound sets
  for older versions: they read only `rules`, and when they save the file they drop `rule_sets`,
  so without it they would show the example rules; newer versions ignore `rules` while `rule_sets`
  is there; an older version's save loses the sets but keeps its flat list, which migrates).
  `rule_sets` has a field-level `serde(default)` (empty) – with the struct default an old
  file would get the example set instead of its own rules; only `Config::default()` / the first
  run have the example set. **Which rules apply** is decided in one place:
  `RuleSet::is_active(def_ids)` = enabled && (no `logdefs` || an open log's definition id is in
  it, case-insensitive) and `Config::active_rules(def_ids)` (sets in list order, rules in order).
  `App::recompile_rules` compiles every pattern (errors per set in `rule_errors[set][rule]`) and
  keeps `self.rules: Vec<CompiledRule>` flat from the active sets only – so `row_colors`, the
  export criterion, the table export and the #71 filter need no changes; `SevRules` is built from
  `active_rules` (`sevrules.rs` unchanged). `def_ids` = `App::open_def_ids` (ids of
  `source_defs`). The definitions are known only after the read, so the **reader thread** decides
  (`SevRules::for_new_defs`: nothing when the ids are unchanged or no set is bound) and applies the
  rules that count for the new ids itself; the result (`ReadDone`) carries `(ids, Arc<SevRules>)`,
  `check_loading` adopts them (`rule_def_ids`, `sev_rules`, `recompile_rules` – equal rules, so no
  second pass over the log). `rules_for_open_logs` after `apply_result` is only a safety net (a
  built-in-parser log has no definition id, so a bound set never applies to it). Measured
  (`batch::tests::bench_bound_set`, release): applying the severity rules of a set to 965 k CBS
  entries 0.2 s, to 1.9 M CMTrace entries 0.4 s – before the reader-thread change this ran on the
  UI thread after the read and then restarted the filter. `batch.rs` (`--export`) derives the ids from the
  `LogSet` it read. Files (`src/rulesets.rs`, tested): `RuleSetFile { name, logdefs, rules }`;
  `parse_rules_file` tries the set object first, then the bare list of #51 (`RulesFile`);
  `import_set` merges into a set of the same name with `import_rules`; built-in sets are
  `rulesets/*.rules`, **embedded only** (not shipped next to the exe, unlike `logdef/` / `logsets/`;
  the test checks that their regexes compile and their bindings name built-in definitions). UI:
  `dialogs/ruleset.rs` (set bar: choice, Active, binding menu from `App::defs`, new / rename /
  duplicate / delete, built-in menu, import), `dialogs/rules.rs` shows `cfg.rule_sets[App::rules_set]`
  (`rules_export_pick`, `rule_errors` per set).
- **Save as new set** (#78): `rulesets::Baseline` (pure, tested; `App::rules_baseline`) holds the
  sets as they were when the rules window was opened, found by **name** (no id in the settings).
  `observe` runs at the top of the set bar every frame and adds only unknown names, so a set made
  later (new, duplicate, import) starts from its first state; *Create a rule for the component*
  calls it before inserting, so the rule counts as a change even when it opens the window. `rename`
  / `forget` follow Rename / Delete; closing the window clears it, and so does taking over changed
  rule sets from another instance (`apply_shared_settings`). The button (set bar) is enabled while
  `changed` = the **rules** differ from the remembered ones (a change of the binding or the On state
  alone does not count). `save_as_new` inserts the current set under the new name **before** the
  original (so the added rules keep their priority) and gives the original its remembered rules and
  binding back; name and On state stay. The name is typed in the row shared with Rename
  (`App::rules_name: Option<(NameEdit, String)>`).
- **Rule severity** (#50, `src/sevrules.rs`, pure + tested): `HighlightRule::severity:
  Option<RuleSeverity>` (JSON key `severity`, `info` / `warning` / `error`, omitted when unset, so old
  files load). `store::Rec` got `base` (the parsed severity, in the former padding – the record is still
  40 bytes) next to `severity` (what everything reads); `LogStore::set_severity` / `base_severity`;
  `copy_entry` / `append` / `split_off` copy both. `SevRules::from_config` = enabled, non-empty,
  valid rules with a severity, in list order (`key` = pattern / regex / case / other-columns /
  severity – colors do not count, so recoloring a rule does not touch the entries); `apply(store,
  from)` = first rule matching the message (or, for a whole-row rule with *Also component*, the other
  columns – `other_columns_match`) else `base`. New data: the reader thread applies the rules
  (`Loading::sev`, an `Arc` taken at `start_poll`) to the committed and provisional stores of the
  result, so the UI thread does no work; when the rules changed meanwhile `check_loading` applies
  the current ones to the arriving result (`Arc::ptr_eq`). Rules edited: `recompile_rules` →
  `update_severity_rules` (only when the `SevRules` differ) → `sev_reapply` → `reapply_severity`
  (UI thread over all entries via `entries_mut`, waits while a table export holds the entries;
  `data_gen += 1`, overview dirty, `refilter_from(0)`). With no severity rule nothing is applied
  (no cost on big logs). `batch::export` applies the config's rules before filtering. Rule window:
  *Severity* combo after *Also component*; keys `rules.col.severity`, `rules.sev.*`. A rule's
  severity applies whatever its scope (row / text).
- Menus taller than the window (#74, `app/menu.rs`): the contents of File, View and Help and of
  their submenus go through `scrolled_menu` / `scrolled_submenu` – a vertical `ScrollArea` with a
  solid bar. A menu of the bar gets the height below the bar, a submenu the window height (egui
  moves it up), at least `MIN_MENU_HEIGHT`. `min_scrolled_height` is needed, otherwise a menu stays
  at the height egui offers a new popup; after the area the menu is widened by the bar (egui sizes
  the popup before it knows about it, the items would wrap); on the sizing pass (menu just opened)
  the scroll offset is reset to the top. A new long menu in the bar has to use the same helpers.
  Highlighting and Tools (one or two items) are not wrapped.
- Themes: system / light / dark (View menu + quick toggle button in the toolbar).
- Zoom: Ctrl + mouse wheel over the log text (table, details message) → `cfg.font_size` (6–48);
  elsewhere → whole-UI `zoom_factor` (0.5–3.0, saved as `cfg.ui_zoom`, also Ctrl+plus/minus/0).
  Hover is tracked per frame in `hover_log`, applied in `handle_zoom` after the panels are drawn.
- Search: text/regex, next/prev, filter mode, info/warning/error toggles; search as you type from 3
  characters (`App::search_active`), the first match gets selected. Enter after typing (#47):
  `TypedSearch` (`app/filter.rs`) – `expect_first` when a typed text is searched,
  `first_selected` in `select_first_match` (also when deferred until a background filter ends)
  remembers the entry, `navigated` on F3 / arrows / new typing; the first Enter
  (`confirm_typed_search`) on that still-selected entry only confirms the search (history) instead
  of `find`; Shift+Enter and every further Enter work as before.

## Filtering
- **Filtering** (`src/filter.rs`, pure; UI part `app/filter.rs`): `FilterSpec` (search regex,
  filter mode, severity, time range, `CellFilter` per column, file labels) → `eval` per entry,
  `run` (range, sequential) / `run_parallel` (64 Ki-entry chunks, scoped threads = cores − 1 so
  the UI thread keeps a core, cancel flag per chunk; same result as `run`, tested).
- Only highlighted rows (#71): `FilterSpec::rules` = `Some(Arc<RuleMatcher>)` while
  `App::rules_only` is on (`App::rule_filter` builds it from the compiled enabled rules, flag
  "also other columns" = whole-row scope + *Also component*, the same test as `row_colors` and
  `is_export_hit`). `eval_with` then requires `RuleMatcher::matches` *instead of* `sev_visible`
  (the toggles are greyed out in the toolbar). `recompile_rules` re-filters when the flag is on;
  the flag is in `SessionState::rules_only`. Test: `rules_filter_ignores_severity_toggles`
  (sequential = parallel).
- Rule colors only (#82): `Config::rule_colors_only`, a read-side override – `show_sev` and
  `color_by_severity` are never written, so switching it off restores everything. What it
  changes: `App::shown_severities` (all three) for `filter_spec` and the export summary,
  `Config::colors_by_severity` for `row_colors` and (`export_severity_colors`) the table export
  and `batch.rs`, no severity marks in `strip.rs`, an uncolored severity name in `details.rs`.
  Everything asks `App::rule_colors_only` = the setting && !`rule_colors_suspended`: `--errors` /
  `--warnings` set that flag (the severity filter must work; nothing is saved), the user's
  toggle (`set_rule_colors_only`) clears it, `SessionState` keeps it over an update restart.
  `rule_colors_changed` (toggle, setting taken over from another instance) marks the overview
  dirty and re-filters only when a severity is hidden and the toggles are in use, so the table
  does not jump back to the selected row otherwise.
- Interned values (#33): component, thread and extra columns are interned ids in the store, so a
  run over at least as many rows as the interner has strings (`FilterSpec::id_tables`) first
  evaluates the search and every text column filter of a component / thread / extra column once
  per interned string (`IdBits::build`, a bit per id, on the worker threads in `run_parallel`)
  and per entry only looks the bit up (`EntryRef::component_id` / `thread_id` / `extra_id(s)`);
  the message is still searched per entry. Smaller runs (rows appended by an auto refresh)
  evaluate per entry as before – no cache, so nothing can go stale. Tested against the
  per-entry evaluation on random stores and patterns.
- Narrowing while typing (#33): `App::search_key` (`SearchKey` = text, regex, case) is the search
  of the current `is_match`; when the new plain-text search contains the previous plain text
  with the same case flag (`SearchKey::narrows`), nothing is being re-filtered and the previous
  matches are at most `SYNC_FILTER_MAX_ENTRIES`, `FilterSpec::narrow` searches only the previous
  matches on the UI thread (filter mode: `filtered` ∩ new matches, else `filtered` unchanged).
  Tested equal to a full search.
- Search cache (#33): `SearchCache` keeps the match bits of the last 5 searches with
  `data_gen` (every append / reset / drop bumps it, so old results are never reused); without
  the filter mode (the displayed rows do not depend on the search) going back to one of them
  (Backspace, history) takes its bits at once. `filter_done` stores every complete result.
- `filtered` is `Vec<u32>` (#33, 4 instead of 8 bytes per shown row: 7.6 instead of 15 MB for
  1.9 M rows, and the copies in jobs); `App::row_entry` / `row_of` / `rows_before` convert.
  More than `u32::MAX` entries panic with a clear message in `FilterSpec::run` (the memory limit
  keeps a log far below).
  `App::refilter_from(start)`: a full re-filter (`start == 0`) of more than
  `SYNC_FILTER_MAX_ENTRIES` (100 000) entries runs in a background thread (#16, `FilterJob`),
  everything else on the UI thread. `entries: Arc<LogStore>` is shared with the job; every
  in-place change goes through `App::entries_mut` (cancels + joins the job and the cancelled
  `stale_filter_jobs`, sets `filter_restart` so the next `refilter_from` starts from 0); a new
  store (open / Reset) is just a new `Arc` after `cancel_filter_job`. While a job runs
  `check_loading` leaves the read result waiting (so appends never stop a search) and the old
  `filtered` / `is_match` stay displayed (not cleared on parameter changes, only for new data).
  Actions that need the result wait in `AfterFilter` (`select_first_match`,
  `scroll_to_end_after_filter`, `scroll_to_selected_after_filter`). Status bar: spinner +
  "Searching…" after `FILTER_HINT_DELAY` (200 ms). Measured (400 MB, frame time while typing,
  temporary instrumentation): v0.7.0 ~160 ms per character, now max ~7 ms; 8 workers on 8 cores
  still gave one 34 ms frame, hence cores − 1.
- `is_match` is `MatchBits` (#18): bit set that keeps its count of ones (`push`, `truncate`
  O(removed), `drain_front` for `drop_front`); `is_match.count()` is the match count – no
  recount per auto refresh; `debug_assert` against `recount()` after every filter.
- Date/time column filter (#17, `colfilter::DateFilter`): `DateLayout` = date pattern + time as
  slots (literal / chronological digit `YYYYMMDDHHMMSSmmm`). Every alternative is aligned at
  every offset of the layout; the fixed digits of each fitting offset must be a chronological
  prefix → inclusive ms range (lowest = zeros with month/day ≥ 1, invalid → empty; highest =
  nines clamped per field); union of ranges per term, `=` only at offset 0 with full length; the
  terms keep the OR / AND / NOT structure of #61 (`ranges: Option<Vec<Vec<DateTerm>>>`, `DateTerm`
  = (negated, ranges)) and are used only when every term is a range.
  Otherwise (e.g. `:30`, `23.10` without the year, non-ASCII) the displayed text is written
  into a stack buffer (`with_displayed`) and matched like before; entries without a parsed
  timestamp match their text. Tests compare it with the plain text filter for many inputs.
  `App::display_dt` = `DateLayout::format_iso`. Measured (`bench_filter`, 400 MB, 1.9 M rows,
  one day): text per row 1.20 s → ranges 40 ms; `:30` on the stack 175 ms; search sequential
  143 ms → parallel 68 ms. A match that would not be
  visible in the Message cell (later line, past `MAX_CELL_CHARS`, past the column width measured
  with `layout_no_wrap`) → `App::message_cell_text` shows `excerpt::around` (context before the
  match, "…"). Details pane: `TextEdit` with a layouter using `text_spans` (rules + search), scrolls
  to the first match once per (row, `search_gen`) (`details_scrolled`).
- Search highlight in the other cells (#44): `App::search_spans(text, offset)` (the search part of
  `text_spans`). In the table, every text cell of a matching row (`is_match`) – component, thread,
  date/time, file (also the colored `■` label: the mark is a span with the log color, search spans
  shifted by its length), extra columns – goes through `text_cell`: spans → `build_job`, no spans →
  the plain label as before. Only drawn rows of matching rows run the regex. Details pane: the
  value inside each column label (`rfind`) gets the spans, `build_job` with the body font.

## Table
- Column widths (#75): `Column::width` (`.def` `width.<column>`) is the initial width of the table
  column (its minimum too when below the usual one); the table id salt contains the widths, so an
  edited definition starts the table afresh (egui_extras keeps the widths per id, in memory only).
  Auto-fit (`app/autofit.rs`): egui_extras 0.37 has it, but `TableBuilder::header` reads the
  double click under `ui.scope_id()…` while the separators use the table's `state_id`, so it never
  fires. `autofit::requested` reads it under the right id → `Column::auto_size_this_frame` +
  `at_most(autofit::max_width(view))` for that frame only (the range also limits dragging). The
  table then runs a sizing pass on the cells of that column, drawn rows and header only (nothing
  else is read, no cost outside that frame): `cell_label` lays the text out whole, the filter
  field asks for no width, the message cell picks its text for the maximum width. The pass is
  discarded (`request_discard`). The last column (`remainder`) has no separator. The headless
  test double-clicks a real separator, so an egui upgrade that changes the ids fails it.
- Empty standard columns (#49): `App::table_columns` = `columns()` minus Component / Date/time /
  Thread when `std_filled` says no entry has a value there (`visible_columns`), only when every
  log of the view uses the built-in parser (`source_defs` all `None`) – log definitions keep all
  their columns. `std_filled` is computed by `filled_columns` (stops when all three are found,
  i.e. at the first CMTrace entry): from 0 after a full read (`Reset`), from `changed` after an
  append, so a column appears with the first value (a full read arrives at once – no flicker).
  Used by the table and Copy as table; `columns()` (column filters, table export choice per log
  type, details pane – which skips empty values anyway) stays complete. The table id salt has
  one default width per column (#75), so the widths start fresh when a column appears.
- Horizontal scrolling of the table (`App::table`): egui_extras tables only scroll vertically, so
  the table is laid out in a child Ui shifted left by `table_scroll_x` and clipped to the visible
  rect – its right edge with the vertical scroll bar stays in view; a separate horizontal
  `ScrollArea` (solid style) below it owns the offset, Shift + wheel changes it too. The natural
  width `table_width` is measured every frame from the header cells (last column min
  `LAST_COLUMN_MIN` = 150, it fills the rest when everything fits).
- Column filters (`src/colfilter.rs`, toolbar toggle `cfg.show_column_filters`): filter row in the
  table header built from `Schema::columns` (adapts to the log type); `App::col_filter_text`
  (by `ColumnKind`) → `col_filters` compiled; checked in `refilter_from` via
  `passes_column_filters` (date/time as displayed). Syntax: contains / `=exact` / OR `a|b` / AND
  `a&b` / per-term NOT `!a` (#61, port of MMPortLens#35; precedence `!` > `&` > `|`, no
  parentheses), case-insensitive. `split` → OR groups of AND terms (`Alternative { text, exact,
  negate }`, repeated `!` toggles, empty terms / groups dropped). Numeric terms (#42):
  `number_range` turns `>n`, `>=n`, `<n`, `<=n`, `a..b` (either bound may be empty) into a
  `(Bound<f64>, Bound<f64>)`. Compiled: groups of one non-negated term are merged into one regex
  (`any_text`) / range list (`any_ranges`) – a plain `a|b|>5` filter costs one regex search per
  cell as before; other groups are `Vec<(negated, Term::Text | Term::Range)>`; `matches` = merged
  hit or any group whose terms all match (≠ negated). A cell is a number when `number` parses it
  (optional sign, digits, one `.`; no exponents / hex / thousands separators). Migration: before
  #61 a leading `!` negated the whole filter; `colfilter::migrate_v1` (`!a|b` → `!a&!b`, one term
  unchanged) is applied to `SessionState::col_filters` (the only place filters are saved – the
  update restart) when `filter_syntax` < `SYNTAX_VERSION` (`#[serde(default)]` = 0 for the state
  of an older version). Highlight rules use their own pattern syntax (no migration). A text like `>abc` or `10.20.7.42` stays a text alternative. The
  date/time column uses `parse_text` (no numeric alternatives, its own time ranges). Cleared when
  the columns change (other log type).
- Error code lookup (Ctrl+E) + automatic explanation in the details pane; descriptions from language
  files (`code.0xXXXXXXXX`) + Windows `FormatMessageW` (also wininet/winhttp). The language text
  comes first, the system message (OS language) below it. IIS `sc-win32-status` values (#43): own
  texts worded for IIS for 1, 50, 64, 121, 995, 1229, 1236, 1314, 1326, 1330, 1331, 1385, 1909 and
  the SSPI values 2148074252 / 2148074254 (`0x8009030C` / `0x8009030E`, parsed as u32 by
  `httpstatus::win32_from_cell`), so they are explained on Linux too and not only by the generic
  (often misleading) system message.
- HTTP / IIS status codes (#28, `src/httpstatus.rs`): `describe(status, substatus)` from the language
  files – `http.<status>`, else the class `http.<n>xx` (`exact` = false), else `http.unknown`;
  substatus `http.<status>.<sub>` (substatus 0 counts only when it has a key, e.g. `http.500.0`, so
  `404 0` shows as `404`). `from_cells` / `win32_from_cell` parse the cell values. Details pane:
  `App::selected_codes` → `RowCodes` (message codes, `http`, `win32` when ≠ 0; a message code equal to
  the Win32 status is dropped), cached in `code_cache` per entry; rows with 🔎 buttons open the lookup
  (`open_lookup_text("HTTP 404.3")`). Table: `App::status_tip` only when the status cell is hovered
  (`cell.hovered()`), so the rows cost nothing extra. Lookup window: `httpstatus::lookup_input` –
  `HTTP …` or a dotted `404.3` = HTTP only, a plain number 100–599 = the error code first and then
  "also an HTTP status", anything else = the error code as before (`errcodes::parse_code`).
  Severity of IIS rows already comes from `sc-status` via `role.severity` + `severity.error/warning`.

## Overview strip
- **Overview strip** (#24, `src/overview.rs` pure + `app/strip.rs`): `Overview` = highest mark per
  bucket of `per` displayed rows (power of two, ≤ 4096 buckets, pairs joined when it grows);
  `update(from, len, mark)` recomputes only from the bucket of `from` (appends: the end).
  `App::overview_dirty` = first changed displayed row (`overview_changed_from`: `refilter_here`
  start position, full job result / `drop_front` / bookmark or mark-setting changes → 0).
  Marks: bookmark 4 > search 3 > error 2 > warning 1 (rules not shown – a regex per row would be
  too slow). Drawn right of the table (the table `view` is narrower by `STRIP_WIDTH` + 2) from
  the header bottom; `runs(px)` per physical pixel; viewport = rows drawn by the table body;
  click / drag → `scroll_to`. `cfg.overview` (`OverviewSettings`).

## Delta column
- **Δ time column** (#23, `app/delta.rs`): `ColumnKind::Delta` inserted by `App::columns()` after
  the date/time column when `cfg.delta_column`; `cfg.delta_mode` (`DeltaMode::Visible` = previous
  row of `filtered` before the entry, also for hidden rows / `Log` = previous entry /
  `Reference` = `App::time_ref` (ms, file, line)), at most `MAX_LOOK_BACK` rows back for a dated
  one; `delta_cell` → text + long gap (`cfg.delta_threshold_s`, palette pair `gap`); never
  filtered (`passes_columns` → true, no filter field); `App::cell(idx, kind)` for copies;
  readable export `ReadableRow::delta` after the date/time; header context menu (header labels
  are not selectable, otherwise they take the click).

## Selection
- **Selection of several rows** (#25, `app/selection.rs`): `selected` = cursor row, `sel: MatchBits`
  (entry indexes; `MatchBits::set / first_one / last_one / ones`), `sel_anchor` for Shift ranges.
  Every single selection goes through `select_only` (also `select_row`); `drop_front` →
  `selection_drop_front`; merged older rows before the selection keep only the cursor row.
  Click modifiers in `click_row`, Shift + keys in `extend_selection`, Ctrl+A, Ctrl+C messages,
  Ctrl+Shift+C table (`columns()` + header), original lines via `parser::read_raw_many` in a
  thread (`copy_job`), `export_selected` (export dialog, reset when it closes). Details pane =
  `details_row()` (first selected row); summary with `timefmt::format_duration`.

## Bookmarks
- **Bookmarks** (#22, `app/bookmarks.rs`, window `dialogs/bookmarks.rs`): `App::bookmarks`
  (file id, line) → note is the truth; `bookmark_rows` = sorted entry indexes, kept like
  `filtered` (`find_bookmarks_from(changed)` after appends, `bookmarks_drop_front`,
  `bookmarks_after_reset` remaps file ids by path via `remap_files` – `open_files` stashes the old
  files in `bookmark_files`, so adding a log / Ctrl+F5 keeps them). Ctrl+F2 / F2 / Shift+F2
  (`app/input.rs`: Shift variants are consumed before the plain key – egui `consume_key` ignores
  extra Shift / Alt, #46),
  filter `FilterSpec::bookmarks` (keys), export criterion `cfg.export_bookmarks`, palette pair
  `bookmark` (line cell), `SessionState::bookmarks` for the update restart; not saved per file.

## Export
- Export highlighted rows with context (Ctrl+Shift+S): lines before/after, criteria (rules, errors,
  warnings, search), overlapping ranges merged (no duplicates), formats original lines / readable
  table, separators, **only records since date/time** (with presets relative to newest log record),
  **only the last N blocks**, **rows visible in the table = highlighted rows**
  (`export_visible_only`: hits = `filtered`, the rules/errors/warnings/search criteria are disabled;
  context always from the whole file – the owner's expectation, an earlier variant that also took
  context only from visible rows was rejected). Order: hits → time filter → merge → clip older
  context → last N.
- Export… is disabled only by a running export or a **full read** (`Loading::full`, set in
  `start_poll` from `!LogSet::has_read()` – first load, Ctrl+F5, a new source after a cancel),
  shown with a spinner and "Reading the log…" (`export.reading`). Refresh reads do not block it
  (#38): with auto refresh on `loading` is `Some` almost all the time (an `Unchanged` read requests
  no repaint, its result is taken over on the next scheduled frame, which starts the next read),
  and `start_export` copies everything it needs (blocks, lines, file paths) before the thread
  starts. `LogSet::loaded` is set for a single log too (`poll_single`).

## Table export
- **Table export** (#32, `src/tabexport/` pure + tested, `app/tabexport.rs`, window
  `dialogs/tabexport.rs`, Ctrl+Shift+E – consumed before Ctrl+E, #46). `Scope` → `Rows`
  (`All(n)` / `List` = `filtered`, `sel.ones()`, `bookmark_rows` / `Blocks` = `export_plan()` with
  `export_selected` taken out for the call); `Col` (table columns + `ADDITIONAL`: severity text,
  path, rule, note, codes, raw, block), keys `line`, `extra:<name>` … saved per log type
  (`cfg.table_export.columns[schema.name]`, `column_choice` = saved order, unknown keys dropped,
  new columns appended – table ones ticked). `Context` is moved into the `rustrace-tabexport`
  thread: `Arc<LogStore>` (no copy), file labels / paths / encodings, rules (light colors), notes,
  severity names, `DateLayout` or ISO, `DeltaFrom` (Visible → previous exported row, Log, Reference).
  While the thread holds the `Arc`, `check_loading` leaves read results waiting and
  `enforce_memory_limits` returns (like the background filter; `entries_mut` needs a unique
  `Arc`). `CellMaker::row` → `Cell` (Text / Int / Seconds / Date{ms,text}) + `RowLook` (first
  whole-row rule, else severity palette); codes cached per code, raw lines via
  `parser::RawReader` (one open file per file id). `write_table` → `TableSink`; `Control` = done
  counter + cancel flag checked every 1024 rows (`Interrupted` → the partial file is removed).
  CSV (`tabexport/csv.rs`): BOM / UTF-16 LE, CRLF, `push_field` (RFC 4180, `\r\n` → `\n`,
  formula guard only for `Cell::Text`), decimal comma with `;`, `system_list_separator` =
  `GetLocaleInfoEx(LOCALE_SLIST)`. Measured (release, 400 MB CMTrace, 1.9 M rows, 5 columns):
  258 MB CSV in ~3 s.
- Matches of *Text only* rules (#83): `write_table_stats` asks `TableSink::wants_marks` (HTML and
  XLSX with colors; CSV / JSON Lines / copying never run the regexes) and, for the `Col::Message`
  cell only (as in the table), passes `Marks` to `row`. `text_marks` returns non-overlapping pieces
  of the **full** message: the first rule wins separately for text and background color, at most
  `MAX_MARKS_PER_RULE` matches per rule (shared with `App::text_spans`). HTML: `<span style>` with
  the rule colors (`esc_marked`, split between `<summary>` and `<pre>`). XLSX: rich text runs in
  the inline string (`push_rich` / `push_run`) – Excel has no background for a part of a cell, so a
  match is bold in the rule's background (else text) color, made readable on the cell background
  (`readable`, contrast ≥ 4.5). Excel does not give runs after a formatted one the cell style,
  therefore **every** run has a complete `<rPr>` (including the row text color), in the order
  Excel accepts (`rFont`, `family`, `b`, `color`, `sz`).
- XLSX (#32 part 2, `tabexport/xlsx.rs`, own writer instead of `rust_xlsxwriter` – no new
  dependency, the binary grows by a few kB only): `zip.rs` streams every part through a
  `DeflateEncoder<Vec<u8>>` (fast level, drained to the file every 1 MB) and patches CRC / sizes in
  the local header afterwards (output must be `Seek`; no ZIP64 → error above 4 GB). Worksheets use
  inline strings (no shared-string table in memory), `<cols>` widths per `Col` before
  `<sheetData>`, frozen pane + `autoFilter` + hidden `_xlnm._FilterDatabase` defined name per
  sheet. Styles are collected while streaming (`Styles::get`: (kind General / Date numFmt 164 /
  Seconds 165 / Header bold, font color, fill) → xf index) and `styles.xml`, `workbook.xml`, the
  rels and `[Content_Types].xml` are written last (ZIP order does not matter). Dates = serial
  `ms / 86 400 000 + 25 569` (store ms are local time). Split at `max_rows` (header repeated, names
  `Log`, `Log (2)`; `sheet_name` sanitizes, `unique_name`), text over `MAX_CELL_CHARS` cut with
  `…` (`truncated` → status message), XML-invalid control characters dropped. `small_sheet` /
  `new_data_sheet` / `front` for the Summary / Statistics / per-file sheets (part 3).
  Checked with Excel 2016 via COM (`RUSTRACE_XLSX_OUT=<file> cargo test xlsx_sample -- --ignored`
  writes a sample): opens without repair, Double cells for numbers and dates, AutoFilter, frozen
  row, colors. Measured: 1.9 M rows → 2 sheets, 135 MB, ~8 s.
- Summary / Statistics / sheet per file (#32 part 3, `tabexport/stats.rs`): `write_xlsx` drives
  the workbook; `write_table_stats` feeds every written entry into `Stats` (counts, first / last
  timestamp, per component (errors, warnings), `find_codes` of error / warning messages, per hour
  `ts.div_euclid(3 600 000)`), `done_before` keeps the progress over several sheets. Sheet per file:
  the file ids in row order → `Rows::of_file` (`Rows::Numbered`, block numbers kept) →
  `XlsxWriter::new_data_sheet(label)` (names sanitized / unique). The small sheets are written
  after the data (they need the counts) with `front: Some(rank)` – the workbook lists them first
  (Summary 0, Statistics 1). Texts come translated from the UI thread (`SheetTexts`,
  `App::table_export_extras`: version, time, `format_name`, file paths, scope, search + filter
  mode, `show_sev`, column filters, time range).
- Part 4: `tabexport::Job` + `run` (format by `TableFormat`, removes the file on error / cancel) is
  shared by the window thread and `--export`. `jsonl.rs` (`Col::json_key`: extra columns by name,
  dates `ms_to_iso`, empty cells left out, `serde_json` string escaping), `html.rs` (inline CSS,
  `<details>` for multi-line cells, `RowLook` as `style`, no scripts). Presets:
  `Settings::presets: Vec<(name, Settings)>` (stored without their own presets, `apply_preset`
  keeps the list; `table_export_cols` reset after applying). `open_after` → `App::open_exported`
  (`open::that_detached`; Show in folder = `explorer.exe /select,"path"` via `raw_arg`),
  `table_export_last`. Context menu Copy as CSV / Copy for Excel: `copy_selection_as_table` →
  `CsvWriter` into a `Vec` in a `rustrace-copy` thread, result through the existing `copy_job`
  channel. `--export` (`src/batch.rs`, `cli::Options::export`, `NeedsFile`): `LogSet` read once
  (defs, merge_rotated from the config), `FilterSpec` from the view options (search + filter,
  severities, `parse_range_bound`), `FilterSpec::run`, columns = saved choice or table columns,
  rules compiled from the config; `console::attach_console` (`AttachConsole(ATTACH_PARENT_PROCESS)`)
  before printing, no message boxes; exit 0 / 1 / 2. Measured: 400 MB log, `--errors --export x.csv` →
  95 133 rows in ~5 s (mostly reading).

## Updates
- **Updates** (#15, #31, `src/update.rs`, `src/http.rs`): Help → Check for updates; GitHub API
  `releases?per_page=100` via WinHTTP FFI (system proxy / certs, follows redirects);
  `parse_releases` drops drafts / pre-releases / non-version tags, `Updates { latest, missed }`
  (`missed_releases` = newer than the current version, newest first; install always from
  `latest`); `is_newer` on major.minor.patch. Auto check `cfg.update_when` = start (default) /
  daily / never (`UpdateCheck::due` with `cfg.update_last_check`); the old bool `update_check`
  is read as `update_check_old` (never written) and migrated in `Config::load` (false → never)
  – old versions ignore `update_when`. Silent: window only for a newer, not
  `cfg.update_skipped` latest version; errors ignored; not after `--restore`. Window: one
  collapsible section per missed version (version – date, notes), the newest open;
  status-bar `⬆ <version>` button (`update_available: Option<Updates>`). Install: ZIP asset `*-windows-x64.zip` + its `.sha256`, own ZIP
  reader (stored / deflate via flate2, CRC check, no `..`), write probe first, running exe renamed to
  `rustrace.exe.old` (`update::cleanup_old` at start), files written next to it, then
  `rustrace.exe --restore <temp json>` (`SessionState`: path, format, selection, search, filters,
  time range, window pos/size × `zoom_factor`) and the old window closes. Restore: search/format at
  start, selection + column filters after the first read (`pending_restore`).
- **Failures** (#60, port of MMPortLens#26): `http::get` returns `HttpError` – `Status { code,
  limits }` (`Limits` = `Retry-After`, `X-RateLimit-Remaining`, `X-RateLimit-Reset` read with
  `WinHttpQueryHeaders(WINHTTP_QUERY_CUSTOM)`, `Limits::from_headers` pure), `Network { code, text }`
  (WinHTTP error, text from `errcodes`) or `Other`; `From<HttpError> for String` keeps `?` in the
  download code. `HttpError::kind()` (5xx = server unavailable, 429 / 403 with remaining 0 = rate
  limited, 404, network, other); `retry_delay(attempt)` only for 502 / 503 / 504 and WinHTTP
  12002 / 12029 / 12030, waits 2, 5, 10 s, `Retry-After` honoured up to 30 s, never 4xx;
  `http::retry(op, sleep)`. `fetch_updates` wraps the GET in `retry` and returns `CheckError {
  message, transient, server }` (`from_http`: `update.err.unavailable` / `rate_limited` /
  `rate_limited_until` with the local reset time / `network`, the raw code kept in the text).
  `poll_update` does not set `update_last_check` for a transient error; `UpdateState::Failed`
  holds the `CheckError`, `server` → link `update.github_status` to `GITHUB_STATUS_URL`.
  `RUSTRACE_UPDATE_URL` replaces the GitHub URL (testing, e.g. `https://httpbin.org/status/503`);
  `cargo test real_http_errors -- --ignored` checks real 404 / 503 / rate-limit headers / DNS errors.
  `RUSTRACE_UPDATE_AS_VERSION=0.5.0` pretends an older version (testing the update);
  `cargo test fetch_latest_release -- --ignored` downloads + installs the real latest release into temp.
  The release notes of the GitHub release are shown in the window – write them for users.

## Command line
- **Command-line arguments** (#26, `src/cli.rs`, pure + tested; glue in `main.rs::command_line`
  and `app/cli.rs`): `rustrace [OPTIONS] [FILE]...`, hand-written parser (no dependency) →
  `cli::Options { files, view: ViewOptions, merge, lang, help, version, restore }`. Options
  before or after the files, `--opt value` / `--opt=value`, `--` ends options, last repeated
  option wins, anything else starting with `-` (or `/?`) is an option → unknown = error; a plain
  path (file association `"%1"`) is a FILE as before. `--line`, `--regex`, `--case`, `--filter`
  need a FILE / `--search` (empty `--search` = none). Order in `main`: `Config::load` → language
  of the settings → parse → `--lang` checked against `i18n::available()` codes (`check_lang`) and
  set → help / version → `--restore` → `validate` (`--from` / `--to` with
  `export::parse_range_bound` and `format.date` of the language, the regex compiled like
  `compile_pattern`). Help / version / errors: `cli::show_message` = stdout / stderr +
  `MessageBoxW` on Windows (help with tabs in the box, padded on the console); errors exit 2,
  help / version exit 0, before the splash and `update::cleanup_old`.
- **Console encoding** (#62, `src/console.rs`, port of MMPortLens#40): every console message
  (`--export` result / errors, help, version, command-line errors) goes through `console::out` /
  `console::err` instead of `println!` / `eprintln!`. The target is decided per handle
  (`console::target`, pure + tested): a console → as before (the standard library writes UTF-16
  with `WriteConsoleW`); a pipe while a console is attached (`GetConsoleOutputCP()` ≠ 0 / 65001)
  and the parent process (Toolhelp snapshot, `parent_of`) is `powershell.exe` / `pwsh.exe` /
  `powershell_ise.exe` → the text in the console code page via `WideCharToMultiByte` (best fit,
  `–` → `-`), because PowerShell decodes the bytes of a native program with
  `[Console]::OutputEncoding`; anything else (a file, a bash / grep pipe, no console) → UTF-8.
  The console code page is never changed (`SetConsoleOutputCP` would not help – PowerShell fixes
  its decoder when it starts the process).
- `--restore <file>` (update restart, `update::RESTORE_ARG`) is the same form as since #15, so an
  older installed version installing this one restarts it correctly; it is accepted anywhere,
  hidden from the help, and when present the other arguments are ignored.
- Several FILEs: always one merged view (`App::open_files`, as Open / drop of several files and
  the command line since #21); `--merge` only makes it explicit.
- App side: `App::new(cc, paths, view, lang, restore)`; `lang` overrides `cfg.language` only in
  `i18n::set_language` (never written to the config; the language menu still shows the saved
  choice, reload language files returns to it). `apply_cli_view` sets search (+
  `search_confirmed`, so short texts search), regex / case / filter mode, `show_sev`
  (`Severities::show_sev`), time range texts (`apply_time_range`), `cfg.auto_scroll` for
  `--tail` / `--no-follow` (like the toolbar checkbox, so it is remembered; ends a pause), then
  `cli_select = Line(n) | FirstMatch` when files were given. `check_loading` applies it after the
  first `Reset` (a full read returns the whole file at once), `open_files` clears it.
  `Line(n)`: file id of the first FILE itself (`files[id].path == paths[0]` among the files of
  log 0, else its last file – not the rotated parts), the last entry of that file with
  `line_no ≤ n` (multi-line entries); select + `scroll_to_selected_after_filter`, follow paused (#37),
  `after_filter.scroll_end` dropped; none → status info `cli.line_not_found`. `FirstMatch` =
  `select_first_match` (waits for a background re-filter). `filter_done` now runs `scroll_end`
  before `select_first`, so a pending first match wins over following the end.
- **`--set` / `--computer`** (#67, `src/setcli.rs`): `cli::Options::{set, computer}`; `--line` + `--set`
  → `CliError::LineWithSet`, `--computer` without `--set` → `NeedsSet`; `--line` / `--export` accept
  a set instead of a FILE. `main::command_line` (after `validate`): `setcli::open` → `find` (an
  existing file or a `….set` path is parsed with `LogSetDef::parse`; else `LogSetDef::matches` =
  file name with / without `.set` or the name in any language, case-insensitive, own sets win over
  predefined ones) → `paths` (`logset::resolve` with `this_computer_vars()` or `remote_vars(pc)`; an
  unknown variable is an error) → `logset::check_file` of every path (blocking, also over SMB –
  up to the remote timeout). Any problem → one message (wording of the window: *Not found*, *Access
  denied* …) – message box + stderr, or stderr only with `--export`, exit 2. The set paths come
  first, FILEs of the command line are appended, then it is the normal merged start (`open_files`)
  or `batch::export`. `--merge` is not special (a set is always merged). `local_vars` of the dialog
  moved to `logset::this_computer_vars`.
- Help → About: row "Command line" (`about.cmdline`) pointing to `rustrace.exe --help`.

## Guides
- **Guides** (#39, `src/guides.rs` pure + tested): `GUIDES` = (language key of the title, file in
  `docs/guides/`) in menu order, `INDEX` = `README.md`; `url(REPOSITORY, file)` =
  `{repo}/blob/master/docs/guides/<file>`. Help → Guides submenu (`app/menu.rs`), About row
  `about.guides` (`dialogs/help.rs`), log set window: `LogSetDef::guides` (repeatable `guide` key)
  → 📖 buttons next to the set combo; `guides::target` = a plain file name → GitHub URL, anything
  with `/ \ :` (URL, path) as it is; title = the translated `title_key` or the value itself.
  `App::open_link` → `open::that_detached`, on error `error.open_link` with the link in the status
  bar. Test `table_matches_the_guide_files`: every table file exists and is in the index, every
  `docs/guides/*.md` is in the table; built-in sets' guides must be in the table. Adding a guide =
  one `GUIDES` line + `help.guide.*` keys.

## Tool windows (#68)
- `app/native_window.rs`: `ToolWindow` (open / focus / geometry the native window opened with) and
  `ToolSpec` (title, default and minimum size); adapted from MM PortLens without its own zoom (the
  zoom factor belongs to the context all viewports share, so the text follows the main window's
  UI zoom). `show(ctx, native, spec, state, content)`: `native` = `Config::separate_windows &&
  !ctx.embed_viewports()` → `ctx.show_viewport_immediate` (own OS window, program icon cached in a
  `OnceLock`), otherwise an `egui::Window` in the main window. The builder is fixed at the first
  frame (`opened_at`), a builder that changes between frames moves the open window. Position and
  size are stored in `Config::windows` (a map by window key of `ToolWindowState`, logical pixels = egui points ×
  zoom, `window_geometry`; not stored while minimized / maximized). Esc closes the native window
  only when no widget has focus and no popup is open. `ctx.input` is never called inside another
  `input` closure (the context is locked there).
- `App::show_tool(ctx, |a| &mut a.xxx_win, spec, |app, ui, keep| ..)` is what the windows call:
  the `ToolWindow` is moved out of `App` (`mem::replace`) while it is drawn, because the content
  closure borrows the app (it gets `app` as a parameter instead of `self`); the geometry is read
  from / written to `Config::windows[key]` and `cfg_dirty` set when it changed; clearing `keep`
  closes the window; the return value says whether it is still open. `ToolSpec::new` windows
  scroll when smaller than their content, `.no_scroll()` for content with its own scroll areas
  (Highlight rules). `ToolWindow::locked` ignores × / Esc (the Update window while an update is
  installed; a native window gets `CancelClose`).
- Windows with their own `Option` state (`log_sets` + `log_sets_win`, `assoc` + `assoc_win`) open
  the `ToolWindow` where the state is created and close it when the state is dropped.
- **Convention: every new separately opened window uses `ToolWindow`** (movable outside the main
  window). All windows are converted (#68 Highlight rules, #69 the rest: Colors, Bookmarks, Export with
  context, Table export, Log sets, Error code lookup, Keyboard shortcuts, About, File association,
  Update, Log definition update notice); none of them is a short modal confirmation, so none stayed
  in the main window. The windows that used to size themselves to their content (Colors, Keyboard
  shortcuts, About, Export, Table export, File association, Update) now have a default size.

## Localization and settings
- Localization: built-in en / sk / cs / de; external `<code>.lang` files load **without recompiling**
  from `lang\` next to the exe or `%APPDATA%\RusTrace\lang`; fallback to English.
- Settings saved automatically to `%APPDATA%\RusTrace\config.json` (with migration of old settings).
- Settings shared by running instances (`app/sync.rs`): the file is written through a temporary
  file + rename (`Config::write_value`), a `settings-watch` thread checks its modification time /
  size every second and requests a frame when it changes. `App::cfg_base` is the file as last read
  or written (canonical JSON of the parsed `Config`). `check_shared_settings` reads the file; when
  it differs from the base, `config::merge_settings` puts every top-level key this instance changed
  since the base (own unsaved changes) into it and `apply_shared_settings` swaps `cfg` and applies
  side effects (theme, UI zoom, language, rules recompile, overview strip, follow end, memory limit,
  log definitions; a full re-read for log definition sources / keyword severity / rotated parts).
  `save_settings` does the same merge with the file just before writing, so concurrent changes of
  other settings are not lost; last writer wins only for the same key (e.g. `rules`).

## Windows modules
- `src/splash.rs` – start-up splash (#11, Windows): own thread + message loop, WS_POPUP window,
  painted into a DIB (icon, anti-aliased ring of 8 dots, GDI text), per-monitor DPI aware; closed by
  `App::ui` on the second frame (`splash::close`, safe before the window exists).
- `src/winfit.rs` (#74) – the main window above the taskbar at start-up: eframe limits the initial
  size only to the monitor size, so with e.g. 150 % scaling 1400 × 850 reached under the taskbar
  and the bottom of menus could not be seen (a menu that "fits the window" gets no scroll bar).
  `fit_to_work_area` is called in the app creator in `main.rs` while the window is still hidden
  (eframe shows it after the first frame), for a normal start and for `--restore`; not for a
  restored maximized window (resizing it before it is shown would lose the maximized state), nor a
  zoomed / minimized one. Physical pixels: `GetWindowRect`, the work area of the nearest monitor,
  widened left / right / bottom by the invisible resize border (frame + padded border for the DPI,
  about 1 px more than what is invisible), then the pure, tested `fit` (move first, shrink only
  when larger) and `SetWindowPos`. The `extern` declarations must have the same types as those in
  `splash.rs` (`clashing_extern_declarations`).
- `src/icon.rs` – program icon drawn in code (`rgba(size)`, `ico(sizes)`); `build.rs` includes it
  with `#[path]` and embeds the .ico + version info with `winresource` (needs `rc.exe`).
- `src/fileassoc.rs` – Windows file association (.log / .lo_, HKCU only, raw advapi32 FFI):
  ProgID `RusTrace.LogFile`, `RegisteredApplications` → Settings page; `status()` reads
  `UserChoiceLatest\ProgId` / `UserChoiceLatest` / `UserChoice` (a user choice cannot be set by a
  program) only as the fallback. The decision is the pure `decide(user_choice, class_default,
  resolved_exe, current_exe)` (#64): the executable Windows starts (`AssocQueryStringW` with
  `ASSOCSTR_EXECUTABLE`, which follows the real choice – `UserChoice` can hold a stale ProgID while
  `UserChoiceLatest` has the current one) is compared with `current_exe()` (case-insensitive, quotes /
  `\\?\` prefix removed): same → `RusTrace`, another `rustrace*.exe` → `OtherCopy(path)`, anything
  else → `Other(friendly name via ASSOCSTR_FRIENDLYAPPNAME)`; without an executable `classify`
  (ProgID strings) decides as before. Test `register_and_unregister` uses its own HKCU key.

## Tests and benchmarks
- `cargo test` (223 tests: structured-log heuristic, offer flag, log definition proposal / preview / agreement with the built-in definitions (#79), Text only rule matches in the table export – precedence, HTML spans, Excel rich text, readable colors, cut cells (#83), rule colors only – no severity colors, off in older settings, saved (#82), column auto-fit on a double click / column widths of log definitions (#75), log set search (#77), saving log sets – paths to variables / file names / collisions / editing the text of a set file (#76), Windows Update (#81) and Zscaler tunnel (#72) log definitions, window placement above the taskbar (#74), rule sets – migration of the old rule list / binding / set files / built-in sets (#70), only highlighted rows filter (#71), rule severity – first rule wins / base kept / JSON key (#50), `--set` lookup by name / id / language and remote paths (#67), window title for none / one / several logs / log set (#65), default app state decided by the executable Windows starts (#64), settings of two running instances merged, interned-value tables = per-entry evaluation, narrowed search = full search, search cache, CMTrace attribute / date / thread helpers = the old code (#33), column filter AND / NOT / precedence / migration of old negations, also for the date column and the update restart state (#61), ReportingEvents.log definition / HRESULT cells (#63), update check failures – HTTP error kinds / retry delays / rate-limit headers / retry loop / check error texts (#60), console target / PowerShell pipe encoding (#62), empty standard columns of plain text hidden (#49), highlight rules import without duplicates / export of ticked rules (#51), Enter after search as you type (#47), IIS Win32 status texts (#43), numeric column filters (#42), table export scopes / cells / columns / cancel / CSV / XLSX / ZIP writer / statistics / sheet per file / JSONL / HTML / presets / `--export` (#32), MSI verbose log / header dates (#40), guides table / URLs / log set guides (#39), IIS column order with `*` (#41), follow end pause / resume (#37), rules window default width (#48), keyboard shortcut order (Shift+F3 / Shift+F2 not taken by F3 / F2, #46), log sets (set file parsing / translations / built-in sets, variables, loading priorities, file checks, remote computer names / variables / drive letters / share roots, network error codes, recent computers), HTTP status lookup / class fallback / lookup input parsing and ambiguity / cell values, status column keys of log definitions, command-line parsing (file association, all options, errors, `--restore`, language / time / regex checks, help text), overview buckets incremental = full / pixel runs, readable export with Δ, durations, match bits set / iterate, bookmark file id remap, update releases list / missed versions / check setting migration, merged logs (order by time, appended older rows, formats + rotated parts + re-read, single log unchanged, interleave), store copy_entry / split_off, raw lines of entries (all formats / encodings), filter (parallel = sequential, match bits), date column filter = text filter, updates (versions, release JSON, notes, sha256 file, ZIP, install, restore state), icon / .ico layout, search as you type threshold, status-bar position percentage, file association (registry in an own HKCU test key), search history, store drop_front / move to temp file, rotated parts (naming, merge on open, rotation while watching, replaced
  file), export segments by file, time range bounds, column filter syntax, parsers, chunked/ANSI/UTF-16 reading, log definitions (CBS, DISM, IIS,
  Exchange connectivity / CSV separator, choice by name/content, appending across refreshes), store (32-byte record, ISO ↔ ms, push /
  truncate / append, mapped temp file growing past 64 MB, interner), export incl. end-to-end and
  visible rows as highlighted rows, error codes, i18n completeness, config migration)
- Filter benchmark (ignored): `RUSTRACE_BENCH_FILE=<log> cargo test --release bench_filter --
  --ignored --nocapture` – loads with the built-in log definitions; date column filter as text vs
  ranges (dated logs), search `error 0x8007` and a search hitting extra columns
  (`RUSTRACE_BENCH_SEARCH2`, default `jdoe` = an IIS user) sequential vs parallel.
- Load phases (ignored): `RUSTRACE_BENCH_FILE=<log> cargo test --release bench_load_phases --
  --ignored --nocapture` – read, line ends, UTF-8 check, `parse_line`, `LogStore::push`, each on
  top of the previous ones (CMTrace / plain text).
- #33 before / after (release, the generated test logs, two runs each, Windows 11):

  | Log | Measure | Before | After |
  |---|---|---|---|
  | CMTrace 400 MB, 1.9 M entries | load (`bench_large_file`) | 4.43 / 4.60 s | 1.77 / 1.79 s |
  | | private bytes after load | 237–238 MB | 221 MB |
  | | search `error 0x8007` sequential / parallel | 144–169 / 65–79 ms | 102–103 / 44–52 ms |
  | | search `jdoe` (no hit) sequential / parallel | 144–178 / 82–97 ms | 90–93 / 42–46 ms |
  | IIS 100 MB, 0.8 M entries, 10 extra columns | load | 378–379 ms | 304–319 ms |
  | | private bytes | 153 MB | 137 MB |
  | | search `error 0x8007` sequential / parallel | 144–145 / 61–62 ms | 48 / 23–24 ms |
  | | search `jdoe` (201 560 hits) sequential / parallel | 137–144 / 78–92 ms | 44–47 / 21–25 ms |
  | CBS 100 MB, 1.0 M entries | load | 434–439 ms | 359–362 ms |
  | | private bytes | 161 MB | 145 MB |
  | | search sequential / parallel | 63–71 / 28–42 ms | 47–52 / 21–23 ms |

  Date column filter and random access unchanged. Narrowing and the cache are UI paths: on the
  400 MB log typing `0x800` → `0x8007` searched only the 54 379 previous matches (32 663 left)
  and Backspace back to `0x800` took the cached bits (54 379), the counts equal a full search.
- Benchmark (ignored test, Windows): `RUSTRACE_BENCH_FILE=<log> cargo test --release
  bench_large_file -- --ignored --nocapture` (`RUSTRACE_BENCH_MAPPED=1` = temp file); prints load /
  search / random access times and private bytes. A realistic 400 MB CMTrace log can be generated
  with a small script (random components, threads, messages, ~1 % multi-line).
- **Test logs**: `python scripts/gen_testlogs.py [--small-only]` creates `testlogs/` (in `.gitignore`,
  ~650 MB with the big ones, ~1 min) – CMTrace (UTF-8, UTF-8 BOM, UTF-16 LE, multi-line, unfinished
  last line), SMS format, plain ANSI 1250 / without timestamps, CBS, DISM, IIS (two `#Fields` sets,
  detection by content), Exchange Transport Connectivity (by name and by content), a rotation set with set modification times, big CMTrace 400 MB / CBS
  100 MB / IIS 100 MB; list in `testlogs/README.txt`. Use these for manual / GUI checks.
  `cargo test --release testlogs_overview -- --ignored --nocapture` loads all of them and prints
  format, encoding, files, entries, errors/warnings, dated entries and time.
- `cargo fmt` + `cargo clippy --all-targets --locked -- -D warnings` – the code is rustfmt-clean and
  clippy-clean; CI (`.github/workflows/ci.yml`, #20) fails otherwise. CI on every push to master and
  every PR: Windows job fmt / clippy / test / release build (exe as artifact), Linux job clippy /
  test. Formatting-only commits go into `.git-blame-ignore-revs`.

## Packaging and releases
- `scripts\package.ps1` → `dist\RusTrace-v<version>-windows-x64.exe` (7-Zip SFX) and `.zip` (same
  content, for extracting manually), each with a `.sha256`; both extract to
  `RusTrace\` with `rustrace.exe` + `lang\` + `logdef\` + `logsets\` + `LICENSE`. Needs 7-Zip.
- Releases: push tag `v<version>` (matching `Cargo.toml`) → GitHub Actions `release.yml` tests,
  builds, packages and creates a **draft** release; then publish it. Manual workflow run = artifact only.
  `scripts\release.ps1 <version> [-Publish] [-DryRun] [-NoWatch] [-Yes]` does all of it (checks,
  version bump, tests with config backup, commit, push, tag, wait, publish); the owner runs it
  himself to save tokens.
- CRT is linked statically via `.cargo/config.toml` (no VC++ redistributable needed).
- Line endings: `.gitattributes` forces LF for all text files (`* text=auto eol=lf`); write new
  files with LF. The release `.sha256` is written with LF so `sha256sum -c` works.

## Module details
- `src/merge.rs` – `LogSet` (several logs in one view by time), `interleave`, `apply_appended`.
- `src/parser.rs` – `LogSource::poll()` chunked incremental reading, encodings, format parsing,
  `read_line_ranges()` for original-line export. Dates stored as ISO `YYYY-MM-DD HH:MM:SS.mmm`,
  formatted for display by the UI (`format.date` in the language file).
- `src/store.rs` – `LogStore` / `EntryRef` (compact entries, text arena memory / mapped temp file,
  interner, `iso_to_ms` / `ms_to_iso`).
- `src/logdef.rs` – log definitions: `.def` parsing, loading/overrides, choice by name/content,
  `DefState::parse()` line → `LogEntry`, `Schema` / `Column` / `Role`.
- `src/filter.rs` – `FilterSpec` / `CellFilter` / `MatchBits`, sequential + parallel filter run.
- `src/colfilter.rs` – column filter syntax, `DateLayout`, `DateFilter` (date column as ranges).
- `src/export.rs` – pure export logic (range merging, time filter, date input parsing, last-N, output).
- `src/logset.rs` – log sets: `.set` parsing, loading, variables (`Vars`, `resolve`), file checks.
- `src/logsetsave.rs` – saving log sets: paths → `file` lines, file names, collisions, editing
  the text of a set file.
- `src/errcodes.rs` – error code detection/parsing/lookup.
- `src/httpstatus.rs` – HTTP status + IIS substatus descriptions, lookup input (`404.3`, `HTTP 500`).
- `src/update.rs` – update check / download / install / restart state; `src/http.rs` – WinHTTP GET.
- `src/excerpt.rs` – text of the message cell: first line, or an excerpt around a search match.
- `src/timefmt.rs` – durations for display (`format_duration`; Δ column, selection span).
- `src/i18n.rs` – language files, `t!()` macro, fallback, external language folders.
- `src/config.rs` – `Config`, `HighlightRule`, per-theme palettes, serde defaults/migration.
- `lang/*.lang` – built-in translations, embedded with `include_str!`.
- `logdef/*.def` – built-in log definitions, embedded with `include_str!` and shipped in `logdef\`.
- `logsets/*.set` – built-in log sets, embedded with `include_str!` and shipped in `logsets\`.
