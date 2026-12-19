//! Kassenbuch, "Mahnung schreiben", Artikelliste and "Artikel bearbeiten",
//! laid out after the person's pictures, drawn in the current colour scheme.
use crate::editor::{date_field, date_pick};
use crate::kit::*;
use crate::models::*;
use crate::render::{self, Op, Reminder};
use crate::tabs::combo_edit;
use crate::{App, Confirm, Screen};
use chrono::{Datelike, NaiveDate};
use egui::{pos2, vec2, Align2, Color32, Context, Pos2, Rect, Rounding, Stroke, Ui};

const MONTHS: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
const DEFAULT_CLOSING: &str = "Sollten Sie die Zahlung inzwischen geleistet haben, betrachten Sie dieses Schreiben bitte als gegenstandslos.";

// ------------------------------------------------------------------------------------------------
// State of the pages

pub struct CashForm {
    pub kasse: String,
    pub bearbeiter: String,
    pub datum: NaiveDate,
    pub nummer: String,
    pub text: String,
    pub ein: String,
    pub aus: String,
    pub netto: bool,
    pub ust: String,
    pub konto: String,
    pub beleg: bool,
    pub month: (i32, u32),
    pub all: bool,
    pub sel: Option<u64>,
    /// booking shown in the form for changing (None = new booking)
    pub edit: Option<u64>,
    /// linked receipt file (inside the receipt folder)
    pub datei: String,
    /// bank transaction the form was filled from (linked when saved)
    pub bank_tx: Option<u64>,
}

impl CashForm {
    pub fn new() -> Self {
        let t = today();
        CashForm {
            kasse: "Standardkasse".into(),
            bearbeiter: String::new(),
            datum: t,
            nummer: String::new(),
            text: String::new(),
            ein: "0,00".into(),
            aus: "0,00".into(),
            netto: false,
            ust: "0,00".into(),
            konto: String::new(),
            beleg: false,
            month: (t.year(), t.month()),
            all: false,
            sel: None,
            edit: None,
            datei: String::new(),
            bank_tx: None,
        }
    }

    /// Puts a booking into the form for changing it.
    pub fn load(&mut self, c: &CashEntry) {
        self.bank_tx = None;
        self.edit = Some(c.id);
        self.sel = Some(c.id);
        self.kasse = if c.kasse.is_empty() { "Standardkasse".into() } else { c.kasse.clone() };
        self.bearbeiter = c.bearbeiter.clone();
        self.datum = c.datum;
        self.nummer = c.nummer.to_string();
        self.text = c.text.clone();
        self.ein = if c.einnahme { money(c.betrag) } else { "0,00".into() };
        self.aus = if c.einnahme { "0,00".into() } else { money(c.betrag) };
        self.netto = false;
        self.ust = money(c.mwst);
        self.konto = c.konto.clone();
        self.datei = c.beleg.clone();
    }

    /// Empty form for the next new booking.
    pub fn clear(&mut self) {
        self.edit = None;
        self.text.clear();
        self.ein = "0,00".into();
        self.aus = "0,00".into();
        self.netto = false;
        self.konto.clear();
        self.datei.clear();
        self.nummer.clear();
        self.bank_tx = None;
    }
}

pub struct DunState {
    pub r: Reminder,
    pub spesen: String,
    pub zinsen: String,
    pub tab: usize,
    pub zoom: f32,
    pub logo: bool,
    pub page: usize,
}

pub struct ArtEdit {
    pub a: Article,
    pub tab: usize,
    pub brutto: bool,
    pub preis: String,
    pub mv_datum: NaiveDate,
    pub mv_menge: String,
    pub mv_text: String,
    pub sp_name: String,
    pub sp_preis: String,
    pub zf_name: String,
    pub zf_wert: String,
    pub file: String,
    pub img_input: bool,
    pub aufschlag: String,
    pub sel: Option<usize>,
}

impl ArtEdit {
    pub fn new(a: Article) -> Self {
        let auf = if a.einkauf > 0.0 { money((a.preis / a.einkauf - 1.0) * 100.0) } else { "0,00".into() };
        ArtEdit {
            preis: money(a.preis),
            a,
            tab: 0,
            brutto: false,
            mv_datum: today(),
            mv_menge: String::new(),
            mv_text: "Wareneingang".into(),
            sp_name: String::new(),
            sp_preis: String::new(),
            zf_name: String::new(),
            zf_wert: String::new(),
            file: String::new(),
            img_input: false,
            aufschlag: auf,
            sel: None,
        }
    }
}

// ------------------------------------------------------------------------------------------------
// Small drawing helpers

fn caption(ui: &Ui, pos: Pos2, text: &str) {
    ui.painter().text(pos, Align2::LEFT_CENTER, text, reg(12.5), if cur().classic { TEXT } else { Color32::from_rgb(71, 85, 105) });
}

fn combo(ui: &mut Ui, rect: Rect, id: &str, value: &mut String, options: &[String], empty: &str) {
    #[allow(deprecated)]
    let mut cu = ui.child_ui(rect, egui::Layout::left_to_right(egui::Align::Center), None);
    let shown = if value.is_empty() { empty.to_string() } else { value.clone() };
    egui::ComboBox::from_id_salt(id).width(rect.width() - 4.0).selected_text(shown).show_ui(&mut cu, |ui| {
        ui.selectable_value(value, String::new(), if empty.is_empty() { " " } else { empty });
        for o in options {
            ui.selectable_value(value, o.clone(), o);
        }
    });
}

fn num_edit(t: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(t).margin(vec2(5.0, 3.0)).horizontal_align(egui::Align::RIGHT)
}

fn te(t: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(t).margin(vec2(5.0, 3.0))
}

fn gear(ui: &mut Ui, pos: Pos2, tip: &str) {
    let r = Rect::from_min_size(pos, vec2(18.0, 18.0));
    draw_icon(ui.painter(), r, Icon::Gear);
    ui.allocate_rect(r, egui::Sense::hover()).on_hover_text(tip);
}

fn small_check(ui: &mut Ui, rect: Rect, v: &mut bool, text: &str) {
    #[allow(deprecated)]
    let mut cu = ui.child_ui(rect, egui::Layout::left_to_right(egui::Align::Center), None);
    cu.checkbox(v, text);
}

fn drop_arrow(ui: &Ui, r: Rect) {
    let c = r.center();
    ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(-4.0, -2.0), c + vec2(4.0, -2.0), c + vec2(0.0, 3.0)], TEXT, Stroke::NONE));
}

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or("").to_string()
}

/// Row of tabs with rounded tops.
fn tab_strip(ui: &mut Ui, pos: Pos2, labels: &[&str], sel: &mut usize) {
    let pal = cur();
    let mut x = pos.x;
    for (i, l) in labels.iter().enumerate() {
        let w = ui.painter().layout_no_wrap(l.to_string(), reg(12.5), TEXT).size().x + 20.0;
        let r = Rect::from_min_size(pos2(x, pos.y), vec2(w, 24.0));
        let resp = ui.allocate_rect(r, egui::Sense::click());
        let on = *sel == i;
        let fill = if on {
            Color32::WHITE
        } else if resp.hovered() {
            pal.sel_fill
        } else if pal.classic {
            Color32::from_rgb(214, 226, 246)
        } else {
            Color32::from_rgb(236, 240, 245)
        };
        let round = Rounding { nw: 6.0, ne: 6.0, sw: 0.0, se: 0.0 };
        ui.painter().rect_filled(r, round, fill);
        ui.painter().rect_stroke(r, round, Stroke::new(1.0, pal.card_border));
        if on && !pal.classic {
            ui.painter().line_segment([r.left_top() + vec2(5.0, 1.0), r.right_top() + vec2(-5.0, 1.0)], Stroke::new(2.0, pal.accent));
        }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, *l, if on { bold(12.5) } else { reg(12.5) }, TEXT);
        if resp.clicked() {
            *sel = i;
        }
        x += w + 2.0;
    }
}

fn panel(ui: &Ui, r: Rect) {
    let pal = cur();
    let k = if pal.classic { 3.0 } else { 8.0 };
    ui.painter().rect_filled(r, k, Color32::WHITE);
    ui.painter().rect_stroke(r, k, Stroke::new(1.0, pal.card_border));
}

/// A4 page preview with page navigation and zoom.
fn page_view(ui: &mut Ui, area: Rect, pages: &[Vec<Op>], page: &mut usize, zoom: &mut f32, logo: Option<&egui::TextureHandle>, name: &str) {
    let np = pages.len().max(1);
    *page = (*page).min(np - 1);
    let tb = Rect::from_min_max(area.min, pos2(area.right(), area.top() + 26.0));
    let pal = cur();
    if pal.classic {
        vgrad(ui.painter(), tb, Color32::from_rgb(250, 250, 252), Color32::from_rgb(228, 232, 240));
    } else {
        ui.painter().rect_filled(tb, Rounding { nw: 6.0, ne: 6.0, sw: 0.0, se: 0.0 }, pal.header);
    }
    ui.painter().rect_stroke(tb, 0.0, Stroke::new(1.0, pal.card_border));
    let mut x = tb.left() + 6.0;
    let accent = pal.accent;
    let tbtn = |ui: &mut Ui, x: &mut f32, t: &str| -> bool {
        let r = Rect::from_min_size(pos2(*x, tb.top() + 3.0), vec2(22.0, 20.0));
        *x += 24.0;
        let resp = ui.allocate_rect(r, egui::Sense::click());
        if resp.hovered() {
            ui.painter().rect_stroke(r, 3.0, Stroke::new(1.0, accent));
        }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, t, reg(12.0), Color32::from_rgb(60, 60, 70));
        resp.clicked()
    };
    if tbtn(ui, &mut x, "⏮") {
        *page = 0;
    }
    if tbtn(ui, &mut x, "◀") {
        *page = page.saturating_sub(1);
    }
    ui.painter().text(pos2(x + 4.0, tb.center().y), Align2::LEFT_CENTER, format!("{} von {}", *page + 1, np), reg(12.0), TEXT);
    x += 70.0;
    if tbtn(ui, &mut x, "▶") {
        *page = (*page + 1).min(np - 1);
    }
    if tbtn(ui, &mut x, "⏭") {
        *page = np - 1;
    }
    x += 16.0;
    if tbtn(ui, &mut x, "➖") {
        *zoom = (*zoom - 0.1).max(0.5);
    }
    ui.painter().text(pos2(x + 4.0, tb.center().y), Align2::LEFT_CENTER, format!("{:.0}%", *zoom * 100.0), reg(12.0), TEXT);
    x += 44.0;
    if tbtn(ui, &mut x, "➕") {
        *zoom = (*zoom + 0.1).min(2.0);
    }
    if tbtn(ui, &mut x, "1:1") {
        *zoom = 1.0;
    }
    let view = Rect::from_min_max(pos2(area.left(), tb.bottom()), area.max);
    ui.painter().rect_filled(view, 0.0, Color32::from_rgb(238, 240, 244));
    ui.painter().rect_stroke(view, 0.0, Stroke::new(1.0, pal.card_border));
    let pw = (view.width() - 60.0).min(720.0) * *zoom;
    let ph = pw * render::PAGE_H / render::PAGE_W;
    let Some(ops) = pages.get(*page) else { return };
    #[allow(deprecated)]
    let mut cu = ui.child_ui(view.shrink(2.0), egui::Layout::top_down(egui::Align::Center), None);
    egui::ScrollArea::both().id_salt("pages_view").auto_shrink([false, false]).show(&mut cu, |ui| {
        let w = ui.available_width().max(pw + 20.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, ph + 24.0), egui::Sense::hover());
        let page = Rect::from_min_size(pos2(r.center().x - pw / 2.0, r.top() + 10.0), vec2(pw, ph));
        ui.painter().rect_filled(page.translate(vec2(3.0, 3.0)), 2.0, Color32::from_black_alpha(40));
        ui.painter().rect_stroke(page.expand(3.0), 2.0, Stroke::new(2.0, Color32::from_rgb(120, 180, 240)));
        render::paint_page(ui.painter(), page, ops, logo, name);
    });
}

