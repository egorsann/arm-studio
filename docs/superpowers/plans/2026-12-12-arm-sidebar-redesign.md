# ARM Studio paired-tree sidebar redesign — implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** replace ARM Studio's per-page flat list and full-height right column with AMS Studio's paired collection / sub-specimen trees on every page, a bottom chip row, a Records tools window and a card-style page-tab strip.

**Architecture:** one selection model in `app.rs` (selected file -> its parsed specimens -> current cube + multi-select subset) feeds all pages; new `trees.rs` draws the two left panels; `ui_root` composes menu bar, tab strip, trees, central panel and chip row. Pure ordering/filter/step logic lives in a testable `collection.rs`.

**Tech Stack:** Rust, egui 0.37 / eframe (existing stack, no new dependencies), existing `--selftest` harness and `ARM_STUDIO_SCRIPT` driver for verification.

**Spec:** `docs/superpowers/specs/2026-12-12-arm-sidebar-redesign-design.md`

## Global Constraints

- egui 0.37 / eframe; no new crates.
- Counts in labels as `(n=...)`; prompt text above buttons in any new window (`feedback_counts_as_n_equals`, `feedback_prompt_above_buttons`).
- Raw data folders read-only: trees list directories and parse files, never write into the source folder.
- `script.rs` commands and `--selftest` keep working; selftest grows steps, it does not lose them.
- Zero warnings from `cargo build --release`.

## Review Focus

1. A file that fails to parse must show a notice card and leave tree 2 empty, never panic — pinned by task 1 step 2.
2. A filter that matches nothing, or Q/E at the first/last cube, must clamp and stay silent — pinned by task 1 tests.
3. Ctrl-click toggling a cube off must update the selection chips and group statistics; selection entries whose name is gone after a file switch are dropped — pinned by task 1 test and task 5 step.
4. A 960x600 window must not overlap trees and cards (monkey sizes already include it) — pinned by task 2 selftest step.
5. `file:` / `mode:` script commands keep their meaning after the selection unification — pinned by task 6 selftest run.

---

### Task 1: Collection selection model

**Files:**
- Create: `crates/arm-studio/src/collection.rs` (pure helpers + their tests)
- Modify: `crates/arm-studio/src/app.rs` (App fields, `select_file`, `step_specimen`, `cur_spec`, `save_current`)
- Modify: `crates/arm-studio/src/main.rs` (`mod collection;`)

**Interfaces:**
- Produces: `collection::order(names: &[String], rev: bool) -> Vec<usize>`, `collection::matches(name: &str, filter: &str) -> bool`, `collection::step(cur: usize, n: usize, d: i32) -> usize`; App methods `select_file(i: usize)` (parses into the specimen list, keeps the current page), `cur_cube() -> usize`, `set_cur_cube(k: usize)`, `toggle_cube(k: usize)` (ctrl-click), `cube_names() -> Vec<String>`, `selected_cube_names() -> Vec<String>`; fields `file_specs: Vec<Specimen>`, `cur_cube: usize`, `sel_cubes: Vec<usize>`, `cube_rev: bool`, `cube_filter: String`, `pv_file: Option<usize>`.

- [ ] **Step 1: failing tests** in `collection.rs`: `order` returns indices sorted case-insensitively and reversed for `rev`; `matches` is a case-insensitive substring test and true for empty filter; `step` clamps at both ends.
- [ ] **Step 2: run** `cargo test --release -p arm-studio collection` — expect FAIL (module not declared).
- [ ] **Step 3: implement** the three functions + App state per the Interfaces block. `select_file(i)` reads `br_files[i]`, parses jr6 via `jr6::parse_rows`+`make_specimens` or rs3 via `rs3::read_file` into `file_specs` (one specimen for rs3), sets `pv_file = Some(i)`, `cur_cube = 0`, keeps `sel_cubes` entries whose names still exist; on parse error calls `self.err(...)` and leaves `file_specs` empty. Do not touch `mode`.
- [ ] **Step 4: run** `cargo test --release -p arm-studio collection` — expect PASS; `cargo build --release` clean.
- [ ] **Step 5: commit** `feat(arm): collection selection model (file -> cubes, multi-select)`.

### Task 2: The two left trees

**Files:**
- Create: `crates/arm-studio/src/trees.rs` (`pub fn collection_tree(app, ui)`, `pub fn sub_specimen_tree(app, ui)`)
- Modify: `app.rs` (`ui_root` composition; delete the preview left panel and the browser left file list; remove right panels that only held coords/records), `prefs.rs` (`tree2_w: f32 = 190.0`, `tree2_open: bool`; tree 1 reuses `browser_open` / `browser_w`)
- Modify: `main.rs` (`mod trees;`)

