//! Receipt folder ("Belege" inside the data folder) and the receipt viewer.
//! The viewer is an own window that can be placed next to the program. It shows PDF, JPG and
//! PNG files with zoom and page navigation and links a receipt to a cash booking or an expense.

use crate::kit::*;
use crate::models::{fmt_date};
use crate::App;
use egui::{vec2, Color32, Context, Rect, TextureHandle};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

pub fn dir() -> PathBuf {
    crate::data_dir().join("Belege")
}

pub fn path(name: &str) -> PathBuf {
    dir().join(name)
}

pub fn is_receipt(name: &str) -> bool {
    let l = name.to_lowercase();
    [".pdf", ".jpg", ".jpeg", ".png"].iter().any(|e| l.ends_with(e))
}

/// short kind for lists: PDF / JPG / PNG
pub fn kind(name: &str) -> String {
    if name.is_empty() {
        return String::new();
    }
    let e = Path::new(name).extension().map(|e| e.to_string_lossy().to_uppercase()).unwrap_or_default();
    if e == "JPEG" { "JPG".into() } else { e }
}

pub fn list_files() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir())
        .map(|rd| rd.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| is_receipt(n)).collect())
        .unwrap_or_default();
    v.sort_by_key(|a| a.to_lowercase());
    v
}

/// Copies a file into the receipt folder (new name when the name is taken) and returns its name.
pub fn import(src: &Path) -> Result<String, String> {
    let d = dir();
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let name = src.file_name().map(|n| n.to_string_lossy().to_string()).ok_or("kein Dateiname")?;
    if !is_receipt(&name) {
        return Err(format!("{}: nur PDF, JPG oder PNG", name));
    }
    if src.parent().map(|p| p == d).unwrap_or(false) {
        return Ok(name);
    }
    let stem = Path::new(&name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = Path::new(&name).extension().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut target = name.clone();
    let mut i = 2;
    while d.join(&target).exists() {
        target = format!("{} ({}).{}", stem, i, ext);
        i += 1;
    }
    std::fs::copy(src, d.join(&target)).map_err(|e| e.to_string())?;
    Ok(target)
}

/// Bookings a receipt is linked to, readable
pub fn links(db: &crate::models::Db, name: &str) -> Vec<String> {
    if name.is_empty() {
        return vec![];
    }
    let mut v = vec![];
    for c in db.cash.iter().filter(|c| c.beleg == name) {
        v.push(format!("Kasse Nr. {} vom {} – {}", c.nummer, fmt_date(c.datum), c.text.lines().next().unwrap_or("")));
    }
    for e in db.expenses.iter().filter(|e| e.beleg == name) {
        v.push(format!("Ausgabe {} vom {} – {} €", e.lieferant, fmt_date(e.datum), money(e.brutto)));
    }
    v
}

// ------------------------------------------------------------------------------------------------
// rendering (in a worker thread)

struct Rendered {
    img: egui::ColorImage,
    pages: usize,
    /// size of the page at 100 % in screen points
    natural: [f32; 2],
}

fn to_color_image(img: image::DynamicImage) -> egui::ColorImage {
    let img = if img.width().max(img.height()) > 6000 { img.resize(6000, 6000, image::imageops::FilterType::Triangle) } else { img };
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw())
}

fn render(p: &Path, page: usize, width: u32) -> Result<Rendered, String> {
    if !p.is_file() {
        return Err("Die Datei wurde nicht gefunden.".into());
    }
    let pdf = p.extension().map(|e| e.eq_ignore_ascii_case("pdf")).unwrap_or(false);
    if !pdf {
        let img = image::open(p).map_err(|e| format!("Bild kann nicht gelesen werden: {}", e))?;
        let natural = [img.width() as f32, img.height() as f32];
        return Ok(Rendered { img: to_color_image(img), pages: 1, natural });
    }
    let (png, pages, natural) = render_pdf(p, page, width)?;
    let img = image::load_from_memory(&png).map_err(|e| e.to_string())?;
    Ok(Rendered { img: to_color_image(img), pages, natural })
}

