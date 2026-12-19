use crate::kit::*;
use crate::models::*;
use crate::render;
use crate::{App, EditorState, Screen};
use egui::{pos2, vec2, Align2, Color32, Context, Rect, Stroke, Ui};

/// Text field for a date in the form dd.mm.yyyy.
pub fn date_field(ui: &mut Ui, rect: Rect, id: &str, date: &mut chrono::NaiveDate) {
    let key = egui::Id::new(("datefield", id));
    let mut s: String = ui.data_mut(|d| d.get_temp::<String>(key)).unwrap_or_else(|| fmt_date(*date));
    if parse_date(&s).map(|x| x != *date).unwrap_or(false) && !ui.memory(|m| m.has_focus(key)) {
        s = fmt_date(*date);
    }
    let resp = ui.put(rect, egui::TextEdit::singleline(&mut s).id(key).margin(vec2(4.0, 2.0)));
    if resp.changed() {
        if let Some(x) = parse_date(&s) {
            *date = x;
        }
    }
    if resp.lost_focus() {
        s = fmt_date(*date);
    }
    ui.data_mut(|d| d.insert_temp(key, s));
}

/// Date field plus a small calendar button right next to it (button 22 px wide, 4 px gap).
pub fn date_pick(ui: &mut Ui, rect: Rect, id: &str, date: &mut chrono::NaiveDate) {
    date_field(ui, rect, id, date);
    let br = Rect::from_min_size(pos2(rect.right() + 4.0, rect.top()), vec2(22.0, rect.height()));
    if calendar_button(ui, br, id, date) {
        ui.data_mut(|d| d.insert_temp(egui::Id::new(("datefield", id)), fmt_date(*date)));
    }
}

/// Same for a date kept as text (dd.mm.yyyy).
pub fn date_pick_text(ui: &mut Ui, br: Rect, id: &str, text: &mut String) {
    let mut d = parse_date(text).unwrap_or_else(today);
    if calendar_button(ui, br, id, &mut d) {
        *text = fmt_date(d);
    }
}

/// Calendar button with a month popup; returns true when a day was picked.
fn calendar_button(ui: &mut Ui, br: Rect, id: &str, date: &mut chrono::NaiveDate) -> bool {
    use chrono::Datelike;
    let resp = ui.put(br, egui::Button::new("")).on_hover_text("Datum im Kalender wählen");
    // little calendar picture
    let c = br.center();
    let p = ui.painter();
    let ink = ui.visuals().text_color();
    let r = Rect::from_center_size(c + vec2(0.0, 1.0), vec2(12.0, 11.0));
    p.rect_stroke(r, 1.5, Stroke::new(1.2, ink));
    p.rect_filled(Rect::from_min_max(r.min, pos2(r.right(), r.top() + 3.0)), 1.0, Color32::from_rgb(210, 50, 45));
    for k in 0..3 {
        for j in 0..2 {
            p.rect_filled(Rect::from_min_size(pos2(r.left() + 2.0 + k as f32 * 3.0, r.top() + 5.0 + j as f32 * 2.8), vec2(1.6, 1.6)), 0.0, ink);
        }
    }
    let pid = egui::Id::new(("kalender", id));
    let mid = egui::Id::new(("kalender_monat", id));
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(pid));
        ui.data_mut(|d| d.insert_temp(mid, (date.year(), date.month())));
    }
    let mut picked = false;
    egui::popup_below_widget(ui, pid, &resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
        const MON: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
        let (mut y, mut m): (i32, u32) = ui.data(|d| d.get_temp(mid)).unwrap_or((date.year(), date.month()));
        ui.set_min_width(230.0);
        ui.horizontal(|ui| {
            if ui.small_button(" ◀ ").on_hover_text("Vormonat").clicked() {
                (y, m) = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(" ▶ ").on_hover_text("Nächster Monat").clicked() {
                    (y, m) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
                }
                ui.centered_and_justified(|ui| ui.label(egui::RichText::new(format!("{} {}", MON[(m - 1) as usize], y)).strong()));
            });
        });
        ui.data_mut(|d| d.insert_temp(mid, (y, m)));
        let first = chrono::NaiveDate::from_ymd_opt(y, m, 1).unwrap_or(*date);
        let offset = first.weekday().num_days_from_monday() as i64;
        let start = first - chrono::Duration::days(offset);
        let now = today();
        egui::Grid::new(("kal_grid", id)).spacing(vec2(2.0, 2.0)).show(ui, |ui| {
            for w in ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"] {
                ui.add_sized(vec2(30.0, 18.0), egui::Label::new(egui::RichText::new(w).size(11.0).weak()));
            }
            ui.end_row();
            for week in 0..6 {
                for wd in 0..7 {
                    let d = start + chrono::Duration::days(week * 7 + wd);
                    let mut txt = egui::RichText::new(d.day().to_string());
                    if d.month() != m {
                        txt = txt.weak();
                    } else if wd >= 5 {
                        txt = txt.color(Color32::from_rgb(190, 60, 50));
                    }
                    if d == now {
                        txt = txt.underline().strong();
                    }
                    if ui.add_sized(vec2(30.0, 24.0), egui::SelectableLabel::new(d == *date, txt)).clicked() {
                        *date = d;
                        picked = true;
                    }
                }
                ui.end_row();
            }
        });
        ui.separator();
        if ui.button(format!("Heute ({})", fmt_date(now))).clicked() {
            *date = now;
            picked = true;
        }
    });
    if picked {
        ui.memory_mut(|m| m.close_popup());
    }
    picked
}

