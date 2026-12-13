//! Graphics > Save graphics to file: the dpi of each pane and the render that gives it (the AMS Studio pattern).
//!
//! A pane is saved at the size it has on screen, counted at 96 dpi. At a higher dpi the pane is drawn again - by
//! the same code that draws it on screen (`App::card` and `App::draw_mark`) - in a second invisible egui context
//! whose scale is `dpi / 96`, into an off-screen wgpu texture (in tiles, so a large picture does not hit the
//! graphics card's texture limit), and read back. Lines, text and markers are therefore drawn at the final size,
//! not stretched, and the dpi is stored in the PNG (`pHYs`), so Word, LaTeX and Inkscape place it at
//! pixels / dpi inches.

use crate::app::{App, PlotTag};
use std::path::{Path, PathBuf};
use eframe::{egui_wgpu, wgpu};
use egui::{Color32, Pos2, Rect, RichText, Vec2};
use std::sync::{Arc, OnceLock};

/// What 1 point on the screen is, in dpi.
pub const REF_DPI: f32 = 96.0;
pub const DPI_MIN: f32 = 72.0;
pub const DPI_MAX: f32 = 2400.0;
pub const DPI_DEFAULT: f32 = 300.0;
/// Above this the window warns.
pub const DPI_WARN: f32 = 800.0;
/// A picture of more pixels than this is refused (4 bytes each, plus the copy that is encoded).
const MAX_PIXELS: u64 = 400_000_000;
/// Edge of one render tile in pixels (well below the 8192 every wgpu device has).
const TILE: u32 = 4096;

/// Pixel size of a pane of `size` points saved at `dpi`.
pub fn pixel_size(size: Vec2, dpi: f32) -> (u32, u32) {
    let s = dpi / REF_DPI;
    (((size.x * s).round() as i64).max(1) as u32, ((size.y * s).round() as i64).max(1) as u32)
}

/// A readable size: bytes of the uncompressed picture in MB.
fn megabytes(w: u32, h: u32) -> f64 {
    w as f64 * h as f64 * 4.0 / 1.0e6
}

fn tag_name(tag: PlotTag) -> &'static str {
    match tag {
        PlotTag::Stereo => "stereonet",
        PlotTag::Zijd => "zijderveld",
        PlotTag::Decay => "decay",
        PlotTag::Susc => "susceptibility",
        PlotTag::ModuleTab => "module",
    }
}

/// `png` bytes with a `pHYs` chunk (pixels per metre) right after the header, so that other programs know the dpi.
pub fn with_dpi(png: Vec<u8>, dpi: f32) -> Vec<u8> {
    // signature (8) + IHDR chunk (4 length + 4 type + 13 data + 4 crc)
    const AFTER_IHDR: usize = 8 + 25;
    if png.len() < AFTER_IHDR || &png[1..4] != b"PNG" {
        return png;
    }
    let ppm = (dpi as f64 / 0.0254).round() as u32;
    let mut data = Vec::with_capacity(9);
    data.extend_from_slice(&ppm.to_be_bytes());
    data.extend_from_slice(&ppm.to_be_bytes());
    data.push(1); // unit: metre
    let mut chunk = Vec::with_capacity(21);
    chunk.extend_from_slice(&9u32.to_be_bytes());
    let mut body = b"pHYs".to_vec();
    body.extend_from_slice(&data);
    chunk.extend_from_slice(&body);
    chunk.extend_from_slice(&crc32(&body).to_be_bytes());
    let mut out = Vec::with_capacity(png.len() + chunk.len());
    out.extend_from_slice(&png[..AFTER_IHDR]);
    out.extend_from_slice(&chunk);
    out.extend_from_slice(&png[AFTER_IHDR..]);
    out
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in bytes {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

/// Encodes RGBA pixels as a PNG that carries its dpi.
pub fn png_bytes(w: u32, h: u32, rgba: &[u8], dpi: f32) -> Result<Vec<u8>, String> {
    use image::ImageEncoder;
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out).write_image(rgba, w, h, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string())?;
    Ok(with_dpi(out, dpi))
}

/// One pane's row in the window: tick box, dpi slider and the size that results. Returns the dpi when it is above
/// the warning limit (and the pane is ticked).
fn dpi_row(ui: &mut egui::Ui, tick: &mut bool, label: &str, dpi: &mut f32, size: Vec2) -> Option<f32> {
    let amber = Color32::from_rgb(214, 150, 40);
    let red = Color32::from_rgb(214, 70, 70);
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(Vec2::new(190.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| ui.checkbox(tick, label));
        ui.add_enabled_ui(*tick, |ui| {
            ui.add(egui::Slider::new(dpi, DPI_MIN..=DPI_MAX).logarithmic(true).integer().suffix(" dpi"));
        });
    });
    let (w, h) = pixel_size(size, *dpi);
    ui.label(RichText::new(format!("      {w} \u{d7} {h} px   ({:.1} \u{d7} {:.1} in)", w as f32 / *dpi, h as f32 / *dpi)).weak().small());
    if !*tick {
        return None;
    }
    if w as u64 * h as u64 > MAX_PIXELS {
        ui.label(RichText::new(format!("      {label} is too large ({:.0} MB of pixels): lower its dpi.", megabytes(w, h))).color(red));
        None
    } else if *dpi > DPI_WARN {
        ui.label(RichText::new(format!("      {:.0} dpi: this picture needs about {:.0} MB of memory to make and the file gets large.", *dpi, megabytes(w, h))).color(amber));
        Some(*dpi)
    } else {
        None
    }
}

