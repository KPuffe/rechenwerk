#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod bank;
mod editor;
mod fibu;
mod finance;
mod kit;
mod konten;
mod belege;
mod mail;
mod lists;
mod models;
mod pages;
mod print;
mod render;
mod sample;
mod settings;
mod start;
mod tabs;
mod update;
mod zugferd;

use egui::{pos2, vec2, Color32, Context, Rect, Ui};
use kit::*;
use models::*;
use std::path::PathBuf;

pub const APP_NAME: &str = "Rechnungswerk";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Start,
    Docs(DocType),
    Editor,
    Contacts(ContactKind),
    Articles,
    OpenItems,
    Dunning,
    Recurring,
    Stats,
    Cashbook,
    Expenses,
    Commissions,
    Fibu,
    Settings,
    Company,
    Templates,
    Texts,
    DunningSettings,
    Styles,
    Info(&'static str),
    DunningEditor,
    ArticleEdit,
    Backup,
}

pub struct EditorState {
    pub doc: Document,
    pub is_new: bool,
    pub tab: usize,
    pub sub: usize,
    pub zoom: f32,
    pub page: usize,
    pub show_logo: bool,
    pub show_sum: bool,
    pub cust_query: String,
    pub art_query: String,
    pub sel_pos: Option<usize>,
    /// the position being entered or edited on tab "3. Artikel"
    pub form: Position,
    pub form_idx: Option<usize>,
    pub art_tab: usize,
    pub art_group: String,
    pub art_sel: Option<u64>,
    pub pending_contact: Option<u64>,
}

pub struct PaymentDlg {
    pub doc_id: u64,
    pub betrag: String,
    pub datum: String,
    pub kommentar: String,
}

pub struct App {
    pub db: Db,
    pub persist: bool,
    pub data_path: PathBuf,
    pub screen: Screen,
    pub stack: Vec<Screen>,
    // start page
    pub start_search: [String; 6],
    pub cust_search: String,
    pub art_search: String,
    // document list
    pub doc_query: String,
    pub doc_sel: Option<u64>,
    pub f_positions: bool,
    pub f_editor: bool,
    pub f_editor_name: String,
    pub f_date: bool,
    pub f_from: String,
    pub f_to: String,
    pub f_status: bool,
    pub f_status_val: DocStatus,
    pub f_recurring: bool,
    pub sort: (usize, bool),
    // contacts / articles
    pub contact_query: String,
    pub contact_group: String,
    pub contact_sel: Option<u64>,
    pub contact_edit: Option<Contact>,
    pub article_query: String,
    pub article_sel: Option<u64>,
    pub article_group: String,
    pub art: Option<pages::ArtEdit>,
    pub art_import: Option<String>,
    pub stock_in: Option<(u64, String, String)>,
    pub art_img: Option<(String, Option<egui::TextureHandle>)>,
    // editor
    pub ed: Option<EditorState>,
    // finance
    pub op_only_open: bool,
    pub op_filter_date: bool,
    pub op_year: i32,
    pub op_payments: bool,
    pub op_query: String,
    pub op_sel: Option<u64>,
    pub payment_dlg: Option<PaymentDlg>,
    pub status_dlg: Option<(u64, DocStatus, String)>,
    pub cash_form: pages::CashForm,
    pub belege: belege::Viewer,
    pub bank: bank::BankView,
    pub upd: update::UpdateState,
    pub dun: Option<pages::DunState>,
    pub exp_form: (String, String, String, String, bool),
    pub exp: finance::ExpEdit,
    pub stats_year: i32,
    pub fibu_months: u16,
    pub fibu_excel: bool,
    pub reminder_preview: Option<(u64, u8)>,
    // settings
    pub company_page: usize,
    pub text_sel: usize,
    pub logo_tex: Option<egui::TextureHandle>,
    pub logo_img: Option<render::LogoImage>,
    pub print_dlg: Option<print::PrintDlg>,
    pub print_rx: print::PrintRx,
    pub mail_dlg: Option<mail::MailDlg>,
    pub mail_rx: mail::MailRx,
    pub mail_busy: bool,
    pub logo_loaded: String,
    pub logo_input: String,
    // dialogs
    pub toast: Option<(String, f64)>,
    pub show_help: bool,
    pub show_notes: bool,
    pub bk: backup::BackupState,
    pub reminded: bool,
    pub show_about: bool,
    pub show_modules: bool,
    pub confirm: Option<(String, Confirm)>,
    pub import_dlg: Option<(ContactKind, String)>,
    // screenshot mode
    pub screenshot: Option<PathBuf>,
    pub frame: u32,
}

#[derive(Clone, Copy)]
pub enum Confirm {
    DeleteDoc(u64),
    DeleteContact(u64),
    DeleteArticle(u64),
    RestoreBackup,
    Quit,
}

