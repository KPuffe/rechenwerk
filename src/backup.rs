//! "Daten sichern und wiederherstellen": back up into one ZIP file, restore chosen parts,
//! check/optimise the data and build a support package.
//!
//! Layout of a backup file (own structure, readable with any ZIP program):
//!   daten/daten.json             all data (customers, articles, documents, cash book, ...)
//!   druckvorlagen/vorlagen.json  company data, text blocks, reminder texts, colours
//!   logo/<file>                  the company logo picture
//!   artikelbilder/<id>_<file>    pictures of the articles
//!   belege/<file>                scanned receipts of the receipt folder
//!   info.txt                     when and with which program the backup was made
use crate::kit::*;
use crate::models::*;
use crate::{App, Confirm};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Shape, Stroke, Ui};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct BackupState {
    /// 0 = choice, 1 = back up, 2 = restore
    pub view: u8,
    pub target: String,
    pub source: String,
    pub part_data: bool,
    pub part_templates: bool,
}

#[derive(Serialize, Deserialize)]
struct Templates {
    company: Company,
    textblocks: Vec<TextBlock>,
    mahngebuehr: [f64; 3],
    mahntexte: [String; 3],
    style: u8,
}

pub fn default_folder() -> PathBuf {
    crate::output_dir().join("Sicherungen")
}

fn file_name_for_today() -> String {
    format!("Rechnungswerk-Sicherung_{}.zip", chrono::Local::now().format("%Y_%m_%d"))
}

fn safe_name(p: &str) -> String {
    Path::new(p).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_else(|| "datei".into())
}

