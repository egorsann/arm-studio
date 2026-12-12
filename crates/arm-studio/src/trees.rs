//! The two left trees of every data page (the AMS Studio pairing): tree 1 is the collection - the folder and its
//! specimen files with their counts; tree 2 is the sub-specimens (cubes) of the selected file, ordered and filtered
//! like AMS's sub-specimen list, with single click selecting and ctrl/shift clicking adding to the selection.

use crate::app::App;
use egui::{Pos2, RichText, Vec2};

fn file_name(p: &std::path::Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| p.display().to_string())
}

/// Tree 1: the folder of specimen files and one row per file with its cube count.
pub fn collection_tree(app: &mut App, ui: &mut egui::Ui) {
    let dark = app.prefs.dark;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Folder").strong());
        let w = ui.available_width();
        ui.allocate_space(Vec2::new((w - 80.0).max(0.0), 0.0));
        if ui.small_button("«").on_hover_text("Hide the collection tree").clicked() {
            app.prefs.browser_open = false;
        }
    });
    ui.horizontal(|ui| {
        if ui.small_button("Choose ...").on_hover_text("Folder of specimen files").clicked() {
            let mut d = crate::fdialog::FileDialog::new().set_title("Folder of specimen files");
            if let Some(x) = app.br_dir.clone() {
                d = d.set_directory(x);
            }
            if let Some(dir) = d.pick_folder() {
                app.set_browser_dir(dir);
            }
        }
        if ui.small_button("Refresh").on_hover_text("Read the folder again from disk").clicked() {
            app.refresh_file_list();
        }
    });
    if let Some(d) = app.br_dir.clone() {
        ui.label(RichText::new(d.display().to_string()).weak().small().monospace());
    }
    let files: Vec<std::path::PathBuf> = app.br_files.clone();
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for (i, f) in files.iter().enumerate() {
            let n = app.br_counts.get(i).copied().unwrap_or(0);
            let sel = app.br_cur == Some(i);
            let t = RichText::new(format!("{}  (n={})", file_name(f), n)).monospace();
            let t = if sel && dark { t.color(egui::Color32::WHITE) } else { t };
            if ui.add(egui::Button::selectable(sel, t).min_size(Vec2::new(ui.available_width(), 0.0))).clicked() {
                app.select_file(i);
            }
        }
    });
}