/// Folder of the program file (the USB stick when run from there).
/// On macOS this is the folder that contains "Rechnungswerk.app", not the inside of the bundle.
pub fn exe_dir() -> PathBuf {
    let d = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| PathBuf::from("."));
    if d.ends_with("Contents/MacOS") {
        if let Some(outside) = d.parent().and_then(|c| c.parent()).and_then(|app| app.parent()) {
            return outside.to_path_buf();
        }
    }
    d
}

fn home() -> PathBuf {
    std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."))
}

/// System font folders (Windows, macOS, Linux)
pub fn font_dirs() -> Vec<PathBuf> {
    let mut v = vec![];
    if let Ok(w) = std::env::var("WINDIR") {
        v.push(PathBuf::from(w).join("Fonts"));
    } else if cfg!(windows) {
        v.push(PathBuf::from("C:\\Windows\\Fonts"));
    }
    for d in ["/System/Library/Fonts/Supplemental", "/System/Library/Fonts", "/Library/Fonts", "/usr/share/fonts/truetype/msttcorefonts", "/usr/share/fonts/truetype/liberation"] {
        v.push(PathBuf::from(d));
    }
    v.push(home().join("Library/Fonts"));
    v
}

/// First font file found under one of the names
pub fn find_font(names: &[&str]) -> Option<PathBuf> {
    for d in font_dirs() {
        for n in names {
            let p = d.join(n);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// Opens a web or mailto link with the system
pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

/// Portable mode: a file "portable.txt" or a folder "Daten" next to the program.
/// Then all data and documents stay in the program folder (e.g. on a USB stick).
pub fn portable() -> bool {
    let d = exe_dir();
    d.join("portable.txt").exists() || d.join("Daten").join("daten.json").exists()
}

pub fn data_dir() -> PathBuf {
    if portable() {
        return exe_dir().join("Daten");
    }
    if cfg!(target_os = "macos") {
        return home().join("Library/Application Support").join(APP_NAME);
    }
    let base = std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| home().join(".local/share"));
    base.join(APP_NAME)
}

pub fn output_dir() -> PathBuf {
    let d = if portable() {
        exe_dir().join("Dokumente")
    } else {
        home().join("Documents").join(APP_NAME)
    };
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Turns a stored folder into a real path: relative paths count from the program folder.
pub fn resolve_path(stored: &str) -> PathBuf {
    let p = PathBuf::from(stored.trim().trim_matches('"'));
    if p.is_absolute() {
        p
    } else {
        exe_dir().join(p)
    }
}

/// Stores a chosen folder relative to the program folder when it lies inside it,
/// so the path still fits when the USB stick gets another drive letter.
pub fn store_path(chosen: &std::path::Path) -> String {
    match chosen.strip_prefix(exe_dir()) {
        Ok(rel) if portable() => {
            let r = rel.display().to_string();
            if r.is_empty() { ".".into() } else { r }
        }
        _ => chosen.display().to_string(),
    }
}

pub fn open_path(p: &std::path::Path) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("cmd").args(["/C", "start", ""]).arg(p).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(p).spawn();
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(p).spawn();
    }
}

impl App {
    fn new(cc: &eframe::CreationContext, screenshot: Option<PathBuf>) -> Self {
        setup_fonts(&cc.egui_ctx);
        setup_style(&cc.egui_ctx);
        let data_path = data_dir().join("daten.json");
        let persist = screenshot.is_none();
        let db = if persist {
            std::fs::read_to_string(&data_path)
                .ok()
                .and_then(|s| serde_json::from_str::<Db>(&s).ok())
                .unwrap_or_else(sample::sample_db)
        } else {
            sample::sample_db()
        };
        let year = chrono::Datelike::year(&today());
        let mut app = App {
            db,
            persist,
            data_path,
            screen: Screen::Start,
            stack: vec![],
            start_search: Default::default(),
            cust_search: String::new(),
            art_search: String::new(),
            doc_query: String::new(),
            doc_sel: None,
            f_positions: false,
            f_editor: false,
            f_editor_name: String::new(),
            f_date: false,
            f_from: String::new(),
            f_to: String::new(),
            f_status: false,
            f_status_val: DocStatus::Offen,
            f_recurring: false,
            sort: (2, false),
            contact_query: String::new(),
            contact_group: String::new(),
            contact_sel: None,
            contact_edit: None,
            article_query: String::new(),
            article_sel: None,
            article_group: String::new(),
            art: None,
            art_import: None,
            stock_in: None,
            art_img: None,
            ed: None,
            op_only_open: true,
            op_filter_date: false,
            op_year: year,
            op_payments: false,
            op_query: String::new(),
            op_sel: None,
            payment_dlg: None,
            status_dlg: None,
            cash_form: pages::CashForm::new(),
            belege: Default::default(),
            bank: Default::default(),
            upd: Default::default(),
            dun: None,
            exp_form: (fmt_date(today()), String::new(), String::new(), String::new(), true),
            exp: Default::default(),
            stats_year: 2026.max(year),
            fibu_months: 0xfff,
            fibu_excel: true,
            reminder_preview: None,
            company_page: 0,
            text_sel: 0,
            logo_tex: None,
            logo_img: None,
            print_dlg: None,
            print_rx: None,
            mail_dlg: None,
            mail_rx: None,
            mail_busy: false,
            logo_loaded: String::new(),
            logo_input: String::new(),
            toast: None,
            show_help: false,
            show_notes: false,
            bk: Default::default(),
            reminded: false,
            show_about: false,
            show_modules: false,
            confirm: None,
            import_dlg: None,
            screenshot,
            frame: 0,
        };
        app.logo_input = app.db.company.logo_path.clone();
        cc.egui_ctx.data_mut(|d| d.insert_temp(kit::colw_key(), app.db.col_widths.clone()));
        // developer aid: start on another page (used for picture checks)
        if let Ok(s) = std::env::var("RW_START") {
            let first_inv = app.db.documents.iter().find(|d| d.typ == DocType::Rechnung).cloned();
            match s.as_str() {
                "docs" => app.screen = Screen::Docs(DocType::Rechnung),
                "kunden" => app.screen = Screen::Contacts(ContactKind::Kunde),
                "artikel" => app.screen = Screen::Articles,
                "kunde_neu" => app.new_contact(ContactKind::Kunde),
                "op" => app.screen = Screen::OpenItems,
                "settings" => app.screen = Screen::Settings,
                "firma" => app.screen = Screen::Company,
                "email" => {
                    app.screen = Screen::Company;
                    app.company_page = 5;
                    mail::ensure_signatures(&mut app.db.company);
                }
                "mail" => {
                    if let Some(d) = first_inv.clone() {
                        app.open_editor(d.clone(), false);
                        app.open_mail(&d);
                    }
                }
                "vorlagen" => app.screen = Screen::Templates,
                "stats" => app.screen = Screen::Stats,
                "kasse" => app.screen = Screen::Cashbook,
                "ausgaben" => app.screen = Screen::Expenses,
                "updates" => app.upd.open = true,
                "bank" => {
                    cc.egui_ctx.set_embed_viewports(std::env::var("RW_EMBED").map(|v| v != "0").unwrap_or(true));
                    app.bank.open = true;
                    if let Ok(f) = std::env::var("RW_BANKCSV") {
                        if let Ok(txs) = std::fs::read(f).map_err(|e| e.to_string()).and_then(|b| bank::parse_csv(&b)) {
                            bank::merge(&mut app.db, txs);
                        }
                        app.bank.sel = if std::env::var("RW_BANKSEL").is_ok() {
                            app.db.bank.iter().find(|t| t.betrag < 0.0).map(|t| t.id)
                        } else {
                            app.db.bank.iter().find(|t| bank::suggest(&app.db, t).is_some()).map(|t| t.id)
                        };
                    }
                }
                "kalender" => {
                    app.screen = Screen::Cashbook;
                    cc.egui_ctx.memory_mut(|m| m.open_popup(egui::Id::new(("kalender", "cash_date"))));
                }
                "kasse_edit" => {
                    app.screen = Screen::Cashbook;
                    if let Some(c) = app.db.cash.iter().find(|c| !c.einnahme).cloned() {
                        app.cash_form.load(&c);
                    }
                }
                "belege" => {
                    // the receipt window drawn inside the main window so the picture check sees it
                    cc.egui_ctx.set_embed_viewports(std::env::var("RW_EMBED").map(|v| v != "0").unwrap_or(true));
                    app.screen = Screen::Cashbook;
                    app.belege.open = true;
                    if let Ok(f) = std::env::var("RW_BELEG") {
                        app.belege.sel = Some(f);
                    }
                }
                "fibu" => app.screen = Screen::Fibu,
                "mahn" => app.screen = Screen::Dunning,
                "mahn_schreiben" => {
                    app.screen = Screen::Dunning;
                    if let Some(d) = app.db.documents.iter().find(|d| d.overdue()).map(|d| d.id) {
                        app.open_reminder(d);
                    }
                }
                "sichern" => app.screen = Screen::Backup,
                "standard" => {
                    app.screen = Screen::Company;
                    app.company_page = 3;
                }
                "nummern" => {
                    app.screen = Screen::Company;
                    app.company_page = 4;
                }
                "speicherorte" => {
                    app.screen = Screen::Company;
                    app.company_page = 7;
                }
                "sichern2" => {
                    app.screen = Screen::Backup;
                    app.bk.view = 1;
                    app.bk.target = backup::default_folder().join("Rechnungswerk-Sicherung_2026_12_10.zip").display().to_string();
                }
                "sichern3" => {
                    app.screen = Screen::Backup;
                    app.bk.view = 2;
                    app.bk.part_data = true;
                    app.bk.part_templates = true;
                }
                "beenden" => app.confirm = Some(("Programm beenden?".into(), Confirm::Quit)),
                "umwandeln" => {
                    if let Some(d) = app.db.documents.iter().find(|d| d.typ == DocType::Angebot).cloned() {
                        app.open_editor(d, false);
                        if let Some(mut ed) = app.ed.take() {
                            editor::convert_type(&app.db, &mut ed.doc, DocType::Rechnung);
                            app.ed = Some(ed);
                        }
                        cc.egui_ctx.data_mut(|m| m.insert_temp(egui::Id::new("editor_leave"), true));
                    }
                }
                "artikel_edit" => {
                    app.screen = Screen::Articles;
                    if let Some(a) = app.db.articles.first().cloned() {
                        app.open_article(a);
                    }
                }
                "drucken" => {
                    if let Some(d) = first_inv {
                        let pages = render::layout(&d, &app.db.company, &render::Opts { logo: true, summe: true, template: false });
                        let title = d.betreff.clone();
                        app.open_editor(d, false);
                        app.open_print(&title, pages, true);
                    }
                }
                "editor" | "editor3" | "editor2" => {
                    if let Some(d) = first_inv {
                        app.open_editor(d, false);
                        if let Some(ed) = app.ed.as_mut() {
                            ed.tab = if s == "editor3" { 2 } else if s == "editor2" { 1 } else { 0 };
                        }
                    }
                }
                _ => {}
            }
        }
        if app.persist {
            update::cleanup();
        }
        if app.persist && !app.data_path.exists() {
            app.save();
        }
        app
    }

    pub fn save(&mut self) {
        if !self.persist {
            return;
        }
        if let Some(dir) = self.data_path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(s) = serde_json::to_string_pretty(&self.db) {
            let tmp = self.data_path.with_extension("tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(&tmp, &self.data_path);
            }
        }
    }

    pub fn go(&mut self, s: Screen) {
        if self.screen != s {
            self.stack.push(self.screen);
            self.screen = s;
        }
    }

    pub fn back(&mut self) {
        self.screen = self.stack.pop().unwrap_or(Screen::Start);
    }

    pub fn toast(&mut self, ctx: &Context, msg: impl Into<String>) {
        self.toast = Some((msg.into(), ctx.input(|i| i.time) + 3.5));
    }

    pub fn pal(&self) -> Palette {
        palette(self.db.style)
    }

    /// Loads the logo picture chosen in the company settings (if any).
    fn sync_logo(&mut self, ctx: &Context) {
        if self.logo_loaded == self.db.company.logo_path {
            return;
        }
        self.logo_loaded = self.db.company.logo_path.clone();
        self.logo_tex = None;
        self.logo_img = None;
        if self.logo_loaded.is_empty() {
            return;
        }
        if let Ok(img) = image::open(resolve_path(&self.logo_loaded)) {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
            self.logo_tex = Some(ctx.load_texture("logo", ci, Default::default()));
            let mut rgb = Vec::with_capacity((w * h * 3) as usize);
            for px in rgba.pixels() {
                let a = px[3] as u32;
                for k in 0..3 {
                    rgb.push(((px[k] as u32 * a + 255 * (255 - a)) / 255) as u8);
                }
            }
            self.logo_img = Some(render::LogoImage { w, h, rgb });
        }
    }

    /// Standard frame of the list screens: back button, left filter column and list area.
    pub fn list_frame(&mut self, ui: &mut Ui) -> (Rect, Rect, bool) {
        let pal = self.pal();
        backdrop(ui, &pal);
        let full = ui.max_rect();
        let back = button(ui, Rect::from_min_size(full.min + vec2(12.0, 12.0), vec2(90.0, 44.0)), Some(Icon::Back), "Zurück", false).clicked();
        let left = Rect::from_min_max(full.min + vec2(12.0, 84.0), pos2(full.left() + 214.0, full.bottom() - 30.0));
        let list = Rect::from_min_max(pos2(full.left() + 224.0, full.top() + 86.0), pos2(full.right() - 4.0, full.bottom() - 30.0));
        (left, list, back)
    }

    pub fn help_button(&mut self, ui: &mut Ui) {
        let full = ui.max_rect();
        let r = Rect::from_min_size(pos2(full.right() - 50.0, 18.0), vec2(30.0, 30.0));
        let resp = ui.allocate_rect(r, egui::Sense::click());
        draw_icon(ui.painter(), r, Icon::Help);
        if resp.clicked() {
            self.show_help = true;
        }
    }

    /// The finished PDF of a document; invoices and credit notes become ZUGFeRD e-invoices
    /// (PDF/A-3 with factur-x.xml).
    pub fn doc_pdf_bytes(&self, doc: &Document) -> Vec<u8> {
        let pages = render::layout(doc, &self.db.company, &render::Opts { logo: true, summe: true, template: false });
        if matches!(doc.typ, DocType::Rechnung | DocType::Gutschrift) {
            let buyer = doc.kunde_id.and_then(|id| self.db.contact(id)).cloned();
            let (xml, _) = zugferd::cii_xml(doc, &self.db.company, buyer.as_ref());
            zugferd::pdf_a3(&pages, self.logo_img.as_ref(), &self.db.company.firmenname, &xml, &doc.betreff, &self.db.company.firmenname)
                .unwrap_or_else(|_| render::pdf(&pages, self.logo_img.as_ref(), &self.db.company.firmenname))
        } else {
            render::pdf(&pages, self.logo_img.as_ref(), &self.db.company.firmenname)
        }
    }

    pub fn export_pdf(&mut self, ctx: &Context, doc: &Document, open: bool) -> Option<PathBuf> {
        let bytes = self.doc_pdf_bytes(doc);
        let name = format!("{}.pdf", doc.betreff.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_"));
        let path = self.doc_dir(doc.typ).join(name);
        match std::fs::write(&path, bytes) {
            Ok(_) => {
                self.toast(ctx, format!("PDF gespeichert: {}", path.display()));
                if open {
                    open_path(&path);
                }
                Some(path)
            }
            Err(e) => {
                self.toast(ctx, format!("PDF konnte nicht gespeichert werden: {}", e));
                None
            }
        }
    }

    /// Storage folder for a document type (settings > Speicherorte), else the standard folder.
    pub fn doc_dir(&self, typ: DocType) -> PathBuf {
        let d = match self.db.company.ablage.get(typ.name()) {
            Some(s) if !s.trim().is_empty() => resolve_path(s),
            _ => output_dir(),
        };
        let _ = std::fs::create_dir_all(&d);
        d
    }

    pub fn write_csv(&mut self, ctx: &Context, name: &str, header: &[&str], rows: Vec<Vec<String>>) {
        let mut s = String::from("\u{feff}");
        s.push_str(&header.join(";"));
        s.push_str("\r\n");
        for r in rows {
            s.push_str(&r.iter().map(|c| format!("\"{}\"", c.replace('"', "\"\""))).collect::<Vec<_>>().join(";"));
            s.push_str("\r\n");
        }
        let path = output_dir().join(name);
        match std::fs::write(&path, s) {
            Ok(_) => {
                self.toast(ctx, format!("Gespeichert: {}", path.display()));
                open_path(&path);
            }
            Err(e) => self.toast(ctx, format!("Fehler beim Speichern: {}", e)),
        }
    }

    fn dialogs(&mut self, ctx: &Context) {
        if self.show_help {
            let mut open = true;
            egui::Window::new("Handbuch").open(&mut open).default_size([520.0, 420.0]).collapsible(false).show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Kurzanleitung");
                    for (t, b) in [
                        ("Startseite", "Von hier erreichen Sie alle Bereiche: Dokumente anlegen und suchen, Kunden und Artikel verwalten und die Finanzen."),
                        ("Dokument anlegen", "Klicken Sie z. B. auf \"Neue Rechnung\". Unter 1. Allgemein tragen Sie Datum und Texte ein, unter 2. Kunde wählen Sie den Empfänger, unter 3. Artikel fügen Sie Positionen hinzu. Rechts sehen Sie sofort die Druckansicht."),
                        ("Drucken / PDF", "Mit den Knöpfen rechts neben der Vorschau erzeugen Sie ein PDF, öffnen es zum Drucken, exportieren eine Tabelle oder bereiten eine E-Mail vor."),
                        ("Zahlungen", "Unter Finanzen > Offene Posten buchen Sie Zahlungseingänge. Voll bezahlte Rechnungen werden automatisch grün."),
                        ("Mahnungen", "Überfällige Rechnungen erscheinen unter Mahnungen. Dort erstellen Sie Zahlungserinnerung und Mahnstufen als PDF."),
                        ("Einstellungen", "Firmendaten, Bankverbindung, Logo, Nummernkreise, Textbausteine und Farben stellen Sie unter Einstellungen ändern ein."),
                        ("Datensicherung", "Unter Daten sichern legen Sie eine Kopie aller Daten an und können sie später wiederherstellen."),
                    ] {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(t).strong());
                        ui.label(b);
                    }
                });
            });
            self.show_help = open;
        }
        if self.show_notes {
            let mut open = true;
            let mut changed = false;
            egui::Window::new("Notizen").open(&mut open).default_size([360.0, 300.0]).show(ctx, |ui| {
                changed = ui.add_sized(ui.available_size(), egui::TextEdit::multiline(&mut self.db.notizen)).changed();
            });
            if changed || !open {
                self.save();
            }
            self.show_notes = open;
        }
        if self.show_about {
            let mut open = true;
            egui::Window::new("Über dieses Programm").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label(egui::RichText::new(format!("{} {}", APP_NAME, env!("CARGO_PKG_VERSION"))).size(20.0).strong());
                ui.label(if portable() { "Portable Version (alle Daten im Programmordner)" } else { "Installierte Version" });
                ui.label("Rechnungen, Angebote, Kunden, Artikel und Finanzen – einfach verwaltet.");
                ui.add_space(6.0);
                ui.label(format!("Daten: {}", self.data_path.display()));
                ui.label(format!("Ausgaben (PDF, Listen): {}", output_dir().display()));
            });
            self.show_about = open;
        }
        if let Some((msg, what)) = self.confirm.clone() {
            let answer = yes_no_prompt(ctx, &msg);
            let yes = answer == 1;
            let no = answer == 2;
            if yes {
                match what {
                    Confirm::DeleteDoc(id) => {
                        self.db.documents.retain(|d| d.id != id);
                        self.doc_sel = None;
                    }
                    Confirm::DeleteContact(id) => {
                        self.db.contacts.retain(|c| c.id != id);
                        self.contact_sel = None;
                    }
                    Confirm::DeleteArticle(id) => {
                        self.db.articles.retain(|a| a.id != id);
                        self.article_sel = None;
                    }
                    Confirm::RestoreBackup => self.restore_backup(ctx),
                    Confirm::Quit => {
                        self.save();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                self.save();
                self.confirm = None;
            } else if no {
                self.confirm = None;
            }
        }
        self.payment_dialog(ctx);
        self.status_dialog(ctx);
        self.contact_dialog(ctx);
        self.article_windows(ctx);
        // toast
        let now = ctx.input(|i| i.time);
        if let Some((msg, until)) = self.toast.clone() {
            if now > until {
                self.toast = None;
            } else {
                egui::Area::new(egui::Id::new("toast")).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -50.0]).show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).fill(Color32::from_rgb(255, 250, 220)).show(ui, |ui| {
                        ui.label(egui::RichText::new(msg).color(TEXT));
                    });
                });
                ctx.request_repaint();
            }
        }
    }

    fn status_dialog(&mut self, ctx: &Context) {
        let Some((id, mut st, mut kom)) = self.status_dlg.clone() else { return };
        let mut ok = false;
        let mut cancel = false;
        egui::Window::new("Status und Kommentare").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.horizontal(|ui| {
                for s in [DocStatus::Offen, DocStatus::Bezahlt, DocStatus::Erledigt, DocStatus::Storniert] {
                    ui.radio_value(&mut st, s, s.label());
                }
            });
            ui.label("Kommentar:");
            ui.add(egui::TextEdit::multiline(&mut kom).desired_rows(3).desired_width(340.0));
            ui.horizontal(|ui| {
                ok = ui.button("OK").clicked();
                cancel = ui.button("Abbrechen").clicked();
            });
        });
        if ok {
            if let Some(d) = self.db.documents.iter_mut().find(|d| d.id == id) {
                d.status = st;
                d.kommentar = kom;
            }
            self.save();
            self.status_dlg = None;
        } else if cancel {
            self.status_dlg = None;
        } else {
            self.status_dlg = Some((id, st, kom));
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        fit_window(ctx);
        self.sync_logo(ctx);
        if !self.reminded {
            self.reminded = true;
            self.backup_reminder(ctx);
        }
        if self.db.style > 2 {
            self.db.style = 0;
        }
        kit::set_style(self.db.style);
        let applied = egui::Id::new("applied_style");
        if ctx.data(|d| d.get_temp::<u8>(applied)) != Some(self.db.style) {
            apply_visuals(ctx, self.db.style);
            ctx.data_mut(|d| d.insert_temp(applied, self.db.style));
        }
        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            match self.screen {
                Screen::Start => self.start_screen(ui),
                Screen::Docs(t) => self.docs_screen(ui, t),
                Screen::Editor => self.editor_screen(ui),
                Screen::Contacts(k) => self.contacts_screen(ui, k),
                Screen::Articles => self.articles_screen(ui),
                Screen::OpenItems => self.open_items_screen(ui),
                Screen::Dunning => self.dunning_screen(ui),
                Screen::Recurring => self.recurring_screen(ui),
                Screen::Stats => self.stats_screen(ui),
                Screen::Cashbook => self.cashbook_screen(ui),
                Screen::Expenses => self.expenses_screen(ui),
                Screen::Commissions => self.commissions_screen(ui),
                Screen::Fibu => self.fibu_screen(ui),
                Screen::Settings => self.settings_screen(ui),
                Screen::Company => self.company_screen(ui),
                Screen::Templates => self.templates_screen(ui),
                Screen::Texts => self.texts_screen(ui),
                Screen::DunningSettings => self.dunning_settings_screen(ui),
                Screen::Styles => self.styles_screen(ui),
                Screen::Info(t) => self.info_screen(ui, t),
                Screen::DunningEditor => self.dunning_editor_screen(ui),
                Screen::ArticleEdit => self.article_edit_screen(ui),
                Screen::Backup => self.backup_screen(ui),
            }
            match footer(ui) {
                Some(0) => self.show_help = true,
                Some(2) => self.show_about = true,
                _ => {}
            }
        });
        self.dialogs(ctx);
        self.print_dialog(ctx);
        self.mail_dialog(ctx);
        if ctx.data_mut(|d| d.remove_temp::<bool>(kit::colw_save_key())).unwrap_or(false) {
            if let Some(m) = ctx.data(|d| d.get_temp::<kit::ColWidths>(kit::colw_key())) {
                self.db.col_widths = m;
                self.save();
            }
        }
        self.belege_window(ctx);
        self.bank_window(ctx);
        self.update_window(ctx);

        if let Some(path) = self.screenshot.clone() {
            self.frame += 1;
            ctx.request_repaint();
            if self.frame == std::env::var("RW_SHOT_FRAME").ok().and_then(|v| v.parse().ok()).unwrap_or(120) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            }
            let shot = ctx.input(|i| {
                i.raw.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None })
            });
            if let Some(img) = shot {
                let [w, h] = img.size;
                let mut buf = Vec::with_capacity(w * h * 4);
                for p in &img.pixels {
                    buf.extend_from_slice(&[p.r(), p.g(), p.b(), 255]);
                }
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = image::save_buffer(&path, &buf, w as u32, h as u32, image::ColorType::Rgba8) {
                    eprintln!("screenshot failed: {e}");
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if self.frame > std::env::var("RW_SHOT_FRAME").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(120) + 480 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    /// Picture checks only: RW_CLICK="x,y;x,y" clicks at these points (one every 40 frames).
    fn raw_input_hook(&mut self, _ctx: &Context, raw: &mut egui::RawInput) {
        if self.screenshot.is_none() {
            return;
        }
        let Ok(spec) = std::env::var("RW_CLICK") else { return };
        // "x,y" clicks, "x,y,dx" drags sideways by dx
        let pts: Vec<(egui::Pos2, f32)> = spec
            .split(';')
            .filter_map(|p| {
                let v: Vec<f32> = p.split(',').filter_map(|n| n.trim().parse().ok()).collect();
                if v.len() < 2 {
                    return None;
                }
                Some((egui::pos2(v[0], v[1]), v.get(2).copied().unwrap_or(0.0)))
            })
            .collect();
        for (i, (p, dx)) in pts.iter().enumerate() {
            let f = 40 + i as u32 * 40;
            let btn = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            if self.frame == f - 2 {
                raw.events.push(egui::Event::PointerMoved(*p));
            } else if *dx == 0.0 {
                if self.frame == f || self.frame == f + 1 {
                    raw.events.push(btn(*p, self.frame == f));
                }
            } else if self.frame == f {
                raw.events.push(btn(*p, true));
            } else if self.frame > f && self.frame <= f + 10 {
                raw.events.push(egui::Event::PointerMoved(*p + egui::vec2(dx * (self.frame - f) as f32 / 10.0, 0.0)));
            } else if self.frame == f + 12 {
                raw.events.push(btn(*p + egui::vec2(*dx, 0.0), false));
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(ed) = &self.ed {
            // keep unsaved editor work as a document rather than losing it
            if !ed.is_new || !ed.doc.positionen.is_empty() {
                let d = ed.doc.clone();
                if let Some(x) = self.db.documents.iter_mut().find(|x| x.id == d.id) {
                    *x = d;
                } else {
                    self.db.documents.insert(0, d);
                }
            }
        }
        self.save();
    }
}

fn setup_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    let load = |f: &[&str]| find_font(f).and_then(|p| std::fs::read(p).ok());
    let mut add = |key: &str, file: &[&str], fam: egui::FontFamily, front: bool| {
        if let Some(bytes) = load(file) {
            fonts.font_data.insert(key.into(), egui::FontData::from_owned(bytes));
            let list = fonts.families.entry(fam).or_default();
            if front {
                list.insert(0, key.into());
            } else {
                list.push(key.into());
            }
        }
    };
    // Windows: Segoe UI · macOS: Arial (always installed) · Linux: Liberation Sans
    add("segoe", &["segoeui.ttf", "Arial.ttf", "LiberationSans-Regular.ttf"], egui::FontFamily::Proportional, true);
    add("segoe_b", &["segoeuib.ttf", "Arial Bold.ttf", "LiberationSans-Bold.ttf"], egui::FontFamily::Name("bold".into()), true);
    add("segoe_l", &["segoeuil.ttf", "Arial.ttf", "LiberationSans-Regular.ttf"], egui::FontFamily::Name("light".into()), true);
    // fallbacks so the named families always work
    let prop = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    for fam in ["bold", "light"] {
        let list = fonts.families.entry(egui::FontFamily::Name(fam.into())).or_default();
        for f in &prop {
            if !list.contains(f) {
                list.push(f.clone());
            }
        }
    }
    ctx.set_fonts(fonts);
}

fn apply_visuals(ctx: &Context, style: u8) {
    let pal = kit::palette(style);
    let mut v = ctx.style().visuals.clone();
    let r = egui::Rounding::same(if pal.classic { 2.0 } else { 5.0 });
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.rounding = r;
    }
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, if pal.classic { Color32::from_rgb(120, 140, 170) } else { Color32::from_rgb(160, 170, 186) });
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, pal.accent);
    v.widgets.hovered.weak_bg_fill = pal.sel_fill;
    v.selection.bg_fill = if pal.classic { Color32::from_rgb(170, 205, 245) } else { pal.sel_row };
    v.selection.stroke = egui::Stroke::new(1.5, pal.accent);
    v.window_fill = if pal.classic { Color32::from_rgb(244, 247, 252) } else { Color32::WHITE };
    v.window_rounding = egui::Rounding::same(if pal.classic { 6.0 } else { 10.0 });
    v.window_stroke = egui::Stroke::new(1.0, pal.card_border);
    v.panel_fill = pal.top;
    ctx.set_visuals(v);
}

