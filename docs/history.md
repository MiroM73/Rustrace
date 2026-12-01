# RusTrace – history and open ideas

Notes for Claude, linked from `CLAUDE.md`.

## History (2026-10-23)
1. Initial viewer: parser, highlight rules, regex search, auto refresh (ms/s/min, pause).
2. Background chunked loading with progress; error code lookup.
3. All code translated to English; localization system (en/sk/cs/de, external .lang files).
4. Theme quick toggle + separate light/dark colors for rules and severity colors.
5. Export of highlighted rows with context (merging, two formats).
6. Export: since date/time filter + last N blocks.
7. Owner rewrote the history so that all commits are authored by him (Claude stays as
   `Co-Authored-By`); old hashes are gone.
8. Release packaging (7-Zip SFX), GitHub Actions release workflow, static CRT; first release v0.1.0
   (https://github.com/MiroM73/Rustrace/releases/tag/v0.1.0, published 2026-10-23).
9. Unlicense added, AI-authorship notice moved to the top of the README, CLAUDE.md committed.

## History (2026-10-24)
10. Ctrl + mouse wheel zoom: log text vs. whole UI depending on the pointer position.
11. Release v0.2.0 (zoom; LICENSE now shipped in the archive).
12. Export option "rows visible in the table" as the highlighted rows (context from the whole file).
13. Log definitions (owner's idea): `logdef\*.def` files, built-in IIS (W3C) / DISM / CBS,
    View → Log format, dynamic table columns, extra columns in search/rules/details/readable export.
14. Memory saving (owner's idea): measured first, then compact `LogStore`, text in a memory-mapped
    temp file for big logs (View menu setting, 💾 in the status bar), DX12 preferred on Windows.
15. Column filters: filter row under the headers, adapts to the columns of the open log type.
16. Time range filter (from – to) in the main view: `cfg.show_time_range`, `App::time_range` (ms),
    `export::parse_range_bound` (inclusive end fills up the missing day/hour/minute/second).
17. Merging of rotated logs (owner: only concatenation for now, also the dated history files,
    File column only for logs of several files) incl. rotation while watching.
18. Memory protection for long-watched logs: automatic move to the temp file + size limit that
    removes the oldest records (owner agreed to dropping old records from memory and view).
19. Release v0.3.0 (log definitions, memory saving, column filters, time range, rotated logs,
    memory limit); the release now also contains a plain ZIP next to the self-extracting .exe.
20. Test logs generator (`scripts/gen_testlogs.py`, `testlogs/` not in git) + `testlogs_overview`;
    it found that a `.lo_` opened directly was merged with itself – fixed (rotated parts opened
    directly are never merged).
21. Release v0.3.1 (bug fix: a rotated part opened directly was read twice).
22. Fix: a later w3c `#Fields:` header replaced the table columns, so rows of the first part lost
    their columns; now the first header replaces the default fields, later ones only add columns.
23. Horizontal scroll bar under the table for columns that do not fit (Shift + wheel too).
24. Log definitions: clear priority (user folder > next to exe > built-in) instead of file-name
    order, active definition with its file shown, warning when several match (owner's report).
25. Own definitions no longer replace predefined ones with the same file name (both offered),
    setting which groups are used, notice of new / changed predefined definitions after updates.
26. Release v0.4.0 (IIS columns fix, horizontal scroll bar, log definition priority / groups /
    update notice).

## History (2026-10-25)
27. GitHub workflow with issues + PRs started. #2: match count right after the search
    field.

## History (2026-10-26)
28. #1: a search match hidden in a long message → excerpt in the cell, highlighted and
    scrolled to in the details pane.
29. #13: Exchange Server Transport Connectivity log definition; w3c definitions got `separator`
    (comma-separated `#Fields:` and values, CSV quoting, `-` kept as a value).
30. Release v0.5.0 (#2 search match count, #1 search match in long messages, #13 Exchange
    Transport Connectivity log definition + w3c `separator`).
31. `scripts/release.ps1` – the owner makes releases himself (checks, version, tests, tag, publish).
32. #10 version in the window title, #7 Help → About, #5 search history (🕘 next to the search
    field, `cfg.search_history`, max 30), #9 default app for .log / .lo_ (`src/fileassoc.rs`).
33. Release v0.6.0 (#10, #7, #5, #9).
34. #6 high CPU: the AMD driver spun a core with wgpu → OpenGL renderer by default with wgpu
    fallback; fewer frames per auto refresh.
35. Release v0.6.1 (#6 high CPU fix).
36. #3: position of the selected row in the status bar (`📍 Row 25 / 100 (25 %)`, counted among
    the displayed rows `filtered`, tooltip = line in the file; `position_percent` rounds down).
37. #4: search as you type from `INSTANT_SEARCH_MIN_CHARS` (3) characters, the first match (from the
    top of `filtered`) is selected; shorter texts only after Enter / F3 / history / search component
    (`search_confirmed`, cleared by typing); before, every keystroke searched even 1 character.
38. #11: start-up splash (icon, name + version, "Starting…", rotating dots) until the main window
    shows; new program icon drawn in code, used for the window and embedded in the exe.
39. #15: update check (Help menu + automatic once a day, can be turned off), download + install of
    the release ZIP over the running program and restart with the same log and view.
40. Release v0.7.0 (#11 splash + icon, #15 updates). Verified end to end on the published release:
    0.7.0 started with RUSTRACE_UPDATE_AS_VERSION=0.6.0 updated itself and came back with the log,
    search and selected row; `rustrace.exe.old` was deleted by the new process.

## History (2026-10-27)
41. #19: `src/app.rs` (~4 450 lines) split into `src/app/` modules – a pure move of code, no
    behaviour change. Checked: the multiset of non-blank source lines is the same apart from module
    headers / visibility, 64 tests pass, clippy shows the same warnings as before, Xvfb screenshots
    of the main window from the old and new build are pixel-identical (except the clock in the
    status bar). Not run through `cargo fmt` on purpose (the code was not rustfmt-clean before and
    formatting would hide the move in the diff).
42. #20: CI workflow `ci.yml` (Windows: fmt, clippy -D warnings, tests, release build artifact;
    Linux: clippy, tests), the whole code formatted with `cargo fmt` in its own commit (listed in
    `.git-blame-ignore-revs`), the one clippy warning (test in `config.rs`) fixed, CI badge.
43. #16 search / filters of big logs in a background thread (parallel, cancelable,
    previous result stays visible), #17 date/time column filter compared as time ranges,
    #18 match count kept incrementally (`MatchBits`). Release v0.8.0.
44. #29 details pane Message | Raw line (byte range of every entry, read from the file on demand).
45. #21 several different logs merged into one view by time (`LogSet`), tabs still not wanted.
    Release v0.9.0 (#21, #29), published 2026-10-27.
46. #31 update check at every start (setting start / daily / never) and the notes of all missed
    releases in the update window. Release v0.9.1.
47. #22 bookmarks (Ctrl+F2, F2 / Shift+F2, notes, list window, filter, export criterion).
48. #25 several selected rows (Shift / Ctrl, Ctrl+A, copy messages / table / original lines,
    export selected rows).
49. #23 Δ time column (previous shown / previous of the log / reference row, long gaps colored).
50. #24 overview strip next to the scroll bar (errors, warnings, search, bookmarks; click to scroll).
51. Release v0.9.5 (#22 bookmarks, #25 several selected rows, #23 Δ time column, #24 overview
    strip).
52. #26 command-line arguments (`--line`, `--search` / `--regex` / `--case` / `--filter`,
    `--errors` / `--warnings`, `--from` / `--to`, `--tail` / `--no-follow`, `--merge`, `--lang`,
    `--help`, `--version`; own small parser in `src/cli.rs`, message box on Windows, `--restore`
    unchanged).
53. #28 HTTP / IIS status codes explained (details pane, tooltip of the status cells, Ctrl+E accepts
    `404.3` / `HTTP 500`; a plain 100–599 shows both meanings), driven by the new optional `.def`
    keys `http_status` / `http_substatus` / `win32_status` set in `iisweb.log.def`; descriptions
    `http.*` in all four languages (`src/httpstatus.rs`).
