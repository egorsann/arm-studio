# ARM Studio

> **Superseded by [RockMag Studio](https://github.com/egorsann/rockmag-studio):** Standalone development of ARM Studio has stopped and now continues inside **[RockMag Studio](https://github.com/egorsann/rockmag-studio)**, which integrates AMS, ARM, ARM Curve, and TX under a single tabbed desktop application.

[AGICO](https://www.agico.com/) of Brno gave rock magnetism its instruments and its software: the JR-6 and JR-5 spinner magnetometers, the Rema6 anisotropy unit, and **Remasoft 3.0**, the program that has processed palaeomagnetic demagnetization data in laboratories around the world for years. Remasoft 3.0 is the reference, and this project owes everything to it. **ARM Studio is not a replacement for Remasoft 3.0.** It is a companion for people who already work with it: a viewer for Linux and Windows that reads and writes the same `.jr6`, `.jra`, `.rs3`, `.ged` and `.rsf` files, reproduces its demagnetization plots, PCA / great-circle fits and group statistics, and adds an anisotropy-of-remanence page for AIRM / AARM runs measured with Rema6 and compared with AMS.

> **Download (Windows):** [`arm-studio-windows-x64.exe`](https://github.com/egorsann/arm-studio/releases/latest/download/arm-studio-windows-x64.exe) from the [latest release](../../releases/latest) (the SHA-256 is next to it). Double-click it, there is no installer. After that the program tells you at the top right when a newer version exists and installs it with one click. On Linux, `arm-studio-linux-x64` is on the same page, or build from source (below). Try it with the made-up files in [`examples/`](examples). The window title carries the version (**ARM Studio 0.3.1**), so a stale running instance is visible at a glance.

## What it does

* **Preview** (`File > Open`): JR6 / JRA files (or PMD, RS3) as virtual specimens; overview plots; Import geological
  data / susceptibility; **Make specimen file(s)** writes one `.rs3` per specimen into a folder you choose (never the
  folder of the JR6 files).
* **Browser**: a folder of `.rs3` and `.jr6`/`.jra` files with the views of Remasoft: Overview, Module plots (M, Mx, My, Mz, K, cursor
  read-out, demagnetization parameters), XYZ plots (front, side, top and any direction of view), PCA (free, include
  origin, anchored; MAD; append the component to the file), Great circle (pole, MAD, normalized weighting or Fisher
  mean; append), Edit data (header, orientation, notes, delete records). Specimen, geographic, tilt-corrected and
  fully corrected coordinates; equal-area Schmidt (default) or Wulff projection. Anisotropy JR6 files open directly on the Anisotropy page.
* **Group statistics**: specimen files or saved means pooled; states and component names to include; Fisher mean,
  orientation matrix / great-circle intersection, VGP with dp / dm and ASD; Normal / Reversed / Invert selection,
  rectangle selection by hemisphere, Disregard / Restore (in memory only), transposed (one polarity) statistics; save
  means to `.rsf`, VGPs to a text list, the displayed records as RSF, MPS, SpheriStat, ASCII or JR6.
* **Anisotropy** (not in Remasoft): remanence tensors from JR6 lines whose steps are Rema6 direction labels (User mode
  U1..U18, P-mode P1..P15, A, B, C, D modes; table from the REMA6W manual, Figure 13). Works both with one folder per
  core (finding `<core>_AMS` nearby) and when all measurement files sit in one folder (matching by core prefix or
  specimen names, keeping same-named specimens from different files separate). Least-squares fit of `M = K h` over all
  components (the last measurement of a repeated direction is used), normalized eigenvalues, P, Pj, T, L, F, misfit, the
  angle of each remanence to its field direction (finds mislabelled positions). With the `.ams` file of the same
  specimens: AMS axes on the same net (K1 red squares, K2 green triangles, K3 blue circles; filled remanence, open AMS)
  and the angles between the axes. Press **W** to switch between in-phase and out-of-phase AMS (with a red outline
  reminder while out-of-phase AMS is shown, disableable via the hover popup or `View > Highlight out-of-phase AMS`).
  Table export to CSV. Use **Q / E** (or Up / Down) to step through specimens and **Shift+Q / Shift+E** to step between files in the browser folder.
  On that page's net the pointer works like everywhere else: a rubber-band drag selects the specimens inside it (their axes light up, a *Selected (n=k)* counter and a clear button appear in the header row), With no modifier every K axis counts in the band; Ctrl picks only K1, Alt only K2 and Shift only K3 (the AMS Studio scheme), measured directions join when nothing is held, Esc clears the selection, and Alt + hover labels the nearest marker.
* **Tools**: coordinate system rotation, plane from two lineations, angle between vectors, magnetic inclination, VGP
  calculator; Geological file editor; Settings (projection, Zijderveld orientation, symbols in step names, default
  orientation parameters, default site, startup update check).
* **The window shell**: two trees on the left - the collection (the folder and its specimen files with their cube counts)
  and the sub-specimens of the open file (sort icons, filter box, *Selected only*, ctrl-click adds or removes a cube from
  the selection, double click opens the Specimen plots page); a chip row at the bottom holding the coordinate systems as
  chips, the current cube's facts (records and selected counts) and the two import buttons; the four pages as tabs under
  the menu bar (*Specimen plots*, *Set plots*, *Group statistics*, *Anisotropy*). The records table is a window of its own
  under **Tools > Specimen records table** (`win:records` in `ARM_STUDIO_SCRIPT`). Tree widths and the collapsed state are
  remembered in the preferences; Group statistics can restrict itself to the tree selection (*Selection only*).
* **The stereonet takes the pointer**: drag a rectangle to rubber-band select the directions inside it (it replaces
  the selection); with Ctrl only the demagnetization directions count, with Alt only the saved analyses. Alt + hover
  labels the nearest marker (specimen and step / great circle / fit), the AMS Studio basics on every stereonet.
* **It remembers your session**: every preference, the folder you browsed, **the specimen file that was open** and the
  page, tab and coordinate frame you left it on all come back at the next start (a `file=` line and a
  `page=mode:tab:coord` line in `settings.txt`; a command-line argument still wins over both).

## Run it

**Windows 10 / 11 (64-bit):** download [`arm-studio-windows-x64.exe`](https://github.com/egorsann/arm-studio/releases/latest/download/arm-studio-windows-x64.exe) from the [latest release](../../releases/latest) (its SHA-256 is attached as `arm-studio-windows-x64.exe.sha256`) and double-click it. The executable is not code-signed, so Windows SmartScreen may say "unknown publisher": choose *More info* then *Run anyway*. Preferences are kept in `%APPDATA%\arm-studio\settings.txt`.

**Linux:** download `arm-studio-linux-x64` from the latest release (`chmod +x` it) or build from source (below); it needs a Wayland or X11 session. Preferences are in `~/.config/arm-studio/settings.txt`.

**From source:**

```
cargo build --release
./target/release/arm-studio [files or folder]
```

Linux needs the usual egui dependencies (X11 or Wayland, OpenGL).

**Without a window:** `arm-studio --selftest report.txt` walks through every page, tab and window on invented data
with a monkey that clicks, drags, scrolls and types at random, behind the same panic guard as the screen; the report
lists every step. `ARM_STUDIO_SCRIPT="open:...;shot:out.png;quit"` drives single commands and screenshots off-screen.

`arm-studio --stereo-png out.png FILE [CUBE] [--coord spec|geo|tilt|full]` renders a single stereonet without opening a
window and writes it as a PNG at 96 dpi; exit code 0 on success, 2 with the reason on stderr. When `FILE` does not hold
`CUBE` - or ARM cannot read it at all - the folder of `FILE` is searched for a run that does, because the specimen name
is the link between the two programs' data; this is how AMS Studio's *ARM view* gets its picture.

## Updates

At the top right of the menu bar the program shows its version and whether a newer one exists. A click on **Update available** asks, shows what is new and, on *Install*, downloads the new executable from this repository's [releases](../../releases), checks its SHA-256 against the checksum attached to the release, replaces the running program (the old one is deleted at the next start) and offers a restart. It works on any computer that has the executable and an internet connection: TLS and the certificate roots are built in, nothing is installed, no account is needed, and nothing but the request for the release page of this repository leaves the computer. `Help > Look for a new version at start` (or `Auxiliary > Settings`) turns the automatic check off.

## Demo data

`examples/` holds made-up files (no real measurements): `demo_AF.jr6`, `demo_TH.jr6` (two-component
demagnetization), `demo_AIRM.jr6` (P-mode run with User-mode labels and one mislabelled repeat), `demo_AMS.ams` and a
`demo_specimen.rs3` so the Browser page has data to open. They are regenerated by
`cargo run -p arm-core --example make_demo -- examples`, and the same code (`arm_core::demo`) feeds the self-test.

## Status

See [`docs/ORIGINAL_BEHAVIOUR.md`](docs/ORIGINAL_BEHAVIOUR.md) for what is verified against Remasoft and what is still open.

## Legal

ARM Studio is an independent application written from observed behaviour of AGICO's Remasoft 3.0 and the Rema6 / JR-6 manuals. It contains **no AGICO code, binaries, icons or screenshots**. Remasoft, Rema6 and Safyr are products of AGICO, Brno; this project is not affiliated with or endorsed by AGICO. MIT licensed.
