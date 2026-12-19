use crate::kit::*;
use crate::models::*;
use crate::{App, PaymentDlg};
use chrono::Datelike;
use egui::{pos2, vec2, Align2, Color32, Context, Rect, Stroke, Ui};

fn sel_get(ui: &Ui, key: &str) -> Option<u64> {
    ui.data(|d| d.get_temp::<u64>(egui::Id::new(("sel", key))))
}
fn sel_set(ui: &Ui, key: &str, v: u64) {
    ui.data_mut(|d| d.insert_temp(egui::Id::new(("sel", key)), v));
}

impl App {
    fn year_combo(&mut self, ui: &mut Ui, rect: Rect, id: &str, year: &mut i32) {
        let mut years: Vec<i32> = self.db.documents.iter().map(|d| d.jahr).collect();
        years.push(today().year());
        years.sort();
        years.dedup();
        let mut cu = ui.child_ui(rect, egui::Layout::left_to_right(egui::Align::Center), None);
        egui::ComboBox::from_id_salt(id).width(rect.width() - 4.0).selected_text(year.to_string()).show_ui(&mut cu, |ui| {
            for y in years.iter().rev() {
                ui.selectable_value(year, *y, y.to_string());
            }
        });
    }

    pub(crate) fn side_title(&self, ui: &Ui, left: Rect, text: &str, icon: Icon) {
        // vertical caption + icon at the bottom of the filter column, like the original's side art
        let p = ui.painter();
        let base = pos2(left.left() + 2.0, left.bottom() - 4.0);
        let col = if cur().classic { Color32::from_rgba_unmultiplied(240, 245, 255, 230) } else { Color32::from_rgb(148, 163, 184) };
        let galley = p.layout_no_wrap(text.to_string(), light(22.0), col);
        let mut shape = egui::epaint::TextShape::new(base, galley, Color32::WHITE);
        shape.angle = -std::f32::consts::FRAC_PI_2;
        p.add(shape);
        draw_icon(p, Rect::from_min_size(pos2(left.left() + 34.0, left.bottom() - 70.0), vec2(64.0, 64.0)), icon);
    }

    // --------------------------------------------------------------------------------------------
    pub fn open_items_screen(&mut self, ui: &mut Ui) {
        let (left, list, back) = self.list_frame(ui);
        if back {
            self.back();
            return;
        }
        let ctx = ui.ctx().clone();
        let o = ui.max_rect().min;
        let q = self.op_query.trim().to_lowercase();
        let idx: Vec<usize> = self
            .db
            .documents
            .iter()
            .enumerate()
            .filter(|(_, d)| d.typ == DocType::Rechnung && d.status != DocStatus::Storniert)
            .filter(|(_, d)| !self.op_only_open || d.is_open_invoice())
            .filter(|(_, d)| !self.op_filter_date || d.jahr == self.op_year)
            .filter(|(_, d)| q.is_empty() || d.betreff.to_lowercase().contains(&q) || d.adresse.firma.to_lowercase().contains(&q) || d.kundennr.contains(&q))
            .map(|(i, _)| i)
            .collect();
        let sel = self.op_sel.and_then(|id| self.db.documents.iter().position(|d| d.id == id));
        if button(ui, Rect::from_min_size(o + vec2(224.0, 12.0), vec2(150.0, 44.0)), Some(Icon::Plus), "Neuen Eingang\nbuchen", false).clicked() {
            match sel {
                Some(i) => {
                    let d = &self.db.documents[i];
                    self.payment_dlg = Some(PaymentDlg { doc_id: d.id, betrag: money(d.open_amount()), datum: fmt_date(today()), kommentar: String::new() });
                }
                None => self.toast(&ctx, "Bitte zuerst eine Rechnung auswählen"),
            }
        }
        if button(ui, Rect::from_min_size(o + vec2(380.0, 12.0), vec2(160.0, 44.0)), Some(Icon::Export), "Offene Posten\nexportieren", false).clicked() {
            let rows = idx
                .iter()
                .map(|&i| {
                    let d = &self.db.documents[i];
                    vec![d.betreff.clone(), fmt_date(d.datum), fmt_date(d.faellig), d.kundennr.clone(), d.adresse.firma.clone(), money(d.net()), money(d.gross()), money(d.open_amount())]
                })
                .collect();
            self.write_csv(&ctx, "Offene Posten.csv", &["Betreff", "Datum", "Fälligkeitsdatum", "KundenNr", "Kunde", "Summe Netto", "Summe Brutto", "offen"], rows);
        }
        if button(ui, Rect::from_min_size(o + vec2(546.0, 12.0), vec2(110.0, 44.0)), Some(Icon::Folder), "Rechnung\nöffnen", false).clicked() {
            if let Some(i) = sel {
                let d = self.db.documents[i].clone();
                self.open_editor(d, false);
                return;
            }
        }
        self.help_button(ui);

        let lp = left.min;
        field(ui, Rect::from_min_size(lp, vec2(163.0, 28.0)), &mut self.op_query, "Suche ...");
        draw_icon(ui.painter(), Rect::from_min_size(lp + vec2(168.0, 2.0), vec2(24.0, 24.0)), Icon::Search);
        ui.put(Rect::from_min_size(lp + vec2(0.0, 36.0), vec2(200.0, 20.0)), egui::Checkbox::new(&mut self.op_only_open, "nur offene"));
        ui.put(Rect::from_min_size(lp + vec2(0.0, 56.0), vec2(200.0, 20.0)), egui::Checkbox::new(&mut self.op_filter_date, "Filter nach Jahr"));
        let mut y = self.op_year;
        self.year_combo(ui, Rect::from_min_size(lp + vec2(0.0, 80.0), vec2(190.0, 22.0)), "op_year", &mut y);
        self.op_year = y;
        let box_r = Rect::from_min_size(lp + vec2(0.0, 112.0), vec2(190.0, 62.0));
        ui.painter().rect_stroke(box_r, 3.0, Stroke::new(1.0, Color32::from_rgb(255, 255, 255)));
        label_at(ui, box_r.min + vec2(6.0, 10.0), "Ansicht");
        if ui.put(Rect::from_min_size(box_r.min + vec2(8.0, 20.0), vec2(170.0, 18.0)), egui::RadioButton::new(!self.op_payments, "Offene Posten")).clicked() {
            self.op_payments = false;
        }
        if ui.put(Rect::from_min_size(box_r.min + vec2(8.0, 40.0), vec2(170.0, 18.0)), egui::RadioButton::new(self.op_payments, "Zahlungen")).clicked() {
            self.op_payments = true;
        }
        let sum: f64 = idx.iter().map(|&i| self.db.documents[i].open_amount()).sum();
        label_at(ui, lp + vec2(0.0, 192.0), &format!("{} Einträge gefunden", idx.len()));
        label_at(ui, lp + vec2(0.0, 210.0), "Summe offener Beträge:");
        label_at(ui, lp + vec2(0.0, 226.0), &format!("€ {}", money(sum)));
        self.side_title(ui, left, "Offene Posten", Icon::Coins);

        if self.op_payments {
            let mut pays: Vec<(chrono::NaiveDate, String, String, f64, String)> = vec![];
            for d in &self.db.documents {
                if d.typ != DocType::Rechnung || (self.op_filter_date && d.jahr != self.op_year) {
                    continue;
                }
                for z in &d.zahlungen {
                    pays.push((z.datum, d.betreff.clone(), d.adresse.firma.clone(), z.betrag, z.kommentar.clone()));
                }
            }
            pays.sort_by(|a, b| b.0.cmp(&a.0));
            let cols = [col("Status", 46.0), col("Datum", 90.0), col("Betreff", 200.0), col("Kunde", 260.0), rcol("Betrag", 110.0), col("Kommentar", 300.0)];
            table(ui, list, "payments", &cols, pays.len(), None, &|r, c| {
                let p = &pays[r];
                match c {
                    1 => fmt_date(p.0),
                    2 => p.1.clone(),
                    3 => p.2.clone(),
                    4 => money(p.3),
                    5 => p.4.clone(),
                    _ => String::new(),
                }
            }, &|_| Color32::from_rgb(60, 190, 60));
            return;
        }
        let cols = [
            col("Status", 46.0),
            rcol("Mahnstatus", 74.0),
            col("Betreff", 170.0),
            col("Datum", 80.0),
            col("Fälligkeitsdatum", 110.0),
            col("KundenNr", 72.0),
            col("Kunde", 230.0),
            rcol("Summe Netto", 100.0),
            rcol("Summe Brutto", 100.0),
            rcol("offen", 100.0),
        ];
        let docs = &self.db.documents;
        let sel_row = self.op_sel.and_then(|id| idx.iter().position(|&i| docs[i].id == id));
        let out = table(ui, list, "openitems", &cols, idx.len(), sel_row, &|r, c| {
            let d = &docs[idx[r]];
            match c {
                1 => d.mahnstufe.to_string(),
                2 => d.betreff.clone(),
                3 => fmt_date(d.datum),
                4 => fmt_date(d.faellig),
                5 => d.kundennr.clone(),
                6 => d.adresse.firma.clone(),
                7 => money(d.net()),
                8 => money(d.gross()),
                9 => money(d.open_amount()),
                _ => String::new(),
            }
        }, &|r| docs[idx[r]].status.color());
        if let Some(r) = out.clicked {
            self.op_sel = Some(self.db.documents[idx[r]].id);
        }
        if let Some(r) = out.double {
            let d = &self.db.documents[idx[r]];
            self.op_sel = Some(d.id);
            self.payment_dlg = Some(PaymentDlg { doc_id: d.id, betrag: money(d.open_amount()), datum: fmt_date(today()), kommentar: String::new() });
        }
    }