54. #27 (part 1) log sets: File → Open log set…, `.set` files (built-in application deployment /
    software updates / client installation / policy / Intune; own in `%APPDATA%\RusTrace\logsets`),
    names / descriptions translated in the set file, `%CCMLOGS%` from the client's registry, file
    check in a background thread, Open = merged view. Paths of the issue checked: ccmsetup logs
    in `%WINDIR%\ccmsetup\Logs`, IME logs in `%PROGRAMDATA%\Microsoft\IntuneManagementExtension\Logs`
    (+ `AppWorkload.log`, `AppActionProcessor.log`), `WindowsUpdate.log` left out (ETL since Win 10).
55. #27 (part 2) log sets on a remote computer: name / IP → admin shares (`%WINDIR%` =
    `\\pc\admin$`, `%PROGRAMDATA%` = `\\pc\c$\ProgramData`, drive letters → `\\pc\x$`), shares
    checked first with a 10 s timeout, translated messages (unreachable / no answer / access denied /
    share missing), recently used computers in the settings, UNC watching + rotation tested over
    `\\localhost\c$`. Not tested on a real remote ConfigMgr client.
56. Release v1.0.0 (#26 command line, #28 HTTP / IIS status codes, #27 log sets) – first version
    the owner considers complete for full everyday use.
57. Guides for real situations (`docs/guides/`, linked from the README): the first one, *An
    application deployment failed* (log set, errors only, error code explanation, Δ time,
    bookmarks, filter by application, MSI log, export, command line, table of typical codes),
    with annotated screenshots of v1.0.0 made on Xvfb from invented logs
    (`scripts/gen_guide_logs.py`, fixed seed). Found while taking them: a click on a row does not
    turn "Follow end" off (the view jumps to the end after a filter change), and the Export button
    is disabled while an automatic refresh read is pending (`busy` = `self.loading.is_some()`; on
    Xvfb with 6 merged logs it stayed disabled until the refresh was paused) – not fixed yet.
58. Second guide *Software updates do not install* (remote log set over `admin$`, CMTrace + CBS.log
    merged, column filters `ScanAgent|WUAHandler` and `!CSI`, time range around the deadline,
    highlight rule for the update ID / KB / CBS package, raw line, export of the visible rows,
    codes table for scan / install errors). `scripts/gen_guide_logs.py` now runs one generator per
    guide from `scripts/guide_logs/` (the first guide's logs are unchanged, checked by checksum).

## History (2026-10-28)
59. Guides 3 and 4: *A new ConfigMgr client does not register* (client installation log
    set with a rotated part, rows without a date, harmless MSI notes, regex milestones, time
    reference, bookmarks list, error code lookup) and *The management point / distribution point is
    not healthy* (IIS log: own log definition with the status columns first, 500 after 30 s,
    503.2 tooltip, column filter `!=2`, 401.1 + 1326, 404.3, regex search of slow requests);
    generators `scripts/guide_logs/client_install.py`, `iis_management_point.py`. Issues found
    while writing them: #40 MSI verbose log definition (rows at the top of a merged view, false
    errors), #41 IIS column order, #42 numeric column filters, #43 IIS Win32 status texts (the
    1326 / 50 texts in the IIS screenshots come from a temporary external `en.lang` override –
    without it the Linux build shows "Unknown code"; on Windows the system message is shown),
    #44 search highlight in all cells. Note: the screenshot build splits file names on `\` too
    (Windows-like names on Linux); log definitions match by `Path::file_name`, so on Linux the
    own IIS definition needed `detect` to be chosen – not an issue on Windows.
60. Guide 5 *The ConfigMgr client installation fails* (ccmsetup.log: 1618 then 1603 with the failed
    action and the error messages in the details pane, resizing the details pane; client.msi.log:
    misleading keyword errors, MSI highlight rules shipped as `docs/guides/rules/msi-verbose-log.json`,
    the first `Return value 3`, selection → Copy original lines / Explain code, WMI fix);
    generator `scripts/guide_logs/client_msi_1603.py`. Issues found: #46 Shift+F3 / Shift+F2 go
    forward (egui `consume_key` ignores extra Shift – NONE pattern checked first), #47 Enter after
    search-as-you-type skips the first match, #48 rules window columns cut off, #49 empty columns
    of plain text logs, #50 severity from highlight rules, #51 rules import duplicates / partial
    export.