/// PDF page as PNG bytes, number of pages and page size at 100 % (Windows: built-in PDF renderer)
#[cfg(windows)]
fn render_pdf(p: &Path, page: usize, width: u32) -> Result<(Vec<u8>, usize, [f32; 2]), String> {
    use windows::core::HSTRING;
    use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
    use windows::Storage::StorageFile;
    use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};
    unsafe {
        let _ = windows::Win32::System::WinRT::RoInitialize(windows::Win32::System::WinRT::RO_INIT_MULTITHREADED);
    }
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let run = || -> windows::core::Result<(Vec<u8>, usize, [f32; 2])> {
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(abs.as_path()))?.get()?;
        let doc = PdfDocument::LoadFromFileAsync(&file)?.get()?;
        let n = doc.PageCount()? as usize;
        let pg = doc.GetPage(page.min(n.saturating_sub(1)) as u32)?;
        let size = pg.Size()?;
        let opts = PdfPageRenderOptions::new()?;
        opts.SetDestinationWidth(width)?;
        let stream = InMemoryRandomAccessStream::new()?;
        pg.RenderWithOptionsToStreamAsync(&stream, &opts)?.get()?;
        let len = stream.Size()? as u32;
        let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
        reader.LoadAsync(len)?.get()?;
        let mut buf = vec![0u8; len as usize];
        reader.ReadBytes(&mut buf)?;
        Ok((buf, n, [size.Width, size.Height]))
    };
    run().map_err(|e| format!("PDF kann nicht angezeigt werden: {}", e.message()))
}

/// macOS: Quick Look renders the first page; other systems: pdftoppm when installed
#[cfg(not(windows))]
fn render_pdf(p: &Path, page: usize, width: u32) -> Result<(Vec<u8>, usize, [f32; 2]), String> {
    use std::process::Command;
    let tmp = std::env::temp_dir().join(format!("rw_beleg_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if cfg!(target_os = "macos") {
        let _ = Command::new("qlmanage").args(["-t", "-s", &width.to_string(), "-o"]).arg(&tmp).arg(p).output();
        let out = tmp.join(format!("{}.png", name));
        if let Ok(b) = std::fs::read(&out) {
            let _ = std::fs::remove_file(&out);
            let img = image::load_from_memory(&b).map_err(|e| e.to_string())?;
            let s = 595.0 / img.width().max(1) as f32 * 1.333;
            return Ok((b, 1, [img.width() as f32 * s, img.height() as f32 * s]));
        }
        let out = tmp.join("seite.png");
        let _ = Command::new("sips").args(["-s", "format", "png"]).arg(p).arg("--out").arg(&out).output();
        let b = std::fs::read(&out).map_err(|_| "PDF-Vorschau nicht möglich – bitte „Extern öffnen“ verwenden.".to_string())?;
        let img = image::load_from_memory(&b).map_err(|e| e.to_string())?;
        return Ok((b, 1, [img.width() as f32 * 1.333, img.height() as f32 * 1.333]));
    }
    let base = tmp.join("seite");
    let pg = (page + 1).to_string();
    let _ = Command::new("pdftoppm").args(["-png", "-singlefile", "-scale-to-x", &width.to_string(), "-scale-to-y", "-1", "-f", &pg, "-l", &pg]).arg(p).arg(&base).output();
    let b = std::fs::read(base.with_extension("png")).map_err(|_| "PDF-Vorschau nicht möglich – bitte „Extern öffnen“ verwenden.".to_string())?;
    let pages = Command::new("pdfinfo")
        .arg(p)
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).lines().find_map(|l| l.strip_prefix("Pages:").and_then(|x| x.trim().parse().ok())))
        .unwrap_or(1);
    let img = image::load_from_memory(&b).map_err(|e| e.to_string())?;
    let s = 595.0 * 1.333 / img.width().max(1) as f32;
    Ok((b, pages, [img.width() as f32 * s, img.height() as f32 * s]))
}

// ------------------------------------------------------------------------------------------------
// viewer state

#[derive(Clone, Copy, PartialEq)]
pub enum Fit {
    Page,
    Width,
    Free,
}

