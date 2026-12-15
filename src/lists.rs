use crate::kit::*;
use crate::models::*;
use crate::{App, Confirm, EditorState, Screen};
use egui::{pos2, vec2, Align2, Context, Rect, Ui};

pub const DOC_COLS: [Col; 14] = [
    col("Status", 46.0),
    col("Betreff", 200.0),
    col("Datum", 69.0),
    col("Kunde", 251.0),
    col("Adresse", 83.0),
    col("PLZ", 46.0),
    col("Ort", 114.0),
    col("Projekt", 52.0),
    rcol("Summe Netto", 88.0),
    rcol("Summe Brutto", 88.0),
    col("Kommentar", 76.0),
    rcol("Leistungszeitraum", 110.0),
    rcol("offen", 74.0),
    col("Kundennummer", 100.0),
];

fn contains(h: &str, q: &str) -> bool {
    h.to_lowercase().contains(q)
}

impl App {
    pub fn open_editor(&mut self, doc: Document, is_new: bool) {
        self.ed = Some(EditorState {
            doc,
            is_new,
            tab: 0,
            sub: 0,
            zoom: 1.0,
            page: 0,
            show_logo: true,
            show_sum: true,
            cust_query: String::new(),
            art_query: String::new(),
            sel_pos: None,
            form: Position { menge: 1.0, einheit: self.db.company.std_einheit.clone(), mwst: self.db.company.std_mwst, ..Default::default() },
            form_idx: None,
            art_tab: 0,
            art_group: String::new(),
            art_sel: None,
            pending_contact: None,
        });
        self.go(Screen::Editor);
    }

    fn doc_cell(d: &Document, c: usize) -> String {
        match c {
            1 => d.betreff.clone(),
            2 => fmt_date(d.datum),
            3 => d.adresse.firma.clone(),
            4 => d.adresse.strasse.clone(),
            5 => d.adresse.plz.clone(),
            6 => d.adresse.ort.clone(),
            7 => d.projekt.clone(),
            8 => money(d.net()),
            9 => money(d.gross()),
            10 => d.kommentar.clone(),
            11 => d.leistungszeitraum.clone(),
            12 => money(d.open_amount()),
            13 => d.kundennr.clone(),
            _ => String::new(),
        }
    }

    fn filtered_docs(&self, t: DocType) -> Vec<usize> {
        let q = self.doc_query.trim().to_lowercase();
        let from = parse_date(&self.f_from);
        let to = parse_date(&self.f_to);
        let mut v: Vec<usize> = self
            .db
            .documents
            .iter()
            .enumerate()
            .filter(|(_, d)| d.typ == t)
            .filter(|(_, d)| {
                if q.is_empty() {
                    return true;
                }
                let base = [&d.betreff, &d.adresse.firma, &d.adresse.ort, &d.adresse.strasse, &d.projekt, &d.kommentar, &d.kundennr, &d.referenz];
                base.iter().any(|s| contains(s, &q))
                    || (self.f_positions && d.positionen.iter().any(|p| contains(&p.text, &q) || contains(&p.beschreibung, &q) || contains(&p.artikel_nr, &q)))
            })
            .filter(|(_, d)| !self.f_editor || self.f_editor_name.is_empty() || d.bearbeiter == self.f_editor_name)
            .filter(|(_, d)| !self.f_date || (from.map(|f| d.datum >= f).unwrap_or(true) && to.map(|t| d.datum <= t).unwrap_or(true)))
            .filter(|(_, d)| !self.f_status || d.status == self.f_status_val)
            .filter(|(_, d)| !self.f_recurring || d.wiederholung_monate > 0)
            .map(|(i, _)| i)
            .collect();
        let (sc, asc) = self.sort;
        let docs = &self.db.documents;
        v.sort_by(|&a, &b| {
            let (x, y) = (&docs[a], &docs[b]);
            let o = match sc {
                1 => (x.jahr, x.nummer).cmp(&(y.jahr, y.nummer)),
                2 => (x.datum, x.nummer).cmp(&(y.datum, y.nummer)),
                8 => x.net().partial_cmp(&y.net()).unwrap_or(std::cmp::Ordering::Equal),
                9 => x.gross().partial_cmp(&y.gross()).unwrap_or(std::cmp::Ordering::Equal),
                12 => x.open_amount().partial_cmp(&y.open_amount()).unwrap_or(std::cmp::Ordering::Equal),
                0 => x.status.label().cmp(y.status.label()),
                c => Self::doc_cell(x, c).to_lowercase().cmp(&Self::doc_cell(y, c).to_lowercase()),
            };
            if asc {
                o
            } else {
                o.reverse()
            }
        });
        v
    }