61. #46 Shift+F3 / Shift+F2 went forward: egui `consume_key` matches modifiers with
    `matches_logically` (extra Shift / Alt ignored) and the `NONE` pattern was checked first, so it
    also took the Shift variant. New helper `consume_key_and_shifted` in `app/input.rs` consumes
    `Shift+key` first (F3 and F2), module note on the order rule, unit test (fails with the old
    order). Other `consume_key` calls reviewed: Ctrl+Shift+S has no Ctrl+S counterpart and is
    consumed first anyway; Ctrl is matched exactly, so F5 / Ctrl+F5 and F2 / Ctrl+F2 are fine;
    Ctrl+Shift+C does not produce egui's `Copy` event (egui-winit requires Ctrl only).
62. #48 Highlight rules window columns cut off: the table (name 150 px, pattern 300 px fields) was
    wider than the 1150 px default window, egui's floating scroll bars stayed hidden, so the
    ↑ ↓ 🗑 column (or On / Name) was cut off without any hint. Name 140 px / pattern 250 px with
    the full text in the tooltip, default width 1240 px limited to the main window (min. 600 px),
    solid scroll bar style, scroll offset reset on opening. Verified on Xvfb: 3 default + 3 MSI
    rules fully visible in a 1400 × 900 window (English and German), 1000 × 800 shows the
    horizontal bar and starts at the left; unit test for the width.
63. #37 Follow end paused while a row is selected: `cfg.auto_scroll` stays the user's setting, a
    runtime `Follow` pause (`app/follow.rs`) is set by every selection path above the last row and
    cleared by Esc (new: clears the selection), Ctrl+click on the only selected row, a click below
    the last row, the last row (End, click, ↓ / PgDn), scrolling to the bottom, the status bar
    button, the checkbox, reloading. Filter changes keep the selected row in view. Paused shown by
    the orange checkbox (first version changed the label to "(paused)", which moved the toolbar
    buttons under the pointer – a click meant for Info hit the checkbox), "(paused)" in the View
    menu and *⏸ Follow end paused* in the status bar. `SessionState::follow_paused` keeps it
    over an update restart. Verified on Xvfb with an appended client.msi.log: click on row 107 →
    paused, 40 appended rows do not scroll, Info off / on keeps row 107 centered, Esc → selection
    cleared and the view follows new rows, End on a row → follows, mouse wheel to the bottom →
    follows. Guides (client-install, client-msi-1603, failed-app-install) no longer tell users to
    untick Follow end.
64. #38 Export… disabled while an automatic refresh read was pending (with auto refresh on almost
    always – the guides told users to press Ctrl+P first). The button now waits only for a full
    read (`Loading::full` from `LogSet::has_read()`, which is now set for a single log too) with a
    spinner and "Reading the log…"; refresh reads do not block it because the export copies the
    rows, lines and file paths before its thread starts. Ctrl+P workaround removed from the
    failed-app-install and software-updates guides; unit test for `has_read` in
    `single_log_passes_through`.
65. Release v1.0.8 (#38 export during auto refresh, #37 Follow end paused by a selection, #46
    Shift+F3 / Shift+F2, #48 rules window width, guides 1–5). `release.ps1` must run under
    PowerShell 7 (`pwsh`): Windows PowerShell 5.1 strips the quotes of the `gh run list --jq`
    filter, so the "waiting for the workflow" step failed after the tag was pushed.
66. #41 Built-in IIS definition shows the status columns first: new `*` item in the `columns` key
    of log definitions (= all the other columns in field order, so no `#Fields:` field
    disappears); `iisweb.log.def` gets `columns = datetime sc-status sc-substatus sc-win32-status
    time-taken c-ip cs-username message *`. Users with an own copy get the "changed predefined
    definitions" notice. Tests for the default and a large `#Fields:` set, and for `columns`
    without `*` (unlisted columns hidden); the IIS guide's step 2 is now optional.
67. #39 Guides in the program: Help → Guides (📖 submenu, one entry per guide with a translated
    title, *All guides…* = the index, tooltip "opens the guide (in English) on GitHub"), About
    window row *Guides*, optional `guide = …` key of log sets (file name of `docs/guides` or a URL
    / path) shown as 📖 buttons next to the set – the built-in *Application deployment*,
    *Software updates* and *Client installation* (two guides) sets use it. One table
    (`src/guides.rs`); a failed open shows the link in the status bar. Tests for URLs / targets,
    the table against the files and the index, the guides of the built-in sets.
68. #40 Built-in definition for Windows Installer verbose logs (`msi.log.def`): new `header.date`
    / `header.date.format` keys (date from a header line, time of every line, rows without a time
    keep the previous one, midnight roll-over), `role.severity` with several columns; MSI rows of
    the *Client installation* set now stand between 08:02:58 and 08:07:20 instead of at the top;
    errors only for real failures (`Return value 3`, `Error NNNN.`, `returned actual error code`,
    `@@ERR:`, `is returning`, failed installation, `error status: [1-9]`), `Return value 2` =
    warning, the `Note: 1: 2205 / 2228 / 2262` lines and `error status: 0` stay Info. The error
    code lookup reads `error status: 1603`; `Error NNNN.` numbers are not looked up (MSI message
    ids ≠ Win32 codes). Guides client-install (steps 2, 3) and client-msi-1603 (step 4, 7)
    updated; their screenshots still show the old behaviour (noted in the text). Verified with
    the guide logs in the release build: merged view places the MSI rows at 08:02:58 …, Info off
    shows no MSI rows. Tests: MSI lines / dates / roll-over / severities, header date orders,
    own date format, session reset.