/// Writes the whole backup file.
pub fn write_backup(db: &Db, target: &Path) -> Result<(), String> {
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(target).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut put = |zip: &mut zip::ZipWriter<std::fs::File>, name: &str, bytes: &[u8]| -> Result<(), String> {
        zip.start_file(name, opt).map_err(|e| e.to_string())?;
        zip.write_all(bytes).map_err(|e| e.to_string())
    };
    let data = serde_json::to_vec_pretty(db).map_err(|e| e.to_string())?;
    put(&mut zip, "daten/daten.json", &data)?;
    let t = Templates { company: db.company.clone(), textblocks: db.textblocks.clone(), mahngebuehr: db.mahngebuehr, mahntexte: db.mahntexte.clone(), style: db.style };
    put(&mut zip, "druckvorlagen/vorlagen.json", &serde_json::to_vec_pretty(&t).map_err(|e| e.to_string())?)?;
    if !db.company.logo_path.is_empty() {
        if let Ok(b) = std::fs::read(crate::resolve_path(&db.company.logo_path)) {
            put(&mut zip, &format!("logo/{}", safe_name(&db.company.logo_path)), &b)?;
        }
    }
    for a in db.articles.iter().filter(|a| !a.bild.is_empty()) {
        if let Ok(b) = std::fs::read(&a.bild) {
            put(&mut zip, &format!("artikelbilder/{}_{}", a.id, safe_name(&a.bild)), &b)?;
        }
    }
    for name in crate::belege::list_files() {
        if let Ok(b) = std::fs::read(crate::belege::path(&name)) {
            put(&mut zip, &format!("belege/{}", name), &b)?;
        }
    }
    let info = format!(
        "{} – Datensicherung\r\nErstellt: {}\r\nKunden/Lieferanten: {}\r\nArtikel: {}\r\nDokumente: {}\r\nKassenbuchungen: {}\r\n",
        crate::APP_NAME,
        chrono::Local::now().format("%d.%m.%Y %H:%M:%S"),
        db.contacts.len(),
        db.articles.len(),
        db.documents.len(),
        db.cash.len()
    );
    put(&mut zip, "info.txt", info.as_bytes())?;
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

/// What a backup file contains.
struct Loaded {
    db: Option<Db>,
    templates: Option<Templates>,
    logo: Option<(String, Vec<u8>)>,
    pictures: Vec<(u64, String, Vec<u8>)>,
    belege: Vec<(String, Vec<u8>)>,
}

fn read_backup(path: &Path) -> Result<Loaded, String> {
    // backups of earlier versions were a single JSON file
    if path.extension().map(|e| e.eq_ignore_ascii_case("json")).unwrap_or(false) {
        let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let db: Db = serde_json::from_str(&s).map_err(|_| "Die Datei ist keine gültige Sicherung.".to_string())?;
        return Ok(Loaded { db: Some(db), templates: None, logo: None, pictures: vec![], belege: vec![] });
    }
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(f).map_err(|_| "Die Datei ist keine gültige Sicherung (ZIP).".to_string())?;
    let mut out = Loaded { db: None, templates: None, logo: None, pictures: vec![], belege: vec![] };
    for i in 0..zip.len() {
        let mut e = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = e.name().to_string();
        let mut buf = vec![];
        e.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        if name == "daten/daten.json" {
            out.db = serde_json::from_slice(&buf).ok();
        } else if name == "druckvorlagen/vorlagen.json" {
            out.templates = serde_json::from_slice(&buf).ok();
        } else if let Some(f) = name.strip_prefix("logo/") {
            out.logo = Some((f.to_string(), buf));
        } else if let Some(f) = name.strip_prefix("belege/") {
            if !f.is_empty() && !f.contains(['/', '\\']) {
                out.belege.push((f.to_string(), buf));
            }
        } else if let Some(f) = name.strip_prefix("artikelbilder/") {
            if let Some((id, file)) = f.split_once('_') {
                if let Ok(id) = id.parse() {
                    out.pictures.push((id, file.to_string(), buf));
                }
            }
        }
    }
    if out.db.is_none() && out.templates.is_none() {
        return Err("In der Datei wurden keine Daten gefunden.".into());
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------
// Pictures for the big buttons

fn ellipse(c: Pos2, rx: f32, ry: f32) -> Vec<Pos2> {
    (0..32).map(|k| {
        let a = k as f32 / 32.0 * std::f32::consts::TAU;
        c + vec2(a.cos() * rx, a.sin() * ry)
    }).collect()
}

fn database(p: &egui::Painter, c: Pos2, s: f32) {
    let w = s * 0.62;
    let h = s * 0.7;
    let top = c.y - h / 2.0;
    let body = Rect::from_min_max(pos2(c.x - w / 2.0, top), pos2(c.x + w / 2.0, top + h));
    vgrad(p, body, Color32::from_rgb(200, 205, 214), Color32::from_rgb(120, 128, 142));
    p.add(Shape::convex_polygon(ellipse(pos2(c.x, body.bottom()), w / 2.0, s * 0.1), Color32::from_rgb(120, 128, 142), Stroke::NONE));
    for k in 1..3 {
        let y = top + h * k as f32 / 3.0;
        p.add(Shape::line(ellipse(pos2(c.x, y), w / 2.0, s * 0.1).into_iter().skip(1).take(15).collect(), Stroke::new(1.5, Color32::from_rgb(235, 238, 244))));
    }
    p.add(Shape::convex_polygon(ellipse(pos2(c.x, top), w / 2.0, s * 0.1), Color32::from_rgb(228, 232, 238), Stroke::new(1.0, Color32::from_rgb(140, 148, 160))));
}

/// Arrow pointing right (into the database) or left (out of it).
fn arrow(p: &egui::Painter, c: Pos2, s: f32, right: bool, col: Color32) {
    let d = if right { 1.0 } else { -1.0 };
    // head triangle + shaft
    let head = vec![c + vec2(0.05 * s * d, -0.24 * s), c + vec2(0.32 * s * d, 0.0), c + vec2(0.05 * s * d, 0.24 * s)];
    p.add(Shape::convex_polygon(head, col, Stroke::NONE));
    p.rect_filled(Rect::from_two_pos(c + vec2(-0.30 * s * d, -0.10 * s), c + vec2(0.06 * s * d, 0.10 * s)), 1.0, col);
}

fn refresh(p: &egui::Painter, c: Pos2, s: f32, col: Color32) {
    let r = s * 0.3;
    for half in 0..2 {
        let a0 = half as f32 * std::f32::consts::PI + 0.35;
        let pts: Vec<Pos2> = (0..=20).map(|k| {
            let a = a0 + k as f32 / 20.0 * 2.3;
            c + vec2(a.cos() * r, a.sin() * r)
        }).collect();
        let end = *pts.last().unwrap();
        let a = a0 + 2.3;
        let tangent = vec2(-a.sin(), a.cos());
        let normal = vec2(a.cos(), a.sin());
        p.add(Shape::line(pts, Stroke::new(s * 0.09, col)));
        p.add(Shape::convex_polygon(vec![end + tangent * s * 0.13, end + normal * s * 0.11, end - normal * s * 0.11], col, Stroke::NONE));
    }
}

fn lifebuoy(p: &egui::Painter, c: Pos2, r: f32) {
    let pal = cur();
    let ring = if pal.classic { Color32::from_rgb(200, 225, 245) } else { Color32::from_rgb(214, 226, 240) };
    let band = if pal.classic { Color32::from_rgb(150, 110, 140) } else { Color32::from_rgb(220, 120, 110) };
    p.circle_stroke(c, r, Stroke::new(r * 0.42, ring));
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
        let pts: Vec<Pos2> = (0..=6).map(|j| {
            let b = a - 0.25 + j as f32 / 6.0 * 0.5;
            c + vec2(b.cos() * r, b.sin() * r)
        }).collect();
        p.add(Shape::line(pts, Stroke::new(r * 0.44, band)));
    }
}

fn warning(p: &egui::Painter, c: Pos2, s: f32) {
    let pts = vec![c + vec2(0.0, -s * 0.5), c + vec2(s * 0.55, s * 0.45), c + vec2(-s * 0.55, s * 0.45)];
    p.add(Shape::convex_polygon(pts, Color32::from_rgb(250, 204, 21), Stroke::new(1.0, Color32::from_rgb(160, 120, 0))));
    p.text(c + vec2(0.0, s * 0.08), Align2::CENTER_CENTER, "!", bold(s * 0.6), Color32::from_rgb(40, 40, 40));
}

/// Large square button with a picture on top and the caption below.
fn tile(ui: &mut Ui, r: Rect, label: &str, picture: &dyn Fn(&egui::Painter, Pos2, f32)) -> bool {
    let pal = cur();
    let resp = ui.allocate_rect(r, egui::Sense::click());
    let p = ui.painter();
    let round = if pal.classic { 3.0 } else { 10.0 };
    if !pal.classic {
        p.rect_filled(r.translate(vec2(0.0, 2.0)), round, Color32::from_black_alpha(14));
    }
    let fill = if resp.hovered() { pal.sel_fill } else if pal.classic { Color32::from_rgb(246, 246, 248) } else { Color32::WHITE };
    p.rect_filled(r, round, fill);
    p.rect_stroke(r, round, Stroke::new(1.0, if resp.hovered() { pal.accent } else { pal.card_border }));
    picture(p, pos2(r.center().x, r.top() + r.height() * 0.4), r.height() * 0.55);
    p.text(pos2(r.center().x, r.bottom() - 20.0), Align2::CENTER_CENTER, label, reg(13.5), TEXT);
    resp.clicked()
}

impl App {
    pub fn backup_screen(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        backdrop(ui, &pal);
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let o = full.min;
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(x, y), vec2(w, h));
        if button(ui, at(12.0, 12.0, 90.0, 44.0), Some(Icon::Back), "Zurück", false).clicked() {
            if self.bk.view == 0 {
                self.back();
            } else {
                self.bk.view = 0;
            }
            return;
        }
        section_title(ui, o + vec2(176.0, 14.0), None, "Daten sichern und wiederherstellen", &pal, 30.0);
        lifebuoy(ui.painter(), pos2(o.x + 80.0, full.bottom() - 100.0), 48.0);
        let green = Color32::from_rgb(60, 170, 60);
        let red = Color32::from_rgb(200, 50, 40);
        let blue = if pal.classic { Color32::from_rgb(40, 120, 210) } else { pal.accent };
        let (t1, t2, t3) = (at(176.0, 100.0, 140.0, 120.0), at(340.0, 100.0, 140.0, 120.0), at(504.0, 100.0, 140.0, 120.0));
        match self.bk.view {
            0 => {
                if tile(ui, t1, "Sichern", &|p, c, s| {
                    database(p, c + vec2(s * 0.12, 0.0), s);
                    arrow(p, c + vec2(-s * 0.18, s * 0.08), s * 0.8, true, green);
                }) {
                    self.bk.view = 1;
                    if self.bk.target.is_empty() {
                        self.bk.target = default_folder().join(file_name_for_today()).display().to_string();
                    }
                }
                if tile(ui, t2, "Wiederherstellen", &|p, c, s| {
                    database(p, c + vec2(s * 0.12, 0.0), s);
                    arrow(p, c + vec2(-s * 0.18, s * 0.08), s * 0.8, false, red);
                }) {
                    self.bk.view = 2;
                    self.bk.part_data = true;
                    self.bk.part_templates = true;
                }
                if tile(ui, t3, "Optimieren", &|p, c, s| refresh(p, c, s, blue)) {
                    let msg = self.optimize();
                    self.toast(&ctx, msg);
                }
                if button_sized(ui, at(668.0, 100.0, 190.0, 26.0), Some(Icon::BoxIcon), "Supportpaket schnüren", 12.5).on_hover_text("Erstellt eine ZIP-Datei mit Ihren Daten und Programm-Infos, z. B. für eine Fehlersuche").clicked() {
                    self.support_package(&ctx);
                }
                let last = if self.db.letzte_sicherung.is_empty() { "noch keine".to_string() } else { self.db.letzte_sicherung.clone() };
                label_at(ui, o + vec2(176.0, 248.0), &format!("Letzte Sicherung: {}", last));
                {
                    #[allow(deprecated)]
                    let mut cu = ui.child_ui(at(176.0, 272.0, 420.0, 26.0), egui::Layout::left_to_right(egui::Align::Center), None);
                    let mut changed = cu.checkbox(&mut self.db.sicherung_erinnern, "Erinnere mich an die Sicherung alle").changed();
                    changed |= cu.add(egui::DragValue::new(&mut self.db.sicherung_tage).range(1..=365)).changed();
                    cu.label("Tage");
                    if changed {
                        self.save();
                    }
                }
                warning(ui.painter(), o + vec2(190.0, 322.0), 26.0);
                label_at(ui, o + vec2(214.0, 316.0), "Bitte bearbeiten Sie während des Sicherns oder Wiederherstellens keine Daten.");
                label_at(ui, o + vec2(214.0, 334.0), "Beim Wiederherstellen werden die gewählten Teile Ihrer aktuellen Daten ersetzt –");
                label_at(ui, o + vec2(214.0, 352.0), "vorher wird automatisch eine Sicherung des jetzigen Stands angelegt.");
            }
            1 => {
                if tile(ui, t1, "Ordner wählen", &|p, c, s| draw_icon(p, Rect::from_center_size(c, vec2(s, s)), Icon::Folder)) {
                    let start = Path::new(&self.bk.target).parent().map(|p| p.to_path_buf()).unwrap_or_else(default_folder);
                    let _ = std::fs::create_dir_all(&start);
                    if let Some(dir) = rfd::FileDialog::new().set_title("Ordner für die Datensicherung wählen").set_directory(&start).pick_folder() {
                        self.bk.target = dir.join(file_name_for_today()).display().to_string();
                    }
                }
                label_at(ui, o + vec2(340.0, 108.0), "Datensicherung speichern nach ...");
                let br = at(340.0, 122.0, 356.0, 98.0);
                ui.painter().rect_filled(br, 6.0, Color32::WHITE);
                ui.painter().rect_stroke(br, 6.0, Stroke::new(1.0, pal.card_border));
                ui.put(br.shrink(8.0), egui::TextEdit::multiline(&mut self.bk.target).frame(false).desired_width(br.width() - 16.0));
                if tile(ui, at(720.0, 100.0, 140.0, 120.0), "Starten", &|p, c, s| draw_icon(p, Rect::from_center_size(c, vec2(s, s)), Icon::Check)) {
                    let target = PathBuf::from(self.bk.target.trim());
                    match write_backup(&self.db, &target) {
                        Ok(_) => {
                            self.db.letzte_sicherung = chrono::Local::now().format("%d.%m.%Y %H:%M:%S").to_string();
                            self.save();
                            self.toast(&ctx, format!("Sicherung erstellt: {}", target.display()));
                            if let Some(dir) = target.parent() {
                                crate::open_path(dir);
                            }
                            self.bk.view = 0;
                        }
                        Err(e) => self.toast(&ctx, format!("Sicherung fehlgeschlagen: {}", e)),
                    }
                }
                label_at(ui, o + vec2(176.0, 250.0), "Gesichert werden alle Daten, Firmendaten und Texte, das Logo und die Artikelbilder – in einer einzigen ZIP-Datei.");
            }
            _ => {
                if tile(ui, t1, "Datei wählen", &|p, c, s| draw_icon(p, Rect::from_center_size(c, vec2(s, s)), Icon::Folder)) {
                    let start = default_folder();
                    let _ = std::fs::create_dir_all(&start);
                    if let Some(f) = rfd::FileDialog::new().set_title("Sicherungsdatei wählen").set_directory(&start).add_filter("Sicherung", &["zip", "json"]).pick_file() {
                        self.bk.source = f.display().to_string();
                    }
                }
                label_at(ui, o + vec2(340.0, 108.0), "Welche Teile der Sicherung wollen Sie wiederherstellen?");
                let br = at(340.0, 122.0, 356.0, 98.0);
                ui.painter().rect_filled(br, 6.0, Color32::WHITE);
                ui.painter().rect_stroke(br, 6.0, Stroke::new(1.0, pal.card_border));
                {
                    #[allow(deprecated)]
                    let mut cu = ui.child_ui(Rect::from_min_size(br.min + vec2(12.0, 10.0), vec2(330.0, 56.0)), egui::Layout::top_down(egui::Align::Min), None);
                    cu.spacing_mut().item_spacing.y = 8.0;
                    cu.checkbox(&mut self.bk.part_data, "Daten (Kunden, Artikel, Dokumente, Kasse)");
                    cu.checkbox(&mut self.bk.part_templates, "Druckvorlagen (Firma, Logo, Texte)");
                }
                let shown = if self.bk.source.is_empty() { "Noch keine Datei gewählt".to_string() } else { safe_name(&self.bk.source) };
                ui.painter().with_clip_rect(br.shrink(4.0)).text(br.min + vec2(14.0, 80.0), Align2::LEFT_CENTER, format!("Datei: {}", shown), reg(12.0), Color32::from_rgb(90, 100, 115));
                if tile(ui, at(720.0, 100.0, 140.0, 120.0), "Starten", &|p, c, s| draw_icon(p, Rect::from_center_size(c, vec2(s, s)), Icon::Check)) {
                    if self.bk.source.trim().is_empty() {
                        self.toast(&ctx, "Bitte zuerst die Sicherungsdatei wählen");
                    } else if !self.bk.part_data && !self.bk.part_templates {
                        self.toast(&ctx, "Bitte mindestens einen Teil auswählen");
                    } else {
                        self.confirm = Some(("Die gewählten Teile Ihrer aktuellen Daten durch die Sicherung ersetzen?".into(), Confirm::RestoreBackup));
                    }
                }
                if !self.bk.source.is_empty() {
                    label_at(ui, o + vec2(176.0, 250.0), &self.bk.source.clone());
                }
            }
        }
    }

    /// Called after the person confirmed the restore.
    pub fn restore_backup(&mut self, ctx: &egui::Context) {
        let path = PathBuf::from(self.bk.source.trim());
        let loaded = match read_backup(&path) {
            Ok(l) => l,
            Err(e) => {
                self.toast(ctx, format!("Wiederherstellen nicht möglich: {}", e));
                return;
            }
        };
        // keep the current state first
        let safety = default_folder().join(format!("vor-Wiederherstellung_{}.zip", chrono::Local::now().format("%Y_%m_%d_%H-%M-%S")));
        if let Err(e) = write_backup(&self.db, &safety) {
            self.toast(ctx, format!("Abgebrochen – aktueller Stand konnte nicht gesichert werden: {}", e));
            return;
        }
        let dir = crate::data_dir();
        let mut parts = vec![];
        if self.bk.part_data {
            if let Some(src) = &loaded.db {
                self.db.contacts = src.contacts.clone();
                self.db.articles = src.articles.clone();
                self.db.documents = src.documents.clone();
                self.db.cash = src.cash.clone();
                self.db.expenses = src.expenses.clone();
                self.db.bank = src.bank.clone();
                self.db.kasse_anfang = src.kasse_anfang;
                self.db.notizen = src.notizen.clone();
                self.db.next_id = self.db.next_id.max(src.next_id);
                let pic_dir = dir.join("Artikelbilder");
                for (id, file, bytes) in &loaded.pictures {
                    let _ = std::fs::create_dir_all(&pic_dir);
                    let p = pic_dir.join(format!("{}_{}", id, file));
                    if std::fs::write(&p, bytes).is_ok() {
                        if let Some(a) = self.db.articles.iter_mut().find(|a| a.id == *id) {
                            a.bild = p.display().to_string();
                        }
                    }
                }
                if !loaded.belege.is_empty() {
                    let bd = crate::belege::dir();
                    let _ = std::fs::create_dir_all(&bd);
                    for (file, bytes) in &loaded.belege {
                        let _ = std::fs::write(bd.join(file), bytes);
                    }
                }
                parts.push("Daten");
            }
        }
        if self.bk.part_templates {
            let t = loaded.templates.or_else(|| loaded.db.as_ref().map(|d| Templates { company: d.company.clone(), textblocks: d.textblocks.clone(), mahngebuehr: d.mahngebuehr, mahntexte: d.mahntexte.clone(), style: d.style }));
            if let Some(t) = t {
                self.db.company = t.company;
                self.db.textblocks = t.textblocks;
                self.db.mahngebuehr = t.mahngebuehr;
                self.db.mahntexte = t.mahntexte;
                self.db.style = t.style;
                if let Some((file, bytes)) = &loaded.logo {
                    let ld = dir.join("Logo");
                    let _ = std::fs::create_dir_all(&ld);
                    let p = ld.join(file);
                    if std::fs::write(&p, bytes).is_ok() {
                        self.db.company.logo_path = p.display().to_string();
                    }
                }
                self.logo_input = self.db.company.logo_path.clone();
                parts.push("Druckvorlagen");
            }
        }
        self.save();
        self.art_img = None;
        if parts.is_empty() {
            self.toast(ctx, "Die Sicherung enthält die gewählten Teile nicht");
        } else {
            self.toast(ctx, format!("Wiederhergestellt: {}", parts.join(" und ")));
            self.bk.view = 0;
        }
    }

    /// Checks the data for loose ends and writes it again.
    fn optimize(&mut self) -> String {
        let mut fixed = 0;
        let ids: std::collections::HashSet<u64> = self.db.contacts.iter().map(|c| c.id).collect();
        for d in self.db.documents.iter_mut() {
            if let Some(k) = d.kunde_id {
                if !ids.contains(&k) {
                    d.kunde_id = None;
                    fixed += 1;
                }
            }
            let before = d.positionen.len();
            d.positionen.retain(|p| !(p.text.trim().is_empty() && p.beschreibung.trim().is_empty() && p.preis == 0.0));
            fixed += before - d.positionen.len();
        }
        let max_id = self
            .db
            .documents
            .iter()
            .map(|d| d.id)
            .chain(self.db.contacts.iter().map(|c| c.id))
            .chain(self.db.articles.iter().map(|a| a.id))
            .chain(self.db.cash.iter().map(|c| c.id))
            .chain(self.db.expenses.iter().map(|e| e.id))
            .max()
            .unwrap_or(0);
        if self.db.next_id < max_id {
            self.db.next_id = max_id;
            fixed += 1;
        }
        self.save();
        if fixed == 0 {
            "Daten geprüft – alles in Ordnung.".into()
        } else {
            format!("Daten geprüft – {} Stelle(n) bereinigt.", fixed)
        }
    }

    fn support_package(&mut self, ctx: &egui::Context) {
        let target = crate::output_dir().join(format!("Supportpaket_{}.zip", chrono::Local::now().format("%Y_%m_%d_%H-%M")));
        match write_backup(&self.db, &target) {
            Ok(_) => {
                self.toast(ctx, format!("Supportpaket erstellt: {}", target.display()));
                if let Some(dir) = target.parent() {
                    crate::open_path(dir);
                }
            }
            Err(e) => self.toast(ctx, format!("Supportpaket fehlgeschlagen: {}", e)),
        }
    }

    /// Shows a hint on start when the last backup is older than the chosen number of days.
    pub fn backup_reminder(&mut self, ctx: &egui::Context) {
        if !self.db.sicherung_erinnern || self.screenshot.is_some() {
            return;
        }
        let last = chrono::NaiveDateTime::parse_from_str(&self.db.letzte_sicherung, "%d.%m.%Y %H:%M:%S").ok();
        let due = match last {
            Some(l) => (chrono::Local::now().naive_local() - l).num_days() >= self.db.sicherung_tage.max(1) as i64,
            None => true,
        };
        if due {
            self.toast(ctx, "Zeit für eine Datensicherung – Startseite > Daten sichern und wiederherstellen");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_round_trip() {
        let db = crate::sample::sample_db();
        let p = std::env::temp_dir().join("rw_backup_test.zip");
        write_backup(&db, &p).unwrap();
        let l = read_backup(&p).unwrap();
        let back = l.db.unwrap();
        assert_eq!(back.documents.len(), db.documents.len());
        assert_eq!(back.articles.len(), db.articles.len());
        assert_eq!(l.templates.unwrap().company.firmenname, db.company.firmenname);
        let _ = std::fs::remove_file(p);
    }
}