**Interfaces:**
- Consumes: task 1 App methods. Produces: the two panel fns called from `ui_root` before the central panel; collapse strips ("»"/"«" buttons) restoring width from prefs.

- [ ] **Step 1:** tree 1 rows = files in `browser_dir` with `(n=)` counts (jr6 rows -> distinct names, rs3 -> 1), selected row highlighted, click = `select_file`, folder button keeps the old "Choose ..." dialog.
- [ ] **Step 2:** tree 2 header = current file name + sort icons (A-Z / Z-A toggling `cube_rev`) + filter text box bound to `cube_filter` (+ hide-unselected toggle); rows = `order(cube_names(), cube_rev)` filtered by `matches`; single click sets current cube, ctrl/shift-click toggles into `sel_cubes`, double click switches to the Specimen page; selected/current rows use the existing selectable-button style.
- [ ] **Step 3:** both panels `egui::Panel::left(...).resizable(true)` writing back to prefs; collapse to a 26 px strip like today's `br_strip`.
- [ ] **Step 4:** `cargo build --release` clean; run `--selftest` (old steps must still pass after the right-panel removal) and shoot `mode:preview` at 1280x800 to see the trees.
- [ ] **Step 5: commit** `feat(arm): paired collection / sub-specimen trees replace flat lists and right column`.

### Task 3: Chip row and Records window

**Files:**
- Modify: `app.rs` (`ui_root`: add `TopBottomPanel::bottom("chips")` after the central panel; delete `records_list` right-panel call sites), `tools.rs` (`Win::Records`, menu entry, window body reusing the old records table)
- Consumes: task 2. Produces: chip row = coordinate chips (Spec/Geo/Tilt/Full) + current cube facts + selection count; Tools > Records opens the old table for the current cube.

- [ ] **Step 1:** move `coord_selector` body into the chip row as selectable chips; add `(n=records)` and `(n=selected)` weak labels there.
- [ ] **Step 2:** add `Win::Records`; its window shows the old `records_list` content for the current cube; menu Tools gains "Records (table of the current specimen)".
- [ ] **Step 3:** delete both right-panel call sites (`app.rs` ~1496 and ~1531) so nothing is orphaned.
- [ ] **Step 4:** `cargo build --release` clean; `--selftest` passes (add step: open Tools > Records).
- [ ] **Step 5: commit** `feat(arm): bottom chip row, Records tools window`.

### Task 4: Page-tab strip

**Files:** Modify `app.rs` (menu bar mode buttons ~1113 removed; new `TopBottomPanel::top("page_tabs")`).

- [ ] **Step 1:** tab strip row under the menu bar with four card-style buttons labelled **Specimen plots**, **Set plots**, **Group statistics**, **Anisotropy**; selected tab filled with the accent colour, others plain card fill; clicking sets `mode`.
- [ ] **Step 2:** remove the old selectable buttons from the menu bar; keep version / update-check label at the menu bar right.
- [ ] **Step 3:** `cargo build --release` clean; shoot all four pages off-screen (script `mode:` commands) and check each tab highlights.
- [ ] **Step 4: commit** `feat(arm): card-style page tab strip with descriptive names`.

### Task 5: Group statistics selection-only

**Files:** Modify `group.rs` page header + compute input filtering; consume `selected_cube_names()` (task 1).

- [ ] **Step 1:** "Selection only" checkbox in the group page header, above its tables and plots (prompt-above-buttons rule).
- [ ] **Step 2:** when on, restrict the aggregated specimens to `selected_cube_names()`; empty selection falls back to all with a weak "(n=0 selected: showing all)" note.
- [ ] **Step 3:** selftest step: ctrl-click two cubes, switch to Group statistics, tick Selection only, frame without panic.
- [ ] **Step 4: commit** `feat(arm): group statistics can follow the tree selection`.

### Task 6: Verification, docs, release

**Files:** Modify `selftest.rs`, `script.rs` doc comment, `README.md`, `AGENTS.md`, root `Cargo.toml` (0.2.0).

- [ ] **Step 1:** selftest steps for the new layout (file -> cubes -> multi-select -> group selection-only; tab strip; Records window; Q/E clamp at ends).
- [ ] **Step 2:** update README "What it does" / AGENTS map lines for `trees.rs`, `collection.rs`; note the tab names.
- [ ] **Step 3:** `cargo test --release`, `--selftest` exit 0, zero-warning build; screenshots of Specimen and Set pages at 1600x900 into `/tmp/arm_v020_*.png` for the user.
- [ ] **Step 4:** install by rename, commit, tag `v0.2.0`, push (release workflow publishes binaries).