    pub fn payment_dialog(&mut self, ctx: &Context) {
        let Some(mut p) = self.payment_dlg.take() else { return };
        let Some(di) = self.db.documents.iter().position(|d| d.id == p.doc_id) else { return };
        let mut ok = false;
        let mut cancel = false;
        let (title, gross, open) = {
            let d = &self.db.documents[di];
            (d.betreff.clone(), d.gross(), d.open_amount())
        };
        egui::Window::new("Zahlungseingang buchen").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.label(egui::RichText::new(&title).strong());
            ui.label(format!("Gesamtbetrag {} €   ·   offen {} €", money(gross), money(open)));
            ui.add_space(6.0);
            egui::Grid::new("paygrid").num_columns(2).show(ui, |ui| {
                ui.label("Betrag €");
                ui.text_edit_singleline(&mut p.betrag);
                ui.end_row();
                ui.label("Datum");
                ui.text_edit_singleline(&mut p.datum);
                ui.end_row();
                ui.label("Bemerkung");
                ui.text_edit_singleline(&mut p.kommentar);
                ui.end_row();
            });
            ui.horizontal(|ui| {
                ok = ui.button("Buchen").clicked();
                cancel = ui.button("Abbrechen").clicked();
            });
        });
        if ok {
            match (parse_num(&p.betrag), parse_date(&p.datum)) {
                (Some(b), Some(dt)) if b != 0.0 => {
                    let d = &mut self.db.documents[di];
                    d.zahlungen.push(Payment { datum: dt, betrag: b, kommentar: p.kommentar.clone() });
                    if d.gross() - d.paid() <= 0.005 {
                        d.status = DocStatus::Bezahlt;
                    }
                    self.save();
                    self.toast(ctx, "Zahlung gebucht");
                }
                _ => {
                    self.toast(ctx, "Bitte Betrag und Datum (TT.MM.JJJJ) prüfen");
                    self.payment_dlg = Some(p);
                }
            }
        } else if !cancel {
            self.payment_dlg = Some(p);
        }
    }

    // --------------------------------------------------------------------------------------------
    pub fn dunning_screen(&mut self, ui: &mut Ui) {
        let (left, list, back) = self.list_frame(ui);
        if back {
            self.back();
            return;
        }
        let ctx = ui.ctx().clone();
        let o = ui.max_rect().min;
        let t = today();
        let idx: Vec<usize> = self.db.documents.iter().enumerate().filter(|(_, d)| d.overdue()).map(|(i, _)| i).collect();
        let sel = sel_get(ui, "dun").and_then(|id| self.db.documents.iter().position(|d| d.id == id && d.overdue()));
        if button(ui, Rect::from_min_size(o + vec2(224.0, 12.0), vec2(150.0, 44.0)), Some(Icon::BinderRed), "Mahnung\nschreiben", false).clicked() {
            match sel {
                Some(i) => {
                    let id = self.db.documents[i].id;
                    self.open_reminder(id);
                    return;
                }
                None => self.toast(&ctx, "Bitte zuerst eine Rechnung auswählen"),
            }
        }
        if button(ui, Rect::from_min_size(o + vec2(380.0, 12.0), vec2(150.0, 44.0)), Some(Icon::Cancel), "Mahnstufe\nzurücksetzen", false).clicked() {
            if let Some(i) = sel {
                self.db.documents[i].mahnstufe = 0;
                self.save();
            }
        }
        if button(ui, Rect::from_min_size(o + vec2(536.0, 12.0), vec2(150.0, 44.0)), Some(Icon::Coins), "Zahlung\nbuchen", false).clicked() {
            if let Some(i) = sel {
                let d = &self.db.documents[i];
                self.payment_dlg = Some(PaymentDlg { doc_id: d.id, betrag: money(d.open_amount()), datum: fmt_date(t), kommentar: String::new() });
            }
        }
        self.help_button(ui);
        let sum: f64 = idx.iter().map(|&i| self.db.documents[i].open_amount()).sum();
        label_at(ui, left.min + vec2(0.0, 10.0), &format!("{} überfällige Rechnungen", idx.len()));
        label_at(ui, left.min + vec2(0.0, 30.0), &format!("Summe: € {}", money(sum)));
        label_at(ui, left.min + vec2(0.0, 60.0), "Stufe 1 = Zahlungserinnerung");
        label_at(ui, left.min + vec2(0.0, 78.0), "Stufe 2/3 = 1./2. Mahnung");
        self.side_title(ui, left, "Mahnungen", Icon::BinderRed);
        let cols = [col("Status", 46.0), rcol("Mahnstufe", 74.0), col("Betreff", 170.0), col("Datum", 80.0), col("Fällig", 80.0), rcol("Tage überfällig", 110.0), col("Kunde", 240.0), rcol("offen", 100.0), rcol("nächste Gebühr", 110.0)];
        let docs = &self.db.documents;
        let fees = self.db.mahngebuehr;
        let sel_row = sel.and_then(|s| idx.iter().position(|&i| i == s));
        let out = table(ui, list, "dunning", &cols, idx.len(), sel_row, &|r, c| {
            let d = &docs[idx[r]];
            match c {
                1 => d.mahnstufe.to_string(),
                2 => d.betreff.clone(),
                3 => fmt_date(d.datum),
                4 => fmt_date(d.faellig),
                5 => (t - d.faellig).num_days().to_string(),
                6 => d.adresse.firma.clone(),
                7 => money(d.open_amount()),
                8 => money(fees[(d.mahnstufe as usize).min(2)]),
                _ => String::new(),
            }
        }, &|r| if docs[idx[r]].mahnstufe > 0 { Color32::from_rgb(220, 50, 40) } else { Color32::from_rgb(244, 200, 30) });
        if let Some(r) = out.clicked {
            sel_set(ui, "dun", self.db.documents[idx[r]].id);
        }
        if let Some(r) = out.double {
            let id = self.db.documents[idx[r]].id;
            self.open_reminder(id);
        }
    }

    // --------------------------------------------------------------------------------------------
    pub fn recurring_screen(&mut self, ui: &mut Ui) {
        let (left, list, back) = self.list_frame(ui);
        if back {
            self.back();
            return;
        }
        let ctx = ui.ctx().clone();
        let o = ui.max_rect().min;
        let t = today();
        let idx: Vec<usize> = self.db.documents.iter().enumerate().filter(|(_, d)| d.wiederholung_monate > 0).map(|(i, _)| i).collect();
        let due = idx.iter().filter(|&&i| self.db.documents[i].naechste_wiederholung.map(|n| n <= t).unwrap_or(false)).count();
        if button(ui, Rect::from_min_size(o + vec2(224.0, 12.0), vec2(170.0, 44.0)), Some(Icon::Clock), "Fällige jetzt\nerstellen", false).clicked() {
            let mut made = 0;
            for i in idx.clone() {
                while let Some(n) = self.db.documents[i].naechste_wiederholung.filter(|n| *n <= t) {
                    let src = self.db.documents[i].clone();
                    let mut nd = self.db.copy_document(&src, src.typ);
                    nd.datum = n;
                    nd.jahr = n.year();
                    nd.nummer = self.db.next_doc_number(src.typ, nd.jahr);
                    nd.betreff = self.db.betreff_for(src.typ, nd.jahr, nd.nummer);
                    nd.faellig = n + chrono::Days::new((src.faellig - src.datum).num_days().max(0) as u64);
                    nd.vortext = src.vortext.clone();
                    nd.zahlungsbedingungen = src.zahlungsbedingungen.clone();
                    nd.schlusstext = src.schlusstext.clone();
                    nd.referenz = String::new();
                    self.db.documents.insert(0, nd);
                    let s = &mut self.db.documents[i + 1];
                    s.naechste_wiederholung = n.checked_add_months(chrono::Months::new(s.wiederholung_monate));
                    made += 1;
                    if made > 200 {
                        break;
                    }
                }
            }
            self.save();
            self.toast(&ctx, format!("{} Dokument(e) erstellt", made));
            return;
        }
        if button(ui, Rect::from_min_size(o + vec2(400.0, 12.0), vec2(100.0, 44.0)), Some(Icon::Folder), "Öffnen", false).clicked() {
            if let Some(i) = sel_get(ui, "rec").and_then(|id| self.db.documents.iter().position(|d| d.id == id)) {
                let d = self.db.documents[i].clone();
                self.open_editor(d, false);
                return;
            }
        }
        self.help_button(ui);
        label_at(ui, left.min + vec2(0.0, 10.0), &format!("{} Wiederholungen", idx.len()));
        label_at(ui, left.min + vec2(0.0, 30.0), &format!("{} jetzt fällig", due));
        label_at(ui, left.min + vec2(0.0, 60.0), "Wiederholung einstellen:");
        label_at(ui, left.min + vec2(0.0, 78.0), "Dokument öffnen > Allgemein >");
        label_at(ui, left.min + vec2(0.0, 96.0), "Reiter \"Wiederholung\"");
        self.side_title(ui, left, "Wiederholungen", Icon::Clock);
        let cols = [col("Status", 46.0), col("Betreff", 190.0), col("Kunde", 250.0), rcol("alle … Monate", 110.0), col("  nächste Erstellung", 150.0), rcol("Summe Brutto", 110.0)];
        let docs = &self.db.documents;
        let sel_row = sel_get(ui, "rec").and_then(|id| idx.iter().position(|&i| docs[i].id == id));
        let out = table(ui, list, "recurring", &cols, idx.len(), sel_row, &|r, c| {
            let d = &docs[idx[r]];
            match c {
                1 => d.betreff.clone(),
                2 => d.adresse.firma.clone(),
                3 => d.wiederholung_monate.to_string(),
                4 => format!("  {}", d.naechste_wiederholung.map(fmt_date).unwrap_or_default()),
                5 => money(d.gross()),
                _ => String::new(),
            }
        }, &|r| if docs[idx[r]].naechste_wiederholung.map(|n| n <= t).unwrap_or(false) { Color32::from_rgb(244, 200, 30) } else { Color32::from_rgb(60, 190, 60) });
        if let Some(r) = out.clicked {
            sel_set(ui, "rec", self.db.documents[idx[r]].id);
        }
        if let Some(r) = out.double {
            let d = self.db.documents[idx[r]].clone();
            self.open_editor(d, false);
        }
    }

    // --------------------------------------------------------------------------------------------
    pub fn stats_screen(&mut self, ui: &mut Ui) {
        let (left, list, back) = self.list_frame(ui);
        if back {
            self.back();
            return;
        }
        let o = ui.max_rect().min;
        let pal = self.pal();
        section_title(ui, o + vec2(224.0, 14.0), None, "Umsatzstatistik", &pal, 34.0);
        let yr = self.stats_year;
        if button(ui, Rect::from_min_size(left.min, vec2(40.0, 30.0)), None, "◀", false).clicked() {
            self.stats_year -= 1;
        }
        ui.painter().text(left.min + vec2(95.0, 15.0), Align2::CENTER_CENTER, yr.to_string(), bold(18.0), TEXT);
        if button(ui, Rect::from_min_size(left.min + vec2(150.0, 0.0), vec2(40.0, 30.0)), None, "▶", false).clicked() {
            self.stats_year += 1;
        }
        let mut rev = [0.0f64; 12];
        let mut paid = [0.0f64; 12];
        let mut exp = [0.0f64; 12];
        let mut by_cust: std::collections::BTreeMap<String, f64> = Default::default();
        for d in &self.db.documents {
            if d.datum.year() != yr || d.status == DocStatus::Storniert {
                continue;
            }
            let sign = match d.typ {
                DocType::Rechnung => 1.0,
                DocType::Gutschrift => -1.0,
                _ => continue,
            };
            let m = d.datum.month0() as usize;
            rev[m] += sign * d.net();
            if d.status == DocStatus::Bezahlt {
                paid[m] += sign * d.net();
            }
            *by_cust.entry(d.adresse.firma.clone()).or_default() += sign * d.net();
        }
        for e in &self.db.expenses {
            if e.datum.year() == yr {
                exp[e.datum.month0() as usize] += e.brutto / (1.0 + e.mwst / 100.0);
            }
        }
        let total: f64 = rev.iter().sum();
        let total_exp: f64 = exp.iter().sum();
        label_at(ui, left.min + vec2(0.0, 50.0), "Umsatz netto:");
        label_at(ui, left.min + vec2(0.0, 68.0), &format!("€ {}", money(total)));
        label_at(ui, left.min + vec2(0.0, 94.0), "Ausgaben netto:");
        label_at(ui, left.min + vec2(0.0, 112.0), &format!("€ {}", money(total_exp)));
        label_at(ui, left.min + vec2(0.0, 138.0), "Ergebnis:");
        label_at(ui, left.min + vec2(0.0, 156.0), &format!("€ {}", money(total - total_exp)));
        self.side_title(ui, left, "Statistik", Icon::Pie);

        let p = ui.painter();
        p.rect_filled(list, 0.0, Color32::WHITE);
        p.rect_stroke(list, 0.0, Stroke::new(1.0, Color32::from_rgb(130, 160, 200)));
        let chart = Rect::from_min_max(list.min + vec2(70.0, 50.0), pos2(list.right() - 360.0, list.bottom() - 60.0));
        p.text(list.min + vec2(20.0, 22.0), Align2::LEFT_CENTER, format!("Umsatz je Monat {} (netto)", yr), bold(15.0), TEXT);
        let maxv = rev.iter().chain(exp.iter()).cloned().fold(1.0, f64::max);
        let step = nice_step(maxv / 5.0);
        let top = (maxv / step).ceil() * step;
        for k in 0..=((top / step) as i32) {
            let v = k as f64 * step;
            let y = chart.bottom() - (v / top) as f32 * chart.height();
            p.line_segment([pos2(chart.left(), y), pos2(chart.right(), y)], Stroke::new(1.0, Color32::from_rgb(230, 230, 235)));
            p.text(pos2(chart.left() - 8.0, y), Align2::RIGHT_CENTER, money(v).trim_end_matches(",00").to_string(), reg(11.0), TEXT);
        }
        let months = ["Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez"];
        let bw = chart.width() / 12.0;
        for m in 0..12 {
            let x0 = chart.left() + m as f32 * bw;
            let h = |v: f64| (v.max(0.0) / top) as f32 * chart.height();
            let r1 = Rect::from_min_max(pos2(x0 + bw * 0.12, chart.bottom() - h(rev[m])), pos2(x0 + bw * 0.42, chart.bottom()));
            vgrad(p, r1, Color32::from_rgb(110, 170, 240), Color32::from_rgb(40, 100, 190));
            let r2 = Rect::from_min_max(pos2(x0 + bw * 0.42, chart.bottom() - h(paid[m])), pos2(x0 + bw * 0.62, chart.bottom()));
            vgrad(p, r2, Color32::from_rgb(140, 220, 120), Color32::from_rgb(50, 150, 50));
            let r3 = Rect::from_min_max(pos2(x0 + bw * 0.62, chart.bottom() - h(exp[m])), pos2(x0 + bw * 0.86, chart.bottom()));
            vgrad(p, r3, Color32::from_rgb(250, 170, 120), Color32::from_rgb(210, 90, 50));
            p.text(pos2(x0 + bw / 2.0, chart.bottom() + 14.0), Align2::CENTER_CENTER, months[m], reg(12.0), TEXT);
        }
        p.line_segment([chart.left_bottom(), chart.right_bottom()], Stroke::new(1.0, TEXT));
        let lg = pos2(chart.left(), chart.bottom() + 38.0);
        for (i, (c, t)) in [(Color32::from_rgb(60, 120, 210), "Umsatz"), (Color32::from_rgb(70, 170, 60), "davon bezahlt"), (Color32::from_rgb(220, 110, 60), "Ausgaben")].iter().enumerate() {
            let x = lg.x + i as f32 * 140.0;
            p.rect_filled(Rect::from_min_size(pos2(x, lg.y - 6.0), vec2(12.0, 12.0)), 2.0, *c);
            p.text(pos2(x + 18.0, lg.y), Align2::LEFT_CENTER, *t, reg(12.0), TEXT);
        }
        // top customers
        let tx = list.right() - 330.0;
        p.text(pos2(tx, list.top() + 22.0), Align2::LEFT_CENTER, "Umsatzstärkste Kunden", bold(15.0), TEXT);
        let mut v: Vec<(String, f64)> = by_cust.into_iter().collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        for (i, (n, s)) in v.iter().take(15).enumerate() {
            let y = list.top() + 56.0 + i as f32 * 26.0;
            if i % 2 == 1 {
                p.rect_filled(Rect::from_min_size(pos2(tx - 6.0, y - 12.0), vec2(320.0, 24.0)), 0.0, alt_row());
            }
            p.text(pos2(tx, y), Align2::LEFT_CENTER, n, reg(12.0), TEXT);
            p.text(pos2(tx + 308.0, y), Align2::RIGHT_CENTER, money(*s), reg(12.0), TEXT);
        }
    }

    // --------------------------------------------------------------------------------------------
    // --------------------------------------------------------------------------------------------
    pub fn expenses_screen(&mut self, ui: &mut Ui) {
        let (left, list, back) = self.list_frame(ui);
        if back {
            self.back();
            return;
        }
        let ctx = ui.ctx().clone();
        let o = ui.max_rect().min;
        let sel = sel_get(ui, "exp");
        self.belege.exp_sel = sel;
        if button(ui, Rect::from_min_size(o + vec2(224.0, 12.0), vec2(100.0, 44.0)), Some(Icon::Coins), "Bezahlt\nJa / Nein", false).clicked() {
            if let Some(e) = sel.and_then(|id| self.db.expenses.iter_mut().find(|e| e.id == id)) {
                e.bezahlt = !e.bezahlt;
                self.save();
            }
        }
        if button(ui, Rect::from_min_size(o + vec2(330.0, 12.0), vec2(97.0, 44.0)), Some(Icon::Trash), "Löschen", false).clicked() {
            if let Some(id) = sel {
                if self.exp.edit == Some(id) {
                    self.exp.clear();
                }
                for t in self.db.bank.iter_mut().filter(|t| t.ausgabe == Some(id)) {
                    t.ausgabe = None;
                }
                self.db.expenses.retain(|e| e.id != id);
                self.save();
            }
        }
        let mut ex = self.db.expenses.clone();
        ex.sort_by(|a, b| b.datum.cmp(&a.datum));
        let skr_list = self.db.company.kontenrahmen.min(1);
        let rows: Vec<(u64, bool, Vec<String>)> = ex
            .iter()
            .map(|e| {
                let net = e.brutto / (1.0 + e.mwst / 100.0);
                let (k, auto) = crate::fibu::expense_account(skr_list, e);
                let konto = format!("{}{}", crate::konten::label(skr_list, &k.to_string()), if auto { " (Vorschlag)" } else { "" });
                (e.id, e.bezahlt, vec![fmt_date(e.datum), e.lieferant.clone(), e.kategorie.clone(), e.beschreibung.clone(), konto, money(net), money(e.brutto - net), money(e.brutto), crate::belege::kind(&e.beleg)])
            })
            .collect();
        if button(ui, Rect::from_min_size(o + vec2(433.0, 12.0), vec2(88.0, 44.0)), Some(Icon::Export), "Export", false).clicked() {
            self.write_csv(&ctx, "Ausgaben.csv", &["Datum", "Lieferant", "Kategorie", "Beschreibung", "Buchungskonto", "Netto", "MwSt", "Brutto", "Beleg"], rows.iter().map(|r| r.2.clone()).collect());
        }
        if button(ui, Rect::from_min_size(o + vec2(527.0, 12.0), vec2(100.0, 44.0)), Some(Icon::Folder), "Beleg", false)
            .on_hover_text("Belegfenster öffnen – den Beleg der gewählten Ausgabe anzeigen oder einen Beleg verknüpfen")
            .clicked()
        {
            let cur = sel.and_then(|id| self.db.expenses.iter().find(|e| e.id == id)).map(|e| e.beleg.clone());
            self.open_belege(&ctx, cur);
        }
        self.help_button(ui);
        let lp = left.min;
        let skr = self.db.company.kontenrahmen.min(1);
        if self.exp.ust.is_empty() {
            self.exp.ust = money(self.db.company.std_mwst);
        }
        let editing = self.exp.edit.filter(|id| self.db.expenses.iter().any(|e| e.id == *id));
        if editing.is_none() {
            self.exp.edit = None;
        }
        let head = if editing.is_some() {
            "Ausgabe bearbeiten"
        } else if self.exp.bank_tx.is_some() {
            "Neue Ausgabe (aus Bankkonto)"
        } else {
            "Neue Ausgabe"
        };
        label_at(ui, lp + vec2(0.0, 8.0), head);
        let at = |y: f32, w: f32| Rect::from_min_size(lp + vec2(0.0, y), vec2(w, 24.0));
        field(ui, at(22.0, 162.0), &mut self.exp_form.0, "Datum");
        crate::editor::date_pick_text(ui, Rect::from_min_size(lp + vec2(166.0, 22.0), vec2(24.0, 24.0)), "exp_date", &mut self.exp_form.0);
        field(ui, at(50.0, 190.0), &mut self.exp_form.1, "Lieferant");
        field(ui, at(78.0, 190.0), &mut self.exp_form.2, "Kategorie");
        field(ui, at(106.0, 190.0), &mut self.exp.beschreibung, "Beschreibung");
        field(ui, at(134.0, 190.0), &mut self.exp_form.3, "Betrag brutto €");
        label_at(ui, lp + vec2(0.0, 174.0), "USt. %");
        crate::tabs::combo_edit(ui, Rect::from_min_size(lp + vec2(60.0, 162.0), vec2(90.0, 24.0)), "exp_ust", &mut self.exp.ust, &["0,00", "7,00", "19,00"]);
        crate::konten::picker(ui, at(190.0, 190.0), "exp_konto", skr, &mut self.exp.konto, "Konto automatisch");
        ui.put(Rect::from_min_size(lp + vec2(0.0, 218.0), vec2(190.0, 20.0)), egui::Checkbox::new(&mut self.exp_form.4, "bereits bezahlt"));
        let mut do_save = false;
        if editing.is_some() || self.exp.bank_tx.is_some() {
            if button(ui, Rect::from_min_size(lp + vec2(0.0, 244.0), vec2(70.0, 32.0)), Some(Icon::Plus), "Neu", false).on_hover_text("Formular leeren für eine neue Ausgabe").clicked() {
                self.exp.clear();
                self.exp_form.1.clear();
                self.exp_form.2.clear();
                self.exp_form.3.clear();
                self.exp_form.0 = fmt_date(today());
            }
            if button(ui, Rect::from_min_size(lp + vec2(76.0, 244.0), vec2(114.0, 32.0)), Some(Icon::Check), if editing.is_some() { "Ändern" } else { "Erfassen" }, false).clicked() {
                do_save = true;
            }
        } else if button(ui, Rect::from_min_size(lp + vec2(0.0, 244.0), vec2(190.0, 32.0)), Some(Icon::Plus), "Erfassen", false).clicked() {
            do_save = true;
        }
        if do_save {
            match (parse_date(&self.exp_form.0), parse_num(&self.exp_form.3)) {
                (Some(dt), Some(b)) if b > 0.0 && !self.exp_form.1.trim().is_empty() => {
                    let ust = parse_num(&self.exp.ust).unwrap_or(self.db.company.std_mwst);
                    let mut e = Expense {
                        id: editing.unwrap_or(0),
                        datum: dt,
                        lieferant: self.exp_form.1.trim().into(),
                        kategorie: self.exp_form.2.trim().into(),
                        beschreibung: self.exp.beschreibung.trim().into(),
                        brutto: b,
                        mwst: ust,
                        bezahlt: self.exp_form.4,
                        beleg: String::new(),
                        konto: self.exp.konto.trim().into(),
                    };
                    if let Some(id) = editing {
                        if let Some(x) = self.db.expenses.iter_mut().find(|x| x.id == id) {
                            e.beleg = x.beleg.clone();
                            *x = e;
                        }
                        self.toast(&ctx, "Ausgabe geändert");
                    } else {
                        let id = self.db.new_id();
                        e.id = id;
                        self.db.expenses.push(e);
                        if let Some(t) = self.exp.bank_tx.and_then(|t| self.db.bank.iter_mut().find(|x| x.id == t)) {
                            t.ausgabe = Some(id);
                        }
                        sel_set(ui, "exp", id);
                        self.toast(&ctx, "Ausgabe erfasst");
                    }
                    self.exp.clear();
                    self.exp_form.1.clear();
                    self.exp_form.2.clear();
                    self.exp_form.3.clear();
                    self.save();
                }
                _ => self.toast(&ctx, "Bitte Datum, Lieferant und Betrag angeben"),
            }
        }
        let total: f64 = ex.iter().map(|e| e.brutto).sum();
        let open: f64 = ex.iter().filter(|e| !e.bezahlt).map(|e| e.brutto).sum();
        label_at(ui, lp + vec2(0.0, 296.0), &format!("{} Einträge", ex.len()));
        label_at(ui, lp + vec2(0.0, 314.0), &format!("Summe: € {}", money(total)));
        label_at(ui, lp + vec2(0.0, 332.0), &format!("davon offen: € {}", money(open)));
        label_at(ui, lp + vec2(0.0, 362.0), "Zum Ändern eine Ausgabe");
        label_at(ui, lp + vec2(0.0, 380.0), "in der Liste anklicken.");
        self.side_title(ui, left, "Ausgaben", Icon::BinderYellow);
        let cols = [col("Status", 46.0), col("Datum", 90.0), col("Lieferant", 220.0), col("Kategorie", 140.0), col("Beschreibung", 220.0), col("Buchungskonto", 260.0), rcol("Netto", 100.0), rcol("MwSt", 90.0), rcol("Brutto", 100.0), col("Beleg", 60.0)];
        let sel_row = sel.and_then(|id| rows.iter().position(|r| r.0 == id));
        let out = table(ui, list, "expenses", &cols, rows.len(), sel_row, &|r, c| rows[r].2.get(c.wrapping_sub(1)).cloned().unwrap_or_default(), &|r| {
            if rows[r].1 {
                Color32::from_rgb(60, 190, 60)
            } else {
                Color32::from_rgb(244, 200, 30)
            }
        });
        if let Some(r) = out.clicked {
            let id = rows[r].0;
            sel_set(ui, "exp", id);
            if let Some(e) = self.db.expenses.iter().find(|e| e.id == id).cloned() {
                self.exp_form = (fmt_date(e.datum), e.lieferant.clone(), e.kategorie.clone(), money(e.brutto), e.bezahlt);
                self.exp = ExpEdit { edit: Some(id), beschreibung: e.beschreibung.clone(), ust: money(e.mwst), konto: e.konto.clone(), bank_tx: None };
            }
        }
    }

    // --------------------------------------------------------------------------------------------
    pub fn commissions_screen(&mut self, ui: &mut Ui) {
        let (left, list, back) = self.list_frame(ui);
        if back {
            self.back();
            return;
        }
        let yr = self.stats_year;
        let o = ui.max_rect().min;
        let pal = self.pal();
        section_title(ui, o + vec2(224.0, 14.0), None, "Provisionen", &pal, 34.0);
        if button(ui, Rect::from_min_size(left.min, vec2(40.0, 30.0)), None, "◀", false).clicked() {
            self.stats_year -= 1;
        }
        ui.painter().text(left.min + vec2(95.0, 15.0), Align2::CENTER_CENTER, yr.to_string(), bold(18.0), TEXT);
        if button(ui, Rect::from_min_size(left.min + vec2(150.0, 0.0), vec2(40.0, 30.0)), None, "▶", false).clicked() {
            self.stats_year += 1;
        }
        label_at(ui, left.min + vec2(0.0, 50.0), "Grundlage: bezahlte Rechnungen");
        label_at(ui, left.min + vec2(0.0, 68.0), "(netto) des Bearbeiters.");
        label_at(ui, left.min + vec2(0.0, 92.0), "Sätze unter Einstellungen >");
        label_at(ui, left.min + vec2(0.0, 110.0), "Meine Firma > Mitarbeiter");
        self.side_title(ui, left, "Provisionen", Icon::Person);
        let rows: Vec<Vec<String>> = self
            .db
            .company
            .mitarbeiter
            .iter()
            .map(|m| {
                let docs: Vec<&Document> = self.db.documents.iter().filter(|d| d.typ == DocType::Rechnung && d.bearbeiter == m.name && d.jahr == yr).collect();
                let all: f64 = docs.iter().map(|d| d.net()).sum();
                let paid: f64 = docs.iter().filter(|d| d.status == DocStatus::Bezahlt).map(|d| d.net()).sum();
                vec![m.name.clone(), docs.len().to_string(), money(all), money(paid), format!("{} %", m.provision), money(paid * m.provision / 100.0)]
            })
            .collect();
        let cols = [col("Status", 46.0), col("Bearbeiter", 220.0), rcol("Rechnungen", 100.0), rcol("Umsatz netto", 130.0), rcol("davon bezahlt", 130.0), rcol("Satz", 80.0), rcol("Provision €", 130.0)];
        table(ui, list, "comm", &cols, rows.len(), None, &|r, c| rows[r].get(c.wrapping_sub(1)).cloned().unwrap_or_default(), &|_| Color32::from_rgb(90, 150, 230));
    }

    // --------------------------------------------------------------------------------------------
    pub fn fibu_screen(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        backdrop(ui, &pal);
        let ctx = ui.ctx().clone();
        let o = ui.max_rect().min;
        if button(ui, Rect::from_min_size(o + vec2(12.0, 12.0), vec2(82.0, 34.0)), Some(Icon::Back), "Zurück", false).clicked() {
            self.back();
            return;
        }
        section_title(ui, o + vec2(176.0, 14.0), None, "FiBu Schnittstelle", &pal, 30.0);
        let mut y = self.stats_year;
        label_at(ui, o + vec2(176.0, 100.0), "Geschäftsjahr");
        self.year_combo(ui, Rect::from_min_size(o + vec2(290.0, 89.0), vec2(100.0, 22.0)), "fibu_year", &mut y);
        self.stats_year = y;
        label_at(ui, o + vec2(176.0, 136.0), "Kontenrahmen");
        let mut skr = self.db.company.kontenrahmen.min(1);
        {
            let mut cu = ui.child_ui(Rect::from_min_size(o + vec2(290.0, 125.0), vec2(100.0, 22.0)), egui::Layout::left_to_right(egui::Align::Center), None);
            egui::ComboBox::from_id_salt("fibu_skr").width(96.0).selected_text(crate::fibu::SKR[skr as usize]).show_ui(&mut cu, |ui| {
                for (i, s) in crate::fibu::SKR.iter().enumerate() {
                    ui.selectable_value(&mut skr, i as u8, *s);
                }
            });
        }
        if skr != self.db.company.kontenrahmen {
            self.db.company.kontenrahmen = skr;
            self.save();
        }

        // period: whole year, quarters or single months
        label_at(ui, o + vec2(176.0, 172.0), "Zeitraum");
        let mut m = self.fibu_months;
        let quick: [(&str, u16); 5] = [("Ganzes Jahr", 0xfff), ("1. Quartal", 0x007), ("2. Quartal", 0x038), ("3. Quartal", 0x1c0), ("4. Quartal", 0xe00)];
        let mut x = o.x + 290.0;
        for (name, mask) in quick {
            let w = if mask == 0xfff { 100.0 } else { 86.0 };
            let r = Rect::from_min_size(pos2(x, o.y + 160.0), vec2(w, 26.0));
            if seg(ui, r, name, m == mask, &pal).clicked() {
                m = mask;
            }
            x += w + 6.0;
        }
        label_at(ui, o + vec2(176.0, 208.0), "Monate");
        for i in 0..12 {
            let r = Rect::from_min_size(o + vec2(290.0 + i as f32 * 49.0, 196.0), vec2(45.0, 26.0));
            let on = m & (1 << i) != 0;
            if seg(ui, r, crate::fibu::MONTHS[i], on, &pal).clicked() {
                m ^= 1 << i;
            }
        }
        if m == 0 {
            m = 1 << (today().month0());
        }
        self.fibu_months = m;
        let per = crate::fibu::Period { year: y, months: m };
        ui.painter().text(o + vec2(290.0, 240.0), egui::Align2::LEFT_CENTER, format!("Export für: {}", per.text()), egui::FontId::proportional(13.5), pal.accent);
        {
            let mut cu = ui.child_ui(Rect::from_min_size(o + vec2(176.0, 256.0), vec2(700.0, 24.0)), egui::Layout::left_to_right(egui::Align::Center), None);
            cu.checkbox(&mut self.fibu_excel, "CSV-Dateien für Excel (Datum bleibt beim Öffnen in Excel immer TT.MM.JJJJ)");
        }
        let o = o + vec2(0.0, 112.0);

        // 1) the simple list
        let card = |ui: &mut Ui, r: Rect| {
            ui.painter().rect(r, 8.0, Color32::from_rgba_unmultiplied(255, 255, 255, 200), egui::Stroke::new(1.0, Color32::from_rgb(214, 222, 232)));
        };
        let c1 = Rect::from_min_size(o + vec2(176.0, 172.0), vec2(760.0, 112.0));
        card(ui, c1);
        section_title(ui, c1.min + vec2(16.0, 10.0), None, "Buchungsliste", &pal, 17.0);
        label_at(ui, c1.min + vec2(16.0, 46.0), "Eine Tabelle mit allen Rechnungen, Gutschriften und Ausgaben des Zeitraums.");
        label_at(ui, c1.min + vec2(16.0, 64.0), "Datum immer TT.MM.JJJJ, Beträge mit Komma – als Excel-Datei und als CSV.");
        if button(ui, Rect::from_min_size(c1.right_top() + vec2(-236.0, 34.0), vec2(220.0, 44.0)), Some(Icon::Export), "Buchungsliste erstellen", false).clicked() {
            let sheets = crate::fibu::build(&self.db, per);
            let list = &sheets[..1];
            let dir = crate::output_dir();
            let csv = dir.join(format!("Buchungsliste {}.csv", per.label()));
            let xlsx = dir.join(format!("Buchungsliste {}.xlsx", per.label()));
            let res = std::fs::write(&csv, crate::fibu::csv_text(&list[0], self.fibu_excel)).map_err(|e| e.to_string()).and_then(|_| crate::fibu::write_xlsx(&xlsx, list));
            match res {
                Ok(_) => {
                    self.toast(&ctx, format!("Gespeichert: {} (und .csv)", xlsx.display()));
                    crate::open_path(&xlsx);
                }
                Err(e) => self.toast(&ctx, format!("Fehler beim Speichern: {}", e)),
            }
        }

        // 2) the full bookkeeping export
        let c2 = Rect::from_min_size(o + vec2(176.0, 300.0), vec2(760.0, 330.0));
        card(ui, c2);
        section_title(ui, c2.min + vec2(16.0, 10.0), None, "FiBu-Export für Steuerberatung", &pal, 17.0);
        label_at(ui, c2.min + vec2(16.0, 46.0), "Ordner mit Excel-Datei und CSV-Dateien, dazu die Unterordner „Belege“ und „Ausgangsrechnungen“ (PDF).");
        let colw = 360.0;
        let lists: [(&str, &[&str]); 2] = [
            (
                "Rechnungsdaten",
                &[
                    "Rechnungs- und Belegnummer",
                    "Rechnungs- und Leistungsdatum",
                    "Kunde mit vollständiger Anschrift",
                    "Netto, Umsatzsteuer, Brutto",
                    "Steuersatz und Steuerart",
                    "Positionen: Beschreibung, Menge, Einzelpreis",
                    "Zahlungsziel und Zahlungsstatus",
                    "Gutschriften und Stornierungen",
                ],
            ),
            (
                "Buchhaltungsdaten",
                &[
                    "Debitoren und Kreditoren",
                    "Buchungssätze",
                    "Soll- und Haben-Konten",
                    "Sachkonten und Gegenkonten",
                    "Buchungsdatum",
                    "Belegnummer und Buchungstext",
                    "Umsatzsteuerkennzeichen",
                    "Zahlungszuordnungen",
                ],
            ),
        ];
        for (i, (head, items)) in lists.iter().enumerate() {
            let x = c2.min.x + 16.0 + i as f32 * colw;
            let mut yy = c2.min.y + 78.0;
            ui.painter().text(pos2(x, yy), egui::Align2::LEFT_CENTER, *head, egui::FontId::proportional(13.5), pal.title);
            yy += 22.0;
            for it in items.iter() {
                ui.painter().text(pos2(x + 2.0, yy), egui::Align2::LEFT_CENTER, "✔", egui::FontId::proportional(12.0), Color32::from_rgb(60, 160, 80));
                label_at(ui, pos2(x + 22.0, yy), it);
                yy += 20.0;
            }
        }
        if button(ui, Rect::from_min_size(pos2(c2.min.x + 16.0, c2.max.y - 58.0), vec2(220.0, 44.0)), Some(Icon::Export), "FiBu-Export erstellen", false).clicked() {
            let res = crate::fibu::export(&self.db, per, self.fibu_excel, &crate::output_dir(), &|d| self.doc_pdf_bytes(d));
            match res {
                Ok(xlsx) => {
                    self.toast(&ctx, format!("Gespeichert: {}", xlsx.display()));
                    crate::open_path(&xlsx);
                }
                Err(e) => self.toast(&ctx, format!("Fehler beim Export: {}", e)),
            }
        }
        label_at(ui, pos2(c2.min.x + 252.0, c2.max.y - 44.0), "Debitoren = 10000 + Kundennummer, Kreditoren ab 70000.");
        label_at(ui, pos2(c2.min.x + 252.0, c2.max.y - 26.0), "Die Sachkonten sind Vorschläge – bitte mit der Steuerberatung abstimmen.");
        gear_watermark(ui, pos2(o.x + 72.0, ui.max_rect().bottom() - 90.0), 58.0);
    }
}