impl App {
    pub fn editor_screen(&mut self, ui: &mut Ui) {
        let Some(mut ed) = self.ed.take() else {
            self.screen = Screen::Start;
            return;
        };
        let leave = self.editor_inner(ui, &mut ed);
        match leave {
            0 => self.ed = Some(ed),
            1 => {
                // save and close
                self.store_doc(ed.doc);
                self.back();
            }
            _ => self.back(),
        }
    }

    pub fn store_doc(&mut self, doc: Document) {
        let id = doc.id;
        if let Some(x) = self.db.documents.iter_mut().find(|x| x.id == id) {
            *x = doc;
        } else {
            self.db.documents.insert(0, doc);
        }
        self.doc_sel = Some(id);
        self.save();
    }

    fn is_dirty(&self, ed: &EditorState) -> bool {
        match self.db.documents.iter().find(|d| d.id == ed.doc.id) {
            Some(orig) => serde_json::to_string(orig).ok() != serde_json::to_string(&ed.doc).ok(),
            None => true,
        }
    }

    /// Returns 0 = stay, 1 = save & close, 2 = close without saving.
    fn editor_inner(&mut self, ui: &mut Ui, ed: &mut EditorState) -> u8 {
        let pal = self.pal();
        backdrop(ui, &pal);
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let o = full.min;
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(x, y), vec2(w, h));
        let mut result = 0u8;

        // ---- top bar
        let leave_id = egui::Id::new("editor_leave");
        if button(ui, at(12.0, 12.0, 90.0, 44.0), Some(Icon::Back), "Zurück", false).clicked() {
            if self.is_dirty(ed) && !(ed.is_new && ed.doc.positionen.is_empty() && ed.doc.kunde_id.is_none()) {
                ui.data_mut(|d| d.insert_temp(leave_id, true));
            } else {
                return 2;
            }
        }
        for (i, (ic, t, x, w)) in [(Icon::Doc, "1. Allgemein", 162.0, 124.0), (Icon::Person, "2. Kunde", 292.0, 103.0), (Icon::BoxIcon, "3. Artikel", 401.0, 106.0)].iter().enumerate() {
            if button(ui, at(*x, 12.0, *w, 44.0), Some(*ic), t, ed.tab == i).clicked() {
                ed.tab = i;
            }
        }
        let rx = full.right();
        let help_r = Rect::from_min_size(pos2(rx - 408.0, 20.0), vec2(30.0, 30.0));
        draw_icon(ui.painter(), help_r, Icon::Help);
        if ui.allocate_rect(help_r, egui::Sense::click()).clicked() {
            self.show_help = true;
        }
        let xr = Rect::from_min_size(pos2(rx - 365.0, 12.0), vec2(148.0, 44.0));
        if button(ui, xr, Some(Icon::Export), "E-Rechnung\n(ZUGFeRD)", false).on_hover_text("PDF/A-3 mit eingebetteten Rechnungsdaten (Factur-X / ZUGFeRD, Profil EN 16931) und zusätzlich die XML-Datei").clicked() {
            self.export_einvoice(&ctx, &ed.doc);
        }
        if button_sized(ui, Rect::from_min_size(pos2(rx - 211.0, 12.0), vec2(28.0, 21.0)), Some(Icon::Folder), "", 11.0).on_hover_text("Ausgabeordner öffnen").clicked() {
            crate::open_path(&self.doc_dir(ed.doc.typ));
        }
        if button_sized(ui, Rect::from_min_size(pos2(rx - 211.0, 35.0), vec2(28.0, 21.0)), Some(Icon::Copy), "", 11.0).on_hover_text("Als neues Dokument kopieren").clicked() {
            let src = ed.doc.clone();
            let n = self.db.copy_document(&src, src.typ);
            ed.doc = n;
            ed.is_new = true;
            self.toast(&ctx, "Kopie angelegt – noch nicht gespeichert");
        }
        if button(ui, Rect::from_min_size(pos2(rx - 178.0, 12.0), vec2(44.0, 44.0)), Some(Icon::Save), "", false).on_hover_text("Speichern").clicked() {
            self.store_doc(ed.doc.clone());
            ed.is_new = false;
            self.toast(&ctx, format!("{} gespeichert", ed.doc.betreff));
        }
        if button(ui, Rect::from_min_size(pos2(rx - 129.0, 12.0), vec2(117.0, 44.0)), Some(Icon::Check), "Speichern\n& Schließen", false).clicked() {
            result = 1;
        }

