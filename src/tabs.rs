//! Editor tabs "2. Kunde" and "3. Artikel", laid out like the original program
//! (form on top, list below) but in the current colour scheme.
use crate::kit::*;
use crate::models::*;
use crate::{App, EditorState};
use egui::{pos2, vec2, Align2, Color32, Rect, Stroke, Ui};

/// Background of the left editor panel in the current colour scheme.
pub fn side_panel(p: &egui::Painter, r: Rect) {
    let pal = cur();
    if pal.classic {
        p.rect_filled(r, 4.0, Color32::from_rgba_unmultiplied(220, 232, 250, 200));
    } else {
        p.rect_filled(r, 10.0, Color32::from_rgb(250, 251, 253));
        p.rect_stroke(r, 10.0, Stroke::new(1.0, pal.card_border));
    }
}

impl App {
    pub fn tab_customer(&mut self, ui: &mut Ui, ed: &mut EditorState, area: Rect) {
        let bg = area.with_min_x(area.left() + 7.0);
        side_panel(ui.painter(), bg);
        let inner = bg.shrink(12.0);
        let (l, w, top) = (inner.left(), inner.width(), inner.top());

        // a customer created with "Neu" is put on the document as soon as it is saved
        if let Some(id) = ed.pending_contact {
            if let Some(c) = self.db.contact(id).cloned() {
                apply_contact(ed, &c);
                ed.pending_contact = None;
            } else if self.contact_edit.is_none() {
                ed.pending_contact = None;
            }
        }

        let d = &mut ed.doc;
        let fx = l + 100.0;
        let fw = (w * 0.52 - 100.0).max(160.0);
        let rx = l + w * 0.56;
        let rw = inner.right() - rx;

        label_at(ui, pos2(l, top + 11.0), "Anrede");
        combo_edit(ui, Rect::from_min_size(pos2(fx, top), vec2(fw, 22.0)), "anrede", &mut d.adresse.anrede, &["Herr", "Frau", "Firma", "Familie"]);
        label_at(ui, pos2(l, top + 37.0), "Kundenname");
        ui.put(Rect::from_min_size(pos2(fx, top + 26.0), vec2(fw, 44.0)), egui::TextEdit::multiline(&mut d.adresse.firma).margin(vec2(5.0, 3.0)));
        label_at(ui, pos2(l, top + 87.0), "Kontaktperson");
        ui.put(Rect::from_min_size(pos2(fx, top + 76.0), vec2(fw, 22.0)), te(&mut d.adresse.name));
        label_at(ui, pos2(l, top + 113.0), "Adresse");
        ui.put(Rect::from_min_size(pos2(fx, top + 102.0), vec2(fw, 22.0)), te(&mut d.adresse.strasse));
        label_at(ui, pos2(l, top + 139.0), "PLZ & Ort");
        ui.put(Rect::from_min_size(pos2(fx, top + 128.0), vec2(56.0, 22.0)), te(&mut d.adresse.plz));
        ui.put(Rect::from_min_size(pos2(fx + 62.0, top + 128.0), vec2(fw - 62.0, 22.0)), te(&mut d.adresse.ort));
        label_at(ui, pos2(l, top + 165.0), "Land");
        combo_edit(ui, Rect::from_min_size(pos2(fx, top + 154.0), vec2(fw, 22.0)), "land", &mut d.adresse.land, &["Deutschland", "Österreich", "Schweiz"]);

        label_at(ui, pos2(rx, top + 11.0), "UID");
        ui.put(Rect::from_min_size(pos2(rx + 90.0, top), vec2(rw - 90.0, 22.0)), te(&mut d.uid));
        label_at(ui, pos2(rx, top + 37.0), "Keine MwSt");
        ui.put(Rect::from_min_size(pos2(rx + 90.0, top + 27.0), vec2(20.0, 20.0)), egui::Checkbox::without_text(&mut d.keine_mwst))
            .on_hover_text("Auf diesem Dokument wird keine Umsatzsteuer berechnet");
        label_at(ui, pos2(rx, top + 63.0), "Lieferadresse");
        ui.put(
            Rect::from_min_size(pos2(rx, top + 76.0), vec2(rw, 100.0)),
            egui::TextEdit::multiline(&mut d.lieferadresse).hint_text("nur wenn abweichend").margin(vec2(5.0, 3.0)),
        );

        // ---- search + list of customers
        let sy = top + 194.0;
        let sw = (w - 150.0).min(300.0);
        ui.put(Rect::from_min_size(pos2(l, sy), vec2(sw, 26.0)), egui::TextEdit::singleline(&mut ed.cust_query).hint_text("Suche ...").margin(vec2(6.0, 4.0)));
        draw_icon(ui.painter(), Rect::from_min_size(pos2(l + sw + 8.0, sy + 2.0), vec2(22.0, 22.0)), Icon::Search);
        let kind = if ed.doc.typ == DocType::Bestellung { ContactKind::Lieferant } else { ContactKind::Kunde };
        if button(ui, Rect::from_min_size(pos2(inner.right() - 84.0, sy - 1.0), vec2(84.0, 28.0)), Some(Icon::Plus), "Neu", false).clicked() {
            let id = self.db.new_id();
            let n = self.db.next_contact_number(kind);
            self.contact_edit = Some(Contact::new(kind, id, n));
            ed.pending_contact = Some(id);
        }
        let q = ed.cust_query.to_lowercase();
        let list: Vec<Contact> = self
            .db
            .contacts
            .iter()
            .filter(|c| c.kind == kind)
            .filter(|c| q.is_empty() || c.list_name().to_lowercase().contains(&q) || c.ort.to_lowercase().contains(&q) || c.number_text().contains(&q))
            .cloned()
            .collect();
        let cols = [col("Status", 46.0), col("Nummer", 64.0), col(kind.singular(), (w - 46.0 - 64.0 - 110.0 - 20.0).max(120.0)), col("Gruppe", 110.0)];
        let sel = ed.doc.kunde_id.and_then(|id| list.iter().position(|c| c.id == id));
        let tr = Rect::from_min_max(pos2(l, sy + 34.0), inner.max);
        let out = table(
            ui,
            tr,
            "cust_tab",
            &cols,
            list.len(),
            sel,
            &|r, c| match c {
                1 => list[r].number_text(),
                2 => list[r].list_name(),
                3 => list[r].gruppe.clone(),
                _ => String::new(),
            },
            &|_| Color32::from_rgb(160, 166, 176),
        );
        if let Some(r) = out.clicked.or(out.double) {
            apply_contact(ed, &list[r]);
        }
    }