fn nice_step(x: f64) -> f64 {
    let p = 10f64.powf(x.max(1.0).log10().floor());
    for m in [1.0, 2.0, 2.5, 5.0, 10.0] {
        if m * p >= x {
            return m * p;
        }
    }
    10.0 * p
}

/// toggle button for the period choice
fn seg(ui: &mut Ui, r: Rect, text: &str, on: bool, pal: &crate::kit::Palette) -> egui::Response {
    let resp = ui.allocate_rect(r, egui::Sense::click());
    let (fill, fg, border) = if on {
        (pal.accent, Color32::WHITE, pal.accent)
    } else if resp.hovered() {
        (Color32::from_rgb(238, 243, 250), pal.title, Color32::from_rgb(170, 186, 206))
    } else {
        (Color32::WHITE, pal.title, Color32::from_rgb(200, 210, 222))
    };
    ui.painter().rect(r, 5.0, fill, egui::Stroke::new(1.0, border));
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(12.5), fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Extra state of the expense form (edit mode and the fields beyond the simple ones).
#[derive(Default)]
pub struct ExpEdit {
    pub edit: Option<u64>,
    pub beschreibung: String,
    pub ust: String,
    pub konto: String,
    /// bank transaction the form was filled from
    pub bank_tx: Option<u64>,
}

impl ExpEdit {
    pub fn clear(&mut self) {
        *self = ExpEdit::default();
    }
}