pub struct Viewer {
    pub open: bool,
    pub files: Vec<String>,
    scanned: f64,
    pub sel: Option<String>,
    pub filter: String,
    pub only_free: bool,
    pub page: usize,
    pub pages: usize,
    pub scale: f32,
    pub fit: Fit,
    /// expense selected in the expense list (link target)
    pub exp_sel: Option<u64>,
    /// where the window was put when it was opened
    pos: Option<egui::Pos2>,
    tex: Option<(String, usize, u32, TextureHandle, [f32; 2])>,
    job: Option<(String, usize, u32, Receiver<Result<Rendered, String>>)>,
    error: Option<(String, usize, String)>,
}

impl Default for Viewer {
    fn default() -> Self {
        Viewer { open: false, files: vec![], scanned: -10.0, sel: None, filter: String::new(), only_free: false, page: 0, pages: 1, scale: 1.0, fit: Fit::Page, exp_sel: None, pos: None, tex: None, job: None, error: None }
    }
}

impl Viewer {
    fn select(&mut self, name: Option<String>) {
        if self.sel != name {
            self.sel = name;
            self.page = 0;
            self.pages = 1;
            self.error = None;
        }
    }

    /// keeps the texture of the shown page up to date; starts rendering when needed
    fn update_texture(&mut self, ctx: &Context, want_px: u32) {
        if let Some((_, _, _, rx)) = &self.job {
            if let Ok(res) = rx.try_recv() {
                let (name, page, w, _) = self.job.take().unwrap();
                match res {
                    Ok(r) => {
                        self.pages = r.pages.max(1);
                        let t = ctx.load_texture("beleg_seite", r.img, egui::TextureOptions::LINEAR);
                        self.tex = Some((name, page, w, t, r.natural));
                    }
                    Err(e) => self.error = Some((name, page, e)),
                }
            }
        }
        let Some(name) = self.sel.clone() else { return };
        if self.error.as_ref().map(|e| e.0 == name && e.1 == self.page).unwrap_or(false) {
            return;
        }
        let pdf = name.to_lowercase().ends_with(".pdf");
        let bucket = if pdf { ((want_px + 399) / 400 * 400).clamp(800, 4000) } else { 0 };
        let have = match &self.tex {
            Some((n, p, w, _, _)) if *n == name && *p == self.page => Some(*w),
            _ => None,
        };
        let good = match have {
            Some(w) => !pdf || w >= bucket || w >= 4000,
            None => false,
        };
        let busy = self.job.as_ref().map(|j| j.0 == name && j.1 == self.page && j.2 >= bucket).unwrap_or(false);
        if good || busy {
            return;
        }
        let (tx, rx) = channel();
        let p = path(&name);
        let page = self.page;
        let c = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(render(&p, page, bucket.max(800)));
            c.request_repaint();
        });
        self.job = Some((name, self.page, bucket, rx));
    }
}

// ------------------------------------------------------------------------------------------------
// the window

impl App {
    /// Opens the receipt window, optionally with a receipt already chosen.
    pub fn open_belege(&mut self, ctx: &Context, show: Option<String>) {
        let _ = std::fs::create_dir_all(dir());
        if !self.belege.open {
            let r = ctx.input(|i| i.viewport().outer_rect).unwrap_or(Rect::from_min_size(egui::pos2(100.0, 60.0), vec2(1200.0, 800.0)));
            let mon = ctx.input(|i| i.viewport().monitor_size).unwrap_or(vec2(1920.0, 1080.0));
            let x = if r.right() + 620.0 <= mon.x { r.right() + 4.0 } else { (mon.x - 760.0).max(0.0) };
            self.belege.pos = Some(egui::pos2(x, r.top().max(0.0)));
        } else {
            ctx.send_viewport_cmd_to(egui::ViewportId::from_hash_of("belege_fenster"), egui::ViewportCommand::Focus);
        }
        self.belege.open = true;
        self.belege.scanned = -10.0;
        if let Some(n) = show.filter(|n| !n.is_empty()) {
            self.belege.select(Some(n));
        }
    }