        // ---- leave confirmation
        if ui.data(|d| d.get_temp::<bool>(leave_id)).unwrap_or(false) {
            let a = save_prompt(&ctx, "Das Dokument wurde geändert. Möchten Sie die Änderungen speichern?");
            if a != 0 {
                ui.data_mut(|d| d.insert_temp(leave_id, false));
                if a < 3 {
                    result = a;
                }
            }
        }

        // ---- left icon column
        let side: [(Icon, &str); 6] = [(Icon::Doc, "Allgemein"), (Icon::Percent, "Skonto"), (Icon::Folder, "Projekt"), (Icon::Coins, "Zahlung buchen"), (Icon::Clock, "Wiederholung"), (Icon::Person, "Kunde")];
        for (i, (ic, tip)) in side.iter().enumerate() {
            if button(ui, at(20.0, 96.0 + i as f32 * 40.0, 36.0, 36.0), Some(*ic), "", false).on_hover_text(*tip).clicked() {
                match i {
                    0 => ed.tab = 0,
                    1 => {
                        ed.tab = 0;
                        ed.sub = 4
                    }
                    2 => {
                        ed.tab = 0;
                        ed.sub = 1
                    }
                    3 => {
                        if self.db.documents.iter().any(|d| d.id == ed.doc.id) {
                            self.payment_dlg = Some(crate::PaymentDlg { doc_id: ed.doc.id, betrag: money(ed.doc.open_amount()), datum: fmt_date(today()), kommentar: String::new() });
                        } else {
                            self.toast(&ctx, "Bitte das Dokument zuerst speichern");
                        }
                    }
                    4 => {
                        ed.tab = 0;
                        ed.sub = 5
                    }
                    _ => ed.tab = 1,
                }
            }
        }
        // payments may have changed the stored document: refresh payment fields
        if let Some(stored) = self.db.documents.iter().find(|d| d.id == ed.doc.id) {
            if stored.zahlungen.len() != ed.doc.zahlungen.len() {
                ed.doc.zahlungen = stored.zahlungen.clone();
                ed.doc.status = stored.status;
            }
        }

        let left_w = ((full.width() - 80.0) * 0.36).clamp(532.0, 720.0);
        let left = Rect::from_min_max(o + vec2(80.0, 90.0), pos2(o.x + 80.0 + left_w, full.bottom() - 30.0));
        match ed.tab {
            0 => self.tab_general(ui, ed, left),
            1 => self.tab_customer(ui, ed, left),
            _ => self.tab_articles(ui, ed, left),
        }

        // splitter look
        let sp = Rect::from_min_size(pos2(left.right() + 13.0, o.y + 86.0), vec2(if cur().classic { 9.0 } else { 1.0 }, full.bottom() - 116.0 - o.y));
        ui.painter().rect_filled(sp, 4.0, if cur().classic { Color32::from_rgba_unmultiplied(255, 255, 255, 120) } else { cur().card_border });