/// The window: which panes of the page are saved, and the dpi of each.
pub fn window(app: &mut App, ctx: &egui::Context) {
    if !app.shot_dlg {
        return;
    }
    // keep the per-pane settings in step with the panes of this page
    for (tag, _) in app.plot_marks.iter() {
        if !app.export_cfg.iter().any(|(t, _, _)| *t == *tag) {
            app.export_cfg.push((*tag, true, DPI_DEFAULT));
        }
    }
    app.export_cfg.retain(|(t, _, _)| app.plot_marks.iter().any(|(m, _)| m == t));
    let dark = app.prefs.dark;
    let (mut open, mut go, mut cancel) = (true, false, false);
    egui::Window::new("Save Graphics To File").open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
        ui.set_max_width(620.0);
        ui.spacing_mut().slider_width = 300.0;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Resolution of each saved picture").strong());
            crate::app::info_icon(
                ui,
                "A pane is saved at the size it has on screen, counted at 96 dpi. 300 dpi gives about 3.1 times as many pixels in each direction, and the lines, text and markers are drawn at that size, so the picture is sharp. The dpi is also stored in the PNG, so Word, LaTeX and Inkscape place it at pixels / dpi inches.",
            );
        });
        ui.label(RichText::new("One PNG file per ticked pane, named after the file that is open.").weak());
        ui.add_space(4.0);
        let mut worst: Option<f32> = None;
        for i in 0..app.export_cfg.len() {
            let (tag, _, _) = app.export_cfg[i];
            let Some(size) = app.plot_marks.iter().find(|(m, _)| *m == tag).map(|(_, r)| r.size()) else { continue };
            let label = app.card_meta(tag).0;
            let mut tick = app.export_cfg[i].1;
            let mut dpi = app.export_cfg[i].2;
            if let Some(d) = dpi_row(ui, &mut tick, &label, &mut dpi, size) {
                worst = worst.map_or(Some(d), |m: f32| Some(m.max(d)));
            }
            app.export_cfg[i] = (tag, tick, dpi);
        }
        if let Some(m) = worst {
            ui.add_space(2.0);
            let amber = Color32::from_rgb(214, 150, 40);
            ui.label(RichText::new(format!("Warning: more than {DPI_WARN:.0} dpi (up to {m:.0}). Journals usually ask for 300 to 600 dpi for photographs and 600 to 1200 dpi for line art, and a picture this sharp can be slow to save and heavy to open.")).color(amber));
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let b = egui::Button::new(RichText::new("Choose file and save ...").strong().color(Color32::WHITE)).fill(if dark { Color32::from_rgb(52, 104, 200) } else { Color32::from_rgb(47, 111, 222) }).min_size(Vec2::new(190.0, 0.0));
            go = ui.add(b).clicked();
            let w = ui.available_width();
            ui.allocate_space(Vec2::new((w - 90.0).max(0.0), 0.0));
            if ui.button("Cancel").clicked() {
                cancel = true;
            }
        });
    });
    if cancel || !open {
        app.shot_dlg = false;
    }
    if go {
        app.shot_dlg = false;
        save_graphics(app);
    }
}