    pub fn tab_articles(&mut self, ui: &mut Ui, ed: &mut EditorState, area: Rect) {
        let ctx = ui.ctx().clone();
        let bg = area.with_min_x(area.left() + 7.0);
        side_panel(ui.painter(), bg);
        let inner = bg.shrink(12.0);
        let (l, w, top) = (inner.left(), inner.width(), inner.top());
        let pal = cur();
        let grey = Color32::from_rgb(90, 102, 120);
        let cap = |ui: &Ui, x: f32, y: f32, t: &str, b: bool| {
            ui.painter().text(pos2(x, y), Align2::LEFT_TOP, t, if b { bold(12.5) } else { reg(12.5) }, if b { TEXT } else { grey });
        };
        let mut chapters: Vec<String> = ed.doc.positionen.iter().map(|p| p.kapitel.clone()).filter(|k| !k.is_empty()).collect();
        chapters.dedup();
        let mut subs: Vec<String> = ed.doc.positionen.iter().map(|p| p.unterkapitel.clone()).filter(|k| !k.is_empty()).collect();
        subs.dedup();
        let chapters: Vec<&str> = chapters.iter().map(|s| s.as_str()).collect();
        let subs: Vec<&str> = subs.iter().map(|s| s.as_str()).collect();

        // ---- entry form for one position
        let f = &mut ed.form;
        let half = (w - 10.0) / 2.0;
        cap(ui, l, top, "Kapitelname", false);
        combo_edit(ui, Rect::from_min_size(pos2(l, top + 18.0), vec2(half, 24.0)), "kapitel", &mut f.kapitel, &chapters);
        cap(ui, l + half + 10.0, top, "Unterkapitel", false);
        combo_edit(ui, Rect::from_min_size(pos2(l + half + 10.0, top + 18.0), vec2(half, 24.0)), "ukapitel", &mut f.unterkapitel, &subs);

        let y2 = top + 50.0;
        let name_w = (w * 0.46).max(200.0);
        cap(ui, l, y2, "Artikelname", true);
        ui.put(Rect::from_min_size(pos2(l, y2 + 18.0), vec2(name_w, 26.0)), egui::TextEdit::singleline(&mut f.text).margin(vec2(6.0, 4.0)));
        let x2 = l + name_w + 10.0;
        cap(ui, x2, y2, "Einzelpreis", true);
        ui.put(Rect::from_min_size(pos2(x2, y2 + 18.0), vec2(84.0, 26.0)), egui::DragValue::new(&mut f.preis).speed(0.1).fixed_decimals(2));
        let x3 = x2 + 94.0;
        cap(ui, x3, y2, "Rabatt %", false);
        ui.put(Rect::from_min_size(pos2(x3, y2 + 18.0), vec2(62.0, 26.0)), egui::DragValue::new(&mut f.rabatt).speed(0.5).range(0.0..=100.0).fixed_decimals(2));
        let x4 = x3 + 72.0;
        if x4 + 90.0 <= inner.right() {
            let mut cu = ui.child_ui(Rect::from_min_size(pos2(x4, y2 + 18.0), vec2(inner.right() - x4, 26.0)), egui::Layout::left_to_right(egui::Align::Center), None);
            cu.checkbox(&mut f.alternativ, "Alternativ")
                .on_hover_text("Alternativposition: wird angezeigt, aber nicht in die Summe gerechnet");
        }

        let y3 = y2 + 52.0;
        cap(ui, l, y3, "Menge", false);
        ui.put(Rect::from_min_size(pos2(l, y3 + 18.0), vec2(80.0, 26.0)), egui::DragValue::new(&mut f.menge).speed(0.1).range(-1e6..=1e6).max_decimals(3));
        cap(ui, l + 90.0, y3, "Einheit", false);
        combo_edit(
            ui,
            Rect::from_min_size(pos2(l + 90.0, y3 + 18.0), vec2(110.0, 26.0)),
            "einheit",
            &mut f.einheit,
            &["Stück", "Std", "Tag", "m", "m²", "m³", "lfm", "kg", "Psch", "Eimer", "Pak."],
        );
        cap(ui, l + 210.0, y3, "MwSt %", false);
        {
            let mut cu = ui.child_ui(Rect::from_min_size(pos2(l + 210.0, y3 + 18.0), vec2(80.0, 26.0)), egui::Layout::left_to_right(egui::Align::Center), None);
            egui::ComboBox::from_id_salt("form_mwst").width(74.0).selected_text(format!("{}", f.mwst)).show_ui(&mut cu, |ui| {
                for r in [0.0, 7.0, 19.0, 20.0] {
                    ui.selectable_value(&mut f.mwst, r, format!("{}", r));
                }
            });
        }
        cap(ui, l + 300.0, y3, "Summe", false);
        let sr = Rect::from_min_size(pos2(l + 300.0, y3 + 18.0), vec2(100.0, 26.0));
        ui.painter().rect_filled(sr, 4.0, pal.header);
        ui.painter().rect_stroke(sr, 4.0, Stroke::new(1.0, pal.card_border));
        ui.painter().text(sr.right_center() - vec2(8.0, 0.0), Align2::RIGHT_CENTER, money(f.net()), bold(13.0), TEXT);
        if l + 410.0 + 60.0 <= inner.right() {
            cap(ui, l + 410.0, y3, "Art.-Nr.", false);
            ui.put(Rect::from_min_size(pos2(l + 410.0, y3 + 18.0), vec2(inner.right() - l - 410.0, 26.0)), egui::TextEdit::singleline(&mut f.artikel_nr).margin(vec2(6.0, 4.0)));
        }

        let y4 = y3 + 52.0;
        cap(ui, l, y4, "Beschreibung", false);
        let desc_h = (inner.height() - (y4 - top) - 16.0 - 300.0).clamp(56.0, 170.0);
        ui.put(Rect::from_min_size(pos2(l, y4 + 18.0), vec2(w, desc_h)), egui::TextEdit::multiline(&mut f.beschreibung).margin(vec2(6.0, 4.0)));

        // ---- take over button
        let yb = y4 + 18.0 + desc_h + 8.0;
        let mode = match ed.form_idx {
            Some(i) => format!("Position {} wird bearbeitet", i + 1),
            None => "Neue Position".to_string(),
        };
        ui.painter().text(pos2(l, yb + 16.0), Align2::LEFT_CENTER, mode, reg(12.5), grey);
        if ed.form_idx.is_some() && button(ui, Rect::from_min_size(pos2(l + 190.0, yb), vec2(130.0, 32.0)), Some(Icon::DocNew), "Neue Position", false).clicked() {
            ed.form_idx = None;
            clear_form(&mut ed.form);
        }
        if button(ui, Rect::from_min_size(pos2(inner.right() - 140.0, yb), vec2(140.0, 32.0)), Some(Icon::Plus), "Übernehmen", false).clicked() {
            if ed.form.text.trim().is_empty() {
                self.toast(&ctx, "Bitte einen Artikelnamen eingeben");
            } else {
                match ed.form_idx {
                    Some(i) if i < ed.doc.positionen.len() => ed.doc.positionen[i] = ed.form.clone(),
                    _ => ed.doc.positionen.push(ed.form.clone()),
                }
                ed.form_idx = None;
                clear_form(&mut ed.form);
            }
        }
        let ys = yb + 42.0;
        ui.painter().line_segment([pos2(l, ys), pos2(inner.right(), ys)], Stroke::new(1.0, pal.card_border));

        // ---- bottom tabs
        let yt = ys + 10.0;
        let n = ed.doc.positionen.len();
        let mut x = l;
        let titles = ["Artikelliste".to_string(), format!("Verrechnete Positionen ({})", n)];
        for (i, t) in titles.iter().enumerate() {
            let tw = ui.painter().layout_no_wrap(t.clone(), reg(12.5), TEXT).size().x + 20.0;
            let r = Rect::from_min_size(pos2(x, yt), vec2(tw, 26.0));
            let resp = ui.allocate_rect(r, egui::Sense::click());
            let on = ed.art_tab == i;
            let fill = if on {
                Color32::WHITE
            } else if resp.hovered() {
                lerp(Color32::WHITE, pal.sel_fill, 0.6)
            } else {
                pal.header
            };
            let rr = egui::Rounding { nw: 5.0, ne: 5.0, sw: 0.0, se: 0.0 };
            ui.painter().rect_filled(r, rr, fill);
            ui.painter().rect_stroke(r, rr, Stroke::new(1.0, pal.card_border));
            if on {
                ui.painter().line_segment([r.left_top() + vec2(2.0, 0.5), r.right_top() + vec2(-2.0, 0.5)], Stroke::new(2.0, pal.accent));
            }
            ui.painter().text(r.center(), Align2::CENTER_CENTER, t, if on { bold(12.5) } else { reg(12.5) }, TEXT);
            if resp.clicked() {
                ed.art_tab = i;
            }
            x += tw + 3.0;
        }
        let panel = Rect::from_min_max(pos2(l, yt + 26.0), inner.max);
        if panel.height() < 60.0 {
            return;
        }
        let py = panel.top() + 8.0;
        if ed.art_tab == 0 {
            let sw = (w - 280.0).clamp(120.0, 260.0);
            ui.put(Rect::from_min_size(pos2(l, py), vec2(sw, 26.0)), egui::TextEdit::singleline(&mut ed.art_query).hint_text("Suche ...").margin(vec2(6.0, 4.0)));
            let mut groups: Vec<String> = self.db.articles.iter().map(|a| a.gruppe.clone()).filter(|g| !g.is_empty()).collect();
            groups.sort();
            groups.dedup();
            {
                let mut cu = ui.child_ui(Rect::from_min_size(pos2(l + sw + 8.0, py), vec2(150.0, 26.0)), egui::Layout::left_to_right(egui::Align::Center), None);
                let shown = if ed.art_group.is_empty() { "alle Gruppen".to_string() } else { ed.art_group.clone() };
                egui::ComboBox::from_id_salt("art_group").width(144.0).selected_text(shown).show_ui(&mut cu, |ui| {
                    ui.selectable_value(&mut ed.art_group, String::new(), "alle Gruppen");
                    for g in groups {
                        ui.selectable_value(&mut ed.art_group, g.clone(), g);
                    }
                });
            }
            if button(ui, Rect::from_min_size(pos2(inner.right() - 84.0, py - 1.0), vec2(84.0, 28.0)), Some(Icon::Plus), "Neu", false)
                .on_hover_text("Neuen Artikel anlegen")
                .clicked()
            {
                self.new_article();
            }
            let q = ed.art_query.to_lowercase();
            let arts: Vec<Article> = self
                .db
                .articles
                .iter()
                .filter(|a| ed.art_group.is_empty() || a.gruppe == ed.art_group)
                .filter(|a| q.is_empty() || a.name.to_lowercase().contains(&q) || a.nummer.contains(&q) || a.beschreibung.to_lowercase().contains(&q))
                .cloned()
                .collect();
            let cols = [col("Nummer", 70.0), col("Artikelname", (w - 70.0 - 100.0 - 110.0 - 20.0).max(120.0)), rcol("Verkaufspreis", 100.0), col("Gruppe", 110.0)];
            let sel = ed.art_sel.and_then(|id| arts.iter().position(|a| a.id == id));
            let out = table(
                ui,
                Rect::from_min_max(pos2(l, py + 34.0), panel.max),
                "art_tab",
                &cols,
                arts.len(),
                sel,
                &|r, c| match c {
                    0 => arts[r].nummer.clone(),
                    1 => arts[r].name.clone(),
                    2 => money(arts[r].preis),
                    3 => arts[r].gruppe.clone(),
                    _ => String::new(),
                },
                &|_| Color32::GRAY,
            );
            if let Some(r) = out.clicked {
                let a = &arts[r];
                ed.art_sel = Some(a.id);
                fill_form_from_article(&mut ed.form, a, ed.doc.brutto_preise);
                ed.form_idx = None;
            }
            if let Some(r) = out.double {
                fill_form_from_article(&mut ed.form, &arts[r], ed.doc.brutto_preise);
                ed.doc.positionen.push(ed.form.clone());
                ed.form_idx = None;
                clear_form(&mut ed.form);
                self.toast(&ctx, format!("{} hinzugefügt", arts[r].name));
            }
        } else {
            let mut bx = l;
            let sel = ed.form_idx;
            let mut act = None;
            let btns: [(Option<Icon>, &str); 4] = [(None, "▲"), (None, "▼"), (Some(Icon::Trash), "Entfernen"), (Some(Icon::DocNew), "Neue Position")];
            for (k, (ic, t)) in btns.iter().enumerate() {
                let bw = if k < 2 { 34.0 } else { 124.0 };
                if button(ui, Rect::from_min_size(pos2(bx, py - 1.0), vec2(bw, 28.0)), *ic, t, false).clicked() {
                    act = Some(k);
                }
                bx += bw + 6.0;
            }
            match (act, sel) {
                (Some(0), Some(i)) if i > 0 => {
                    ed.doc.positionen.swap(i, i - 1);
                    ed.form_idx = Some(i - 1);
                }
                (Some(1), Some(i)) if i + 1 < n => {
                    ed.doc.positionen.swap(i, i + 1);
                    ed.form_idx = Some(i + 1);
                }
                (Some(2), Some(i)) if i < n => {
                    ed.doc.positionen.remove(i);
                    ed.form_idx = None;
                    clear_form(&mut ed.form);
                }
                (Some(3), _) => {
                    ed.form_idx = None;
                    clear_form(&mut ed.form);
                }
                (Some(_), None) => self.toast(&ctx, "Bitte zuerst eine Position in der Liste anklicken"),
                _ => {}
            }
            let pos = ed.doc.positionen.clone();
            let cols = [
                col("Pos", 40.0),
                col("Kapitel", 100.0),
                col("Artikelname", (w - 40.0 - 100.0 - 70.0 - 90.0 - 90.0 - 20.0).max(100.0)),
                rcol("Menge", 70.0),
                rcol("Einzelpreis", 90.0),
                rcol("Summe", 90.0),
            ];
            let out = table(
                ui,
                Rect::from_min_max(pos2(l, py + 34.0), panel.max),
                "pos_tab",
                &cols,
                pos.len(),
                ed.form_idx,
                &|r, c| {
                    let p = &pos[r];
                    match c {
                        0 => format!("{}", r + 1),
                        1 => p.kapitel.clone(),
                        2 => {
                            if p.alternativ {
                                format!("{} (Alt.)", p.text)
                            } else {
                                p.text.clone()
                            }
                        }
                        3 => format!("{} {}", money(p.menge), p.einheit),
                        4 => money(p.preis),
                        5 => money(p.net()),
                        _ => String::new(),
                    }
                },
                &|_| Color32::GRAY,
            );
            if let Some(r) = out.clicked.or(out.double) {
                ed.form = pos[r].clone();
                ed.form_idx = Some(r);
            }
        }
    }
}