impl App {
    pub fn write_pdf(&mut self, ctx: &Context, name: &str, pages: &[Vec<Op>], with_logo: bool, open: bool) -> Option<std::path::PathBuf> {
        let file = format!("{}.pdf", name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_"));
        let p = crate::output_dir().join(file);
        let bytes = render::pdf(pages, if with_logo { self.logo_img.as_ref() } else { None }, &self.db.company.firmenname);
        match std::fs::write(&p, bytes) {
            Ok(_) => {
                if open {
                    crate::open_path(&p);
                }
                self.toast(ctx, format!("Gespeichert: {}", p.display()));
                Some(p)
            }
            Err(e) => {
                self.toast(ctx, format!("PDF konnte nicht gespeichert werden: {}", e));
                None
            }
        }
    }
}

// ================================================================================================
// Kassenbuch

impl App {
    pub fn cashbook_screen(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        backdrop(ui, &pal);
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let o = full.min;
        let rx = full.right();
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(x, y), vec2(w, h));
        if button(ui, at(12.0, 12.0, 90.0, 44.0), Some(Icon::Back), "Zurück", false).clicked() {
            self.back();
            return;
        }
        let skr = self.db.company.kontenrahmen.min(1);
        let mut msg: Option<String> = None;
        let next_nr = self.db.cash.iter().map(|c| c.nummer).max().unwrap_or(0) + 1;
        if self.cash_form.edit.is_some() && !self.db.cash.iter().any(|c| Some(c.id) == self.cash_form.edit) {
            self.cash_form.clear();
        }
        if self.cash_form.nummer.trim().is_empty() {
            self.cash_form.nummer = next_nr.to_string();
        }
        let kasse_of = |c: &CashEntry| if c.kasse.is_empty() { "Standardkasse".to_string() } else { c.kasse.clone() };
        let mut kassen: Vec<String> = self.db.cash.iter().map(kasse_of).collect();
        kassen.push("Standardkasse".into());
        kassen.sort();
        kassen.dedup();

        // ---- entries of the shown cash box and month
        let f = &self.cash_form;
        let (yy, mm) = f.month;
        let month_end = NaiveDate::from_ymd_opt(yy, mm, 1).and_then(|d| d.checked_add_months(chrono::Months::new(1))).unwrap_or(today());
        let kasse = f.kasse.trim().to_string();
        let mut entries: Vec<CashEntry> = self.db.cash.iter().filter(|c| kasse_of(c) == kasse).cloned().collect();
        entries.sort_by(|a, b| a.datum.cmp(&b.datum).then(a.nummer.cmp(&b.nummer)).then(a.id.cmp(&b.id)));
        let start = if kasse == "Standardkasse" { self.db.kasse_anfang } else { 0.0 };
        let balance: f64 = start + entries.iter().filter(|c| f.all || c.datum < month_end).map(|c| if c.einnahme { c.betrag } else { -c.betrag }).sum::<f64>();
        let shown: Vec<CashEntry> = entries.into_iter().filter(|c| f.all || (c.datum.year() == yy && c.datum.month() == mm)).collect();
        let rows: Vec<Vec<String>> = shown
            .iter()
            .map(|c| {
                vec![
                    fmt_date(c.datum),
                    if c.nummer > 0 { c.nummer.to_string() } else { String::new() },
                    first_line(&c.text),
                    crate::konten::label(skr, &c.konto),
                    c.bearbeiter.clone(),
                    if c.einnahme { money(c.betrag) } else { String::new() },
                    if c.einnahme { String::new() } else { money(c.betrag) },
                    money(c.mwst),
                    crate::belege::kind(&c.beleg),
                ]
            })
            .collect();
        let title = if f.all { format!("{} – alle Buchungen", kasse) } else { format!("{} {}", MONTHS[(mm - 1) as usize], yy) };

        // ---- top bar (right side)
        if button(ui, Rect::from_min_size(pos2(rx - 490.0, o.y + 12.0), vec2(112.0, 44.0)), Some(Icon::Folder), "Belege", false)
            .on_hover_text("Belegordner in eigenem Fenster öffnen (gescannte PDF, JPG, PNG)")
            .clicked()
        {
            let cur = self.cash_form.datei.clone();
            self.open_belege(&ctx, Some(cur));
        }
        if button(ui, Rect::from_min_size(pos2(rx - 372.0, o.y + 12.0), vec2(108.0, 44.0)), Some(Icon::Trash), "Löschen", false).on_hover_text("Ausgewählte Buchung löschen").clicked() {
            match self.cash_form.sel {
                Some(id) => {
                    self.db.cash.retain(|c| c.id != id);
                    self.cash_form.sel = None;
                    if self.cash_form.edit == Some(id) {
                        self.cash_form.clear();
                    }
                    self.save();
                    msg = Some("Buchung gelöscht".into());
                }
                None => msg = Some("Bitte zuerst eine Buchung auswählen".into()),
            }
        }
        if button(ui, Rect::from_min_size(pos2(rx - 258.0, o.y + 12.0), vec2(140.0, 44.0)), Some(Icon::Printer), "Monatsansicht", !self.cash_form.all)
            .on_hover_text("Ein: nur der gewählte Monat · Aus: alle Buchungen der Kasse")
            .clicked()
        {
            self.cash_form.all = !self.cash_form.all;
        }
        if button(ui, Rect::from_min_size(pos2(rx - 112.0, o.y + 12.0), vec2(100.0, 44.0)), Some(Icon::Printer), "Drucken", false).clicked() {
            let mut prows: Vec<Vec<String>> = rows.iter().map(|r| vec![r[0].clone(), r[1].clone(), r[2].clone(), r[3].clone(), r[4].clone(), r[5].clone(), r[6].clone(), r[7].clone()]).collect();
            let ein: f64 = shown.iter().filter(|c| c.einnahme).map(|c| c.betrag).sum();
            let aus: f64 = shown.iter().filter(|c| !c.einnahme).map(|c| c.betrag).sum();
            let e = String::new;
            prows.push(vec![]);
            prows.push(vec![e(), e(), "Summe".into(), e(), e(), money(ein), money(aus), e()]);
            prows.push(vec![e(), e(), "Kassenstand".into(), e(), e(), money(balance), e(), e()]);
            let cols = [("Datum", 19.0), ("Nr.", 9.0), ("Buchungstext", 46.0), ("Konto", 32.0), ("Bearbeiter", 20.0), ("Einnahmen", 17.0), ("Ausgaben", 17.0), ("USt.", 8.0)];
            let pages = render::list_pages(&format!("Kassenbuch {}", title), &cols, prows);
            self.write_pdf(&ctx, &format!("Kassenbuch {}", title), &pages, false, true);
        }