        self.preview(ui, ed, Rect::from_min_max(pos2(left.right() + 43.0, o.y + 84.0), pos2(rx - 90.0, full.bottom() - 30.0)));

        // ---- right action column
        let acts: [(Icon, &str); 6] = [(Icon::Printer, "Drucken"), (Icon::Printer, "Drucken ohne Logo"), (Icon::Pdf, "Als PDF speichern"), (Icon::Excel, "Positionen als Tabelle"), (Icon::Mail, "Per E-Mail senden"), (Icon::Pencil, "Druckvorlage bearbeiten")];
        for (i, (ic, tip)) in acts.iter().enumerate() {
            let r = Rect::from_min_size(pos2(rx - 70.0, o.y + 136.0 + i as f32 * 50.0), vec2(50.0, 44.0));
            if button(ui, r, Some(*ic), "", false).on_hover_text(*tip).clicked() {
                match i {
                    0 | 1 => {
                        let logo = i == 0;
                        let pages = render::layout(&ed.doc, &self.db.company, &render::Opts { logo, summe: if logo { true } else { ed.show_sum }, template: false });
                        let title = if logo { ed.doc.betreff.clone() } else { format!("{} (ohne Logo)", ed.doc.betreff) };
                        self.open_print(&title, pages, logo);
                    }
                    2 => {
                        if let Some(p) = self.export_pdf(&ctx, &ed.doc, false) {
                            if let Some(dir) = p.parent() {
                                crate::open_path(dir);
                            }
                        }
                    }
                    3 => {
                        let rows = ed.doc.positionen.iter().enumerate().map(|(k, p)| vec![(k + 1).to_string(), p.artikel_nr.clone(), p.text.clone(), money(p.menge), p.einheit.clone(), money(p.preis), format!("{}", p.mwst), money(p.rabatt), money(p.net())]).collect();
                        self.write_csv(&ctx, &format!("{} Positionen.csv", ed.doc.betreff), &["Pos", "Artikel", "Text", "Menge", "Einheit", "Einzelpreis", "MwSt %", "Rabatt %", "Summe"], rows);
                    }
                    4 => self.open_mail(&ed.doc),
                    _ => self.go_templates_from_editor(),
                }
            }
        }
        result
    }

    fn go_templates_from_editor(&mut self) {
        self.go(Screen::Templates);
    }

    /// E-Rechnung: ZUGFeRD PDF (PDF/A-3 with factur-x.xml) plus the XML on its own.
    fn export_einvoice(&mut self, ctx: &Context, doc: &Document) {
        let miss = crate::zugferd::missing(doc, &self.db.company);
        if !matches!(doc.typ, DocType::Rechnung | DocType::Gutschrift) {
            self.toast(ctx, miss.join(" · "));
            return;
        }
        let buyer = doc.kunde_id.and_then(|id| self.db.contact(id)).cloned();
        let (xml, _) = crate::zugferd::cii_xml(doc, &self.db.company, buyer.as_ref());
        let base = doc.betreff.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
        let dir = self.doc_dir(doc.typ);
        let xml_path = dir.join(format!("{} (E-Rechnung).xml", base));
        let res = std::fs::write(&xml_path, &xml).map_err(|e| e.to_string()).and_then(|_| self.export_pdf(ctx, doc, false).ok_or_else(|| "PDF konnte nicht erstellt werden".to_string()));
        match res {
            Ok(pdf) => {
                if miss.is_empty() {
                    self.toast(ctx, format!("E-Rechnung (ZUGFeRD) gespeichert: {}", pdf.display()));
                } else {
                    self.toast(ctx, format!("E-Rechnung gespeichert – bitte ergänzen: {}", miss.join(" · ")));
                }
                crate::open_path(&dir);
            }
            Err(e) => self.toast(ctx, format!("Fehler: {}", e)),
        }
    }

    // --------------------------------------------------------------------------------------------

    fn tab_general(&mut self, ui: &mut Ui, ed: &mut EditorState, area: Rect) {
        let o = area.min - vec2(80.0, 90.0);
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(x, y), vec2(w, h));
        let d = &mut ed.doc;
        label_at(ui, o + vec2(87.0, 108.0), "Betreff");
        ui.put(at(183.0, 98.0, 186.0, 21.0), egui::TextEdit::singleline(&mut d.betreff).margin(vec2(4.0, 2.0)));
        label_at(ui, o + vec2(87.0, 134.0), "Leistungszeitraum");
        ui.put(at(190.0, 124.0, 179.0, 21.0), egui::TextEdit::singleline(&mut d.leistungszeitraum).margin(vec2(4.0, 2.0)));
        label_at(ui, o + vec2(87.0, 158.0), "Referenz");
        ui.put(at(183.0, 148.0, 186.0, 21.0), egui::TextEdit::singleline(&mut d.referenz).margin(vec2(4.0, 2.0)));
        label_at(ui, o + vec2(87.0, 184.0), "Bearbeiter");
        {
            let mut cu = ui.child_ui(at(183.0, 173.0, 186.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), None);
            let names: Vec<String> = self.db.company.mitarbeiter.iter().map(|m| m.name.clone()).collect();
            egui::ComboBox::from_id_salt("bearbeiter").width(182.0).selected_text(d.bearbeiter.clone()).show_ui(&mut cu, |ui| {
                ui.selectable_value(&mut d.bearbeiter, String::new(), "(keiner)");
                for n in names {
                    ui.selectable_value(&mut d.bearbeiter, n.clone(), n);
                }
            });
        }
        label_at(ui, o + vec2(409.0, 108.0), "Datum");
        let before = d.datum;
        date_pick(ui, at(474.0, 98.0, 105.0, 21.0), "datum", &mut d.datum);
        if d.datum != before {
            let days = (d.faellig - before).num_days().max(0) as u64;
            d.faellig = d.datum + chrono::Days::new(days);
            if d.jahr != chrono::Datelike::year(&d.datum) && ed.is_new {
                d.jahr = chrono::Datelike::year(&d.datum);
            }
        }
        label_at(ui, o + vec2(409.0, 134.0), "Fälligkeit anzeigen");
        ui.put(at(522.0, 124.0, 20.0, 20.0), egui::Checkbox::without_text(&mut d.faelligkeit_anzeigen));
        label_at(ui, o + vec2(409.0, 158.0), "Fällig am");
        date_pick(ui, at(474.0, 148.0, 105.0, 21.0), "faellig", &mut d.faellig);
        label_at(ui, o + vec2(474.0, 188.0), "Einzelpreise sind");
        ui.put(at(474.0, 199.0, 60.0, 20.0), egui::RadioButton::new(!d.brutto_preise, "netto")).clicked().then(|| d.brutto_preise = false);
        ui.put(at(536.0, 199.0, 70.0, 20.0), egui::RadioButton::new(d.brutto_preise, "brutto")).clicked().then(|| d.brutto_preise = true);
        label_at(ui, o + vec2(87.0, 210.0), &format!("Status: {}", d.status.label()));

        // sub tabs
        let subs = ["Zahlungsbedingungen", "Projekt", "Vortext", "Schlusstext", "Skonto", "Wiederholung"];
        let mut x = o.x + 87.0;
        let ty = o.y + 223.0;
        let panel = Rect::from_min_max(pos2(o.x + 87.0, ty + 22.0), pos2(area.right() - 7.0, area.bottom()));
        let pal = cur();
        let (pfill, pline) = if pal.classic { (Color32::from_rgb(214, 228, 248), Color32::from_rgb(120, 150, 200)) } else { (Color32::WHITE, pal.card_border) };
        ui.painter().rect_filled(panel, if pal.classic { 4.0 } else { 8.0 }, pfill);
        ui.painter().rect_stroke(panel, if pal.classic { 4.0 } else { 8.0 }, Stroke::new(1.0, pline));
        for (i, s) in subs.iter().enumerate() {
            let w = ui.painter().layout_no_wrap(s.to_string(), reg(12.5), TEXT).size().x + 12.0;
            let r = Rect::from_min_size(pos2(x, ty), vec2(w, 22.0));
            let resp = ui.allocate_rect(r, egui::Sense::click());
            let fill = if ed.sub == i { pfill } else if resp.hovered() { lerp(Color32::WHITE, pal.sel_fill, 0.6) } else if pal.classic { Color32::from_rgb(196, 214, 244) } else { pal.header };
            ui.painter().rect_filled(r, egui::Rounding { nw: 3.0, ne: 3.0, sw: 0.0, se: 0.0 }, fill);
            ui.painter().rect_stroke(r, egui::Rounding { nw: 3.0, ne: 3.0, sw: 0.0, se: 0.0 }, Stroke::new(1.0, pline));
            if ed.sub == i && !pal.classic {
                ui.painter().line_segment([r.left_bottom() + vec2(1.0, 0.0), r.right_bottom() - vec2(1.0, 0.0)], Stroke::new(2.0, pfill));
                ui.painter().line_segment([r.left_top() + vec2(2.0, 0.5), r.right_top() + vec2(-2.0, 0.5)], Stroke::new(2.0, pal.accent));
            }
            ui.painter().text(r.center(), Align2::CENTER_CENTER, *s, reg(12.5), TEXT);
            if resp.clicked() {
                ed.sub = i;
            }
            x += w + 3.0;
        }
        let inner = panel.shrink(12.0);
        let mut cu = ui.child_ui(inner, egui::Layout::top_down(egui::Align::Min), None);
        let blocks: Vec<TextBlock> = self.db.textblocks.clone();
        let text_target: Option<&mut String> = match ed.sub {
            0 => Some(&mut d.zahlungsbedingungen),
            2 => Some(&mut d.vortext),
            3 => Some(&mut d.schlusstext),
            _ => None,
        };
        if let Some(t) = text_target {
            egui::ComboBox::from_id_salt(("tb", ed.sub)).width(inner.width() - 8.0).selected_text("Textbaustein einfügen …").show_ui(&mut cu, |ui| {
                for b in &blocks {
                    if ui.selectable_label(false, &b.titel).clicked() {
                        if !t.is_empty() && !t.ends_with('\n') {
                            t.push('\n');
                        }
                        t.push_str(&b.text);
                    }
                }
            });
            cu.add_space(8.0);
            let h = cu.available_height();
            cu.add_sized([inner.width(), h], egui::TextEdit::multiline(t).font(egui::FontId::proportional(13.0)));
            return;
        }
        match ed.sub {
            1 => {
                cu.label("Projekt");
                cu.add(egui::TextEdit::singleline(&mut d.projekt).desired_width(inner.width()));
                cu.add_space(8.0);
                cu.label("Interner Kommentar (erscheint nicht im Druck)");
                cu.add(egui::TextEdit::multiline(&mut d.kommentar).desired_rows(5).desired_width(inner.width()));
            }
            4 => {
                cu.label("Skonto gewähren");
                cu.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut d.skonto_prozent).range(0.0..=20.0).speed(0.1).suffix(" %"));
                    ui.label("bei Zahlung innerhalb von");
                    ui.add(egui::DragValue::new(&mut d.skonto_tage).range(0..=90));
                    ui.label("Tagen");
                });
                if cu.button("Standard übernehmen").clicked() {
                    d.skonto_prozent = self.db.company.skonto_prozent;
                    d.skonto_tage = self.db.company.skonto_tage;
                }
                cu.add_space(8.0);
                cu.label("0 % = kein Skonto. Der Skontohinweis erscheint unter den Summen.");
            }
            _ => {
                cu.label("Dieses Dokument regelmäßig neu erstellen");
                cu.horizontal(|ui| {
                    ui.label("alle");
                    ui.add(egui::DragValue::new(&mut d.wiederholung_monate).range(0..=24));
                    ui.label("Monate (0 = keine Wiederholung)");
                });
                if d.wiederholung_monate > 0 {
                    let mut nd = d.naechste_wiederholung.unwrap_or_else(|| d.datum.checked_add_months(chrono::Months::new(d.wiederholung_monate)).unwrap_or(d.datum));
                    cu.horizontal(|ui| {
                        ui.label("Nächste Erstellung am");
                        let r = ui.allocate_space(vec2(110.0, 22.0)).1;
                        date_field(ui, r, "naechste", &mut nd);
                    });
                    d.naechste_wiederholung = Some(nd);
                } else {
                    d.naechste_wiederholung = None;
                }
                cu.add_space(8.0);
                cu.label("Fällige Wiederholungen erstellen Sie unter Finanzen > Wiederholungen.");
            }
        }
        // show payments below
        if !d.zahlungen.is_empty() {
            cu.add_space(14.0);
            cu.label(egui::RichText::new("Bisher erhaltene Zahlungen").strong());
            for z in &d.zahlungen {
                cu.label(format!("{}   {} €   {}", fmt_date(z.datum), money(z.betrag), z.kommentar));
            }
        }
    }

    // --------------------------------------------------------------------------------------------

    fn preview(&mut self, ui: &mut Ui, ed: &mut EditorState, area: Rect) {
        let d = &mut ed.doc;
        ui.put(Rect::from_min_size(area.min, vec2(60.0, 20.0)), egui::Checkbox::new(&mut ed.show_logo, "Logo"));
        ui.put(Rect::from_min_size(area.min + vec2(70.0, 0.0), vec2(70.0, 20.0)), egui::Checkbox::new(&mut ed.show_sum, "Summe"));
        {
            let mut cu = ui.child_ui(Rect::from_min_size(area.min + vec2(148.0, -1.0), vec2(320.0, 22.0)), egui::Layout::left_to_right(egui::Align::Center), None);
            cu.label("Typ");
            let old = d.typ;
            let old_betreff = d.betreff.clone();
            egui::ComboBox::from_id_salt("doctype").width(110.0).selected_text(d.typ.name()).show_ui(&mut cu, |ui| {
                for t in DocType::ALL {
                    ui.selectable_value(&mut d.typ, t, t.name());
                }
            });
            if d.typ == DocType::Rechnung {
                cu.add_space(14.0);
                cu.checkbox(&mut d.qr_code, "QR-Code").on_hover_text("Überweisungs-QR-Code (GiroCode) am Ende der Rechnung ein- oder ausblenden");
            }
            if d.typ != old {
                let t = d.typ;
                d.typ = old;
                d.betreff = old_betreff;
                convert_type(&self.db, d, t);
            }
        }
        label_at(ui, area.min + vec2(0.0, 38.0), &format!("Nettosumme {}    Bruttosumme {}", money(d.net()), money(d.gross())));

        let pages = render::layout(d, &self.db.company, &render::Opts { logo: ed.show_logo, summe: ed.show_sum, template: false });
        let np = pages.len();
        ed.page = ed.page.min(np - 1);
        // preview tool bar
        let tb = Rect::from_min_max(area.min + vec2(0.0, 52.0), pos2(area.right(), area.top() + 74.0));
        vgrad(ui.painter(), tb, Color32::from_rgb(250, 250, 252), Color32::from_rgb(228, 232, 240));
        let mut x = tb.left() + 6.0;
        let mut tbtn = |ui: &mut Ui, x: &mut f32, t: &str| -> bool {
            let r = Rect::from_min_size(pos2(*x, tb.top() + 1.0), vec2(20.0, 20.0));
            *x += 22.0;
            let resp = ui.allocate_rect(r, egui::Sense::click());
            if resp.hovered() {
                ui.painter().rect_stroke(r, 2.0, Stroke::new(1.0, Color32::from_rgb(90, 130, 200)));
            }
            ui.painter().text(r.center(), Align2::CENTER_CENTER, t, reg(12.0), Color32::from_rgb(60, 60, 70));
            resp.clicked()
        };
        if tbtn(ui, &mut x, "⏮") {
            ed.page = 0;
        }
        if tbtn(ui, &mut x, "◀") {
            ed.page = ed.page.saturating_sub(1);
        }
        ui.painter().text(pos2(x + 4.0, tb.center().y), Align2::LEFT_CENTER, format!("{} von {}", ed.page + 1, np), reg(12.0), TEXT);
        x += 80.0;
        if tbtn(ui, &mut x, "▶") {
            ed.page = (ed.page + 1).min(np - 1);
        }
        if tbtn(ui, &mut x, "⏭") {
            ed.page = np - 1;
        }
        x += 20.0;
        if tbtn(ui, &mut x, "➖") {
            ed.zoom = (ed.zoom - 0.1).max(0.5);
        }
        ui.painter().text(pos2(x + 4.0, tb.center().y), Align2::LEFT_CENTER, format!("{:.0}%", ed.zoom * 100.0), reg(12.0), TEXT);
        x += 44.0;
        if tbtn(ui, &mut x, "➕") {
            ed.zoom = (ed.zoom + 0.1).min(2.0);
        }
        if tbtn(ui, &mut x, "1:1") {
            ed.zoom = 1.0;
        }

        // thumbnails
        let thumbs = Rect::from_min_max(pos2(area.left(), tb.bottom() + 6.0), pos2(area.left() + 105.0, area.bottom()));
        ui.painter().rect_filled(thumbs, 0.0, Color32::from_rgb(246, 246, 248));
        ui.painter().rect_stroke(thumbs, 0.0, Stroke::new(1.0, Color32::from_rgb(180, 190, 210)));
        for (i, ops) in pages.iter().enumerate() {
            let tr = Rect::from_min_size(pos2(thumbs.left() + 6.0, thumbs.top() + 6.0 + i as f32 * 140.0), vec2(93.0, 132.0));
            if tr.bottom() > thumbs.bottom() {
                break;
            }
            let resp = ui.allocate_rect(tr, egui::Sense::click());
            let sel = i == ed.page;
            ui.painter().rect_filled(tr, 2.0, if sel { Color32::from_rgb(180, 210, 245) } else { Color32::from_rgb(230, 232, 236) });
            let pr = Rect::from_center_size(tr.center(), vec2(83.0, 83.0 * render::PAGE_H / render::PAGE_W));
            render::paint_page(&ui.painter().with_clip_rect(pr), pr, ops, self.logo_tex.as_ref().filter(|_| ed.show_logo), &self.db.company.firmenname);
            ui.painter().rect_stroke(pr, 0.0, Stroke::new(1.0, Color32::from_rgb(140, 150, 170)));
            if resp.clicked() {
                ed.page = i;
            }
        }

        // main page
        let view = Rect::from_min_max(pos2(thumbs.right() + 22.0, tb.bottom() + 6.0), area.max);
        ui.painter().rect_filled(view, 0.0, Color32::from_rgb(238, 238, 240));
        ui.painter().rect_stroke(view, 0.0, Stroke::new(1.0, Color32::from_rgb(180, 190, 210)));
        let pw = 650.0 * ed.zoom;
        let ph = pw * render::PAGE_H / render::PAGE_W;
        let mut cu = ui.child_ui(view.shrink(2.0), egui::Layout::top_down(egui::Align::Center), None);
        let logo = self.logo_tex.clone();
        let name = self.db.company.firmenname.clone();
        egui::ScrollArea::both().id_salt("pageview").auto_shrink([false, false]).show(&mut cu, |ui| {
            let w = ui.available_width().max(pw + 20.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, ph + 16.0), egui::Sense::hover());
            let page = Rect::from_min_size(pos2(r.center().x - pw / 2.0, r.top() + 6.0), vec2(pw, ph));
            ui.painter().rect_stroke(page.expand(3.0), 2.0, Stroke::new(2.0, Color32::from_rgb(120, 180, 240)));
            render::paint_page(ui.painter(), page, &pages[ed.page], logo.as_ref().filter(|_| ed.show_logo), &name);
        });
    }
}