/// Asks for the file name, then renders the ticked panes and writes them.
fn save_graphics(app: &mut App) {
    let stem = app
        .cur_spec()
        .map(|s| s.header.name.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect::<String>())
        .unwrap_or_else(|| "arm-studio".into());
    let mut dlg = crate::fdialog::FileDialog::new().add_filter("PNG base name", &["png"]).set_file_name(format!("{stem}.png")).set_title("Save Graphics To File");
    if let Some(d) = app.prefs.out_dir.clone() {
        dlg = dlg.set_directory(d);
    }
    let Some(base) = dlg.save_file() else { return };
    let dir = base.parent().unwrap_or(std::path::Path::new(".")).to_path_buf();
    app.prefs.out_dir = Some(dir.clone());
    let mut written = 0;
    let mut errs = vec![];
    for (tag, tick, dpi) in app.export_cfg.clone() {
        if !tick {
            continue;
        }
        let Some(size) = app.plot_marks.iter().find(|(m, _)| *m == tag).map(|(_, r)| r.size()) else { continue };
        let name = dir.join(format!("{}_{}.png", stem, tag_name(tag)));
        match render(app, tag, size, dpi) {
            Ok((w, h, px)) => match png_bytes(w, h, &px, dpi) {
                Ok(bytes) => match std::fs::write(&name, bytes) {
                    Ok(()) => written += 1,
                    Err(e) => errs.push(format!("{}: {e}", name.display())),
                },
                Err(e) => errs.push(format!("{}: {e}", name.display())),
            },
            Err(e) => errs.push(format!("{}: {e}", app.card_meta(tag).0)),
        }
    }
    if errs.is_empty() {
        app.note(format!("{written} picture(s) of (n={}) written to {}.", 1, dir.display()));
    } else {
        app.err(errs.join("\n"));
    }
}

/// One pane drawn again at `dpi`; returns width, height and RGBA pixels.
/// A wgpu `RenderState` built without a window: the dpi export normally takes it from the native frame, and the
/// headless CLI (`--stereo-png`) has to make its own.
pub fn headless_render_state() -> Result<eframe::egui_wgpu::RenderState, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        flags: Default::default(),
        backend_options: Default::default(),
        memory_budget_thresholds: Default::default(),
        display: None,
    });
    let adapter = match block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())) {
        Ok(a) => a,
        Err(e) => return Err(format!("no GPU adapter on this computer: {e:?}")),
    };
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).map_err(|e| format!("GPU device request failed: {e:?}"))?;
    let available = block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    let renderer = eframe::egui::epaint::mutex::RwLock::new(egui_wgpu::Renderer::new(
        &device,
        wgpu::TextureFormat::Rgba8Unorm,
        egui_wgpu::RendererOptions { dithering: false, ..Default::default() },
    ));
    Ok(eframe::egui_wgpu::RenderState {
        adapter,
        available_adapters: available,
        instance,
        device,
        queue,
        target_format: wgpu::TextureFormat::Rgba8Unorm,
        renderer: std::sync::Arc::new(renderer),
    })
}

/// Park the thread until the future asks to be woken again (no executor dependency).
pub fn block_on<F: std::future::Future>(f: F) -> F::Output {
    use std::task::{Context, Poll};
    // a noop waker plus a short sleep: good enough for the one-off adapter/device requests here
    let mut fut = Box::pin(f);
    loop {
        // poll with a waker that ignores wake-ups; Pending just sleeps a little
        let noop_waker = std::task::Waker::noop();
        let mut cx = Context::from_waker(noop_waker);
        match std::future::Future::poll(fut.as_mut(), &mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::sleep(std::time::Duration::from_millis(2)),
        }
    }
}