        // ---- left: new booking / change booking
        let editing = self.cash_form.edit.and_then(|id| self.db.cash.iter().find(|c| c.id == id)).map(|c| c.nummer);
        let head = match editing {
            Some(n) => format!("Buchung Nr. {} bearbeiten", n),
            None if self.cash_form.bank_tx.is_some() => "Neue Buchung (Bank)".to_string(),
            None => "Neue Buchung".to_string(),
        };
        section_title(ui, o + vec2(12.0, 80.0), None, &head, &pal, if editing.is_some() { 24.0 } else { 30.0 });
        let lx = 12.0;
        let fx = 106.0;
        let fw = 190.0;
        let mut y = 134.0;
        let step = 27.0;
        let names: Vec<String> = self.db.company.mitarbeiter.iter().map(|m| m.name.clone()).collect();
        let mut templates: Vec<String> = vec![];
        for c in self.db.cash.iter().rev() {
            if !templates.contains(&c.text) && !c.text.is_empty() {
                templates.push(c.text.clone());
            }
            if templates.len() >= 15 {
                break;
            }
        }
        let tpl_src: Vec<CashEntry> = self.db.cash.clone();
        let mut open_viewer: Option<String> = None;
        let f = &mut self.cash_form;
        caption(ui, o + vec2(lx, y + 11.0), "Kassenname");
        let kref: Vec<&str> = kassen.iter().map(|s| s.as_str()).collect();
        combo_edit(ui, at(fx, y, fw, 22.0), "cash_kasse", &mut f.kasse, &kref);
        gear(ui, o + vec2(fx + fw + 6.0, y + 2.0), "Neue Kasse: einfach einen neuen Namen eintippen");
        y += step;
        caption(ui, o + vec2(lx, y + 11.0), "Vorlage");
        let mut picked = String::new();
        combo(ui, at(fx, y, fw, 22.0), "cash_tpl", &mut picked, &templates, "Keine Vorlage");
        if !picked.is_empty() {
            if let Some(c) = tpl_src.iter().rev().find(|c| c.text == picked) {
                f.text = c.text.clone();
                if c.einnahme {
                    f.ein = money(c.betrag);
                    f.aus = "0,00".into();
                } else {
                    f.aus = money(c.betrag);
                    f.ein = "0,00".into();
                }
                f.ust = money(c.mwst);
                f.konto = c.konto.clone();
                f.netto = false;
            }
        }
        gear(ui, o + vec2(fx + fw + 6.0, y + 2.0), "Vorlagen sind Ihre früheren Buchungstexte");
        y += step;
        caption(ui, o + vec2(lx, y + 11.0), "Bearbeiter");
        combo(ui, at(fx, y, fw, 22.0), "cash_bearb", &mut f.bearbeiter, &names, "");
        gear(ui, o + vec2(fx + fw + 6.0, y + 2.0), "Bearbeiter unter Einstellungen > Meine Firma > Mitarbeiter");
        y += step;
        caption(ui, o + vec2(lx, y + 11.0), "Datum");
        date_pick(ui, at(fx, y, 100.0, 22.0), "cash_date", &mut f.datum);
        y += step;
        caption(ui, o + vec2(lx, y + 11.0), "Nummer");
        ui.put(at(fx, y, 100.0, 22.0), num_edit(&mut f.nummer));
        y += step;
        caption(ui, o + vec2(lx, y + 11.0), "Buchungstext");
        ui.put(at(fx, y, fw, 58.0), egui::TextEdit::multiline(&mut f.text).desired_rows(3).margin(vec2(5.0, 3.0)));
        y += 66.0;
        caption(ui, o + vec2(lx, y + 11.0), "Einnahmen");
        ui.put(at(fx, y, 100.0, 22.0), num_edit(&mut f.ein));
        y += step;
        caption(ui, o + vec2(lx, y + 11.0), "Ausgaben");
        ui.put(at(fx, y, 100.0, 22.0), num_edit(&mut f.aus));
        small_check(ui, at(fx + 108.0, y - 14.0, 70.0, 22.0), &mut f.netto, "netto");
        y += step;
        caption(ui, o + vec2(lx, y + 11.0), "USt. %");
        combo_edit(ui, at(fx, y, 100.0, 22.0), "cash_ust", &mut f.ust, &["0,00", "7,00", "19,00"]);
        y += step;
        caption(ui, o + vec2(lx, y + 11.0), "Buchungskonto");
        crate::konten::picker(ui, at(fx, y, fw, 22.0), "cash_konto", skr, &mut f.konto, "automatisch");
        gear(ui, o + vec2(fx + fw + 6.0, y + 2.0), &format!("Konten aus dem {} – Kontenrahmen unter Einstellungen > Meine Firma > Standard", crate::konten::NAMES[skr as usize]));
        y += step;
        caption(ui, o + vec2(lx, y + 11.0), "Beleg");
        {
            let r = at(fx, y, fw - 54.0, 22.0);
            let resp = ui.allocate_rect(r, egui::Sense::click());
            let vis = ui.visuals().clone();
            ui.painter().rect(r, 3.0, vis.extreme_bg_color, vis.widgets.inactive.bg_stroke);
            let (txt, col) = if f.datei.is_empty() { ("kein Beleg".to_string(), vis.weak_text_color()) } else { (f.datei.clone(), vis.text_color()) };
            ui.painter().with_clip_rect(r.shrink(2.0)).text(pos2(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, txt, reg(12.5), col);
            if resp.on_hover_text(if f.datei.is_empty() { "Beleg im Belegfenster auswählen" } else { "Beleg anzeigen" }).clicked() {
                open_viewer = Some(f.datei.clone());
            }
            if ui.put(at(fx + fw - 50.0, y, 24.0, 22.0), egui::Button::new("…")).on_hover_text("Beleg auswählen oder importieren").clicked() {
                open_viewer = Some(f.datei.clone());
            }
            if ui.add_enabled_ui(!f.datei.is_empty(), |ui| ui.put(at(fx + fw - 24.0, y, 24.0, 22.0), egui::Button::new("×"))).inner.on_hover_text("Verknüpfung entfernen").clicked() {
                f.datei.clear();
            }
        }
        y += step;
        caption(ui, o + vec2(lx, y + 11.0), "Beleg drucken");
        small_check(ui, at(fx, y, 30.0, 22.0), &mut f.beleg, "");
        y += step + 4.0;
        let mut receipt: Option<CashEntry> = None;
        if f.edit.is_some() || f.bank_tx.is_some() {
            if button(ui, at(fx + fw - 236.0, y, 110.0, 44.0), Some(Icon::Plus), "Neu", false).on_hover_text("Formular leeren für eine neue Buchung").clicked() {
                f.clear();
                f.sel = None;
            }
        }
        let save_label = if f.edit.is_some() { "Ändern" } else { "Speichern" };
        if button(ui, at(fx + fw - 120.0, y, 120.0, 44.0), Some(Icon::Check), save_label, false).clicked() {
            let ein = parse_num(&f.ein).unwrap_or(-1.0);
            let aus = parse_num(&f.aus).unwrap_or(-1.0);
            let ust = parse_num(&f.ust).unwrap_or(0.0);
            if ein < 0.0 || aus < 0.0 || (ein > 0.0) == (aus > 0.0) {
                msg = Some("Bitte entweder Einnahmen oder Ausgaben angeben".into());
            } else if f.text.trim().is_empty() {
                msg = Some("Bitte einen Buchungstext eingeben".into());
            } else {
                let mut betrag = ein.max(aus);
                if f.netto {
                    betrag = round2(betrag * (1.0 + ust / 100.0));
                }
                let nummer = f.nummer.trim().parse::<u32>().unwrap_or(next_nr);
                let e = CashEntry {
                    id: f.edit.unwrap_or(0),
                    datum: f.datum,
                    text: f.text.trim().into(),
                    einnahme: ein > 0.0,
                    betrag,
                    mwst: ust,
                    nummer,
                    bearbeiter: f.bearbeiter.clone(),
                    kasse: f.kasse.trim().to_string(),
                    konto: f.konto.trim().into(),
                    beleg: f.datei.clone(),
                };
                if f.beleg {
                    receipt = Some(e.clone());
                }
                f.month = (f.datum.year(), f.datum.month());
                let changed = f.edit.is_some();
                let from_bank = f.bank_tx;
                f.clear();
                if changed {
                    if let Some(x) = self.db.cash.iter_mut().find(|c| c.id == e.id) {
                        *x = e;
                    }
                    msg = Some(format!("Buchung Nr. {} geändert", nummer));
                } else {
                    f.nummer = (nummer.max(next_nr - 1) + 1).to_string();
                    let id = self.db.new_id();
                    self.db.cash.push(CashEntry { id, ..e });
                    if let Some(t) = from_bank.and_then(|t| self.db.bank.iter_mut().find(|x| x.id == t)) {
                        t.kasse = Some(id);
                    }
                    f.sel = Some(id);
                    msg = Some("Buchung gespeichert".into());
                }
                self.save();
            }
        }
        let form_bottom = y + 44.0;
        if let Some(e) = receipt {
            let rows = vec![
                vec!["Datum".into(), fmt_date(e.datum)],
                vec!["Beleg-Nr.".into(), e.nummer.to_string()],
                vec!["Kasse".into(), e.kasse.clone()],
                vec!["Buchungstext".into(), e.text.clone()],
                vec![if e.einnahme { "Einnahme €".into() } else { "Ausgabe €".into() }, money(e.betrag)],
                vec!["darin USt.".into(), format!("{} % = {}", money(e.mwst), money(e.betrag - e.betrag / (1.0 + e.mwst / 100.0)))],
                vec!["Buchungskonto".into(), crate::konten::label(skr, &e.konto)],
                vec!["Bearbeiter".into(), e.bearbeiter.clone()],
            ];
            let pages = render::list_pages(&format!("Kassenbeleg Nr. {}", e.nummer), &[("", 40.0), ("", 128.0)], rows);
            self.write_pdf(&ctx, &format!("Kassenbeleg {}", e.nummer), &pages, false, true);
        }
        label_at(ui, o + vec2(lx, form_bottom + 22.0), "Zum Ändern eine Buchung in der Liste anklicken.");
        if full.bottom() - 160.0 > o.y + form_bottom + 10.0 {
            draw_icon(ui.painter(), Rect::from_min_size(pos2(o.x + 14.0, full.bottom() - 160.0), vec2(120.0, 120.0)), Icon::Cashier);
        }
        if let Some(n) = open_viewer {
            self.open_belege(&ctx, Some(n));
        }

        // ---- right: month navigation, balance and list
        let f = &mut self.cash_form;
        let nx = 330.0;
        if !f.all {
            if button(ui, at(nx, 84.0, 44.0, 44.0), Some(Icon::Back), "", false).on_hover_text("Vormonat").clicked() {
                f.month = if f.month.1 == 1 { (f.month.0 - 1, 12) } else { (f.month.0, f.month.1 - 1) };
            }
            let r = at(nx + 50.0, 84.0, 44.0, 44.0);
            if button(ui, r, None, "", false).on_hover_text("Nächster Monat").clicked() {
                f.month = if f.month.1 == 12 { (f.month.0 + 1, 1) } else { (f.month.0, f.month.1 + 1) };
            }
            // forward arrow
            let c = r.center();
            let col = if pal.classic { Color32::from_rgb(70, 160, 60) } else { pal.accent };
            ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(12.0, 0.0), c + vec2(1.0, -11.0), c + vec2(1.0, 11.0)], col, Stroke::NONE));
            ui.painter().rect_filled(Rect::from_min_max(c + vec2(-11.0, -5.0), c + vec2(2.0, 5.0)), 1.0, col);
        }
        let tx = if f.all { nx } else { nx + 104.0 };
        section_title(ui, o + vec2(tx, 86.0), None, &title, &pal, 30.0);
        let bal_txt = format!("Kassenstand {}", money(balance));
        let bal_col = if balance < 0.0 { Color32::from_rgb(200, 40, 40) } else { pal.title };
        let font = if pal.classic { light(30.0) } else { reg(25.0) };
        ui.painter().text(pos2(rx - 12.0, o.y + 106.0), Align2::RIGHT_CENTER, &bal_txt, font, bal_col);
        let list = Rect::from_min_max(o + vec2(nx, 138.0), pos2(rx - 12.0, full.bottom() - 30.0));
        let cols = [
            col("Datum", 88.0),
            col("Nr.", 50.0),
            col("Buchungstext", 250.0),
            col("Buchungskonto", 230.0),
            col("Bearbeiter", 130.0),
            rcol("Einnahmen", 100.0),
            rcol("Ausgaben", 100.0),
            rcol("USt. %", 64.0),
            col("Beleg", 54.0),
        ];
        let sel_row = f.sel.and_then(|id| shown.iter().position(|c| c.id == id));
        let out = table(ui, list, "cashbook", &cols, rows.len(), sel_row, &|r, c| rows[r].get(c).cloned().unwrap_or_default(), &|_| Color32::GRAY);
        if let Some(r) = out.clicked {
            f.load(&shown[r]);
        }
        if rows.is_empty() {
            ui.painter().text(list.center(), Align2::CENTER_CENTER, "Keine Buchungen in diesem Zeitraum", reg(13.0), Color32::from_rgb(150, 160, 175));
        }
        if let Some(m) = msg {
            self.toast(&ctx, m);
        }
    }
}