/// Text field with a small drop-down of suggestions (values can still be typed freely).
pub fn combo_edit(ui: &mut Ui, rect: Rect, id: &str, value: &mut String, options: &[&str]) {
    let tr = Rect::from_min_max(rect.min, pos2(rect.right() - 24.0, rect.bottom()));
    ui.put(tr, egui::TextEdit::singleline(value).margin(vec2(5.0, 3.0)));
    let br = Rect::from_min_max(pos2(rect.right() - 22.0, rect.top()), rect.max);
    let resp = ui.put(br, egui::Button::new(""));
    let c = br.center();
    ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(-4.0, -2.0), c + vec2(4.0, -2.0), c + vec2(0.0, 3.0)], TEXT, Stroke::NONE));
    let pid = ui.make_persistent_id(("combo_edit", id));
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(pid));
    }
    egui::popup_below_widget(ui, pid, &resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(rect.width() - 10.0);
        if options.is_empty() {
            ui.label("(noch keine Einträge)");
        }
        for o in options {
            if ui.selectable_label(value == o, *o).clicked() {
                *value = o.to_string();
            }
        }
    });
}

fn apply_contact(ed: &mut EditorState, c: &Contact) {
    ed.doc.kunde_id = Some(c.id);
    ed.doc.kundennr = c.number_text();
    ed.doc.adresse = c.address();
    ed.doc.uid = c.uid.clone();
    ed.doc.kunde_email = c.email.clone();
    if ed.is_new {
        ed.doc.faellig = ed.doc.datum + chrono::Days::new(c.zahlungsziel as u64);
    }
}

fn clear_form(f: &mut Position) {
    f.text.clear();
    f.beschreibung.clear();
    f.artikel_nr.clear();
    f.preis = 0.0;
    f.rabatt = 0.0;
    f.menge = 1.0;
    f.alternativ = false;
}

fn fill_form_from_article(f: &mut Position, a: &Article, brutto: bool) {
    f.artikel_nr = a.nummer.clone();
    f.text = a.name.clone();
    f.beschreibung = a.beschreibung.clone();
    f.einheit = a.einheit.clone();
    f.preis = if brutto { round2(a.preis * (1.0 + a.mwst / 100.0)) } else { a.preis };
    f.mwst = a.mwst;
    f.rabatt = 0.0;
    f.alternativ = false;
    if f.menge == 0.0 {
        f.menge = 1.0;
    }
}

fn te(t: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(t).margin(vec2(5.0, 3.0))
}