/// Changes a document to another type (e.g. Angebot -> Rechnung): it gets a number of the
/// new type and the heading ("Betreff") and intro text follow, so the print shows the new type.
pub fn convert_type(db: &Db, d: &mut Document, t: DocType) {
    let old = d.typ;
    if old == t {
        return;
    }
    let old_betreff = d.betreff.clone();
    d.typ = t;
    if let Some(stored) = db.documents.iter().find(|x| x.id == d.id && x.typ == t) {
        // switched back to the stored type: restore number, heading and reference
        d.nummer = stored.nummer;
        d.betreff = stored.betreff.clone();
        d.referenz = stored.referenz.clone();
        d.vortext = stored.vortext.clone();
        return;
    }
    let auto = old_betreff.trim().is_empty() || old_betreff == db.betreff_for(old, d.jahr, d.nummer) || DocType::ALL.iter().any(|x| old_betreff.starts_with(x.name()));
    d.nummer = db.next_doc_number(t, d.jahr);
    if auto {
        d.betreff = db.betreff_for(t, d.jahr, d.nummer);
    }
    if d.vortext.trim().is_empty() || d.vortext == old.intro() {
        d.vortext = t.intro().into();
    }
    let was_stored = db.documents.iter().any(|x| x.id == d.id && x.typ == old);
    if was_stored && d.referenz.trim().is_empty() && !old_betreff.trim().is_empty() {
        d.referenz = old_betreff;
    }
}