// ================================================================================================
// Mahnung schreiben

impl App {
    pub fn open_reminder(&mut self, doc_id: u64) {
        let Some(d) = self.db.documents.iter().find(|d| d.id == doc_id) else { return };
        let stufe = (d.mahnstufe + 1).clamp(1, 3);
        let k = (stufe - 1) as usize;
        let r = Reminder {
            doc_id,
            stufe,
            bezeichnung: match stufe {
                1 => "Zahlungserinnerung zu".into(),
                2 => "1. Mahnung zu".into(),
                _ => "2. Mahnung zu".into(),
            },
            mahndatum: today(),
            faellig: today() + chrono::Days::new(7),
            faellig_anzeigen: false,
            spesen: self.db.mahngebuehr[k],
            zinsen: 0.0,
            bearbeiter: d.bearbeiter.clone(),
            zahlungsbedingungen: DEFAULT_CLOSING.into(),
            vortext: self.db.mahntexte[k].clone(),
        };
        self.dun = Some(DunState { spesen: money(r.spesen), zinsen: money(r.zinsen), r, tab: 0, zoom: 1.0, logo: true, page: 0 });
        self.go(Screen::DunningEditor);
    }

    pub fn dunning_editor_screen(&mut self, ui: &mut Ui) {
        let Some(mut st) = self.dun.take() else {
            self.back();
            return;
        };
        let Some(di) = self.db.documents.iter().position(|d| d.id == st.r.doc_id) else {
            self.back();
            return;
        };
        let ctx = ui.ctx().clone();
        match self.dunning_inner(ui, &mut st, di) {
            0 => self.dun = Some(st),
            1 => {
                let d = &mut self.db.documents[di];
                d.mahnstufe = d.mahnstufe.max(st.r.stufe);
                let t = format!("{} vom {}", st.r.bezeichnung.trim_end_matches(" zu"), fmt_date(st.r.mahndatum));
                if !d.kommentar.contains(&t) {
                    d.kommentar = if d.kommentar.is_empty() { t } else { format!("{}\n{}", d.kommentar, t) };
                }
                self.save();
                self.toast(&ctx, "Mahnung gespeichert");
                self.back();
            }
            _ => self.back(),
        }
    }

    fn reminder_mail(&mut self, ctx: &Context, doc: &Document, name: &str, pages: &[Vec<Op>], logo: bool) {
        let Some(p) = self.write_pdf(ctx, name, pages, logo, false) else { return };
        let to = doc.kunde_id.and_then(|id| self.db.contact(id)).map(|c| c.email.clone()).unwrap_or_default();
        let enc = |s: &str| s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{:02X}", b) }).collect::<String>();
        let body = format!("Sehr geehrte Damen und Herren,\n\nanbei erhalten Sie unser Schreiben zu {}.\n\nMit freundlichen Grüßen\n{}", doc.betreff, self.db.company.firmenname);
        let url = format!("mailto:{}?subject={}&body={}", to, enc(name), enc(&body));
        crate::open_url(&url);
        if let Some(dir) = p.parent() {
            crate::open_path(dir);
        }
        self.toast(ctx, "E-Mail vorbereitet – bitte die PDF-Datei aus dem geöffneten Ordner anhängen");
    }

    /// 0 = stay, 1 = save & close, 2 = leave
    fn dunning_inner(&mut self, ui: &mut Ui, st: &mut DunState, di: usize) -> u8 {
        let pal = self.pal();
        backdrop(ui, &pal);
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let o = full.min;
        let rx = full.right();
        let mut result = 0;
        if button(ui, Rect::from_min_size(o + vec2(12.0, 12.0), vec2(90.0, 44.0)), Some(Icon::Back), "Zurück", false).clicked() {
            result = 2;
        }
        let doc = self.db.documents[di].clone();
        st.r.spesen = parse_num(&st.spesen).unwrap_or(0.0);
        st.r.zinsen = parse_num(&st.zinsen).unwrap_or(0.0);
        let pages = render::reminder_layout(&doc, &self.db.company, &st.r, st.logo);
        let pdf_name = format!("{} {}", st.r.bezeichnung.trim_end_matches(" zu"), doc.betreff);
        if button(ui, Rect::from_min_size(pos2(rx - 233.0, o.y + 12.0), vec2(98.0, 44.0)), Some(Icon::Printer), "Drucken", false).clicked() {
            self.open_print(&pdf_name, pages.clone(), st.logo);
        }
        if button(ui, Rect::from_min_size(pos2(rx - 129.0, o.y + 12.0), vec2(117.0, 44.0)), Some(Icon::Check), "Speichern\n& Schließen", false).clicked() {
            result = 1;
        }

        // ---- form
        let fx = 180.0;
        let fwid = 580.0;
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(fx + x, y), vec2(w, h));
        let lab = |ui: &Ui, x: f32, y: f32, t: &str| caption(ui, o + vec2(fx + x, y + 11.0), t);
        let (y1, y2, y3, y4) = (96.0, 124.0, 152.0, 180.0);
        lab(ui, 0.0, y1, "Bezeichnung");
        ui.put(at(84.0, y1, 236.0, 22.0), te(&mut st.r.bezeichnung));
        lab(ui, 340.0, y1, "Betreff");
        let mut betreff = doc.betreff.clone();
        ui.put(at(436.0, y1, fwid - 436.0, 22.0), te(&mut betreff).interactive(false));
        lab(ui, 0.0, y2, "Mahndatum");
        date_pick(ui, at(84.0, y2, 124.0, 22.0), "mahn_datum", &mut st.r.mahndatum);
        lab(ui, 340.0, y2, "Mahnspesen");
        ui.put(at(436.0, y2, 70.0, 22.0), num_edit(&mut st.spesen));
        lab(ui, 512.0, y2, "€");
        lab(ui, 0.0, y3, "Fällig am");
        date_pick(ui, at(84.0, y3, 124.0, 22.0), "mahn_faellig", &mut st.r.faellig);
        small_check(ui, at(242.0, y3, 96.0, 22.0), &mut st.r.faellig_anzeigen, "Anzeigen");
        lab(ui, 340.0, y3, "Verzugszinsen");
        ui.put(at(436.0, y3, 70.0, 22.0), num_edit(&mut st.zinsen));
        lab(ui, 512.0, y3, "% pro Jahr");
        lab(ui, 0.0, y4, "Bearbeiter");
        let names: Vec<String> = self.db.company.mitarbeiter.iter().map(|m| m.name.clone()).collect();
        combo(ui, at(84.0, y4, 236.0, 22.0), "mahn_bearb", &mut st.r.bearbeiter, &names, "");
        if button(ui, at(436.0, y4 - 2.0, fwid - 436.0, 28.0), Some(Icon::Network), "Aktualisieren", false).on_hover_text("Vortext und Mahnspesen aus den Mahnungs-Einstellungen neu laden").clicked() {
            let k = (st.r.stufe - 1) as usize;
            st.r.vortext = self.db.mahntexte[k].clone();
            st.spesen = money(self.db.mahngebuehr[k]);
        }
        let mut tab = st.tab;
        tab_strip(ui, o + vec2(fx, 222.0), &["Zahlungsbedingungen", "Vortext"], &mut tab);
        st.tab = tab;
        let tr = Rect::from_min_max(o + vec2(fx, 246.0), pos2(o.x + fx + fwid, full.bottom() - 30.0));
        panel(ui, tr);
        let txt = if st.tab == 0 { &mut st.r.zahlungsbedingungen } else { &mut st.r.vortext };
        ui.put(tr.shrink(8.0), egui::TextEdit::multiline(txt).frame(false).font(reg(14.0)).desired_width(tr.width() - 16.0));
        self.side_title(ui, Rect::from_min_max(o + vec2(12.0, 300.0), pos2(o.x + 170.0, full.bottom() - 30.0)), "Mahnung schreiben", Icon::BinderRed);

        // ---- preview
        let px = o.x + fx + fwid + 26.0;
        small_check(ui, Rect::from_min_size(pos2(px, o.y + 96.0), vec2(150.0, 22.0)), &mut st.logo, "Logo anzeigen");
        caption(ui, pos2(px + 170.0, o.y + 107.0), &format!("Mahnstufe {}   ·   offene Forderung € {}", st.r.stufe, money(st.r.total(&doc))));
        let area = Rect::from_min_max(pos2(px, o.y + 124.0), pos2(rx - 90.0, full.bottom() - 30.0));
        let logo = self.logo_tex.clone();
        let name = self.db.company.firmenname.clone();
        page_view(ui, area, &pages, &mut st.page, &mut st.zoom, logo.as_ref().filter(|_| st.logo), &name);

        // ---- action column
        let interest = st.r.interest(&doc);
        let acts: [(Icon, &str); 5] = [(Icon::Printer, "Drucken"), (Icon::Pdf, "Als PDF speichern"), (Icon::Excel, "Als Tabelle (CSV)"), (Icon::Mail, "Per E-Mail senden"), (Icon::Pencil, "Mahntexte und Gebühren bearbeiten")];
        for (i, (ic, tip)) in acts.iter().enumerate() {
            let r = Rect::from_min_size(pos2(rx - 70.0, o.y + 124.0 + i as f32 * 50.0), vec2(50.0, 44.0));
            if !button(ui, r, Some(*ic), "", false).on_hover_text(*tip).clicked() {
                continue;
            }
            match i {
                0 => {
                    self.write_pdf(&ctx, &pdf_name, &pages, st.logo, true);
                }
                1 => {
                    if let Some(p) = self.write_pdf(&ctx, &pdf_name, &pages, st.logo, false) {
                        if let Some(dir) = p.parent() {
                            crate::open_path(dir);
                        }
                    }
                }
                2 => {
                    let mut rows = vec![
                        vec!["Rechnung".into(), doc.betreff.clone()],
                        vec!["Rechnungsdatum".into(), fmt_date(doc.datum)],
                        vec!["Kunde".into(), doc.adresse.firma.clone()],
                        vec!["Mahndatum".into(), fmt_date(st.r.mahndatum)],
                        vec!["Rechnungsbetrag".into(), money(doc.gross())],
                        vec!["Summe Eingänge".into(), money(doc.paid())],
                        vec!["Offener Betrag".into(), money(doc.open_amount())],
                        vec!["Mahnspesen".into(), money(st.r.spesen)],
                        vec!["Verzugszinsen".into(), money(interest)],
                        vec!["Offene Forderung".into(), money(st.r.total(&doc))],
                    ];
                    for z in &doc.zahlungen {
                        rows.push(vec![format!("Zahlung {}", fmt_date(z.datum)), money(z.betrag)]);
                    }
                    self.write_csv(&ctx, &format!("{}.csv", pdf_name), &["Feld", "Wert"], rows);
                }
                3 => self.reminder_mail(&ctx, &doc, &pdf_name, &pages, st.logo),
                _ => self.go(Screen::DunningSettings),
            }
        }
        result
    }
}

