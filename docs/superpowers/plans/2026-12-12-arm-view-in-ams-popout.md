# ARM Studio stereonet view inside the AMS Studio pop-out (v0.2.2) - plan

User: AMS's popped-out window (Ctrl+Shift+Space over a pane) should carry a toggle, only in that window, that imports
ARM Studio's stereonet view of the specimen selected in AMS Studio - more hidden and faster than switching apps.

## Task 1 - ARM headless render CLI (`crates/arm-studio/src/main.rs`)
`arm-studio --stereo-png OUT.png FILE [CUBE] [--coord spec|geo|tilt|full]`: build a wgpu `RenderState` by hand
(all fields public), `App::create` + `set_browser_dir(parent)` + `select_file`, pick the cube by name, set the coord,
then `shot::render(app, PlotTag::Stereo, 1100x830, 96 dpi)` and write the bytes. Exit 0/2 with a message on failure.
Gate: run it on the demo TH file under Xvfb-free conditions; PNG > 50 KB and looks like the net.

## Task 2 - AMS toggle in the popped-out window (`crates/ams-studio/src/app.rs` pane_popouts)
When `id == PaneId::Stereo` and that pane is popped: a row at the top of the window with a selectable button
"ARM view" (hover explains; embedded card keeps no such button). While on: key = doc.path + selected specimen name +
coord mapping (AMS Geographic -> geo, else spec); a thread runs the ARM CLI into `temp/ams-arm-view/<key>.png`;
busy label while rendering; `ctx.load_texture` cached by path+mtime shown instead of `plot_slot`. No selection ->
button disabled with hover "select a specimen first". ARM binary found via `ARM_STUDIO_BIN` else PATH else
`~/.local/bin/arm-studio`; missing -> disabled with hover.
Gate: `cargo build --release`, `--selftest`, Xvfb shot with the pop-out popped and toggle on.

## Task 3 - release chores
ARM Cargo.toml 0.2.2 + tag; AMS version bump per its own flow; README/AGENTS lines for the CLI and the toggle;
memory fact update; vault note appended.