/// `arm-studio --stereo-png OUT.png FILE [CUBE] [--coord LABEL]`: one headless render of the stereonet pane of a
/// specimen, for other programs to import (the AMS Studio pop-out toggle). Returns the written path's bytes size.
/// The file to render from: the one asked for when ARM can read it and holds the cube, otherwise a sibling in the same
/// folder that does. The two programs keep their data in different formats (`.ams` records for AMS Studio, `.rs3` and
/// `.jr6` runs for ARM Studio), so the specimen name is the link between them; this is what lets another program hand
/// over "the file I have open plus a cube name" and get a picture back.
fn arm_source(app: &mut App, file: &Path, cube: Option<&str>) -> Result<PathBuf, String> {
    let parent = file.parent().unwrap_or_else(|| std::path::Path::new(".")).to_path_buf();
    let mut cands: Vec<PathBuf> = vec![file.to_path_buf()];
    if let Ok(rd) = std::fs::read_dir(&parent) {
        let mut sib: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| matches!(p.extension().and_then(|x| x.to_str()), Some("jr6") | Some("jra") | Some("rs3") | Some("rsf")))
            .collect();
        sib.sort();
        cands.extend(sib);
    }
    // and the ancestors of that folder, up to four levels: the AMS tree keeps its records in core_samples_AMS/<id>_AMS/
    // while the ARM runs live under a sibling core_samples_ARM/..., so a sibling-only search never reaches them -
    // this is why the user's Kaz folders always ended in the matching error (2026-12-13)
    let mut up = parent.as_path();
    for _ in 0..4 {
        match up.parent() {
            Some(p) if p != up => {
                up = p;
                let root = up.to_path_buf();
                let mut found: Vec<PathBuf> = Vec::new();
                let mut stack = vec![root.clone()];
                let mut visited = 0;
                while let Some(dir) = stack.pop() {
                    visited += 1;
                    if visited > 400 || found.len() > 120 {
                        break;
                    }
                    let Ok(rd) = std::fs::read_dir(&dir) else { continue };
                    for e in rd.filter_map(|e| e.ok()) {
                        let path = e.path();
                        if path.is_dir() {
                            stack.push(path);
                        } else if matches!(path.extension().and_then(|x| x.to_str()), Some("jr6") | Some("jra") | Some("rs3") | Some("rsf")) {
                            found.push(path);
                        }
                    }
                }
                found.sort();
                for f in found {
                    if cands.iter().any(|c| *c == f) {
                        continue;
                    }
                    cands.push(f);
                }
            }
            _ => break,
        }
    }
    let mut tried = 0;
    let mut names: Vec<String> = Vec::new();
    for c in &cands {
        app.set_browser_dir(c.parent().unwrap_or_else(|| std::path::Path::new(".")).to_path_buf());
        let Some(idx) = app.br_files.iter().position(|p| p == c) else { continue };
        app.select_file(idx);
        tried += 1;
        if app.pv_specs.is_empty() {
            continue;
        }
        names.extend(app.pv_specs.iter().map(|sp| sp.header.name.clone()));
        match cube {
            Some(k) if app.pv_specs.iter().any(|sp| sp.header.name == k) => return Ok(c.clone()),
            _ => {}
        }
    }
    // second pass for trees that name specimens "<core>_<cube>" (002_A23) while the asking program calls them by the
    // cube alone: retry as <core>_<cube>, the core being the digit run in the asking file's own stem (ER26PB012_use -> 012)
    if let Some(k) = cube {
        let digits = file
            .file_stem()
            .and_then(|x| x.to_str())
            .and_then(|stem| stem.split(['_', '.', '-']).next())
            .and_then(|tok| {
                // the last digit run of the first token: ER26PB012_use -> 012, demo_AMS -> nothing
                let cs: Vec<char> = tok.chars().collect();
                let mut end = cs.len();
                while end > 0 && !cs[end - 1].is_numeric() {
                    end -= 1;
                }
                if end == 0 {
                    return None;
                }
                let mut start = end;
                while start > 0 && cs[start - 1].is_numeric() {
                    start -= 1;
                }
                Some(cs[start..end].iter().collect::<String>())
            })
            .and_then(|d| d.parse::<u32>().ok())
            .map(|n| format!("{n:03}"));
        if let Some(core) = digits {
            let want = format!("{core}_{k}");
            for c in &cands {
                app.set_browser_dir(c.parent().unwrap_or_else(|| std::path::Path::new(".")).to_path_buf());
                let Some(idx) = app.br_files.iter().position(|p| p == c) else { continue };
                app.select_file(idx);
                if app.pv_specs.iter().any(|sp| sp.header.name == want) {
                    return Ok(c.clone());
                }
            }
        }
    }
    // the tail after ARMNAMES: is for machines - AMS Studio turns it into clickable chips so a cube without its own
    // run still leads to the runs that do exist (B20, B28, ...) instead of a dead end of text
    let mut uniq: Vec<String> = Vec::new();
    for n in &names {
        if !uniq.contains(n) {
            uniq.push(n.clone());
        }
    }
    Err(format!(
        "no file in {} holds a specimen{} ({} read, names seen: {})\n|ARMNAMES:{}",
        parent.display(),
        cube.map_or(String::new(), |c| format!(" named {c}")),
        tried,
        if uniq.is_empty() { "none".to_string() } else { uniq.join(", ") },
        uniq.join(",")
    ))
}