// ================================================================================================
// Artikelliste

impl App {
    pub fn new_article(&mut self) {
        let id = self.db.new_id();
        let nr = self.db.articles.iter().filter_map(|a| a.nummer.parse::<u32>().ok()).max().unwrap_or(1000) + 1;
        let a = Article { id, nummer: nr.to_string(), einheit: self.db.company.std_einheit.clone(), mwst: self.db.company.std_mwst, ..Default::default() };
        self.open_article(a);
    }

    pub fn open_article(&mut self, a: Article) {
        self.art = Some(ArtEdit::new(a));
        self.go(Screen::ArticleEdit);
    }

    fn print_article_list(&mut self, ctx: &Context, idx: &[usize], kind: usize) {
        let arts: Vec<&Article> = idx.iter().map(|&i| &self.db.articles[i]).collect();
        let (title, cols, rows): (&str, Vec<(&str, f32)>, Vec<Vec<String>>) = match kind {
            1 => (
                "Preisliste",
                vec![("Nummer", 20.0), ("Artikelname", 76.0), ("Einheit", 18.0), ("netto €", 26.0), ("brutto €", 28.0)],
                arts.iter().map(|a| vec![a.nummer.clone(), a.name.clone(), a.einheit.clone(), money(a.preis), money(a.preis * (1.0 + a.mwst / 100.0))]).collect(),
            ),
            2 => (
                "Lagerliste",
                vec![("Nummer", 20.0), ("Artikelname", 70.0), ("Bestand", 22.0), ("Mindestb.", 22.0), ("Lagerort", 34.0)],
                arts.iter().map(|a| vec![a.nummer.clone(), a.name.clone(), money(a.bestand), money(a.mindestbestand), a.lagerort.clone()]).collect(),
            ),
            _ => (
                "Artikelliste",
                vec![("Nummer", 20.0), ("Artikelname", 58.0), ("Beschreibung", 50.0), ("Verkaufspreis", 22.0), ("Gruppe", 18.0)],
                arts.iter().map(|a| vec![a.nummer.clone(), a.name.clone(), first_line(&a.beschreibung), money(a.preis), a.gruppe.clone()]).collect(),
            ),
        };
        let pages = render::list_pages(title, &cols, rows);
        self.write_pdf(ctx, title, &pages, false, true);
    }

    pub fn articles_screen(&mut self, ui: &mut Ui) {
        let (left, list, back) = self.list_frame(ui);
        if back {
            self.back();
            return;
        }
        let ctx = ui.ctx().clone();
        let o = ui.max_rect().min;
        let at = |x: f32, w: f32| Rect::from_min_size(o + vec2(x, 12.0), vec2(w, 44.0));
        let q = self.article_query.trim().to_lowercase();
        let grp = self.article_group.clone();
        let idx: Vec<usize> = self
            .db
            .articles
            .iter()
            .enumerate()
            .filter(|(_, a)| grp.is_empty() || a.gruppe == grp)
            .filter(|(_, a)| q.is_empty() || [&a.nummer, &a.name, &a.beschreibung, &a.gruppe, &a.kommentar].iter().any(|s| s.to_lowercase().contains(&q)))
            .map(|(i, _)| i)
            .collect();
        let sel_idx = self.article_sel.and_then(|id| self.db.articles.iter().position(|a| a.id == id));
        if button(ui, at(224.0, 76.0), Some(Icon::Plus), "Neu", false).clicked() {
            self.new_article();
            return;
        }
        if button(ui, at(305.0, 111.0), Some(Icon::Pencil), "Bearbeiten", false).clicked() {
            match sel_idx {
                Some(i) => {
                    let a = self.db.articles[i].clone();
                    self.open_article(a);
                    return;
                }
                None => self.toast(&ctx, "Bitte zuerst einen Artikel auswählen"),
            }
        }
        if button(ui, at(421.0, 101.0), Some(Icon::Copy), "Kopieren", false).clicked() {
            match sel_idx {
                Some(i) => {
                    let mut a = self.db.articles[i].clone();
                    a.id = self.db.new_id();
                    a.nummer = (self.db.articles.iter().filter_map(|a| a.nummer.parse::<u32>().ok()).max().unwrap_or(1000) + 1).to_string();
                    a.name = format!("{} (Kopie)", a.name);
                    a.bewegungen.clear();
                    self.open_article(a);
                    return;
                }
                None => self.toast(&ctx, "Bitte zuerst einen Artikel auswählen"),
            }
        }
        if button(ui, at(527.0, 97.0), Some(Icon::Trash), "Löschen", false).clicked() {
            match sel_idx {
                Some(i) => {
                    let a = &self.db.articles[i];
                    self.confirm = Some((format!("Artikel {} wirklich löschen?", a.name), Confirm::DeleteArticle(a.id)));
                }
                None => self.toast(&ctx, "Bitte zuerst einen Artikel auswählen"),
            }
        }
        if button(ui, at(629.0, 126.0), Some(Icon::Printer), "Liste drucken", false).clicked() {
            self.print_article_list(&ctx, &idx, 0);
        }
        let dd = button(ui, at(756.0, 16.0), None, "", false);
        drop_arrow(ui, dd.rect);
        let pid = egui::Id::new("art_print_menu");
        if dd.clicked() {
            ui.memory_mut(|m| m.toggle_popup(pid));
        }
        let mut pick = None;
        egui::popup_below_widget(ui, pid, &dd, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            ui.set_min_width(190.0);
            for (k, t) in ["Artikelliste", "Preisliste (netto / brutto)", "Lagerliste"].iter().enumerate() {
                if ui.selectable_label(false, *t).clicked() {
                    pick = Some(k);
                }
            }
        });
        if let Some(k) = pick {
            self.print_article_list(&ctx, &idx, k);
        }
        if button_sized(ui, Rect::from_min_size(o + vec2(778.0, 12.0), vec2(86.0, 21.0)), Some(Icon::Import), "Import", 12.0).clicked() {
            self.art_import = Some(crate::output_dir().join("Artikel.csv").display().to_string());
        }
        if button_sized(ui, Rect::from_min_size(o + vec2(778.0, 35.0), vec2(86.0, 21.0)), Some(Icon::Export), "Export", 12.0).clicked() {
            let rows = idx
                .iter()
                .map(|&i| {
                    let a = &self.db.articles[i];
                    vec![a.nummer.clone(), a.name.clone(), a.beschreibung.clone(), a.einheit.clone(), money(a.preis), money(a.mwst), money(a.einkauf), money(a.bestand), a.gruppe.clone(), a.kommentar.clone()]
                })
                .collect();
            self.write_csv(&ctx, "Artikel.csv", &["Nummer", "Artikelname", "Beschreibung", "Einheit", "Verkaufspreis", "MwSt", "Einkauf", "Bestand", "Gruppe", "Kommentar"], rows);
        }
        self.help_button(ui);

        // ---- left column
        let lp = left.min;
        field(ui, Rect::from_min_size(lp, vec2(163.0, 28.0)), &mut self.article_query, "Suche ...");
        draw_icon(ui.painter(), Rect::from_min_size(lp + vec2(168.0, 2.0), vec2(24.0, 24.0)), Icon::Search);
        let mut groups: Vec<String> = self.db.articles.iter().map(|a| a.gruppe.clone()).filter(|g| !g.is_empty()).collect();
        groups.sort();
        groups.dedup();
        combo(ui, Rect::from_min_size(lp + vec2(0.0, 36.0), vec2(172.0, 22.0)), "art_group", &mut self.article_group, &groups, "Alle Gruppen");
        gear(ui, lp + vec2(178.0, 38.0), "Gruppen legen Sie beim Bearbeiten eines Artikels an");
        label_at(ui, lp + vec2(0.0, 74.0), &format!("{} Einträge gefunden", idx.len()));
        if button(ui, Rect::from_min_size(lp + vec2(0.0, 88.0), vec2(200.0, 36.0)), Some(Icon::BoxNew), "Wareneingang buchen ...", false).clicked() {
            match sel_idx {
                Some(i) => self.stock_in = Some((self.db.articles[i].id, String::new(), "Wareneingang".into())),
                None => self.toast(&ctx, "Bitte zuerst einen Artikel auswählen"),
            }
        }
        draw_icon(ui.painter(), Rect::from_min_size(pos2(left.left() + 4.0, left.bottom() - 120.0), vec2(110.0, 110.0)), Icon::BoxIcon);