fn setup_style(ctx: &Context) {
    let mut v = egui::Visuals::light();
    v.extreme_bg_color = Color32::WHITE;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(120, 140, 170));
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(244, 244, 246);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(226, 238, 252);
    v.selection.bg_fill = Color32::from_rgb(170, 205, 245);
    v.selection.stroke = egui::Stroke::new(1.0, Color32::from_rgb(20, 60, 130));
    v.window_fill = Color32::from_rgb(244, 247, 252);
    v.panel_fill = Color32::from_rgb(203, 217, 250);
    v.override_text_color = Some(TEXT);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
        s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
        s.spacing.interact_size.y = 22.0;
    });
}

/// Window size at start (centred on the screen).
const START_SIZE: [f32; 2] = [1600.0, 920.0];
static FIT_DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Once the screen size is known: if the window does not fit, open it full screen (maximised).
fn fit_window(ctx: &Context) {
    use std::sync::atomic::Ordering;
    if FIT_DONE.load(Ordering::Relaxed) {
        return;
    }
    let Some(mon) = ctx.input(|i| i.viewport().monitor_size) else { return };
    FIT_DONE.store(true, Ordering::Relaxed);
    // leave room for the title bar and the taskbar / menu bar
    if mon.x < START_SIZE[0] + 20.0 || mon.y < START_SIZE[1] + 90.0 {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1)).map(PathBuf::from);

    let mut vp = egui::ViewportBuilder::default().with_title(format!("{} {}", APP_NAME, env!("CARGO_PKG_VERSION"))).with_min_inner_size([1100.0, 700.0]);
    if let Ok(img) = image::load_from_memory(include_bytes!("../assets/rechnungswerk.png")) {
        let img = img.to_rgba8();
        let (w, h) = img.dimensions();
        vp = vp.with_icon(egui::IconData { rgba: img.into_raw(), width: w, height: h });
    }
    if screenshot.is_some() {
        vp = vp.with_inner_size([1978.0, 1125.0]).with_active(false);
        #[cfg(windows)]
        {
            vp = vp.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    } else {
        vp = vp.with_inner_size(START_SIZE);
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport: vp, centered: screenshot.is_none(), ..Default::default() };
    FIT_DONE.store(screenshot.is_some(), std::sync::atomic::Ordering::Relaxed);
    #[cfg(target_os = "macos")]
    if screenshot.is_some() {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    let shot = screenshot.clone();
    eframe::run_native(APP_NAME, options, Box::new(move |cc| Ok(Box::new(App::new(cc, shot)))))
}