69. #32 part 1 – table export as CSV: File → Export table (CSV / Excel)… (Ctrl+Shift+E), row context
    menu → Export selected rows to CSV / Excel…; rows: whole log / shown / selected / bookmarked /
    highlighted with context (blocks); column checklist with order, remembered per log type,
    additional columns severity text, source path, highlight rule, bookmark note, error code
    explanation, raw lines, block; CSV separator (Windows list separator by default), UTF-8 BOM /
    UTF-8 / UTF-16 LE, header, ISO or UI dates, RFC 4180 quoting, formula-injection guard;
    background thread on the shared `Arc<LogStore>` with progress and cancel. Verified: unit tests
    (scopes, cells of every column, column choice, cancel, quoting / guard, separators, encodings);
    release build on the 400 MB test log: 1 896 613 rows → 258 MB CSV in ~3 s, UI responsive.
70. #32 part 2 – Excel (.xlsx): own minimal writer (streaming ZIP + inline-string worksheets, no
    `rust_xlsxwriter`, so no new dependency and no binary growth); typed cells (Excel dates with
    `yyyy-mm-dd hh:mm:ss.000`, numbers, Δ seconds `0.000`, text never a formula), bold frozen header
    with AutoFilter, column widths, split at 1 048 576 rows (`Log (2)` …), cells cut at 32 767
    characters with a notice, optional row colors of rules / severities (light theme). Verified:
    unit tests (ZIP read back by the updater's unzip, workbook parts, styles, split, truncation,
    escaping, column names, date serials); Excel 2016 via COM opens the sample and the 1.9 M-row
    export (two sheets, all rows, Double dates, AutoFilter, frozen header, colors); 135 MB in ~8 s.
71. #32 part 3 – Excel Summary sheet (version, export time, log type, files, entries, exported rows,
    search, severities, column filters, time range, counts, first / last time, data sheets, cut
    cells), Statistics sheet (errors / warnings per component, top 20 error codes with
    explanation, entries per hour) and optionally one data sheet per source file. Verified: unit
    tests (counts, sheet order Summary → Statistics → files, rows split by file); Excel 2016 via COM
    on the merged client-install guide logs: Summary 17 rows, Statistics with 0x80072EE7 × 16 and 4
    hours, five file sheets (incl. the rotated LocationServices.lo_) with AutoFilter.
72. #32 part 4 – JSON Lines and HTML report formats, saved presets of the export settings, open
    the file after the export / Open / Show in folder / Copy path of the last export, Copy as CSV
    / Copy for Excel of the selected rows (context menu), `--export <file>` on the command line
    (format by extension, the rows of `--errors` / `--warnings` / `--search --filter` / `--from` /
    `--to`, no window, console output, exit codes 0 / 1 / 2). Verified: unit tests (JSONL objects,
    HTML report, presets + old settings, format by extension, `run` for every format + cleanup on
    cancel, `--export` parsing, batch export of a CMTrace log with `--errors --to`); release build:
    HTML export with colors and a saved preset in the window, Copy for Excel of 35 selected rows
    (clipboard checked), `--export` of two merged logs to XLSX (opened by Excel) and of the 400 MB
    log with `--errors` (95 133 rows, ~5 s), unknown extension → exit code 1. Closes #32.
73. #42 Column filters compare numbers: `>n`, `>=n`, `<n`, `<=n` and inclusive ranges `a..b`
    (open bounds `500..`, `..10`), integers and decimals, combinable with `|` / `!` / `=exact`; a
    cell that is not a number never matches a number condition; the date/time column keeps its
    time ranges. Tooltip of the filter fields lists the syntax; IIS guide step 6 uses `>=10000`.
    Verified: unit tests for every operator, ranges, open bounds, decimals / signs, combinations,
    non-numeric cells and texts that only look like conditions; on the IIS guide log `>=10000` in
    *Time (ms)* matches exactly the 371 rows of the regex search (and equals an integer ≥ 10000
    check on all 23 970 rows).
74. #43 IIS Win32 status texts: own descriptions (en / sk / cs / de) for the `sc-win32-status`
    values typical for IIS / ConfigMgr web logs – 1, 50, 64, 121, 995, 1229, 1236, 1314, 1326, 1330,
    1331, 1385, 1909 and the SSPI codes 2148074252 / 2148074254 – worded for the IIS context (64 =
    the client closed the connection, 1326 = wrong password / broken secure channel of a computer
    account, 2148074254 = the anonymous first step of Negotiate). They are shown in the details pane
    and the cell tooltip on every OS (before: "Unknown code" outside Windows, the generic system
    message on Windows, which stays below the own text). Verified: unit test
    `errcodes::tests::iis_win32_status_codes` (own text first, for ten of the codes),
    `builtin_languages_are_complete`.
75. #44 Search matches highlighted in all table cells (component, thread, date/time, file, extra
    columns), not only in the Message cell, and in the column values of the details pane – a
    match in another column (IIS Client IP, Time (ms), CBS level …) is now visible, also on rows
    colored by severity. `App::search_spans` split off `text_spans`; cells without a match keep the
    plain label. Verified: release build on the IIS guide log, `--search 10.20.7.42 --filter`:
    every Client IP cell of the 55 rows and "Client IP: 10.20.7.42" in the details pane highlighted
    (screenshot); clippy / tests.
76. #47 Enter right after search as you type no longer skips the first match: the automatically
    selected first match is remembered (`TypedSearch`); the first Enter on it only confirms the
    search (adds it to the history), every further Enter / F3 moves on; F3, the arrows, a history
    entry, Shift+Enter, a `--search` on the command line or another selected row behave as
    before. Guide client-msi-1603 step 6: the warning note replaced. Verified: unit test
    `enter_after_typing_keeps_the_first_match`; release build driven by keystrokes on the guide's
    client.msi.log: type `Return value 3` → line 91, Enter → still line 91, Enter → line 92.
77. Release v1.1.6 – the minor number raised by the 8 issues done since v1.0.8 (#32 table export,
    #39 guides in Help, #40 MSI log definition, #41 IIS column order, #42 numeric column filters,
    #43 IIS Win32 status texts, #44 search highlight in all cells, #47 Enter after search as you
    type). `release.ps1 1.1.6 -Publish -Yes` under pwsh: tests, tag, GitHub build (~10 min),
    published with the .exe / .zip and their .sha256.