        let rows: Vec<Vec<String>> = idx
            .iter()
            .map(|&i| {
                let a = &self.db.articles[i];
                vec![if a.bild.is_empty() { String::new() } else { "Bild".into() }, a.nummer.clone(), a.name.clone(), first_line(&a.beschreibung), money(a.preis), a.gruppe.clone(), first_line(&a.kommentar)]
            })
            .collect();
        let cols = [col("Artikelbild", 84.0), col("Nummer", 76.0), col("Artikelname", 240.0), col("Beschreibung", 280.0), rcol("Verkaufspreis", 110.0), col("Gruppe", 140.0), col("Kommentar", 300.0)];
        let sel_row = self.article_sel.and_then(|id| idx.iter().position(|&i| self.db.articles[i].id == id));
        let out = table(ui, list, "articles", &cols, idx.len(), sel_row, &|r, c| rows[r].get(c).cloned().unwrap_or_default(), &|_| Color32::GRAY);
        if let Some(r) = out.clicked {
            self.article_sel = Some(self.db.articles[idx[r]].id);
        }
        if let Some(r) = out.double {
            let a = self.db.articles[idx[r]].clone();
            self.open_article(a);
        }
    }

    /// Small windows of the article list: import and goods receipt.
    pub fn article_windows(&mut self, ctx: &Context) {
        if let Some(mut path) = self.art_import.take() {
            let mut go = false;
            let mut cancel = false;
            egui::Window::new("Artikel importieren").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label("CSV-Datei mit Spalten wie beim Export (getrennt mit ;):");
                ui.add(egui::TextEdit::singleline(&mut path).desired_width(460.0));
                ui.horizontal(|ui| {
                    go = ui.button("Importieren").clicked();
                    cancel = ui.button("Abbrechen").clicked();
                });
            });
            if go {
                match std::fs::read_to_string(&path) {
                    Ok(s) => {
                        let n = self.import_articles(&s);
                        self.save();
                        self.toast(ctx, format!("{} Artikel importiert", n));
                    }
                    Err(e) => {
                        self.toast(ctx, format!("Datei konnte nicht gelesen werden: {}", e));
                        self.art_import = Some(path);
                    }
                }
            } else if !cancel {
                self.art_import = Some(path);
            }
        }
        if let Some((id, mut menge, mut text)) = self.stock_in.take() {
            let Some(ai) = self.db.articles.iter().position(|a| a.id == id) else { return };
            let mut ok = false;
            let mut cancel = false;
            let (name, bestand, einheit) = {
                let a = &self.db.articles[ai];
                (format!("{} {}", a.nummer, a.name), a.bestand, a.einheit.clone())
            };
            egui::Window::new("Wareneingang buchen").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label(egui::RichText::new(&name).strong());
                ui.label(format!("Aktueller Bestand: {} {}", money(bestand), einheit));
                egui::Grid::new("stockin").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
                    ui.label("Menge");
                    ui.add(egui::TextEdit::singleline(&mut menge).desired_width(120.0));
                    ui.end_row();
                    ui.label("Text");
                    ui.add(egui::TextEdit::singleline(&mut text).desired_width(260.0));
                    ui.end_row();
                });
                ui.horizontal(|ui| {
                    ok = ui.button("Buchen").clicked();
                    cancel = ui.button("Abbrechen").clicked();
                });
            });
            if ok {
                match parse_num(&menge) {
                    Some(m) if m != 0.0 => {
                        let a = &mut self.db.articles[ai];
                        a.bestand += m;
                        a.bewegungen.push(StockMove { datum: today(), menge: m, text: text.trim().into() });
                        self.save();
                        self.toast(ctx, "Wareneingang gebucht");
                    }
                    _ => {
                        self.toast(ctx, "Bitte eine Menge eingeben");
                        self.stock_in = Some((id, menge, text));
                    }
                }
            } else if !cancel {
                self.stock_in = Some((id, menge, text));
            }
        }
    }

    fn import_articles(&mut self, s: &str) -> usize {
        let mut lines = s.trim_start_matches('\u{feff}').lines();
        let Some(head) = lines.next() else { return 0 };
        let split = |l: &str| -> Vec<String> { l.split(';').map(|c| c.trim().trim_matches('"').replace("\"\"", "\"")).collect() };
        let h: Vec<String> = split(head).iter().map(|x| x.to_lowercase()).collect();
        let find = |names: &[&str]| h.iter().position(|x| names.contains(&x.as_str()));
        let inr = find(&["nummer", "artikelnummer"]);
        let iname = find(&["artikelname", "bezeichnung", "name"]);
        let ibes = find(&["beschreibung"]);
        let iein = find(&["einheit"]);
        let ipr = find(&["verkaufspreis", "preis netto", "preis"]);
        let imw = find(&["mwst", "mwst %"]);
        let iek = find(&["einkauf", "einkaufspreis"]);
        let ibe = find(&["bestand", "lagerstand"]);
        let igr = find(&["gruppe"]);
        let iko = find(&["kommentar"]);
        let std_mwst = self.db.company.std_mwst;
        let mut n = 0;
        for l in lines {
            if l.trim().is_empty() {
                continue;
            }
            let c = split(l);
            let g = |i: Option<usize>| i.and_then(|i| c.get(i).cloned()).unwrap_or_default();
            let num = |i: Option<usize>| parse_num(&g(i)).unwrap_or(0.0);
            let name = g(iname);
            if name.is_empty() {
                continue;
            }
            let nummer = g(inr);
            let mut a = Article {
                id: 0,
                nummer: nummer.clone(),
                name,
                beschreibung: g(ibes),
                einheit: g(iein),
                preis: num(ipr),
                mwst: if imw.is_some() { num(imw) } else { std_mwst },
                einkauf: num(iek),
                bestand: num(ibe),
                gruppe: g(igr),
                kommentar: g(iko),
                ..Default::default()
            };
            if let Some(x) = self.db.articles.iter_mut().find(|x| !nummer.is_empty() && x.nummer == nummer) {
                a.id = x.id;
                a.bewegungen = std::mem::take(&mut x.bewegungen);
                a.bild = std::mem::take(&mut x.bild);
                *x = a;
            } else {
                a.id = self.db.new_id();
                self.db.articles.push(a);
            }
            n += 1;
        }
        n
    }
}

// ================================================================================================
// Artikel bearbeiten

impl App {
    pub fn article_edit_screen(&mut self, ui: &mut Ui) {
        let Some(mut st) = self.art.take() else {
            self.back();
            return;
        };
        let ctx = ui.ctx().clone();
        match self.article_inner(ui, &mut st) {
            0 => self.art = Some(st),
            1 => {
                if st.a.name.trim().is_empty() {
                    self.toast(&ctx, "Bitte einen Artikelnamen eingeben");
                    self.art = Some(st);
                    return;
                }
                let a = st.a;
                let id = a.id;
                if let Some(x) = self.db.articles.iter_mut().find(|x| x.id == id) {
                    *x = a;
                } else {
                    self.db.articles.push(a);
                }
                self.article_sel = Some(id);
                self.save();
                self.toast(&ctx, "Artikel gespeichert");
                self.back();
            }
            _ => self.back(),
        }
    }

    fn article_dirty(&self, a: &Article) -> bool {
        match self.db.articles.iter().find(|x| x.id == a.id) {
            Some(orig) => serde_json::to_string(orig).ok() != serde_json::to_string(a).ok(),
            None => !a.name.trim().is_empty(),
        }
    }