pub fn render_stereo_png(out: &Path, file: &Path, cube: Option<&str>, coord: Option<arm_core::orient::Coord>) -> Result<(), String> {
    let mut app = App::create(crate::prefs::Prefs::default());
    let src = arm_source(&mut app, file, cube)?;
    if let Some(c) = cube {
        if let Some(k) = app.pv_specs.iter().position(|sp| sp.header.name == c) {
            app.pv_cur = k;
        } else {
            return Err(format!("{} has no specimen named {c}", src.display()));
        }
    }
    if let Some(c) = coord {
        app.coord = c;
        app.zoom = None;
    }
    app.wgpu_rs = Some(headless_render_state()?);
    let (w, h, rgba) = render(&mut app, PlotTag::Stereo, Vec2::new(1100.0, 830.0), 96.0)?;
    let bytes = png_bytes(w, h, &rgba, 96.0)?;
    std::fs::write(out, &bytes).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(())
}

pub fn render(app: &mut App, tag: PlotTag, size: Vec2, dpi: f32) -> Result<(u32, u32, Vec<u8>), String> {
    let rs = app.wgpu_rs.clone().ok_or("this computer draws without wgpu, so the dpi cannot be raised")?;
    let scale = dpi / REF_DPI;
    let (w, h) = pixel_size(size, dpi);
    if w as u64 * h as u64 > MAX_PIXELS {
        return Err(format!("{w} x {h} px is too large; lower the dpi"));
    }
    // the pane is drawn by the code of the window, with the same look, in a context of its own
    let ctx2 = egui::Context::default();
    crate::app::apply_style(&ctx2, app.prefs.dark);
    // the window's own context finds symbols in the system fonts; this one has to be told the same
    static FONTS: OnceLock<Arc<egui_system_font_provider::SystemFontProvider>> = OnceLock::new();
    ctx2.add_font_provider(FONTS.get_or_init(|| Arc::new(egui_system_font_provider::SystemFontProvider::new())).clone());
    ctx2.set_pixels_per_point(scale);
    let area = Rect::from_min_size(Pos2::ZERO, size);
    let mut input = egui::RawInput::default();
    input.screen_rect = Some(area);
    // texture changes in the order egui made them, drained at once (egui panics on a dropped, unhandled delta)
    let mut sets: Vec<(egui::TextureId, egui::epaint::ImageDelta)> = Vec::new();
    let mut frees: Vec<egui::TextureId> = Vec::new();
    let mut last = None;
    // two passes: the first one lays the text out, the second one is what is drawn
    for _ in 0..2 {
        let mut out = ctx2.run_ui(input.clone(), |ui| {
            let inner = app.card(ui, tag, area);
            app.draw_mark(ui, tag, inner);
        });
        let mut dl = std::mem::take(&mut out.textures_delta);
        for (id, ds) in dl.set.drain() {
            sets.extend(ds.into_iter().map(|x| (id, x)));
        }
        frees.extend(dl.free.drain());
        last = Some(out);
    }
    let out = last.ok_or("no frame")?;
    let ppp = out.pixels_per_point;
    let prims = ctx2.tessellate(out.shapes, ppp);
    let clear = ctx2.global_style().visuals.panel_fill;

    let (device, queue) = (&rs.device, &rs.queue);
    let mut renderer = egui_wgpu::Renderer::new(device, wgpu::TextureFormat::Rgba8Unorm, egui_wgpu::RendererOptions { dithering: false, ..Default::default() });
    for (id, delta) in &sets {
        renderer.update_texture(device, queue, *id, delta);
    }
    let mut img = vec![0u8; w as usize * h as usize * 4];
    let [cr, cg, cb, _] = clear.to_normalized_gamma_f32().map(|v| v as f64);
    let mut ty = 0;
    while ty < h {
        let th_px = TILE.min(h - ty);
        let mut tx = 0;
        while tx < w {
            let tw_px = TILE.min(w - tx);
            // this tile's primitives, moved so the tile's corner is the origin
            let off = Vec2::new(tx as f32, ty as f32) / ppp;
            let tile_pts = Rect::from_min_size(Pos2::ZERO, Vec2::new(tw_px as f32, th_px as f32) / ppp);
            let mut jobs: Vec<egui::ClippedPrimitive> = Vec::new();
            for pr in &prims {
                let clip = pr.clip_rect.translate(-off);
                if !clip.intersects(tile_pts) {
                    continue;
                }
                let mut p2 = egui::ClippedPrimitive { clip_rect: clip, primitive: pr.primitive.clone() };
                if let egui::epaint::Primitive::Mesh(m) = &mut p2.primitive {
                    m.translate(-off);
                }
                jobs.push(p2);
            }
            let sd = egui_wgpu::ScreenDescriptor { size_in_pixels: [tw_px, th_px], pixels_per_point: ppp };
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("arm-export-tile"),
                size: wgpu::Extent3d { width: tw_px, height: th_px, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let view = tex.create_view(&Default::default());
            let row_bytes = tw_px * 4;
            let padded = row_bytes.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
            let buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("arm-export-readback"),
                size: padded as u64 * th_px as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut enc = device.create_command_encoder(&Default::default());
            let extra = renderer.update_buffers(device, queue, &mut enc, &jobs, &sd);
            {
                let mut pass = enc
                    .begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("arm-export"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: cr, g: cg, b: cb, a: 1.0 }), store: wgpu::StoreOp::Store },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    })
                    .forget_lifetime();
                renderer.render(&mut pass, &jobs, &sd);
            }
            enc.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(th_px) } },
                wgpu::Extent3d { width: tw_px, height: th_px, depth_or_array_layers: 1 },
            );
            queue.submit(extra.into_iter().chain(std::iter::once(enc.finish())));
            let (tx_ch, rx_ch) = std::sync::mpsc::channel();
            buf.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                let _ = tx_ch.send(r);
            });
            device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("graphics card: {e}"))?;
            rx_ch.recv().map_err(|e| e.to_string())?.map_err(|e| format!("graphics card: {e}"))?;
            {
                let data = buf.slice(..).get_mapped_range().map_err(|e| format!("graphics card: {e}"))?;
                for row in 0..th_px as usize {
                    let src = &data[row * padded as usize..row * padded as usize + row_bytes as usize];
                    let dst = ((ty as usize + row) * w as usize + tx as usize) * 4;
                    img[dst..dst + row_bytes as usize].copy_from_slice(src);
                }
            }
            buf.unmap();
            tex.destroy();
            tx += TILE;
        }
        ty += TILE;
    }
    for id in &frees {
        renderer.free_texture(id);
    }
    // the clear was opaque and egui blends over it, so alpha is already 255; make sure
    for px in img.chunks_exact_mut(4) {
        px[3] = 255;
    }
    Ok((w, h, img))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_size_follows_dpi() {
        assert_eq!(pixel_size(Vec2::new(600.0, 400.0), 96.0), (600, 400));
        assert_eq!(pixel_size(Vec2::new(600.0, 400.0), 300.0), (1875, 1250));
        assert_eq!(pixel_size(Vec2::new(0.1, 0.1), 72.0), (1, 1));
    }

    #[test]
    fn png_carries_its_dpi_and_still_decodes() {
        let px: Vec<u8> = (0..4 * 3 * 4).map(|i| i as u8).collect();
        let png = png_bytes(4, 3, &px, 300.0).unwrap();
        assert_eq!(&png[37..41], b"pHYs");
        assert_eq!(u32::from_be_bytes([png[41], png[42], png[43], png[44]]), 11811);
        let img = image::load_from_memory(&png).unwrap();
        assert_eq!((img.width(), img.height()), (4, 3));
    }

    #[test]
    fn crc_matches_the_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }
}