78. #57 README split: `README.md` (920 → ~110 lines) keeps the AI notice, description, guides,
    an "at a glance" list, download, building, a documentation table and the license; the rest moved
    unchanged to `docs/features.md` (bold feature titles became `##` headings, contents line; also
    start-up window / About, updates, default app, settings path), `docs/export.md`,
    `log-definitions.md`, `log-sets.md`, `languages.md`, `command-line.md`,
    `keyboard-shortcuts.md`, `source-layout.md`, `development.md` (tests, CI, test logs,
    benchmarks, build details), `releasing.md`; each starts with a summary and "← Back to README".
    Links fixed in the new docs, guides `failed-app-install.md` / `client-install.md`,
    `architecture.md`, `CLAUDE.md`; the program itself had no README section references.
    Verified: a script checked that every non-empty line of the old README is in the new files
    (except the reworded headings / links) and that every relative link and `#anchor` in README,
    `docs/*.md` and the guides resolves.
79. #51 Highlight rules import / export: Import… no longer appends duplicates – a rule with the
    same name and pattern is skipped (same settings) or updated in place (other colors, scope …,
    the On state of the existing rule kept); the window reports "N added, N updated, N already
    present (skipped)". Export… shows a checkbox per rule (all ticked, All / None) and writes only
    the ticked rules. Import from a URL (optional in the issue) not done. Verified: unit tests
    `importing_rules_twice_creates_no_duplicates` (the guide's msi-verbose-log.json twice →
    3 rules, newer colors → updated, dark colors filled), `exporting_ticked_rules_only`,
    `export_choice_moves_with_the_rule`; release build driven by clicks: importing the file twice
    → 3 added, then 0 added / 3 skipped, 6 rules; None + the three MSI rules ticked → the written
    JSON holds exactly those three (config.json backed up and restored).
80. #49 Plain text logs: the empty Component, Date / time and Thread columns are hidden – a log
    read by the built-in parser without values there shows only Line and Message (full width).
    Per view: in a merged view a column stays when any log fills it; recomputed for appended rows
    only (a value makes the column appear); log definitions (incl. MSI) and CMTrace unchanged.
    View → Columns menu (optional) not done. Verified: unit tests
    `empty_standard_columns_are_hidden`, `filled_columns_of_plain_text_and_cmtrace` (a real
    plain text file, plain text merged with a CMTrace log, appended rows); release build
    screenshots: a 5-line free-text `test.log` → Line + Message only; `test.log` + AppEnforce.log
    → File, Message, Component, Date / time, Thread; client.msi.log → Date / time, MSI,
    Process:thread, Message as before.