    fn article_picture(&mut self, ctx: &Context, path: &str) -> Option<egui::TextureHandle> {
        if path.is_empty() {
            return None;
        }
        if let Some((p, t)) = &self.art_img {
            if p == path {
                return t.clone();
            }
        }
        let tex = image::open(path).ok().map(|img| {
            let img = img.thumbnail(400, 400).to_rgba8();
            let (w, h) = img.dimensions();
            ctx.load_texture("article_pic", egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()), Default::default())
        });
        self.art_img = Some((path.to_string(), tex.clone()));
        tex
    }

    fn print_article_sheet(&mut self, ctx: &Context, a: &Article, prices: bool) {
        let mut rows = vec![vec!["Artikelnummer".into(), a.nummer.clone()], vec!["Artikelname".into(), a.name.clone()], vec!["Gruppe".into(), a.gruppe.clone()], vec!["Einheit".into(), a.einheit.clone()]];
        if prices {
            rows.push(vec!["Verkaufspreis netto €".into(), money(a.preis)]);
            rows.push(vec!["MwSt %".into(), money(a.mwst)]);
            rows.push(vec!["Verkaufspreis brutto €".into(), money(a.preis * (1.0 + a.mwst / 100.0))]);
            rows.push(vec!["Einkaufspreis €".into(), money(a.einkauf)]);
        }
        rows.push(vec!["Lagerbestand".into(), money(a.bestand)]);
        if !a.lagerort.is_empty() {
            rows.push(vec!["Lagerort".into(), a.lagerort.clone()]);
        }
        for (k, l) in a.beschreibung.lines().enumerate() {
            rows.push(vec![if k == 0 { "Beschreibung".into() } else { String::new() }, l.to_string()]);
        }
        for (k, l) in a.kommentar.lines().enumerate() {
            rows.push(vec![if k == 0 { "Kommentar".into() } else { String::new() }, l.to_string()]);
        }
        for (n, v) in &a.zusatzfelder {
            rows.push(vec![n.clone(), v.clone()]);
        }
        let pages = render::list_pages(&format!("Artikel {} – {}", a.nummer, a.name), &[("", 48.0), ("", 120.0)], rows);
        self.write_pdf(ctx, &format!("Artikel {}", a.nummer), &pages, false, true);
    }

    fn print_label(&mut self, ctx: &Context, a: &Article) {
        let mut ops = vec![];
        let (x, y, w, h) = (20.0, 20.0, 90.0, 50.0);
        for (x1, y1, x2, y2) in [(x, y, x + w, y), (x + w, y, x + w, y + h), (x + w, y + h, x, y + h), (x, y + h, x, y)] {
            ops.push(Op::Line { x1, y1, x2, y2, w: 0.3 });
        }
        let t = |x: f32, y: f32, size: f32, bold: bool, text: String| Op::Text { x, y, size, bold, al: render::Al::L, text, rgb: [0, 0, 0], underline: false };
        ops.push(t(x + 4.0, y + 9.0, 12.0, true, a.name.clone()));
        ops.push(t(x + 4.0, y + 15.0, 8.0, false, format!("Art.-Nr. {}", a.nummer)));
        ops.push(t(x + 4.0, y + 20.0, 8.0, false, first_line(&a.beschreibung)));
        ops.push(t(x + 4.0, y + 38.0, 20.0, true, format!("€ {}", money(a.preis * (1.0 + a.mwst / 100.0)))));
        ops.push(t(x + 4.0, y + 45.0, 7.0, false, format!("je {} inkl. {} % MwSt", a.einheit, money(a.mwst))));
        self.write_pdf(ctx, &format!("Etikett {}", a.nummer), &[ops], false, true);
    }

    /// 0 = stay, 1 = save & close, 2 = leave without saving
    fn article_inner(&mut self, ui: &mut Ui, st: &mut ArtEdit) -> u8 {
        let pal = self.pal();
        backdrop(ui, &pal);
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let o = full.min;
        let rx = full.right();
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(x, y), vec2(w, h));
        let mut result = 0u8;
        let leave_id = egui::Id::new("article_leave");
        if button(ui, at(12.0, 12.0, 90.0, 44.0), Some(Icon::Back), "Zurück", false).clicked() {
            if self.article_dirty(&st.a) {
                ui.data_mut(|d| d.insert_temp(leave_id, true));
            } else {
                return 2;
            }
        }
        if ui.data(|d| d.get_temp::<bool>(leave_id)).unwrap_or(false) {
            let a = save_prompt(&ctx, "Der Artikel wurde geändert. Möchten Sie die Änderungen speichern?");
            if a != 0 {
                ui.data_mut(|d| d.insert_temp(leave_id, false));
                if a < 3 {
                    result = a;
                }
            }
        }
        // ---- print buttons
        if button(ui, at(224.0, 12.0, 112.0, 44.0), Some(Icon::Printer), "Detailblatt\ndrucken", false).clicked() {
            let a = st.a.clone();
            self.print_article_sheet(&ctx, &a, true);
        }
        let dd = button(ui, at(337.0, 12.0, 16.0, 44.0), None, "", false);
        drop_arrow(ui, dd.rect);
        let pid = egui::Id::new("art_detail_menu");
        if dd.clicked() {
            ui.memory_mut(|m| m.toggle_popup(pid));
        }
        let mut pick = None;
        egui::popup_below_widget(ui, pid, &dd, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            ui.set_min_width(180.0);
            if ui.selectable_label(false, "Detailblatt mit Preisen").clicked() {
                pick = Some(true);
            }
            if ui.selectable_label(false, "Detailblatt ohne Preise").clicked() {
                pick = Some(false);
            }
        });
        if let Some(p) = pick {
            let a = st.a.clone();
            self.print_article_sheet(&ctx, &a, p);
        }
        if button(ui, at(360.0, 12.0, 100.0, 44.0), Some(Icon::Printer), "Etikett\ndrucken", false).clicked() {
            let a = st.a.clone();
            self.print_label(&ctx, &a);
        }
        let help_r = Rect::from_min_size(pos2(rx - 170.0, o.y + 19.0), vec2(30.0, 30.0));
        draw_icon(ui.painter(), help_r, Icon::Help);
        if ui.allocate_rect(help_r, egui::Sense::click()).clicked() {
            self.show_help = true;
        }
        if button(ui, Rect::from_min_size(pos2(rx - 129.0, o.y + 12.0), vec2(117.0, 44.0)), Some(Icon::Check), "Speichern\n& Schließen", false).clicked() {
            result = 1;
        }

        // ---- picture (needs &mut self for the texture cache)
        let x0 = 225.0;
        let px = x0 + 440.0;
        caption(ui, o + vec2(px, 92.0), "Artikelbild (klicken und auswählen)");
        let pic = at(px, 104.0, 200.0, 120.0);
        let resp = ui.allocate_rect(pic, egui::Sense::click()).on_hover_text("Bild auswählen");
        ui.painter().rect_filled(pic, 6.0, if resp.hovered() { pal.sel_fill } else { Color32::from_rgba_unmultiplied(255, 255, 255, 150) });
        ui.painter().rect_stroke(pic, 6.0, Stroke::new(1.0, pal.card_border));
        let path = st.a.bild.clone();
        match self.article_picture(&ctx, &path) {
            Some(tex) => {
                let s = tex.size_vec2();
                let k = ((pic.width() - 10.0) / s.x).min((pic.height() - 10.0) / s.y);
                let r = Rect::from_center_size(pic.center(), s * k);
                ui.painter().image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            None => {
                draw_icon(ui.painter(), Rect::from_center_size(pic.center() - vec2(0.0, 6.0), vec2(78.0, 78.0)), Icon::Folder);
                if !path.is_empty() {
                    ui.painter().text(pic.center_bottom() - vec2(0.0, 12.0), Align2::CENTER_CENTER, "Bild nicht gefunden", reg(11.0), Color32::from_rgb(190, 50, 40));
                }
            }
        }
        if resp.clicked() {
            st.img_input = !st.img_input;
        }
        // ---- data for the tabs
        let nr = st.a.nummer.clone();
        let doc_rows: Vec<Vec<String>> = self
            .db
            .documents
            .iter()
            .filter(|d| !nr.is_empty() && d.positionen.iter().any(|p| p.artikel_nr == nr))
            .map(|d| {
                let qty: f64 = d.positionen.iter().filter(|p| p.artikel_nr == nr).map(|p| p.menge).sum();
                let sum: f64 = d.positionen.iter().filter(|p| p.artikel_nr == nr).map(|p| p.net()).sum();
                vec![d.betreff.clone(), fmt_date(d.datum), d.adresse.firma.clone(), money(qty), money(sum)]
            })
            .collect();
        let customers: Vec<String> = self.db.contacts.iter().filter(|c| c.kind == ContactKind::Kunde).map(|c| c.address().firma).collect();
        let mut groups: Vec<String> = self.db.articles.iter().map(|a| a.gruppe.clone()).filter(|g| !g.is_empty()).collect();
        groups.sort();
        groups.dedup();
        let mut msg: Option<&str> = None;

        // ---- head form
        let a = &mut st.a;
        let trash = at(px + 208.0, 106.0, 20.0, 20.0);
        draw_icon(ui.painter(), trash, Icon::Trash);
        if ui.allocate_rect(trash, egui::Sense::click()).on_hover_text("Bild entfernen").clicked() {
            a.bild.clear();
        }
        if st.img_input {
            ui.put(at(px + 236.0, 104.0, 360.0, 24.0), te(&mut a.bild).hint_text("Pfad zum Bild (PNG oder JPG)"));
            caption(ui, o + vec2(px + 236.0, 142.0), "z. B. C:\\Bilder\\artikel.jpg – das Bild erscheint sofort");
        }
        caption(ui, o + vec2(x0, 92.0), "Artikelnummer");
        ui.put(at(x0, 104.0, 190.0, 24.0), te(&mut a.nummer));
        caption(ui, o + vec2(x0 + 200.0, 92.0), "Gruppe");
        let gref: Vec<&str> = groups.iter().map(|s| s.as_str()).collect();
        combo_edit(ui, at(x0 + 200.0, 104.0, 202.0, 24.0), "art_gruppe", &mut a.gruppe, &gref);
        gear(ui, o + vec2(x0 + 408.0, 107.0), "Neue Gruppe: einfach einen neuen Namen eintippen");
        caption(ui, o + vec2(x0, 140.0), "Artikelname");
        ui.put(at(x0, 152.0, 290.0, 24.0), te(&mut a.name).font(bold(13.0)));
        caption(ui, o + vec2(x0 + 300.0, 140.0), "Verkaufspreis");
        let pr = ui.put(at(x0 + 300.0, 152.0, 102.0, 24.0), num_edit(&mut st.preis).font(bold(13.0)));
        if pr.changed() {
            if let Some(v) = parse_num(&st.preis) {
                a.preis = if st.brutto { (v / (1.0 + a.mwst / 100.0) * 10000.0).round() / 10000.0 } else { v };
            }
        }
        if pr.lost_focus() {
            st.preis = money(if st.brutto { a.preis * (1.0 + a.mwst / 100.0) } else { a.preis });
        }
        {
            #[allow(deprecated)]
            let mut cu = ui.child_ui(at(x0 + 300.0, 186.0, 150.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), None);
            if cu.radio(!st.brutto, "netto").clicked() && st.brutto {
                st.brutto = false;
                st.preis = money(a.preis);
            }
            if cu.radio(st.brutto, "brutto").clicked() && !st.brutto {
                st.brutto = true;
                st.preis = money(a.preis * (1.0 + a.mwst / 100.0));
            }
        }
        caption(ui, o + vec2(x0, 188.0), "Einheit");
        combo_edit(ui, at(x0, 200.0, 172.0, 24.0), "art_einheit", &mut a.einheit, &["Stück", "Std", "Tag", "m", "m²", "m³", "kg", "l", "km", "Psch"]);
        gear(ui, o + vec2(x0 + 178.0, 203.0), "Neue Einheit: einfach eintippen");
        caption(ui, o + vec2(x0 + 200.0, 188.0), "% MwSt");
        let mw_id = egui::Id::new("art_mwst_text");
        let cur_mw = a.mwst;
        let mut mw: String = ui.data_mut(|d| d.get_temp::<String>(mw_id)).filter(|s| parse_num(s) == Some(cur_mw)).unwrap_or_else(|| money(cur_mw));
        combo_edit(ui, at(x0 + 200.0, 200.0, 80.0, 24.0), "art_mwst", &mut mw, &["0,00", "7,00", "19,00", "20,00"]);
        if let Some(v) = parse_num(&mw) {
            if (v - a.mwst).abs() > 1e-9 {
                a.mwst = v;
                if st.brutto {
                    st.preis = money(a.preis * (1.0 + a.mwst / 100.0));
                }
            }
        }
        ui.data_mut(|d| d.insert_temp(mw_id, mw));

        // ---- description
        caption(ui, o + vec2(x0, 248.0), "Beschreibung (erscheint unter dem Artikelnamen auf Dokumenten)");
        let dr = Rect::from_min_max(o + vec2(x0, 260.0), pos2(rx - 12.0, o.y + 520.0));
        panel(ui, dr);
        ui.put(dr.shrink(8.0), egui::TextEdit::multiline(&mut a.beschreibung).frame(false).font(reg(14.0)).desired_width(dr.width() - 16.0));
        let sp = Rect::from_min_max(o + vec2(x0, 534.0), pos2(rx - 12.0, o.y + 542.0));
        ui.painter().rect_filled(sp, 4.0, if pal.classic { Color32::from_rgba_unmultiplied(255, 255, 255, 150) } else { pal.card_border });
        ui.painter().line_segment([pos2(sp.center().x - 12.0, sp.center().y), pos2(sp.center().x + 12.0, sp.center().y)], Stroke::new(2.0, pal.accent));

        // ---- bottom tabs
        let l_docs = format!("Dokumente ({})", doc_rows.len());
        let l_files = format!("Dateien ({})", a.dateien.len());
        let labels = ["Kommentar", "Lagerstand", "Lagerbewegung", "Spezifische Preise", "Kalkulation", "Zusatzfelder", l_docs.as_str(), l_files.as_str()];
        let mut tab = st.tab;
        tab_strip(ui, o + vec2(x0, 556.0), &labels, &mut tab);
        if tab != st.tab {
            st.sel = None;
        }
        st.tab = tab;
        let pr = Rect::from_min_max(o + vec2(x0, 580.0), pos2(rx - 12.0, full.bottom() - 34.0));
        panel(ui, pr);
        let inner = pr.shrink(14.0);
        let il = inner.left();
        let it = inner.top();
        let ia = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(pos2(il + x, it + y), vec2(w, h));
        let below = Rect::from_min_max(pos2(il, it + 38.0), inner.max);
        match st.tab {
            0 => {
                ui.put(inner, egui::TextEdit::multiline(&mut a.kommentar).frame(false).font(reg(14.0)).hint_text("Interner Kommentar – wird nicht gedruckt").desired_width(inner.width()));
            }
            1 => {
                caption(ui, pos2(il, it + 12.0), "Aktueller Bestand");
                ui.put(ia(150.0, 0.0, 120.0, 24.0), egui::DragValue::new(&mut a.bestand).speed(1.0).max_decimals(2));
                caption(ui, pos2(il + 280.0, it + 12.0), &a.einheit);
                caption(ui, pos2(il, it + 44.0), "Mindestbestand");
                ui.put(ia(150.0, 32.0, 120.0, 24.0), egui::DragValue::new(&mut a.mindestbestand).speed(1.0).range(0.0..=1e9).max_decimals(2));
                caption(ui, pos2(il, it + 76.0), "Lagerort");
                ui.put(ia(150.0, 64.0, 260.0, 24.0), te(&mut a.lagerort));
                caption(ui, pos2(il, it + 116.0), &format!("Lagerwert zum Einkaufspreis: € {}", money(a.bestand.max(0.0) * a.einkauf)));
                if a.mindestbestand > 0.0 && a.bestand < a.mindestbestand {
                    ui.painter().text(pos2(il, it + 142.0), Align2::LEFT_CENTER, "Mindestbestand unterschritten – bitte nachbestellen", bold(13.0), Color32::from_rgb(200, 40, 40));
                }
                caption(ui, pos2(il + 460.0, it + 12.0), "Zu- und Abgänge buchen Sie im Reiter \"Lagerbewegung\".");
            }
            2 => {
                caption(ui, pos2(il, it + 12.0), "Datum");
                date_field(ui, ia(50.0, 0.0, 110.0, 24.0), "art_mv_date", &mut st.mv_datum);
                caption(ui, pos2(il + 176.0, it + 12.0), "Menge (+ / −)");
                ui.put(ia(266.0, 0.0, 80.0, 24.0), num_edit(&mut st.mv_menge));
                caption(ui, pos2(il + 362.0, it + 12.0), "Text");
                ui.put(ia(398.0, 0.0, 260.0, 24.0), te(&mut st.mv_text));
                if button(ui, ia(670.0, -2.0, 100.0, 28.0), Some(Icon::Plus), "Buchen", false).clicked() {
                    match parse_num(&st.mv_menge) {
                        Some(m) if m != 0.0 => {
                            a.bestand += m;
                            a.bewegungen.push(StockMove { datum: st.mv_datum, menge: m, text: st.mv_text.trim().into() });
                            st.mv_menge.clear();
                        }
                        _ => msg = Some("Bitte eine Menge eingeben (negativ für Abgänge)"),
                    }
                }
                let mut mv: Vec<&StockMove> = a.bewegungen.iter().collect();
                mv.sort_by(|x, y| y.datum.cmp(&x.datum));
                let rows: Vec<Vec<String>> = mv.iter().map(|m| vec![fmt_date(m.datum), money(m.menge), m.text.clone()]).collect();
                let cols = [col("Datum", 110.0), rcol("Menge", 100.0), col("Text", 500.0)];
                table(ui, below, "art_moves", &cols, rows.len(), None, &|r, c| rows[r][c].clone(), &|_| Color32::GRAY);
            }
            3 => {
                let nref: Vec<&str> = customers.iter().map(|s| s.as_str()).collect();
                caption(ui, pos2(il, it + 12.0), "Kunde / Gruppe");
                combo_edit(ui, ia(104.0, 0.0, 260.0, 24.0), "art_sp_name", &mut st.sp_name, &nref);
                caption(ui, pos2(il + 380.0, it + 12.0), "Preis netto");
                ui.put(ia(456.0, 0.0, 90.0, 24.0), num_edit(&mut st.sp_preis));
                if button(ui, ia(558.0, -2.0, 120.0, 28.0), Some(Icon::Plus), "Hinzufügen", false).clicked() {
                    match parse_num(&st.sp_preis) {
                        Some(p) if !st.sp_name.trim().is_empty() && !st.sp_preis.trim().is_empty() => {
                            let n = st.sp_name.trim().to_string();
                            a.sonderpreise.retain(|(x, _)| *x != n);
                            a.sonderpreise.push((n, p));
                            st.sp_name.clear();
                            st.sp_preis.clear();
                        }
                        _ => msg = Some("Bitte Kunde und Preis angeben"),
                    }
                }
                if button(ui, ia(686.0, -2.0, 110.0, 28.0), Some(Icon::Trash), "Entfernen", false).clicked() {
                    if let Some(i) = st.sel.filter(|&i| i < a.sonderpreise.len()) {
                        a.sonderpreise.remove(i);
                        st.sel = None;
                    }
                }
                let rows: Vec<Vec<String>> = a.sonderpreise.iter().map(|(n, p)| vec![n.clone(), money(*p), money(p * (1.0 + a.mwst / 100.0)), money(p - a.preis)]).collect();
                let cols = [col("Kunde / Gruppe", 300.0), rcol("Preis netto", 110.0), rcol("Preis brutto", 110.0), rcol("Abweichung", 110.0)];
                let out = table(ui, below, "art_sp", &cols, rows.len(), st.sel, &|r, c| rows[r][c].clone(), &|_| Color32::GRAY);
                if let Some(r) = out.clicked {
                    st.sel = Some(r);
                }
            }
            4 => {
                caption(ui, pos2(il, it + 12.0), "Einkaufspreis netto €");
                ui.put(ia(170.0, 0.0, 110.0, 24.0), egui::DragValue::new(&mut a.einkauf).speed(0.1).range(0.0..=1e9).fixed_decimals(2));
                caption(ui, pos2(il, it + 44.0), "Aufschlag %");
                ui.put(ia(170.0, 32.0, 110.0, 24.0), num_edit(&mut st.aufschlag));
                if button(ui, ia(292.0, 30.0, 220.0, 28.0), Some(Icon::Percent), "Verkaufspreis berechnen", false).clicked() {
                    let auf = parse_num(&st.aufschlag).unwrap_or(0.0);
                    a.preis = round2(a.einkauf * (1.0 + auf / 100.0));
                    st.preis = money(if st.brutto { a.preis * (1.0 + a.mwst / 100.0) } else { a.preis });
                }
                let gross = a.preis * (1.0 + a.mwst / 100.0);
                let profit = a.preis - a.einkauf;
                let lines = [
                    ("Verkaufspreis netto", money(a.preis)),
                    ("MwSt", format!("{} % = {}", money(a.mwst), money(gross - a.preis))),
                    ("Verkaufspreis brutto", money(gross)),
                    ("Rohgewinn je Einheit", money(profit)),
                    ("Handelsspanne", if a.preis > 0.0 { format!("{} %", money(profit / a.preis * 100.0)) } else { "–".into() }),
                    ("Aufschlag auf Einkauf", if a.einkauf > 0.0 { format!("{} %", money(profit / a.einkauf * 100.0)) } else { "–".into() }),
                ];
                for (k, (t, v)) in lines.iter().enumerate() {
                    let y = it + 86.0 + k as f32 * 24.0;
                    caption(ui, pos2(il, y), t);
                    ui.painter().text(pos2(il + 280.0, y), Align2::RIGHT_CENTER, v, if k == 2 || k == 3 { bold(13.0) } else { reg(13.0) }, TEXT);
                }
            }
            5 => {
                caption(ui, pos2(il, it + 12.0), "Feldname");
                ui.put(ia(70.0, 0.0, 200.0, 24.0), te(&mut st.zf_name));
                caption(ui, pos2(il + 286.0, it + 12.0), "Wert");
                ui.put(ia(324.0, 0.0, 260.0, 24.0), te(&mut st.zf_wert));
                if button(ui, ia(596.0, -2.0, 120.0, 28.0), Some(Icon::Plus), "Hinzufügen", false).clicked() {
                    if st.zf_name.trim().is_empty() {
                        msg = Some("Bitte einen Feldnamen eingeben");
                    } else {
                        a.zusatzfelder.push((st.zf_name.trim().into(), st.zf_wert.trim().into()));
                        st.zf_name.clear();
                        st.zf_wert.clear();
                    }
                }
                let mut remove = None;
                for (k, (n, v)) in a.zusatzfelder.iter_mut().enumerate() {
                    let y = 46.0 + k as f32 * 30.0;
                    if it + y + 24.0 > inner.bottom() {
                        break;
                    }
                    caption(ui, pos2(il, it + y + 12.0), n);
                    ui.put(ia(200.0, y, 384.0, 24.0), te(v));
                    if button(ui, ia(596.0, y - 1.0, 110.0, 26.0), Some(Icon::Trash), "Entfernen", false).clicked() {
                        remove = Some(k);
                    }
                }
                if let Some(k) = remove {
                    a.zusatzfelder.remove(k);
                }
                if a.zusatzfelder.is_empty() {
                    caption(ui, pos2(il, it + 58.0), "Noch keine Zusatzfelder – z. B. Hersteller, Farbe oder Gewicht.");
                }
            }
            6 => {
                let cols = [col("Dokument", 200.0), col("Datum", 100.0), col("Kunde", 300.0), rcol("Menge", 100.0), rcol("Summe netto", 120.0)];
                table(ui, inner, "art_docs", &cols, doc_rows.len(), None, &|r, c| doc_rows[r][c].clone(), &|_| Color32::GRAY);
            }
            _ => {
                caption(ui, pos2(il, it + 12.0), "Datei");
                ui.put(ia(40.0, 0.0, 420.0, 24.0), te(&mut st.file).hint_text("Pfad zur Datei, z. B. ein Datenblatt als PDF"));
                if button(ui, ia(472.0, -2.0, 120.0, 28.0), Some(Icon::Plus), "Hinzufügen", false).clicked() && !st.file.trim().is_empty() {
                    a.dateien.push(st.file.trim().trim_matches('"').into());
                    st.file.clear();
                }
                if button(ui, ia(600.0, -2.0, 100.0, 28.0), Some(Icon::Folder), "Öffnen", false).clicked() {
                    if let Some(f) = st.sel.and_then(|i| a.dateien.get(i)) {
                        crate::open_path(std::path::Path::new(f));
                    }
                }
                if button(ui, ia(708.0, -2.0, 110.0, 28.0), Some(Icon::Trash), "Entfernen", false).clicked() {
                    if let Some(i) = st.sel.filter(|&i| i < a.dateien.len()) {
                        a.dateien.remove(i);
                        st.sel = None;
                    }
                }
                let rows: Vec<Vec<String>> = a.dateien.iter().map(|f| vec![std::path::Path::new(f).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default(), f.clone()]).collect();
                let cols = [col("Name", 260.0), col("Pfad", 700.0)];
                let out = table(ui, below, "art_files", &cols, rows.len(), st.sel, &|r, c| rows[r][c].clone(), &|_| Color32::GRAY);
                if let Some(r) = out.clicked {
                    st.sel = Some(r);
                }
                if let Some(r) = out.double {
                    crate::open_path(std::path::Path::new(&a.dateien[r]));
                }
            }
        }
        draw_icon(ui.painter(), Rect::from_min_size(pos2(o.x + 18.0, full.bottom() - 150.0), vec2(115.0, 115.0)), Icon::BoxIcon);
        if let Some(m) = msg {
            self.toast(&ctx, m);
        }
        result
    }
}
