# ARM Studio: paired specimen/sub-specimen trees and a tab strip (design, 2026-12-12)

## Intent and why

The user compared ARM Studio with AMS Studio side by side: AMS shows **two linked trees** on the left - the
collection (folder of core sets and their files, with counts) and, beside it, the **sub-specimens of whatever is
selected in the first tree** (the cubes, with filter/sort icons and multi-select that drives selection-only plots).
ARM shows one flat list per page instead (Browser lists files; Preview lists every parsed specimen), puts the
coordinates selector and Records table in a full-height right column that sits mostly empty, and carries the page
buttons as plain text inside the menu bar where they read as menus and are hard to find. The result: the hierarchy
of set -> cube is never on screen at once, selection cannot span a core, and the top of the window gives no clear
sense of which page is open.

## Goals / non-goals

- Goals: the two-tree layout with its selection link on every page; the right column gone without losing anything in
  it (coordinates, records); the page buttons as an unmistakable tab strip with descriptive names; multi-select on
  the sub-specimen tree feeding group statistics.
- Non-goals: new data formats; changing what any plot computes; the Anisotropy page layout beyond sharing the trees
  and tab strip; per-file favourites or saved selections.
- Anti-goals: a modal anywhere new; losing the off-screen test drivers (`ARM_STUDIO_SCRIPT`, `--selftest`), which
  must keep working against the new layout.

## Constraints

- egui 0.37 / eframe, same stack as today; no new dependencies expected (tree = indented buttons + `CollapsingHeader`-free custom rows).
- Width: two trees plus a 2x2 card grid must fit a 1600 px window (AMS fits its pair at ~430 px of 2000 px); both
  trees get a drag grip and collapse to an edge strip when closed, widths remembered in prefs like `browser_w`.
- Raw data folders stay read-only (`feedback_raw_folders_read_only`): the collection tree reads directory listings only.
- Counts in labels written as (n=...) per `feedback_counts_as_n_equals`; prompt text above buttons per
  `feedback_prompt_above_buttons` where a new window or dialog is involved.

## Approaches considered

- **A (chosen): AMS-parity paired left trees, right column removed.** Tree 1 = collection (folder root -> files with
  (n=) specimen counts, current file highlighted); tree 2 = sub-specimens of the selected file (parsed names;
  filter/sort icons like AMS: alphabetical and reverse, plus a hide-unselected toggle); single click sets the current
  cube for every page, ctrl/shift-click multi-selects. Coordinates selector and the key facts move to a bottom chip
  row; the Records table moves to Tools > Records. Page buttons become a card-style tab strip on their own row under
  the menu bar. Trades ~360 px of width and new selection plumbing; matches the layout the user points at in AMS.
- **B: one left column, two stacked panels** (files above, sub-specimens below). Saves width but loses the
  side-by-side parity being compared against and makes cubes compete with files vertically. Rejected by the user's pick.
- **C: hierarchical single tree plus a collapsible right drawer.** Least rework; still one sidebar, does not answer
  the comparison. Rejected.

## Decisions (mine unless marked)

1. Multi-select scope (the question left open): selection on tree 2 feeds **Group statistics** through a "Selection
   only" checkbox and the bottom chip row shows the selection count; Preview/Set cards stay single-cube. Flagged to
   the user in conversation, not answered - correct me here if they wanted card filtering too.
2. Tree 1 root is the browser folder already in prefs (`browser_dir`); its rows are files with (n=) counts, not
   nested core folders - ARM's data lives in flat folders today and inventing a set hierarchy would be a new format.
3. Tree 2 lists the specimens parsed from the selected file (jr6 -> one row per specimen name; rs3 -> its single
   specimen), with AMS's two sort icons and a filter field; double click or Enter opens it on the Specimen page.
4. Tab names: **Specimen plots** (was Preview), **Set plots** (was Browser), **Group statistics**, **Anisotropy**;
   selected tab gets a filled card look, the strip sits on its own row separated from the menu bar by a line.
5. Records table -> `Tools > Records` window; the susceptibility pane's double-click table toggle is untouched.
6. Coordinates selector becomes chips (Spec / Geo / Tilt / Full) in the bottom chip row beside current-cube facts.
7. Prefs gain tree widths and collapsed flags; existing `browser_w` pref is reused for tree 1 width.

## What is left to the builder

Pixel details of the tab strip and chip row, grip behaviour, keyboard focus order, and how far the sort/filter icons
on tree 2 go (alphabetical/reverse only in this pass). Keep every existing command of `script.rs` working; add
`tree:` commands only if the self-test needs them to reach a cube by name.

## Verification

- `--selftest` gains steps: select file -> its cubes appear in tree 2 -> ctrl-click two cubes -> group statistics
  with Selection only; tab strip switches pages; Records window opens from Tools.
- Off-screen screenshots of Specimen and Set pages at 1600x900 for the user to compare against AMS.