81. Release notes of v1.1.6 written on GitHub (it had only the generated "Full Changelog" link):
    What's new (#32, #40, #42, #39), What's changed (#41, #43, #44), What's fixed (#47), Removed.
    From now on every release gets such notes (rule in `CLAUDE.md` → Commands).
82. Release v1.1.9 (#57 README split, #51 highlight rules import without duplicates / export of
    ticked rules, #49 empty plain-text columns hidden). `release.ps1 1.1.9 -Publish -Yes` under
    pwsh: tests, tag, GitHub build, published with the .exe / .zip and their .sha256; release notes
    (What's new / changed / fixed / removed) set with `gh release edit`.
83. Settings shared by running instances: a settings change in one window shows up in the other
    running RusTrace windows within ~1 s (`app/sync.rs`). The settings file is written atomically
    (temporary file + rename), a watcher thread checks its time / size every second, changes are
    merged per top-level setting against the file as last read / written (`config::merge_settings`,
    so a window never overwrites settings it did not change) and applied with their side effects
    (theme, UI zoom – egui applies it one frame later, so `handle_zoom` compares with the zoom of
    the previous frame –, language, rules, overview, follow end, memory limit, log definitions,
    re-read for keyword severity / rotated parts / definition sources). Unit test
    `settings_of_two_instances_are_merged`. Verified with two release instances driven by a
    script (config.json backed up / restored): an external atomic write of `theme = dark` turned
    both dark; Ctrl+P + Ctrl+= in A saved `auto_refresh = false`, `ui_zoom = 1.1` and kept the
    dark theme, B did not revert them; Ctrl+P in B then wrote `auto_refresh = true` (B had taken
    over A's pause); no temporary files left. Built with rustc 1.99.1 (egui 0.37 needs ≥ 1.95).
84. #62 Console messages through a PowerShell pipe (port of MMPortLens#40): `src/console.rs`
    writes the text in the console code page when the output is a pipe read by Windows
    PowerShell / PowerShell 7 (before, UTF-8 bytes were decoded as OEM 852 / 437: `ý` → `├╜`);
    a console, a file or a bash pipe unchanged. `attach_console` moved there from `batch.rs`.
    Verified: unit tests (decision table, PowerShell names, parent in the process list, 852 / 437
    encoding); release build under `powershell.exe` 5.1 and `pwsh` 7 with code page 852:
    `rustrace t.log --lang sk --export out.csv 2>&1 | Out-String` equals `Exportovaných 1
    riadkov do out.csv`.
85. #60 Update check: transient GitHub errors retried and explained (port of MMPortLens#26):
    typed `HttpError` with rate-limit headers, `http::retry` (502 / 503 / 504, WinHTTP timeouts:
    waits 2, 5, 10 s, `Retry-After` up to 30 s), `CheckError` with translated texts that keep the
    raw code, a "GitHub status page" link for 5xx, a transient failure of the automatic check not
    counted as done; `RUSTRACE_UPDATE_URL` for testing. Verified: 5 unit tests + the ignored
    network test `real_http_errors` (httpbin.org 404 / 503 with 3 retries, GitHub 404 with
    rate-limit headers, `name.invalid` = network); release build with
    `RUSTRACE_UPDATE_URL=https://httpbin.org/status/503`: the automatic check at start left
    `update_last_check` unchanged after exit, Help → Check for updates showed "GitHub is
    temporarily unavailable (HTTP 503). Try again later." with the status page link after ~17 s
    (config.json backed up and restored).
86. #59 `release.ps1` under Windows PowerShell 5.1: the workflow run of the new tag is found by
    filtering the `gh run list --json databaseId,headBranch` output in PowerShell (`Select-RunId`)
    instead of `--jq` with a quoted string, which 5.1 passed to gh without the quotes (port of
    MMPortLens#25). Verified: `Select-RunId` extracted from the script and run on the real run list
    under `powershell.exe` 5.1 and `pwsh` 7.6: v1.1.9 → its run id, a missing tag / empty output →
    nothing, a one-element array → its id; the script parses without errors in both.
87. #63 Windows Update `ReportingEvents.log`: built-in `reportingevents.log.def` – the pattern of
    the issue adjusted to the real file (UTF-16 LE, 13 tab-separated fields, event names such as
    `175 [(null)]`, empty category / message, HRESULT in hex without `0x`, status
    Success / Failure / Unknown): Failure = error, `_CANCELED]` = warning; new log definition key
    `hresult` (column with an HRESULT, explained like an error code in the details pane and the
    cell tooltip). Verified: unit tests `reporting_events_log` (4 real-form lines incl. `(null)`,
    a `-0500` offset, a missing correlation vector) and the HRESULT cell parser; release build on a
    copy of this PC's ReportingEvents.log (~1030 lines) with `--errors`: detected by name, 9 Failure
    rows (`182 [AGENT_INSTALLING_FAILED]`, `80073d02` / `8024200b`), the details pane explains
    `0x80073D02` ("The package could not be installed because resources it modifies are currently
    in use."); the new-definitions notice lists it.
88. #61 Column filters: AND (`&`) and per-term NOT (`!`) (port of MMPortLens#35): precedence
    `!` > `&` > `|`; a filter is OR groups of AND terms; single plain terms still merged into one
    regex (no slowdown of the usual `a|b`); the date column keeps comparing time ranges with the
    new structure. A leading `!` now negates one term (`!a|b` = (not a) or b, before: neither) –
    `migrate_v1` rewrites the column filters of the update-restart state of an older version
    (`filter_syntax` field). RusTrace has no `/regex/` terms, number `a-b` ranges or address
    alternatives in column filters, and highlight rules do not use this syntax, so those parts of
    the MMPortLens change were not needed. Tooltip `filter.tip` in all four languages. Verified:
    ported unit tests (syntax, numbers, AND / NOT / precedence, migration), date filter =
    text filter for AND / NOT inputs, session state of an older version migrated (`!x|y` →
    `!x&!y`); release build on the copy of ReportingEvents.log: Status column filter
    `!Success&!Unknown` → exactly the 9 Failure rows.
89. #33 Search and load optimizations, same results (baseline and after: `docs/architecture.md`
    → Tests and benchmarks): (1) search / column filters of component, thread and extra columns
    evaluated once per interned value in full runs (IIS search 145 → 48 ms sequential); (2) a
    typed plain-text search that extends the previous one searches only the previous matches;
    (3) the match bits of the last 5 searches are reused while the data is unchanged (no filter
    mode); (4) `filtered` as `Vec<u32>`; (5) CMTrace parsing: attributes in one pass, date / thread
    without temporary strings, UTF-8 chunks validated once and not copied – 400 MB load 4.4 →
    1.8 s, ~16 MB less private memory. `bench_filter` now loads with the log definitions and
    measures a search hitting extra columns; new `bench_load_phases`. Verified: equivalence
    tests for 1, 2, 3 and 5; 154 tests (155 with the shared settings), fmt, clippy; release build on the 400 MB log: `0x800`
    54 379 matches, `0x8007` 32 663 (narrowed), Backspace 54 379 (cache), filter mode "Shown
    32663 of 1899482" – the counts equal an independent count of the file.
    `docs/history.md` "Possible further memory work": the `Vec<u32>` item is done.
90. Release v1.2.0 (#62, #60, #59, #63, #61, #33 and the shared settings between instances; the
    minor number raised for the changed meaning of a leading `!` in column filters). origin/master
    had the shared-settings commit, so the work was merged (doc conflicts only). `release.ps1 1.2.0
    -Publish -Yes` under pwsh: tests, tag, GitHub build watched to the end (the `Select-RunId` of
    #59 found the run), published with the .exe / .zip and their .sha256; release notes (What's
    new / changed / fixed / removed) set with `gh release edit`.
91. #64 Default app window: `.log` showed *opened by another program (RusTrace)* although RusTrace was
    the default. On the owner's PC `UserChoice\ProgId` held a stale `AppX…` ProgID while
    `UserChoiceLatest\ProgId` was `RusTrace.LogFile`, so judging by ProgID strings was unreliable.
    The state is now decided by the executable Windows starts (`decide`, `ASSOCSTR_EXECUTABLE`) with
    a new *another copy of RusTrace* state; the ProgID check is only the fallback. The original
    orange state could not be reproduced live (the registry had been repaired since the report);
    covered by the unit test `decide_trusts_the_resolved_program` with the real values.
92. #65 Window title with the path of the log. First version (owner decision A + C) put the file
    name first and the folder after it; after seeing it the owner asked for the program name and
    version first, then the **full path** of the log (the file name only as a part of the path),
    or the file names `a.log + b.log` when several logs are open (`RusTrace 1.1.9 –
    F:\Logs\iis\u_ex261023.log`); the folder variant was dropped. Then the owner asked for the log
    set name and the number of logs back, in a readable bracket before the list of names:
    `RusTrace 1.1.9 – [Client install / 3 logs] a.log + b.log + c.log` (without a set `[3 logs]`).
    The title does not follow the selection. In a merged view the status bar shows the full path of the selected
    row's log instead of "N logs merged". Pure `window_title` + test; checked in the running
    program (single / several / none); the status bar path was not clicked through.
93. Release v1.2.1 (#64 default app window state, #65 window title with the path of the log). The
    branch `issues-64-65` was started from a master that was behind origin/master (v1.2.0 was
    already released), so master was fast-forwarded first and the branch merged (doc conflicts only).
    `release.ps1 1.2.1 -Publish -Yes` under pwsh: tests, tag, GitHub build watched to the end,
    published with the .exe / .zip and their .sha256; release notes set with `gh release edit`.

94. #67 `--set <NAME|FILE.set>` (+ `--computer <PC>`, the remote computer of the window): opens a log
    set from the command line (`src/setcli.rs`). FILEs are added to the set, `--line` is rejected,
    `--export` and the view options work. Only `--computer` was added from the issue's "consider
    `--set-var`" (generic variables not done). Checked with headless `--export` on a temp `.set`
    (merged by time, missing log → exit 2 with the list, unknown set, `--line`); the window start
    with `--set` was not clicked through.

95. #50 Highlight rules can set the severity of matching rows (combo *Severity* in the rules
    window; JSON key `severity`). Open question of the issue decided as suggested: it applies to all
    logs (CMTrace, definitions, plain text) because the rule is explicit user intent; documented
    in `docs/features.md`. Implemented as `base` + effective severity in the store (no change in
    record size), applied by the reader thread, re-applied on the UI thread when rules change.
    Checked with headless `--export --errors` on a plain log with `0 errors` → Info and
    `exit code [1-9]\d*` → Error rules (exactly the real failures remain; a keyword-only line
    stays an error), and the window starts with such a rule in the settings; the combo and the
    live re-apply of an edited rule were not clicked through. No timing was measured on the 400 MB
    log (nothing runs without a severity rule).
96. Release v1.3.0 (#50 severity set by highlight rules, #67 `--set` / `--computer`). Done at the owner's request by Claude with `release.ps1 1.3.0 -Publish -Yes` under pwsh; release notes set with `gh release edit`.

97. #68 Highlight rules is its own OS window (new `app/native_window.rs`: `ToolWindow` / `ToolSpec`,
    `Config::separate_windows` = *View → Open windows separately*, `Config::rules_window` geometry;
    old config files load unchanged). Verified: `cargo test` (the geometry and open / close logic
    of `ToolWindow`), clippy, rustfmt. The dragging to a second monitor and the restart
    persistence were not clicked through.
98. #69 All the other windows use `ToolWindow` too (Colors, Bookmarks, Export, Table export, Log sets,
    Error code lookup, Keyboard shortcuts, About, File association, Update, Log definition update
    notice). New helper `App::show_tool`; `Config::rules_window` became `Config::windows` (map by
    window key; the #68 field was never released). `show_*` flags became `ToolWindow` fields
    (`*_win`). Verified: `cargo test`, clippy, rustfmt; an automated Ctrl+H smoke test did not show
    the window (keystroke probably not delivered), so the windows were not clicked through – default
    sizes of the formerly self-sizing windows are guesses.
99. Release v1.4.0 (#68, #69 windows open as their own OS windows). Done at the owner's request by the owner with `release.ps1`; release notes set by Claude with `gh release edit`.
100. #71 *Only highlighted rows* filter (toolbar 🖍 Highlighted / View menu): `FilterSpec::rules` + `RuleMatcher` in `filter.rs`, replaces the severity toggles while on; kept by the update restart. Test `rules_filter_ignores_severity_toggles`. Next: rule sets (#70), then "only the active set".
101. #70 Highlight rule sets: `Config::rule_sets` (nested, migration of the old flat list into "Default"), switch / binding to log definitions (`RuleSet::is_active`, `App::rules_for_open_logs`), new / rename / duplicate / delete, import / export of set files (`src/rulesets.rs`, `.rules`), 3 built-in sets (`rulesets/`, embedded only), rule set bar in `dialogs/ruleset.rs`. `--export` honours the binding. Not looked at by eye in the running window (only started with the migrated settings). Follow-up (owner's GUI check): the 🔗 binding menu stays open while ticking (`CloseOnClickOutside`); `to_value` also writes the legacy `rules` key for older versions; the severity rules of a newly bound set are applied on the reader thread (measured 0.2 s / 965 k entries, 0.4 s / 1.9 M; was a UI-thread pass + filter restart). Ideas left: select a single rule / set for the #71 filter, ship `rulesets/` next to the exe.
102. Release v1.5.0 (#70 highlight rule sets, #71 only highlighted rows). Published by Claude at the owner's request with `release.ps1 1.5.0 -Publish -Yes`; release notes set with `gh release edit`.
103. #80 Linux CI repaired: since #69 the `App::assoc_win` field was unused outside Windows and
    clippy failed with `dead_code`; it is now `#[cfg(windows)]` like `App::assoc`. Verified: clippy
    and tests on Windows; in WSL Ubuntu with a temporary Rust 1.100.0 (the version of the failing
    CI run) Linux clippy and tests (170 passed, 6 ignored). The GitHub workflow itself runs after
    the push.
104. #74 View menu cut off on a small display (*Log format* and *Language* unreachable). Two
    causes, two commits; the owner chose both solutions. (a) A window lower than a menu: the
    contents of File, View, Help and their submenus scroll when they do not fit
    (`scrolled_menu` in `app/menu.rs`; chosen over restructuring the menu). (b) The case of the
    issue screenshot: the window opened reaching under the taskbar, where the menu still "fits" the
    window – the new `src/winfit.rs` places the window above the taskbar at start-up. Verified in
    the release build on 2560×1440 at 100 %: menus in windows 1000×520 / 1000×300 / 1200×900;
    window placement for a normal start and for `--restore` states under the taskbar, larger than
    the screen, off the right edge, fitting, snapped left and maximized (the 1 px window border
    may still touch the taskbar), and the issue's case through the start-up path: the View menu is
    complete above the taskbar. Not tried on a really scaled display (125 / 150 %).
105. #81 Built-in `wu.log.def` for the text log of `Get-WindowsUpdateLog`, from the definition in
    the issue with changes found on a real log (47 364 lines, created from this PC's traces): no
    `wu*.log` pattern (it takes ConfigMgr's `WUAHandler.log`); severity only from `*FAILED*` and
    failure HRESULTs (the issue's `error` / `failed` words also match about a thousand normal
    lines such as "… and error 0"); the date accepts the separators of other regional settings;
    the bare code of `*FAILED* [8…]` is explained (`hresult`); the TID group is named `thread`, so
    its header is "TID". Verified: unit test `windows_update_log`; release build `--export` on
    the real log: all 47 364 rows, 2879 errors (= the `*FAILED*` lines), 29 warnings.
106. #72 Built-in `zsatunnel.log.def` (Zscaler Client Connector), from the definition in the issue:
    process and thread id in two columns (`role.thread = process thread` would have merged them),
    no `*.log.*` pattern (older logs are zipped). The layout agrees with example lines published
    for other logs of the client; no vendor sample of a tunnel log was found, so the test logs are
    synthetic. Verified: unit test `zscaler_tunnel_log`, release build `--export` on the generated
    logs. `gen_testlogs.py` writes `windowsupdate/` and `zscaler/` for #81 / #72. Neither
    definition was looked at in the running window.
107. #78 *Save as new set* in the Highlight rules window. Decided with the owner: the original set
    goes back to its state at the opening of the window (unlike *Duplicate*), the button is enabled
    only after its rules changed, the name is asked for, the new set goes before the original.
    `rulesets::Baseline`; tests `saving_as_a_new_set_restores_the_original`,
    `baseline_follows_rename_and_delete`; looked at in the running window with *Open windows
    separately* off.
108. #76 *File → Save as log set…*: the logs of a merged view become an own set (name,
   description, `file` lines). Decided with the owner: paths are written with variables (admin
   share paths as drive paths), and an existing set of that name is overwritten only on request,
   else another name. `src/logsetsave.rs` + tests (198 in all); looked at in the running window
   with *Open windows separately* off (save, prefill, overwrite keeps a `guide` line). Follow-up:
   a taken file name of a differently named set gets a number instead of offering Overwrite;
   checked as a separate window too (`%WINDIR%` line, save), where the name field did not get
   the focus on opening – fixed.
109. #77 Description of log sets and looking them up. The `.set` format already had `description`
   and the window showed it; new: the description is entered when a set is saved (#76), and,
   decided with the owner, the Open log set window lists all sets with descriptions and a search
   field (instead of the combo box) and edits the name / description of own sets (no deleting).
   Test `logset::tests::search`; looked at in the running window with *Open windows separately*
   off (search, edit of a translated set, taken name), later also as a separate window (search
   field focus fixed there, edit form at 700 × 400).
110. #75 Column auto-fit and column widths per log definition. Decided with the owner: widths are
   set with a `width.<column>` key in the `.def` file (nothing saved from the UI), a fitted column
   is at most about as wide as the table, and the built-in definitions get widths. Double click on
   a separator fits the column to the header and the visible rows (egui_extras' own double click
   never fires – wrong id – so `app/autofit.rs` reads it). Tests: auto-fit in a headless table
   (grow, shrink, maximum), `column_widths`, `builtin_column_widths_have_columns` (202 in all);
   looked at in the running window (IIS, DISM, Exchange, wu.log, Zscaler, MSI, CMTrace).
   Follow-up decided with the owner: the notice about changed predefined definitions ignores
   `width.` keys (every upgrading user would have got a list of them), and its Before / Now / Your
   copy values no longer sit lower than the key names; looked at with test configs (widths only =
   no window; other changes, with and without an own copy).
111. #82 *🎨 Rule colors only* (toolbar after Errors / View menu, remembered): rows colored only
   by the highlight rules – no severity colors in the table, overview strip, details pane and
   table export, Info / Warnings / Errors greyed out and not filtering; *🖍 Highlighted* renamed
   to *Only highlighted*, both independent. Decided with the owner: the other filters still
   apply; `--errors` / `--warnings` switch the mode off for that window without saving;
   `--export` follows the saved mode for colors only; a View menu item as well. Test
   `rule_colors_only_removes_the_severity_colors`; GUI check with test settings (both modes,
   restore, restart, `--errors`) and HTML / Excel export colors with the mode on and off.
112. #83 *Text only* rules color the matched text in the Excel and HTML table export too (message
   column, with **Export with colors**). Decided with the owner: Excel cannot color the background
   of a part of a cell, so there the match is bold in the rule's background color (made readable);
   HTML has the exact colors. Tests `marks_of_text_only_rules`, `text_only_matches_are_colored`,
   `text_only_matches_are_bold_and_readable`, `match_colors_are_readable`, `marks_of_a_cut_cell`
   (208 in all). Checked in Excel 2016 via COM – this found that runs after a formatted one lose
   the cell style – and with a release `--export` of a test log (HTML, XLSX, CSV) with temporary
   settings.
113. Release v1.6.0 (#72, #74, #75, #76, #77, #78, #80, #81, #82, #83). Published by Claude at the
   owner's request: `release.ps1 1.6.0 -Yes` (draft), then the release notes and the publishing in
   one `gh release edit`.
114. #79 step 1 (the issue stays open): unknown structured logs – `unknown::looks_structured`,
   `unknown_format` flag of the parser, info bar *Create definition…* / *Not now* that writes a
   prefilled template `.log.def` and opens it. Steps 2 (generator with live preview) and 3
   (*Don't ask* in the config) are not done. "Follow mode" of the issue is not treated specially:
   *Follow end* is on by default, so excluding it would hide the bar almost always.
115. #79 step 2 (the issue stays open): *Create definition…* opens the generator `defgen.rs` +
   `dialogs/defgen.rs` – proposal from the first lines (W3C, delimited, regex with date / UTC
   offset / bracket fields / severity), editor with live preview, *Save and use* (writes, reloads
   the definitions, reads the log with the new one); also View → Log format → *Create log
   definition from this file…*. The template file of step 1 is gone. Only *Don't ask* (step 3) is
   left. Not clicked through in the running GUI (starting the app from the shell was refused in
   this session) – verified by the unit tests only.
116. #79 step 3: *Don't ask for this file* / *for <mask>* on the info bar, saved in
   `Config::unknown_ignore` (`unknown::ignored`, unit-tested). Not clicked through in the GUI.
117. Release v1.7.0 (#79). Version bump by `release.ps1 1.7.0`; release notes set with
   `gh release edit v1.7.0 --notes-file`.

## Ideas not done yet (offered by the owner)
- `--set "<name>"` command-line option for log sets (#27): would need the set loading, the file
  check (and for a remote computer its timeout) before the window starts – not done for now.


## Possible further memory work (not done)
- The "original lines" export reads the whole log file into memory (`read_line_ranges`), a
  temporary peak of ~2× the file size while exporting; could stream the file instead.