    pub fn belege_window(&mut self, ctx: &Context) {
        if !self.belege.open {
            return;
        }
        let mut b = egui::ViewportBuilder::default().with_title(format!("Belege – {}", crate::APP_NAME)).with_inner_size([820.0, 900.0]).with_min_inner_size([520.0, 420.0]);
        if let Some(p) = self.belege.pos {
            b = b.with_position(p);
        }
        let id = egui::ViewportId::from_hash_of("belege_fenster");
        ctx.show_viewport_immediate(id, b, |ctx, class| {
            if class == egui::ViewportClass::Embedded {
                let mut open = true;
                egui::Window::new("Belege").open(&mut open).default_size([760.0, 760.0]).default_pos([440.0, 60.0]).show(ctx, |ui| {
                    ui.set_min_size(vec2(740.0, 740.0));
                    self.belege_ui(ui);
                });
                if !open {
                    self.belege.open = false;
                }
            } else {
                egui::CentralPanel::default().show(ctx, |ui| self.belege_ui(ui));
                if ctx.input(|i| i.viewport().close_requested()) {
                    self.belege.open = false;
                }
            }
        });
    }

    fn belege_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        if now - self.belege.scanned > 2.0 {
            self.belege.files = list_files();
            self.belege.scanned = now;
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
        }
        // files dropped onto the window are taken into the receipt folder
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        let mut note: Option<String> = None;
        let mut take = |paths: Vec<PathBuf>, v: &mut Viewer| {
            let mut last = None;
            for p in paths {
                match import(&p) {
                    Ok(n) => last = Some(n),
                    Err(e) => note = Some(e),
                }
            }
            if last.is_some() {
                v.files = list_files();
                v.select(last);
            }
        };
        if !dropped.is_empty() {
            take(dropped, &mut self.belege);
        }

        // ---- tool bar
        ui.horizontal_wrapped(|ui| {
            if ui.button("Importieren …").on_hover_text("Gescannte PDF-, JPG- oder PNG-Dateien in den Belegordner kopieren\n(Dateien können auch einfach in dieses Fenster gezogen werden)").clicked() {
                if let Some(files) = rfd::FileDialog::new().set_title("Belege importieren").add_filter("Belege (PDF, JPG, PNG)", &["pdf", "jpg", "jpeg", "png", "PDF", "JPG", "JPEG", "PNG"]).pick_files() {
                    take(files, &mut self.belege);
                }
            }
            if ui.button("Ordner öffnen").on_hover_text(dir().display().to_string()).clicked() {
                let _ = std::fs::create_dir_all(dir());
                crate::open_path(&dir());
            }
            let has = self.belege.sel.is_some();
            if ui.add_enabled(has, egui::Button::new("Extern öffnen")).on_hover_text("Mit dem Standardprogramm öffnen").clicked() {
                if let Some(n) = &self.belege.sel {
                    crate::open_path(&path(n));
                }
            }
            ui.separator();
            let v = &mut self.belege;
            if ui.add_enabled(v.page > 0, egui::Button::new(" ◀ ")).on_hover_text("Vorherige Seite").clicked() {
                v.page -= 1;
            }
            ui.label(format!("Seite {} / {}", v.page + 1, v.pages));
            if ui.add_enabled(v.page + 1 < v.pages, egui::Button::new(" ▶ ")).on_hover_text("Nächste Seite").clicked() {
                v.page += 1;
            }
            ui.separator();
            if ui.button(" − ").on_hover_text("Verkleinern").clicked() {
                v.fit = Fit::Free;
                v.scale = (v.scale / 1.25).max(0.1);
            }
            ui.label(format!("{:.0} %", v.scale * 100.0));
            if ui.button(" + ").on_hover_text("Vergrößern").clicked() {
                v.fit = Fit::Free;
                v.scale = (v.scale * 1.25).min(8.0);
            }
            if ui.selectable_label(v.fit == Fit::Page, "Ganze Seite").clicked() {
                v.fit = Fit::Page;
            }
            if ui.selectable_label(v.fit == Fit::Width, "Seitenbreite").clicked() {
                v.fit = Fit::Width;
            }
            if ui.selectable_label(v.fit == Fit::Free && (v.scale - 1.0).abs() < 0.001, "100 %").clicked() {
                v.fit = Fit::Free;
                v.scale = 1.0;
            }
        });
        ui.separator();