    pub fn docs_screen(&mut self, ui: &mut Ui, t: DocType) {
        let (left, list, back) = self.list_frame(ui);
        if back {
            self.back();
            return;
        }
        let o = ui.max_rect().min;
        let at = |x: f32, w: f32| Rect::from_min_size(o + vec2(x, 12.0), vec2(w, 44.0));
        let ctx = ui.ctx().clone();
        let sel_idx = self.doc_sel.and_then(|id| self.db.documents.iter().position(|d| d.id == id));

        if button(ui, at(224.0, 76.0), Some(Icon::Plus), "Neu", false).clicked() {
            self.new_doc(t);
            return;
        }
        if button(ui, at(305.0, 90.0), Some(Icon::Folder), "Öffnen", false).clicked() {
            if let Some(i) = sel_idx {
                let d = self.db.documents[i].clone();
                self.open_editor(d, false);
                return;
            }
            self.toast(&ctx, "Bitte zuerst ein Dokument auswählen");
        }
        let copy_resp = button(ui, at(400.0, 137.0), Some(Icon::Copy), "Kopieren in ...    ", false);
        {
            let c = copy_resp.rect.right_center() - vec2(14.0, 0.0);
            ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(-4.0, -2.0), c + vec2(4.0, -2.0), c + vec2(0.0, 3.0)], TEXT, egui::Stroke::NONE));
        }
        let popup = ui.make_persistent_id("copy_into");
        if copy_resp.clicked() {
            if sel_idx.is_some() {
                ui.memory_mut(|m| m.toggle_popup(popup));
            } else {
                self.toast(&ctx, "Bitte zuerst ein Dokument auswählen");
            }
        }
        let mut copy_to = None;
        egui::popup_below_widget(ui, popup, &copy_resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            ui.set_min_width(160.0);
            for tt in DocType::ALL {
                if ui.button(tt.name()).clicked() {
                    copy_to = Some(tt);
                }
            }
        });
        if let (Some(tt), Some(i)) = (copy_to, sel_idx) {
            let src = self.db.documents[i].clone();
            let n = self.db.copy_document(&src, tt);
            self.open_editor(n, true);
            return;
        }
        if button(ui, at(542.0, 121.0), Some(Icon::Status), "Status und\nKommentare", false).clicked() {
            match sel_idx {
                Some(i) => {
                    let d = &self.db.documents[i];
                    self.status_dlg = Some((d.id, d.status, d.kommentar.clone()));
                }
                None => self.toast(&ctx, "Bitte zuerst ein Dokument auswählen"),
            }
        }
        if button(ui, at(669.0, 100.0), Some(Icon::Coins), "Bezahlt\nJa / Nein", false).clicked() {
            if let Some(i) = sel_idx {
                let d = &mut self.db.documents[i];
                if d.status == DocStatus::Bezahlt {
                    d.status = DocStatus::Offen;
                    d.zahlungen.clear();
                } else {
                    let open = d.open_amount();
                    if open > 0.0 {
                        d.zahlungen.push(Payment { datum: today(), betrag: open, kommentar: "als bezahlt markiert".into() });
                    }
                    d.status = DocStatus::Bezahlt;
                }
                self.save();
            } else {
                self.toast(&ctx, "Bitte zuerst ein Dokument auswählen");
            }
        }
        if button(ui, at(775.0, 108.0), Some(Icon::Cancel), "Stornieren", false).clicked() {
            if let Some(i) = sel_idx {
                let d = &mut self.db.documents[i];
                d.status = if d.status == DocStatus::Storniert { DocStatus::Offen } else { DocStatus::Storniert };
                self.save();
            }
        }
        if button(ui, at(888.0, 97.0), Some(Icon::Trash), "Löschen", false).clicked() {
            if let Some(i) = sel_idx {
                let d = &self.db.documents[i];
                self.confirm = Some((format!("{} wirklich löschen?", d.betreff), Confirm::DeleteDoc(d.id)));
            }
        }
        let idx = self.filtered_docs(t);
        if button(ui, at(990.0, 88.0), Some(Icon::Export), "Export", false).clicked() {
            let rows = idx.iter().map(|&i| (1..14).map(|c| Self::doc_cell(&self.db.documents[i], c)).collect()).collect();
            let hdr: Vec<&str> = DOC_COLS[1..].iter().map(|c| c.title).collect();
            self.write_csv(&ctx, &format!("{}.csv", t.plural()), &hdr, rows);
        }
        self.help_button(ui);

        // --- left filter column
        let lp = left.min;
        let resp = field(ui, Rect::from_min_size(lp, vec2(163.0, 28.0)), &mut self.doc_query, "Suche ...");
        if resp.changed() {
            self.doc_sel = None;
        }
        draw_icon(ui.painter(), Rect::from_min_size(lp + vec2(168.0, 2.0), vec2(24.0, 24.0)), Icon::Search);
        let mut y = lp.y + 36.0;
        let mut cb = |ui: &mut Ui, y: &mut f32, v: &mut bool, t: &str| {
            let mut cu = ui.child_ui(Rect::from_min_size(pos2(lp.x, *y), vec2(200.0, 20.0)), egui::Layout::left_to_right(egui::Align::Center), None);
            cu.checkbox(v, t);
            *y += 20.0;
        };
        cb(ui, &mut y, &mut self.f_positions, "Suche auch in Positionen");
        cb(ui, &mut y, &mut self.f_editor, "Filter nach Bearbeiter");
        if self.f_editor {
            let names: Vec<String> = self.db.company.mitarbeiter.iter().map(|m| m.name.clone()).collect();
            let r = Rect::from_min_size(pos2(lp.x + 20.0, y), vec2(170.0, 22.0));
            let mut cu = ui.child_ui(r, egui::Layout::left_to_right(egui::Align::Center), None);
            egui::ComboBox::from_id_salt("f_editor").width(165.0).selected_text(self.f_editor_name.clone()).show_ui(&mut cu, |ui| {
                ui.selectable_value(&mut self.f_editor_name, String::new(), "(alle)");
                for n in names {
                    ui.selectable_value(&mut self.f_editor_name, n.clone(), n);
                }
            });
            y += 26.0;
        }
        cb(ui, &mut y, &mut self.f_date, "Filter nach Datum");
        if self.f_date {
            field(ui, Rect::from_min_size(pos2(lp.x + 20.0, y), vec2(82.0, 22.0)), &mut self.f_from, "von");
            field(ui, Rect::from_min_size(pos2(lp.x + 108.0, y), vec2(82.0, 22.0)), &mut self.f_to, "bis");
            y += 26.0;
        }
        cb(ui, &mut y, &mut self.f_status, "Filter nach Status");
        if self.f_status {
            let r = Rect::from_min_size(pos2(lp.x + 20.0, y), vec2(170.0, 22.0));
            let mut cu = ui.child_ui(r, egui::Layout::left_to_right(egui::Align::Center), None);
            egui::ComboBox::from_id_salt("f_status").width(165.0).selected_text(self.f_status_val.label()).show_ui(&mut cu, |ui| {
                for s in [DocStatus::Offen, DocStatus::Bezahlt, DocStatus::Erledigt, DocStatus::Storniert] {
                    ui.selectable_value(&mut self.f_status_val, s, s.label());
                }
            });
            y += 26.0;
        }
        cb(ui, &mut y, &mut self.f_recurring, "Filter nach Wiederholungen");
        y += 22.0;
        let net: f64 = idx.iter().map(|&i| self.db.documents[i].net()).sum();
        let gross: f64 = idx.iter().map(|&i| self.db.documents[i].gross()).sum();
        label_at(ui, pos2(lp.x, y), &format!("{} Einträge gefunden", idx.len()));
        label_at(ui, pos2(lp.x, y + 21.0), &format!("Summe Netto: € {}", money(net)));
        label_at(ui, pos2(lp.x, y + 37.0), &format!("Summe Brutto: € {}", money(gross)));
        // decorative document picture bottom-left
        let dr = Rect::from_min_size(pos2(left.left() + 6.0, left.bottom() - 125.0), vec2(92.0, 122.0));
        ui.painter().rect_filled(dr, 2.0, egui::Color32::from_rgba_unmultiplied(220, 232, 250, 140));
        for k in 0..14 {
            let yy = dr.top() + 18.0 + k as f32 * 6.5;
            ui.painter().line_segment([pos2(dr.left() + 12.0, yy), pos2(dr.right() - 12.0 - (k % 3) as f32 * 8.0, yy)], egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(120, 150, 200, 120)));
        }

        // --- list
        let sel_row = self.doc_sel.and_then(|id| idx.iter().position(|&i| self.db.documents[i].id == id));
        let docs = &self.db.documents;
        let out = table(
            ui,
            list,
            "docs",
            &DOC_COLS,
            idx.len(),
            sel_row,
            &|r, c| Self::doc_cell(&docs[idx[r]], c),
            &|r| docs[idx[r]].status.color(),
        );
        if let Some(h) = out.header {
            self.sort = if self.sort.0 == h { (h, !self.sort.1) } else { (h, true) };
        }
        if let Some(r) = out.clicked {
            self.doc_sel = Some(self.db.documents[idx[r]].id);
        }
        if let Some(r) = out.double {
            let d = self.db.documents[idx[r]].clone();
            self.open_editor(d, false);
        }
    }

    // --------------------------------------------------------------------------------------------
    // Customers, suppliers, carriers

    pub fn new_contact(&mut self, kind: ContactKind) {
        let id = self.db.new_id();
        let n = self.db.next_contact_number(kind);
        self.contact_edit = Some(Contact::new(kind, id, n));
    }

    pub fn contacts_screen(&mut self, ui: &mut Ui, kind: ContactKind) {
        let (left, list, back) = self.list_frame(ui);
        if back {
            self.back();
            return;
        }
        let ctx = ui.ctx().clone();
        let o = ui.max_rect().min;
        let at = |x: f32, w: f32| Rect::from_min_size(o + vec2(x, 12.0), vec2(w, 44.0));
        let q = self.contact_query.trim().to_lowercase();
        let idx: Vec<usize> = self
            .db
            .contacts
            .iter()
            .enumerate()
            .filter(|(_, c)| c.kind == kind)
            .filter(|(_, c)| self.contact_group.is_empty() || c.gruppe == self.contact_group)
            .filter(|(_, c)| {
                q.is_empty()
                    || [&c.list_name(), &c.kontaktperson, &c.strasse, &c.ort, &c.plz, &c.email, &c.telefon, &c.number_text(), &c.kommentar].iter().any(|s| contains(s, &q))
            })
            .map(|(i, _)| i)
            .collect();
        let sel_idx = self.contact_sel.and_then(|id| self.db.contacts.iter().position(|c| c.id == id));

        if button(ui, at(224.0, 76.0), Some(Icon::Plus), "Neu", false).clicked() {
            self.new_contact(kind);
        }
        if button(ui, at(305.0, 110.0), Some(Icon::Pencil), "Bearbeiten", false).clicked() {
            match sel_idx {
                Some(i) => self.contact_edit = Some(self.db.contacts[i].clone()),
                None => self.toast(&ctx, "Bitte zuerst einen Eintrag auswählen"),
            }
        }
        if button(ui, at(421.0, 97.0), Some(Icon::Trash), "Löschen", false).clicked() {
            if let Some(i) = sel_idx {
                let c = &self.db.contacts[i];
                self.confirm = Some((format!("{} wirklich löschen?", c.list_name()), Confirm::DeleteContact(c.id)));
            }
        }
        if button(ui, at(523.0, 121.0), Some(Icon::Status), "Status und\nKommentare", false).clicked() {
            if let Some(i) = sel_idx {
                self.db.contacts[i].aktiv = !self.db.contacts[i].aktiv;
                self.save();
                let s = if self.db.contacts[i].aktiv { "aktiv" } else { "inaktiv" };
                self.toast(&ctx, format!("Status: {} (Kommentar über Bearbeiten)", s));
            }
        }
        let rows: Vec<Vec<String>> = idx
            .iter()
            .map(|&i| {
                let c = &self.db.contacts[i];
                vec![c.number_text(), c.list_name(), c.kontaktperson.clone(), c.strasse.clone(), c.plz.clone(), c.ort.clone(), c.telefon.clone(), c.mobil.clone(), c.email.clone(), c.kommentar.clone(), c.gruppe.clone()]
            })
            .collect();
        let hdr = ["Nummer", kind.singular(), "Kontaktperson", "Adresse", "PLZ", "Ort", "Telefon", "Mobil", "eMail", "Kommentar", "Gruppe"];
        if button(ui, at(650.0, 123.0), Some(Icon::Printer), "Liste drucken", false).clicked() {
            let pages = crate::render::list_pages(&format!("{}liste", kind.singular()), &[("Nr", 12.0), ("Name", 48.0), ("Adresse", 40.0), ("PLZ / Ort", 38.0), ("Telefon", 30.0)], rows.iter().map(|r| vec![r[0].clone(), r[1].clone(), r[3].clone(), format!("{} {}", r[4], r[5]), r[6].clone()]).collect());
            let bytes = crate::render::pdf(&pages, None, "");
            let p = crate::output_dir().join(format!("{}.pdf", kind.plural()));
            if std::fs::write(&p, bytes).is_ok() {
                crate::open_path(&p);
            }
        }
        let ir = Rect::from_min_size(o + vec2(779.0, 12.0), vec2(73.0, 21.0));
        if button_sized(ui, ir, Some(Icon::Import), "Import", 12.0).clicked() {
            self.import_dlg = Some((kind, crate::output_dir().join(format!("{}.csv", kind.plural())).display().to_string()));
        }
        if button_sized(ui, ir.translate(vec2(0.0, 23.0)), Some(Icon::Export), "Export", 12.0).clicked() {
            self.write_csv(&ctx, &format!("{}.csv", kind.plural()), &hdr, rows.clone());
        }
        self.help_button(ui);

        let lp = left.min;
        if field(ui, Rect::from_min_size(lp, vec2(163.0, 28.0)), &mut self.contact_query, "Suche ...").changed() {
            self.contact_sel = None;
        }
        draw_icon(ui.painter(), Rect::from_min_size(lp + vec2(168.0, 2.0), vec2(24.0, 24.0)), Icon::Search);
        let mut groups: Vec<String> = self.db.contacts.iter().filter(|c| c.kind == kind && !c.gruppe.is_empty()).map(|c| c.gruppe.clone()).collect();
        groups.sort();
        groups.dedup();
        let r = Rect::from_min_size(lp + vec2(0.0, 34.0), vec2(172.0, 22.0));
        let mut cu = ui.child_ui(r, egui::Layout::left_to_right(egui::Align::Center), None);
        egui::ComboBox::from_id_salt("grp").width(168.0).selected_text(if self.contact_group.is_empty() { "alle Gruppen".to_string() } else { self.contact_group.clone() }).show_ui(&mut cu, |ui| {
            ui.selectable_value(&mut self.contact_group, String::new(), "alle Gruppen");
            for g in groups {
                ui.selectable_value(&mut self.contact_group, g.clone(), g);
            }
        });
        label_at(ui, lp + vec2(0.0, 70.0), &format!("{} Einträge gefunden", idx.len()));
        // big person watermark
        let pr = Rect::from_min_size(pos2(left.left() + 4.0, left.bottom() - 130.0), vec2(100.0, 125.0));
        let mut p = ui.painter().clone();
        p.set_opacity(0.85);
        draw_icon(&p, pr, if kind == ContactKind::Spediteur { Icon::Truck } else { Icon::Person });

        let cols = [
            col("Status", 46.0),
            col("Nummer", 61.0),
            col(match kind { ContactKind::Kunde => "Kunde", ContactKind::Lieferant => "Lieferant", ContactKind::Spediteur => "Spediteur" }, 191.0),
            col("Kontaktperson", 175.0),
            col("Adresse", 149.0),
            col("PLZ", 44.0),
            col("Ort", 107.0),
            col("Telefon", 103.0),
            col("Mobil", 45.0),
            col("eMail", 193.0),
            col("Kommentar", 76.0),
            col("Gruppe", 60.0),
        ];
        let sel_row = self.contact_sel.and_then(|id| idx.iter().position(|&i| self.db.contacts[i].id == id));
        let contacts = &self.db.contacts;
        let out = table(ui, list, "contacts", &cols, idx.len(), sel_row, &|r, c| rows[r].get(c.wrapping_sub(1)).cloned().unwrap_or_default(), &|r| {
            if contacts[idx[r]].aktiv {
                egui::Color32::from_rgb(160, 162, 168)
            } else {
                egui::Color32::from_rgb(220, 60, 50)
            }
        });
        if let Some(r) = out.clicked {
            self.contact_sel = Some(self.db.contacts[idx[r]].id);
        }
        if let Some(r) = out.double {
            self.contact_edit = Some(self.db.contacts[idx[r]].clone());
        }
        self.import_dialog(&ctx);
    }

    fn import_dialog(&mut self, ctx: &Context) {
        let Some((kind, mut path)) = self.import_dlg.clone() else { return };
        let mut go = false;
        let mut cancel = false;
        egui::Window::new("Import").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.label("CSV-Datei (Spalten wie beim Export, getrennt mit ;):");
            ui.add(egui::TextEdit::singleline(&mut path).desired_width(460.0));
            ui.horizontal(|ui| {
                go = ui.button("Importieren").clicked();
                cancel = ui.button("Abbrechen").clicked();
            });
        });
        if go {
            match std::fs::read_to_string(&path) {
                Ok(s) => {
                    let mut n = 0;
                    for line in s.trim_start_matches('\u{feff}').lines().skip(1) {
                        let f: Vec<String> = line.split(';').map(|x| x.trim().trim_matches('"').to_string()).collect();
                        if f.len() < 6 || f[1].is_empty() {
                            continue;
                        }
                        let id = self.db.new_id();
                        let nr = self.db.next_contact_number(kind);
                        let mut c = Contact::new(kind, id, nr);
                        c.firma = f[1].clone();
                        c.kontaktperson = f[2].clone();
                        c.strasse = f[3].clone();
                        c.plz = f[4].clone();
                        c.ort = f[5].clone();
                        c.telefon = f.get(6).cloned().unwrap_or_default();
                        c.mobil = f.get(7).cloned().unwrap_or_default();
                        c.email = f.get(8).cloned().unwrap_or_default();
                        c.kommentar = f.get(9).cloned().unwrap_or_default();
                        c.gruppe = f.get(10).cloned().unwrap_or_default();
                        self.db.contacts.push(c);
                        n += 1;
                    }
                    self.save();
                    self.toast(ctx, format!("{} Einträge importiert", n));
                }
                Err(e) => self.toast(ctx, format!("Datei konnte nicht gelesen werden: {}", e)),
            }
            self.import_dlg = None;
        } else if cancel {
            self.import_dlg = None;
        } else {
            self.import_dlg = Some((kind, path));
        }
    }

    pub fn contact_dialog(&mut self, ctx: &Context) {
        let Some(mut c) = self.contact_edit.take() else { return };
        let mut ok = false;
        let mut cancel = false;
        egui::Window::new(egui::RichText::new(format!("{} {}", c.kind.singular(), c.number_text())).size(18.0)).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            big_form_style(ui);
            egui::Grid::new("cgrid").num_columns(4).spacing([14.0, 10.0]).show(ui, |ui| {
                let row = |ui: &mut Ui, a: &str, va: &mut String, b: &str, vb: &mut String| {
                    ui.label(a);
                    ui.add_sized([300.0, 30.0], egui::TextEdit::singleline(va).margin(vec2(6.0, 5.0)));
                    ui.label(b);
                    ui.add_sized([300.0, 30.0], egui::TextEdit::singleline(vb).margin(vec2(6.0, 5.0)));
                    ui.end_row();
                };
                row(ui, "Firma", &mut c.firma, "Anrede", &mut c.anrede);
                row(ui, "Vorname", &mut c.vorname, "Nachname", &mut c.nachname);
                row(ui, "Kontaktperson", &mut c.kontaktperson, "Gruppe", &mut c.gruppe);
                row(ui, "Adresse", &mut c.strasse, "Land", &mut c.land);
                row(ui, "PLZ", &mut c.plz, "Ort", &mut c.ort);
                row(ui, "Telefon", &mut c.telefon, "Mobil", &mut c.mobil);
                row(ui, "eMail", &mut c.email, "UID Nummer", &mut c.uid);
                ui.label("Zahlungsziel (Tage)");
                ui.add_sized([80.0, 30.0], egui::DragValue::new(&mut c.zahlungsziel).range(0..=365));
                ui.label("Aktiv");
                ui.checkbox(&mut c.aktiv, "");
                ui.end_row();
            });
            ui.label("Kommentar");
            ui.add_sized([ui.available_width(), 90.0], egui::TextEdit::multiline(&mut c.kommentar).margin(vec2(6.0, 5.0)));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ok = ui.button("Speichern").clicked();
                cancel = ui.button("Abbrechen").clicked();
            });
        });
        if ok {
            if c.list_name().is_empty() {
                self.toast(ctx, "Bitte einen Namen oder eine Firma eingeben");
                self.contact_edit = Some(c);
                return;
            }
            let id = c.id;
            if let Some(x) = self.db.contacts.iter_mut().find(|x| x.id == id) {
                *x = c;
            } else {
                self.db.contacts.push(c);
            }
            self.contact_sel = Some(id);
            self.save();
        } else if !cancel {
            self.contact_edit = Some(c);
        }
    }

    // --------------------------------------------------------------------------------------------
    // Articles
}

/// Larger text and buttons for the entry forms (customer / article), so input is easy to read.
fn big_form_style(ui: &mut Ui) {
    let st = ui.style_mut();
    st.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(16.0));
    st.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(16.0));
    st.spacing.interact_size.y = 30.0;
    st.spacing.button_padding = vec2(14.0, 6.0);
}
