# Notes for coding agents (and humans in a hurry)

**What this is:** a Rust companion to AGICO Remasoft 3.0 (VB6, palaeomagnetic demagnetization analysis) with an
added remanence-anisotropy page. Same file formats and results as the original, modern UI; Linux and Windows.

## Read in this order

1. `README.md`
2. `docs/ORIGINAL_BEHAVIOUR.md`: rules recovered from the original, how each was checked, open items.
3. `docs/FORMATS.md`: `.jr6`, `.rs3`, `.ged`, `.rsf`, `.ams`, preferences.

## Repository map

```
crates/arm-core/      no GUI, tested (`cargo test -p arm-core`)
  src/dir.rs          vectors, dec/inc, rotations, symmetric eigen decomposition
  src/orient.rs       orientation parameters P1..P4, specimen -> geo -> tilt -> full rotations
  src/model.rs        Specimen / Record (NRM, steps, components, great circles)
  src/rs3.rs          .rs3 read / write (byte-identical round trip on AGICO's examples)
  src/jr6.rs          .jr6 / .jra rows, step names, virtual specimens
  src/demo.rs         the made-up demo files (make_demo example and the self-test)
  src/fit.rs          PCA line (free / origin / anchored) and plane fits
  src/stats.rs        Fisher, orientation matrix, GC intersection, VGP, ASD, demagnetization parameters
  src/vbfmt.rs        VB6 Single printing (Remasoft's number text)
  src/io_extra.rs     .rsf, VGP list, MPS, SpheriStat, ASCII, PMD import, GED / susceptibility import
  src/aniso.rs        Rema6 direction schemes, remanence tensor fit, .ams reader, AMS matching
  src/ged.rs          .ged files (shared with AMS Studio)
  examples/           roundtrip (rs3), jr6_to_rs3, airm (tensors + AMS), make_demo
crates/arm-studio/    egui 0.37 app
  src/app.rs          state, menus, Preview / Browser pages, specimen views, plots layout, PNG export
  src/group.rs        Group statistics page
  src/aniso_ui.rs     Anisotropy page
  src/tools.rs        Settings, Tools windows, GED editor, Edit data tab
  src/plots.rs        stereonet, Zijderveld, x-y plots, palette
  src/prefs.rs        settings file; also the last opened file (`file=`) and page (`page=mode:tab:coord`), restored in App::create, rewritten every frame from `update`
  src/script.rs       ARM_STUDIO_SCRIPT test driver (off-screen runs, screenshots)
  src/selftest.rs     --selftest: headless walk of every page plus a monkey, behind the panic guard
  src/shot.rs         Graphics > Save graphics to file: panes re-drawn at 72-2400 dpi (pHYs in the PNG); and `--stereo-png`, one headless stereonet for other programs (`arm_source` picks a sibling run holding the cube)
  src/collection.rs   pure selection helpers for the sub-specimen tree: order, filter match, stepped index
  src/trees.rs        the paired left trees: collection files with (n=) counts; cubes with sort / filter / selection
  src/util.rs         clamp_safe and friends: bounds that survive NaN and reversed ranges
  src/crash.rs        panic hook: crash.log, message instead of a closed window
  src/icon.rs         application icon (`arm-studio --write-icons assets`)
  src/update.rs       update checker + self-updater (GitHub releases, SHA-256 checked, tested)
examples/             made-up demo data
checks                --selftest walks every page off-screen; cargo test covers arm-core and the helpers
reference/            (git-ignored) original program, manuals, decompilation, calibration scripts
```

## Rules

* **Releases:** the updater reads the *latest* GitHub release of `egorsann/arm-studio` and needs the assets `arm-studio-windows-x64.exe` (+ `.sha256`) and `arm-studio-linux-x64` (+ `.sha256`) with these exact names, and a tag `vX.Y.Z` higher than the workspace version. Bump `version` in the root `Cargo.toml`, tag and push (or attach all four files). Never replace the assets of a published version under the same tag.
* **Public repository:** nothing real in it (no real specimen IDs, coordinates, borehole surveys or screenshots of real data); made-up IDs only (`SITE1`, `DC26AB012` style).
* Measured data folders are read only: the program never writes into the folder of the JR6 / AMS files it read
  (Make specimen files, table export and group saves refuse those folders). Tests use copies.
* No real specimen names or data in the repository; demo data is invented (`make_demo`).
* Counts in labels are written `(n=3)`; explanations live behind a hover (i) icon; a prompt sits above its buttons.
* K1 red squares, K2 green triangles, K3 blue circles.

## Testing the window without a screen

```
Xvfb :98 -screen 0 1600x1000x24 &
env -u WAYLAND_DISPLAY DISPLAY=:98 XDG_CONFIG_HOME=/tmp/armcfg \
  ARM_STUDIO_SCRIPT="browse:/path/to/rs3;file:0;tab:3;limits:2,8;pca;shot:/tmp/pca.png;quit" \
  target/debug/arm-studio
```
Commands are listed at the top of `src/script.rs`.