        // ---- link bar (bottom)
        let sel = self.belege.sel.clone();
        egui::TopBottomPanel::bottom(egui::Id::new("belege_links")).show_inside(ui, |ui| {
            ui.add_space(4.0);
            match &sel {
                None => {
                    ui.label("Links einen Beleg auswählen, dann mit einer Buchung verknüpfen.");
                }
                Some(n) => {
                    let l = links(&self.db, n);
                    ui.label(egui::RichText::new(n).strong());
                    if l.is_empty() {
                        ui.label(egui::RichText::new("noch mit keiner Buchung verknüpft").color(Color32::from_rgb(190, 120, 20)));
                    } else {
                        for x in &l {
                            ui.label(format!("verknüpft mit: {}", x));
                        }
                    }
                }
            }
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                let cash_txt = match self.cash_form.edit.and_then(|id| self.db.cash.iter().find(|c| c.id == id)) {
                    Some(c) => format!("Mit Kassenbuchung Nr. {} verknüpfen", c.nummer),
                    None => "Für neue Kassenbuchung übernehmen".to_string(),
                };
                if ui.add_enabled(sel.is_some(), egui::Button::new(cash_txt)).on_hover_text("Gilt für die Buchung, die links im Kassenbuch im Formular steht").clicked() {
                    let n = sel.clone().unwrap_or_default();
                    self.cash_form.datei = n.clone();
                    if let Some(id) = self.cash_form.edit {
                        if let Some(c) = self.db.cash.iter_mut().find(|c| c.id == id) {
                            c.beleg = n;
                            note = Some(format!("Beleg mit Kassenbuchung Nr. {} verknüpft", c.nummer));
                        }
                        self.save();
                    } else {
                        note = Some("Beleg wird mit der nächsten gespeicherten Kassenbuchung verknüpft".into());
                    }
                }
                let exp = self.belege.exp_sel.and_then(|id| self.db.expenses.iter().find(|e| e.id == id)).map(|e| (e.id, e.lieferant.clone()));
                let exp_txt = match &exp {
                    Some((_, l)) => format!("Mit Ausgabe „{}“ verknüpfen", l),
                    None => "Mit Ausgabe verknüpfen".into(),
                };
                if ui.add_enabled(sel.is_some() && exp.is_some(), egui::Button::new(exp_txt)).on_hover_text("Zuerst unter Finanzen > Ausgaben eine Ausgabe auswählen").clicked() {
                    if let Some((id, l)) = exp {
                        if let Some(e) = self.db.expenses.iter_mut().find(|e| e.id == id) {
                            e.beleg = sel.clone().unwrap_or_default();
                        }
                        self.save();
                        note = Some(format!("Beleg mit Ausgabe „{}“ verknüpft", l));
                    }
                }
                let linked = sel.as_ref().map(|n| !links(&self.db, n).is_empty()).unwrap_or(false);
                if ui.add_enabled(linked, egui::Button::new("Verknüpfung lösen")).clicked() {
                    let n = sel.clone().unwrap_or_default();
                    for c in self.db.cash.iter_mut().filter(|c| c.beleg == n) {
                        c.beleg.clear();
                    }
                    for e in self.db.expenses.iter_mut().filter(|e| e.beleg == n) {
                        e.beleg.clear();
                    }
                    if self.cash_form.datei == n {
                        self.cash_form.datei.clear();
                    }
                    self.save();
                }
            });
            ui.add_space(4.0);
        });

        // ---- file list (left)
        egui::SidePanel::left(egui::Id::new("belege_liste")).resizable(true).default_width(230.0).show_inside(ui, |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.belege.filter).hint_text("Suchen …").desired_width(f32::INFINITY));
            ui.checkbox(&mut self.belege.only_free, "nur ohne Buchung");
            ui.separator();
            let fl = self.belege.filter.trim().to_lowercase();
            let files = self.belege.files.clone();
            let mut pick = None;
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                if files.is_empty() {
                    ui.label("Der Belegordner ist leer.\n\nMit „Importieren …“ oder per Ziehen und Ablegen Belege hinzufügen.");
                }
                for f in files.iter().filter(|f| fl.is_empty() || f.to_lowercase().contains(&fl)) {
                    let used = !links(&self.db, f).is_empty();
                    if self.belege.only_free && used {
                        continue;
                    }
                    let mark = if used { "● " } else { "○ " };
                    let r = ui.selectable_label(self.belege.sel.as_deref() == Some(f.as_str()), format!("{}{}", mark, f));
                    let r = if used { r.on_hover_text(links(&self.db, f).join("\n")) } else { r.on_hover_text("noch nicht verknüpft") };
                    if r.clicked() {
                        pick = Some(f.clone());
                    }
                }
            });
            if pick.is_some() {
                self.belege.select(pick);
            }
        });

        // ---- page view
        egui::CentralPanel::default().frame(egui::Frame::none().fill(Color32::from_rgb(82, 90, 102))).show_inside(ui, |ui| {
            let area = ui.available_rect_before_wrap();
            let v = &mut self.belege;
            let ppp = ctx.pixels_per_point();
            let natural = v.tex.as_ref().filter(|t| Some(&t.0) == v.sel.as_ref()).map(|t| t.4).unwrap_or([595.0 * 1.333, 842.0 * 1.333]);
            let nat = vec2(natural[0].max(1.0), natural[1].max(1.0));
            let pad = 16.0;
            match v.fit {
                Fit::Page => v.scale = ((area.width() - 2.0 * pad) / nat.x).min((area.height() - 2.0 * pad) / nat.y).max(0.05),
                Fit::Width => v.scale = ((area.width() - 2.0 * pad - 14.0) / nat.x).max(0.05),
                Fit::Free => {}
            }
            // Ctrl + mouse wheel zooms
            let zd = ctx.input(|i| i.zoom_delta());
            if (zd - 1.0).abs() > 0.001 && ui.rect_contains_pointer(area) {
                v.fit = Fit::Free;
                v.scale = (v.scale * zd).clamp(0.1, 8.0);
            }
            let want = (nat.x * v.scale * ppp) as u32;
            v.update_texture(&ctx, want);
            let size = nat * v.scale;
            let busy = v.job.is_some();
            let err = v.error.as_ref().filter(|e| Some(&e.0) == v.sel.as_ref() && e.1 == v.page).map(|e| e.2.clone());
            let tex = v.tex.as_ref().filter(|t| Some(&t.0) == v.sel.as_ref()).map(|t| t.3.clone());
            if v.sel.is_none() {
                ui.centered_and_justified(|ui| ui.label(egui::RichText::new("Kein Beleg ausgewählt").color(Color32::WHITE).size(16.0)));
                return;
            }
            if let Some(e) = err {
                ui.centered_and_justified(|ui| ui.label(egui::RichText::new(e).color(Color32::WHITE).size(14.0)));
                return;
            }
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                let total = vec2(size.x + 2.0 * pad, size.y + 2.0 * pad).max(vec2(area.width(), area.height()));
                let (r, _) = ui.allocate_exact_size(total, egui::Sense::drag());
                let page = Rect::from_center_size(egui::pos2(r.center().x, r.top() + pad + size.y / 2.0), size);
                let page = if size.y + 2.0 * pad < area.height() { Rect::from_center_size(r.center(), size) } else { page };
                ui.painter().rect_filled(page.translate(vec2(3.0, 4.0)), 0.0, Color32::from_black_alpha(70));
                ui.painter().rect_filled(page, 0.0, Color32::WHITE);
                if let Some(t) = tex {
                    ui.painter().image(t.id(), page, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                }
                if busy {
                    ui.painter().text(page.center(), egui::Align2::CENTER_CENTER, "wird geladen …", reg(14.0), Color32::GRAY);
                }
            });
        });
        if let Some(n) = note {
            self.toast(&ctx, n);
        }
    }
}
