//! The two left trees of every data page (the AMS Studio pairing): tree 1 is the collection - the folder and its
//! specimen files with their counts; tree 2 is the sub-specimens (cubes) of the selected file, ordered and filtered
//! like AMS's sub-specimen list, with single click selecting and ctrl/shift clicking adding to the selection.

use crate::app::App;
use egui::{RichText, Vec2};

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
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for k in rows {
            let name = app.pv_specs.get(k).map(|s| s.header.name.clone()).unwrap_or_default();
            let cur = app.pv_cur == k;
            let selected = app.sel_cubes.contains(&k);
            let mut t = RichText::new(&name).monospace();
            if selected {
                t = t.color(app.pal_saved());
            } else if cur && dark {
                t = t.color(egui::Color32::WHITE);
            }
            let tip = if cur {
                let n = app.cur_cube();
                let recs = app.pv_specs.get(n).map(|sp| sp.records.len()).unwrap_or(0);
                format!("Shown in the cards (n={recs} records); ctrl-click adds or removes it from the selection")
            } else {
                "Click to show it in the cards; ctrl-click adds or removes it from the selection".to_string()
            };
            let mut resp = ui.add(egui::Button::selectable(cur, t).min_size(Vec2::new(ui.available_width(), 0.0)));
            resp = resp.on_hover_text(tip);
            if resp.clicked() {
                let mods = ui.input(|i| i.modifiers);
                if mods.ctrl || mods.shift || mods.command {
                    app.toggle_cube(k);
                } else {
                    app.set_cur_cube(k);
                }
            }
            if resp.double_clicked() {
                app.mode = crate::app::Mode::Preview;
            }
        }
    });
}