/// Tree 2: the cubes of the selected file, with AMS's sort icons, a filter box and a hide-unselected toggle.
pub fn sub_specimen_tree(app: &mut App, ui: &mut egui::Ui) {
    let dark = app.prefs.dark;
    ui.horizontal(|ui| {
        let title = app.br_cur.and_then(|i| app.br_files.get(i)).map(|p| file_name(p)).unwrap_or_else(|| "Sub-specimens".into());
        ui.label(RichText::new(title).strong().small());
        let w = ui.available_width();
        ui.allocate_space(Vec2::new((w - 60.0).max(0.0), 0.0));
        if ui.small_button("«").on_hover_text("Hide the sub-specimen tree").clicked() {
            app.prefs.tree2_open = false;
        }
    });
    ui.horizontal(|ui| {
        let sort = if app.cube_rev { "Z-A" } else { "A-Z" };
        if ui.small_button(sort).on_hover_text("Sort the cubes alphabetically / in reverse").clicked() {
            app.cube_rev = !app.cube_rev;
        }
        let mut f = app.cube_filter.clone();
        if ui.add(egui::TextEdit::singleline(&mut f).hint_text("filter").desired_width(70.0)).changed() {
            app.cube_filter = f;
        }
    });
    ui.checkbox(&mut app.cube_sel_only, "Selected only").on_hover_text("Hide the cubes that are not in the selection (ctrl-click adds one)");
    let rows = app.cube_rows();
    const ROW_H: f32 = 20.0;
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let mut started: Option<usize> = None;
    let mut clicked: Option<usize> = None;
    let mut dbl: Option<usize> = None;
    let mut hot: Option<usize> = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show_rows(ui, ROW_H, rows.len(), |ui, range| {
            for pos in range {
                let k = rows[pos];
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), egui::Sense::click_and_drag());
                let cur = app.pv_cur == k;
                let selected = app.sel_cubes.contains(&k);
                // row background: selection fills it, the current cube gets a stronger tint, hover a faint one
                let bg = if selected {
                    egui::Color32::from_rgb(0x2a, 0x3d, 0x66)
                } else if cur {
                    ui.visuals().selection.bg_fill.gamma_multiply(0.55)
                } else if resp.hovered() {
                    ui.visuals().widgets.hovered.weak_bg_fill
                } else {
                    egui::Color32::TRANSPARENT
                };
                if bg != egui::Color32::TRANSPARENT {
                    ui.painter().rect_filled(rect, 2.0, bg);
                }
                let name = app.pv_specs.get(k).map(|sp| sp.header.name.clone()).unwrap_or_default();
                let col = if selected { app.pal_saved() } else if cur && dark { egui::Color32::WHITE } else { ui.visuals().text_color() };
                ui.painter().text(
                    Pos2::new(rect.min.x + 8.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    &name,
                    egui::FontId::monospace(12.0),
                    col,
                );
                let tip = if k == app.cur_cube() {
                    "Shown in the cards; click again clears it, ctrl-click toggles, shift-click extends from the last anchor"
                } else {
                    "Click to show it in the cards and select only it; ctrl-click adds or removes; drag rubber-bands over rows"
                };
                let resp = resp.on_hover_text(tip);
                if resp.drag_started() {
                    started = Some(pos);
                } else if resp.clicked() {
                    clicked = Some(k);
                }
                if resp.double_clicked() {
                    dbl = Some(k);
                }
                if pointer.map_or(false, |pt| rect.contains(pt)) {
                    hot = Some(pos);
                }
            }
        });
    let mods = ui.input(|i| i.modifiers);
    let down = ui.input(|i| i.pointer.primary_down());
    if !down {
        app.cube_drag = None;
    }
    if let Some(pos) = started {
        // ctrl (or command) held at the start of the drag keeps what was already selected, like AMS's list drag
        let additive = mods.ctrl || mods.command;
        let base: Vec<usize> = if additive { app.sel_cubes.clone() } else { vec![] };
        app.cube_drag = Some((pos, additive, base));
    }
    if down && app.cube_drag.is_some() {
        if let (Some(d), Some(cur)) = (&app.cube_drag, hot) {
            let (lo, hi) = (d.0.min(cur), d.0.max(cur));
            let mut sel = d.2.clone();
            for k in &rows[lo..=hi] {
                if !sel.contains(k) {
                    sel.push(*k);
                }
            }
            app.sel_cubes = sel;
        }
    } else if let Some(k) = clicked {
        // AMS's click rules: shift extends from the anchor over the rows as shown, ctrl toggles one row,
        // a plain click selects only this cube (clicking it again when it is the only one clears)
        if mods.shift {
            if let Some(a) = app.cube_anchor {
                if let (Some(pa), Some(pi)) = (rows.iter().position(|&o| o == a), rows.iter().position(|&o| o == k)) {
                    for &j in &rows[pa.min(pi)..=pa.max(pi)] {
                        if !app.sel_cubes.contains(&j) {
                            app.sel_cubes.push(j);
                        }
                    }
                }
            }
            app.cube_anchor = Some(k);
        } else if mods.ctrl || mods.command {
            match app.sel_cubes.iter().position(|&x| x == k) {
                Some(x) => {
                    app.sel_cubes.remove(x);
                }
                None => app.sel_cubes.push(k),
            }
            app.cube_anchor = Some(k);
        } else {
            let was = app.sel_cubes.len() == 1 && app.sel_cubes[0] == k;
            app.sel_cubes.clear();
            if !was {
                app.sel_cubes.push(k);
            }
            app.pv_cur = k;
            app.cube_anchor = Some(k);
        }
    }
    if let Some(k) = dbl {
        app.mode = crate::app::Mode::Preview;
        let _ = k;
    }
}
