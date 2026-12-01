# RusTrace – project memory for Claude

## Working with the owner
- The owner (Miroslav, GitHub `MiroM73`) talks to Claude in **Slovak, informal "ty" form**. Answer in Slovak.
- Everything inside the repository is in **English**: code, comments, README, commit messages.
- After every finished change: run the tests, verify the behaviour, update the user documentation
  (`README.md` is only a short overview – feature details go into the documents it links in `docs/`:
  `features.md`, `export.md`, `log-definitions.md`, `log-sets.md`, `languages.md`,
  `command-line.md`, `keyboard-shortcuts.md`, `source-layout.md`, `development.md`,
  `releasing.md`), and make a commit with a **detailed English commit message** (what changed, why, how it was verified).
- **Close issues from the commit:** the commit message of a change that finishes an issue ends with a
  line `Closes #N` (one per issue: `Closes #12`, `Closes #13`) – GitHub then closes the issue by itself
  when the commit reaches `master` (after the owner's push). `(#N)` in the subject line is only a
  link and does **not** close anything. Use `Refs #N` for a commit that only partly solves an issue.
  Never close issues by hand with `gh issue close` for work that is committed.
- The **first block of the README** states that everything (code, logic, architecture, UI design,
  translations, tests, scripts, docs) was created by Claude (Claude Opus 5.5, `claude-opus-5-5`,
  Anthropic) and the owner only specified requirements. Keep it at the top when editing the README.
- License: **the Unlicense** (public domain, `LICENSE`, `license = "Unlicense"` in Cargo.toml).
  `LICENSE` is also shipped in the release archive.
- This file (`CLAUDE.md`) and `docs/` are committed in the repository.
- Do not push or rewrite published history without asking.

## What the application is
A native desktop log viewer in Rust (eframe/egui 0.37) modelled on **CMTrace** from Microsoft
SCCM / ConfigMgr. Single self-contained executable; main target is Windows. User-facing details
are in `docs/features.md` and the other documents linked from `README.md`.

- **`docs/architecture.md`** – how every feature works inside. Read the section of a feature
  before changing it, and update it with the change.
- **`docs/history.md`** – what was done when (add a line per issue / release), open ideas of the
  owner, possible further memory work.

Feature index (file → section of `docs/architecture.md`):
- Formats, encodings, chunked background reading – `src/parser.rs` → Formats, Reading
- Log definitions (`.def`, W3C, groups, update notice, `header.date` for MSI logs #40, `columns` `*` #41, ReportingEvents.log + `hresult` key #63, `wu.log.def` #81, `zsatunnel.log.def` #72) –
  `src/logdef.rs`, `app/logdefs.rs` → Log definitions
- Highlight rule sets (#70, nested in `Config::rule_sets`, binding to log definitions, `.rules` files, built-in `rulesets/`, save as new set #78) –
  `src/config.rs`, `src/rulesets.rs`, `app/dialogs/ruleset.rs`, `app/filter.rs` → Highlight rules / Rule sets
- Unknown structured logs → offer to create a definition (#79) and the generator with live preview – `src/unknown.rs`, `src/defgen.rs`, `app/unknowndef.rs`, `dialogs/defgen.rs`, `parser.rs` → Log definitions
- Several logs merged by time – `src/merge.rs` → Merged logs
- Log sets (File → Open / Save as log set, `.set` files, variables, remote computer) – `src/logset.rs`,
  `src/logsetsave.rs`, `dialogs/logsets.rs`, `dialogs/savelogset.rs` → Log sets
- Rule colors only mode (#82, `Config::rule_colors_only`, `App::rule_colors_only`) – `app/filter.rs`,
  `app/table.rs`, `app/strip.rs`, `app/details.rs` → Filtering
- Rotated parts, rotation while watching – `src/parser.rs` → Rotated logs
- Compact store, temp file, memory limit – `src/store.rs`, `app/loading.rs` → Compact storage, Memory limits
- Details pane message / raw line – `app/details.rs` → Raw line
- Renderer (glow, wgpu fallback), repaint rules – `src/main.rs` → Renderer and refresh frames
- Search, filters, background re-filter, date column filter, column filter AND / NOT (#61),
  interned-value tables / narrowing / search cache / `u32` rows (#33) – `src/filter.rs`, `src/colfilter.rs`, `app/filter.rs` → Filtering
- Table, horizontal scrolling, column filters, empty plain-text columns hidden (#49) – `app/table.rs`, `app/loading.rs` → Table
- Column auto-fit on double click, `width.<column>` of log definitions (#75) – `app/autofit.rs`,
  `app/table.rs`, `src/logdef.rs` → Table, Log definitions
- Overview strip – `src/overview.rs`, `app/strip.rs` → Overview strip
- Δ time column – `app/delta.rs` → Delta column
- Several selected rows, copying – `app/selection.rs` → Selection
- Bookmarks – `app/bookmarks.rs`, `dialogs/bookmarks.rs` → Bookmarks
- Follow end paused while a row is selected (#37) – `app/follow.rs` → UI basics
- Window title with the path of the log, selected row's log path in the status bar (#65) – `app/title.rs`, `app/statusbar.rs` → UI basics
- Error codes, HTTP / IIS status codes (#28) – `src/errcodes.rs`, `src/httpstatus.rs`, `app/details.rs`,
  `dialogs/lookup.rs` → Table (error code lookup, HTTP / IIS status codes), Log definitions
- Export with context – `src/export.rs`, `dialogs/export.rs` → Export
- Table export CSV / Excel (#32), *Text only* rule colors in Excel / HTML (#83) – `src/tabexport/`, `app/tabexport.rs`, `dialogs/tabexport.rs` → Table export
- Updates, retry / explained failures (#60) – `src/update.rs`, `src/http.rs`, `dialogs/update.rs` → Updates
- Guides in Help → Guides, About, log sets (#39) – `src/guides.rs`, `app/menu.rs` → Guides
- Languages, settings – `src/i18n.rs`, `src/config.rs` → Localization and settings
- Command-line arguments, console encoding (#62) – `src/cli.rs`, `src/console.rs`, `app/cli.rs`, `src/main.rs` → Command line; `--export` – `src/batch.rs` → Table export

## Code layout
- `src/main.rs` – window start-up, command line (parsed by `src/cli.rs`), renderer choice,
  start-up splash.
- `src/splash.rs`, `src/icon.rs`, `build.rs`, `src/fileassoc.rs`, `src/winfit.rs` (window above
  the taskbar at start-up) – Windows-specific parts (details: `docs/architecture.md` → Windows
  modules).
- `src/app/` – the whole UI (`App`), split by area (#19): `mod.rs` holds the `App` struct, its
  helper types/consts, `App::new` and the frame loop; every other file is an `impl App` block for
  one area. Conventions: each submodule starts with `use crate::app::*;` (gets the parent's
  imports, private types and consts – child modules may use private items of their ancestors);
  methods used outside their own file are `pub(in crate::app) fn`; shared free helpers are
  `pub(in crate::app)` and glob-imported in `mod.rs` (`use table::*;` …). A new window →
  `dialogs/<name>.rs` + `mod <name>;` in `dialogs/mod.rs`; keep files under ~800 lines.
- `src/parser.rs` – `LogSource::poll()` chunked incremental reading, encodings, format parsing,
  raw lines. Dates stored as ISO `YYYY-MM-DD HH:MM:SS.mmm`, formatted for display by the UI
  (`format.date` in the language file).
- `src/store.rs` – `LogStore` / `EntryRef` (compact entries, text arena, interner, ISO ↔ ms).
- `src/merge.rs` – `LogSet`, `interleave`, `apply_appended`.
- `src/logdef.rs` – log definitions, `Schema` / `Column` / `ColumnKind` / `Role`.
- `src/logset.rs` – log sets: `.set` parsing / loading, path variables (local / remote), share and file checks.
- `src/logsetsave.rs` – saving log sets (paths → variables, collisions, editing `.set` text).
- `src/filter.rs` – `FilterSpec` / `CellFilter` / `MatchBits`; `src/colfilter.rs` – column filter syntax.
- `src/export.rs` – pure export logic; `src/overview.rs` – overview strip buckets;
  `src/timefmt.rs` – durations; `src/excerpt.rs` – message cell text; `src/errcodes.rs` – error codes;
  `src/httpstatus.rs` – HTTP / IIS status codes.
- `src/update.rs` / `src/http.rs` – updates; `src/i18n.rs` – `t!()`, language files;
  `src/config.rs` – `Config`, rules, per-theme palettes, serde defaults/migration.
- `lang/*.lang` – built-in translations; `logdef/*.def` – built-in log definitions; `logsets/*.set`
  – built-in log sets (all embedded with `include_str!` and shipped next to the exe).

## Conventions
- **A new separately opened window uses `ToolWindow`** (`src/app/native_window.rs`, #68): its own OS
  window that can leave the main window, in-window fallback when *View → Open windows separately*
  is off. Short modal confirmations may stay inside the main window (none exists yet).
- **Every user-visible string goes through `t!("key")`** (placeholders `t!("key", name = value)`).
  A new key must be added to **all four** `lang/*.lang` files with the same placeholders –
  the test `i18n::tests::builtin_languages_are_complete` enforces this.
- Keep heavy work (file reading, export writing) off the UI thread (see `start_poll`, `start_export`).
- New settings: add to `Config` with a default (`#[serde(default)]` keeps old config files loading).
- Prefer pure, unit-tested functions in modules (`export.rs`, `parser.rs`), thin UI code in `src/app/`.
- egui 0.37 API notes: `eframe::App::ui(&mut self, ui, frame)`, `egui::Panel::top/bottom(..).show(ui, ..)`,
  `egui::MenuBar::new().ui(..)`, `ui.close()`, `egui::Id::unique(..)` (not `Id::new`).

## Commands
- `cargo build --release` → `target\release\rustrace.exe`; `cargo test` (222 tests; what they
  cover: `docs/architecture.md` → Tests and benchmarks).
- `cargo fmt` + `cargo clippy --all-targets --locked -- -D warnings` – the code is rustfmt-clean and
  clippy-clean; CI (`.github/workflows/ci.yml`) fails otherwise. Formatting-only commits go into
  `.git-blame-ignore-revs`.
- Do not leave test runs touching `%APPDATA%\RusTrace\config.json`: back it up and restore it
  (or delete it if it did not exist before).
- `cargo` is in `%USERPROFILE%\.cargo\bin` – add it to PATH in shells started before 2026-10-24.
- **Test logs**: `python scripts/gen_testlogs.py [--small-only]` creates `testlogs/` (not in git,
  list in `testlogs/README.txt`, incl. 400 MB CMTrace / 100 MB CBS / IIS). Use these for manual /
  GUI checks; benchmarks: `docs/architecture.md` → Tests and benchmarks.
- Releases: `scripts\release.ps1 <version> [-Publish] [-DryRun] [-NoWatch] [-Yes]`; the owner runs
  it himself to save tokens. Details: `docs/architecture.md` → Packaging and releases.
- **Every release gets written release notes** on GitHub (the workflow only adds the
  "Full Changelog" link): `## What's new`, `## What's changed`, `## What's fixed`, `## Removed`
  ("Nothing." when empty), one item per issue with its number, user-facing (menu paths, short
  examples), then the `**Full Changelog**` compare link; source = `docs/history.md` and
  `git log v<prev>..v<new>`. Set them with `gh release edit v<ver> --notes-file <file>`. The
  in-app update window shows these notes. Example: v1.1.6.
- Line endings: `.gitattributes` forces LF for all text files (`* text=auto eol=lf`); write new
  files with LF.

## Working economically
- `docs/architecture.md` (~700 lines) and `docs/history.md` (~420 lines) are
  never read whole. Grep for the section heading and read that section. For the
  new `docs/history.md` line read only the place where it goes.
- Large sources (`logdef.rs` and `parser.rs` ~2,000 lines each, `store.rs`,
  `tabexport/mod.rs`): find the function with grep and read its range.
- While iterating use `cargo check -q --message-format=short`. Run the full set
  once, when the change is finished: `cargo test -q`, `cargo fmt`,
  `cargo clippy -q --all-targets --locked -- -D warnings`.
- When a test fails, rerun only that test (`cargo test -q <name>`) until it
  passes, then run the whole suite once.
- Generate `testlogs/` with `--small-only` unless the task is about performance
  or memory.
- When an advisor is configured: consult it before finalizing a plan that
  touches more than one module, when the same compile or test error appears a
  second time, and before the final commit of such a change.
