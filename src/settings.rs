use crate::kit::*;
use crate::models::*;
use crate::render;
use crate::{App, Screen};
use egui::{pos2, vec2, Align2, Color32, Rect, Stroke, Ui};

impl App {
    /// Common look of the settings pages: back button, pale title, gear watermark.
    fn settings_frame(&mut self, ui: &mut Ui, title: &str) -> bool {
        let pal = self.pal();
        backdrop_plain(ui, &pal);
        let o = ui.max_rect().min;
        gear_watermark(ui, pos2(o.x + 72.0, ui.max_rect().bottom() - 78.0), 58.0);
        section_title(ui, o + vec2(176.0, 14.0), None, title, &pal, 30.0);
        button(ui, Rect::from_min_size(o + vec2(12.0, 13.0), vec2(82.0, 34.0)), Some(Icon::Back), "Zurück", false).clicked()
    }

    pub fn settings_screen(&mut self, ui: &mut Ui) {
        if self.settings_frame(ui, "Einstellungen") {
            self.back();
            return;
        }
        let o = ui.max_rect().min;
        let tiles: [(Icon, &str, Screen); 11] = [
            (Icon::Building, "Meine Firma", Screen::Company),
            (Icon::ListDown, "Listen", Screen::Info("Listen")),
            (Icon::TextLines, "Textbausteine", Screen::Texts),
            (Icon::Printer, "Druckvorlagen", Screen::Templates),
            (Icon::Printer, "Druck-Standards", Screen::Info("Druck-Standards")),
            (Icon::Network, "Netzwerk", Screen::Info("Netzwerk")),
            (Icon::BinderRed, "Mahnungen", Screen::DunningSettings),
            (Icon::Cashier, "Kassenbuch", Screen::Info("Kassenbuch")),
            (Icon::BinderYellow, "Ausgaben", Screen::Info("Ausgaben")),
            (Icon::People, "Mandanten", Screen::Info("Mandanten")),
            (Icon::Palette, "Styles", Screen::Styles),
        ];
        for (i, (ic, label, scr)) in tiles.iter().enumerate() {
            let r = Rect::from_min_size(o + vec2(176.0 + (i % 4) as f32 * 164.0, 73.0 + (i / 4) as f32 * 144.0), vec2(140.0, 120.0));
            let resp = ui.allocate_rect(r, egui::Sense::click());
            let p = ui.painter();
            let pal = cur();
            if pal.classic {
                let (t, b) = if resp.hovered() { (Color32::WHITE, Color32::from_rgb(214, 232, 252)) } else { (Color32::from_rgb(253, 253, 253), Color32::from_rgb(232, 232, 236)) };
                vgrad(p, r.shrink(1.0), t, b);
            } else {
                p.rect_filled(r.translate(vec2(0.0, 2.0)), 10.0, Color32::from_rgba_unmultiplied(15, 23, 42, 16));
                p.rect_filled(r, 10.0, if resp.hovered() { lerp(Color32::WHITE, pal.sel_fill, 0.5) } else { Color32::WHITE });
            }
            p.rect_stroke(r, if pal.classic { 3.0 } else { 10.0 }, Stroke::new(1.0, if resp.hovered() { pal.accent } else { navy() }));
            draw_icon(p, Rect::from_center_size(r.center() - vec2(0.0, 14.0), vec2(62.0, 62.0)), *ic);
            p.text(pos2(r.center().x, r.bottom() - 20.0), Align2::CENTER_CENTER, *label, reg(12.0), TEXT);
            if resp.clicked() {
                self.go(*scr);
            }
        }
    }

    pub fn company_screen(&mut self, ui: &mut Ui) {
        let pages = ["Firmendaten", "Mitarbeiter", "Bankverbindung", "Standard", "Nummernvergabe", "eMail", "Skonto", "Speicherorte"];
        let title = pages.get(self.company_page).copied().unwrap_or("Firmendaten");
        if self.settings_frame(ui, title) {
            self.save();
            self.back();
            return;
        }
        let o = ui.max_rect().min;
        let lr = Rect::from_min_size(o + vec2(12.0, 73.0), vec2(139.0, 27.0 * pages.len() as f32 + 2.0));
        ui.painter().rect_filled(lr, 0.0, Color32::WHITE);
        ui.painter().rect_stroke(lr, 0.0, Stroke::new(1.0, Color32::from_rgb(130, 160, 200)));
        for (i, p) in pages.iter().enumerate() {
            let r = Rect::from_min_size(lr.min + vec2(1.0, 1.0 + i as f32 * 27.0), vec2(137.0, 27.0));
            let resp = ui.allocate_rect(r, egui::Sense::click());
            if i == self.company_page {
                vgrad(ui.painter(), r, Color32::from_rgb(255, 246, 196), Color32::from_rgb(252, 230, 150));
            } else if resp.hovered() {
                ui.painter().rect_filled(r, 0.0, Color32::from_rgb(255, 246, 196));
            }
            ui.painter().line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, Color32::from_rgb(222, 222, 222)));
            ui.painter().text(r.left_center() + vec2(7.0, 0.0), Align2::LEFT_CENTER, *p, reg(12.5), TEXT);
            if resp.clicked() {
                self.company_page = i;
            }
        }
        let mut changed = false;
        let fx = o.x + 276.0;
        let mut y = o.y + 76.0;
        let row = |ui: &mut Ui, y: &mut f32, label: &str, v: &mut String| -> bool {
            label_at(ui, pos2(o.x + 176.0, *y + 10.0), label);
            let c = ui.put(Rect::from_min_size(pos2(fx, *y), vec2(199.0, 21.0)), egui::TextEdit::singleline(v).margin(vec2(4.0, 2.0))).changed();
            *y += 26.0;
            c
        };
        let c = &mut self.db.company;
        match self.company_page {
            0 => {
                changed |= row(ui, &mut y, "Anrede", &mut c.anrede);
                changed |= row(ui, &mut y, "Firmenname", &mut c.firmenname);
                changed |= row(ui, &mut y, "Vorname", &mut c.vorname);
                changed |= row(ui, &mut y, "Nachname", &mut c.nachname);
                changed |= row(ui, &mut y, "Adresse", &mut c.adresse);
                label_at(ui, pos2(o.x + 176.0, y + 10.0), "PLZ & Ort");
                changed |= ui.put(Rect::from_min_size(pos2(fx, y), vec2(40.0, 21.0)), egui::TextEdit::singleline(&mut c.plz).margin(vec2(3.0, 2.0))).changed();
                changed |= ui.put(Rect::from_min_size(pos2(fx + 45.0, y), vec2(154.0, 21.0)), egui::TextEdit::singleline(&mut c.ort).margin(vec2(4.0, 2.0))).changed();
                y += 26.0;
                changed |= row(ui, &mut y, "Land", &mut c.land);
                changed |= row(ui, &mut y, "Telefon", &mut c.telefon);
                changed |= row(ui, &mut y, "Fax", &mut c.fax);
                changed |= row(ui, &mut y, "eMail", &mut c.email);
                changed |= row(ui, &mut y, "Homepage", &mut c.homepage);
                changed |= row(ui, &mut y, "Firmenbuch Nr.", &mut c.firmenbuch);
                changed |= row(ui, &mut y, "UID Nummer", &mut c.uid);
                changed |= row(ui, &mut y, "Steuernummer", &mut c.steuernummer);
                // logo box
                label_at(ui, o + vec2(496.0, 87.0), "Logo");
                let lb = Rect::from_min_size(o + vec2(496.0, 99.0), vec2(199.0, 155.0));
                ui.painter().rect_filled(lb, 5.0, Color32::from_rgba_unmultiplied(255, 255, 255, 50));
                ui.painter().rect_stroke(lb, 5.0, Stroke::new(1.0, Color32::WHITE));
                let inner = lb.shrink(18.0);
                ui.painter().rect_filled(inner, 0.0, Color32::WHITE);
                if let Some(t) = &self.logo_tex {
                    let sz = t.size_vec2();
                    let k = (inner.width() / sz.x).min(inner.height() / sz.y);
                    ui.painter().image(t.id(), Rect::from_center_size(inner.center(), sz * k), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                } else {
                    render::logo_placeholder(ui.painter(), inner.shrink(8.0), &c.firmenname);
                }
                let xr = Rect::from_min_size(o + vec2(704.0, 103.0), vec2(18.0, 18.0));
                let xresp = ui.allocate_rect(xr, egui::Sense::click()).on_hover_text("Logo entfernen");
                ui.painter().line_segment([xr.left_top(), xr.right_bottom()], Stroke::new(3.5, Color32::from_rgb(210, 40, 36)));
                ui.painter().line_segment([xr.right_top(), xr.left_bottom()], Stroke::new(3.5, Color32::from_rgb(210, 40, 36)));
                if xresp.clicked() {
                    c.logo_path.clear();
                    self.logo_input.clear();
                    changed = true;
                }
                label_at(ui, o + vec2(496.0, 272.0), "Bilddatei (PNG/JPG) – Pfad:");
                ui.put(Rect::from_min_size(o + vec2(496.0, 284.0), vec2(199.0, 21.0)), egui::TextEdit::singleline(&mut self.logo_input).hint_text("C:\\…\\logo.png"));
                if button(ui, Rect::from_min_size(o + vec2(496.0, 310.0), vec2(90.0, 26.0)), None, "Übernehmen", false).clicked() {
                    let pth = self.logo_input.trim().trim_matches('"').to_string();
                    if std::path::Path::new(&pth).exists() {
                        c.logo_path = crate::store_path(std::path::Path::new(&pth));
                        changed = true;
                    } else {
                        let ctx = ui.ctx().clone();
                        self.toast(&ctx, "Datei nicht gefunden");
                    }
                }
            }
            1 => {
                label_at(ui, o + vec2(176.0, 86.0), "Name");
                label_at(ui, o + vec2(420.0, 86.0), "Provision %");
                let mut remove = None;
                for (i, m) in c.mitarbeiter.iter_mut().enumerate() {
                    let yy = o.y + 100.0 + i as f32 * 28.0;
                    changed |= ui.put(Rect::from_min_size(pos2(o.x + 176.0, yy), vec2(230.0, 22.0)), egui::TextEdit::singleline(&mut m.name)).changed();
                    changed |= ui.put(Rect::from_min_size(pos2(o.x + 420.0, yy), vec2(70.0, 22.0)), egui::DragValue::new(&mut m.provision).range(0.0..=100.0).speed(0.1)).changed();
                    if ui.put(Rect::from_min_size(pos2(o.x + 500.0, yy), vec2(26.0, 22.0)), egui::Button::new("✖")).clicked() {
                        remove = Some(i);
                    }
                }
                if let Some(i) = remove {
                    c.mitarbeiter.remove(i);
                    changed = true;
                }
                let yy = o.y + 104.0 + c.mitarbeiter.len() as f32 * 28.0;
                if button(ui, Rect::from_min_size(pos2(o.x + 176.0, yy), vec2(160.0, 28.0)), Some(Icon::Plus), "Mitarbeiter", false).clicked() {
                    c.mitarbeiter.push(Employee { name: "Neuer Mitarbeiter".into(), provision: 0.0 });
                    changed = true;
                }
            }
            2 => {
                changed |= row(ui, &mut y, "Bank", &mut c.bank);
                changed |= row(ui, &mut y, "Inhaber", &mut c.inhaber);
                changed |= row(ui, &mut y, "IBAN", &mut c.iban);
                changed |= row(ui, &mut y, "BIC", &mut c.bic);
            }
            3 => {
                label_at(ui, pos2(o.x + 176.0, y + 10.0), "MwSt %");
                changed |= ui.put(Rect::from_min_size(pos2(fx, y), vec2(80.0, 21.0)), egui::DragValue::new(&mut c.std_mwst).range(0.0..=100.0)).changed();
                y += 26.0;
                label_at(ui, pos2(o.x + 176.0, y + 10.0), "Zahlungsziel");
                changed |= ui.put(Rect::from_min_size(pos2(fx, y), vec2(80.0, 21.0)), egui::DragValue::new(&mut c.std_zahlungsziel).range(0..=365).suffix(" Tage")).changed();
                y += 26.0;
                changed |= row(ui, &mut y, "Einheit", &mut c.std_einheit);
                label_at(ui, pos2(o.x + 176.0, y + 10.0), "Kontenrahmen");
                {
                    #[allow(deprecated)]
                    let mut cu = ui.child_ui(Rect::from_min_size(pos2(fx, y), vec2(200.0, 22.0)), egui::Layout::left_to_right(egui::Align::Center), None);
                    let mut skr = c.kontenrahmen.min(1);
                    egui::ComboBox::from_id_salt("std_skr").width(196.0).selected_text(crate::konten::NAMES[skr as usize]).show_ui(&mut cu, |ui| {
                        ui.selectable_value(&mut skr, 0, "SKR 03 (Prozessgliederung)");
                        ui.selectable_value(&mut skr, 1, "SKR 04 (Abschlussgliederung)");
                    });
                    if skr != c.kontenrahmen {
                        c.kontenrahmen = skr;
                        changed = true;
                    }
                }
                label_at(ui, pos2(fx + 210.0, y + 10.0), "Konten für Kasse und FiBu-Export");
                y += 26.0;
                label_at(ui, pos2(o.x + 176.0, y + 10.0), "Zahlungs-");
                label_at(ui, pos2(o.x + 176.0, y + 26.0), "bedingungen");
                changed |= ui.put(Rect::from_min_size(pos2(fx, y), vec2(400.0, 120.0)), egui::TextEdit::multiline(&mut c.std_zahlungsbedingungen)).changed();
                y += 130.0;
                label_at(ui, pos2(fx, y + 10.0), "Hinweis: Die Konten des Kontenrahmens sind Vorschläge – bitte mit der Steuerberatung abstimmen.");
                label_at(ui, pos2(fx, y + 28.0), "Bereits gebuchte Kassenbuchungen behalten ihre Kontonummer.");
            }
            4 => {
                // like the original: heading text + running number per document type;
                // the year in the text follows the current date automatically
                let year = chrono::Datelike::year(&today());
                let ys = year.to_string();
                let mut yy = o.y + 76.0;
                for t in DocType::ALL.iter() {
                    label_at(ui, pos2(o.x + 176.0, yy + 8.0), &format!("Betreff Text für {}", t.name()));
                    label_at(ui, pos2(o.x + 386.0, yy + 8.0), "Fortlaufende Nummer");
                    let key = egui::Id::new(("betreff_text", t.name()));
                    let tmpl = match c.betreff_vorlage.get(t.name()) {
                        Some(v) if !v.trim().is_empty() => v.clone(),
                        _ => default_betreff_template(*t).to_string(),
                    };
                    let mut shown: String = ui.data_mut(|d| d.get_temp::<String>(key)).unwrap_or_else(|| tmpl.replace("{Jahr}", &ys));
                    let r = ui.put(Rect::from_min_size(pos2(o.x + 176.0, yy + 18.0), vec2(200.0, 22.0)), egui::TextEdit::singleline(&mut shown).margin(vec2(4.0, 2.0)));
                    if r.changed() {
                        // the current year typed in the text is kept as "year placeholder"
                        c.betreff_vorlage.insert(t.name().into(), shown.replace(&ys, "{Jahr}"));
                        changed = true;
                    }
                    if r.has_focus() {
                        ui.data_mut(|d| d.insert_temp(key, shown));
                    } else {
                        ui.data_mut(|d| d.remove::<String>(key));
                    }
                    let used = self.db.documents.iter().filter(|d| d.typ == *t).map(|d| d.nummer).max().unwrap_or(0);
                    let mut v = c.naechste_nummer.get(t.name()).copied().unwrap_or(1).max(used + 1);
                    let nr = ui.put(
                        Rect::from_min_size(pos2(o.x + 386.0, yy + 18.0), vec2(70.0, 22.0)),
                        egui::DragValue::new(&mut v).range((used + 1)..=999999).custom_formatter(|n, _| format!("{:04}", n as u64)),
                    );
                    if nr.changed() {
                        c.naechste_nummer.insert(t.name().into(), v);
                        changed = true;
                    }
                    nr.on_hover_text(format!("Nächste freie Nummer (zuletzt vergeben: {:04})", used));
                    let tm = c.betreff_vorlage.get(t.name()).filter(|v| !v.trim().is_empty()).cloned().unwrap_or_else(|| default_betreff_template(*t).to_string());
                    ui.painter().text(pos2(o.x + 470.0, yy + 29.0), Align2::LEFT_CENTER, format!("→ {}{:04}", tm.replace("{Jahr}", &ys), v), reg(12.5), Color32::from_rgb(90, 100, 115));
                    yy += 49.0;
                }
                label_at(ui, pos2(o.x + 176.0, yy + 10.0), "Die Jahreszahl im Betreff stellt sich zum Jahreswechsel automatisch um,");
                label_at(ui, pos2(o.x + 176.0, yy + 28.0), "die Nummern laufen über die Jahre fortlaufend weiter.");
            }
            5 => {
                crate::mail::ensure_signatures(c);
                let x0 = o.x + 176.0;
                let y0 = o.y + 76.0;
                let chk = |ui: &mut Ui, r: Rect, v: &mut bool, t: &str| -> bool {
                    let mut cu = ui.child_ui(r, egui::Layout::left_to_right(egui::Align::Center), None);
                    cu.checkbox(v, t).changed()
                };
                changed |= chk(ui, Rect::from_min_size(pos2(x0, y0), vec2(300.0, 22.0)), &mut c.mail_eigen, "E-Mails direkt aus Rechnungswerk versenden");
                changed |= chk(ui, Rect::from_min_size(pos2(x0, y0 + 25.0), vec2(300.0, 22.0)), &mut c.mail_kopie, "Automatisch Kopie an mich senden");
                let field = |ui: &mut Ui, x: f32, y: f32, w: f32, label: &str, lx: f32, v: &mut String, pw: bool| -> bool {
                    label_at(ui, pos2(lx, y + 10.0), label);
                    ui.put(Rect::from_min_size(pos2(x, y), vec2(w, 21.0)), egui::TextEdit::singleline(v).password(pw).margin(vec2(4.0, 2.0))).changed()
                };
                changed |= field(ui, x0 + 80.0, y0 + 66.0, 160.0, "Ihr Name", x0, &mut c.mail_name, false);
                changed |= field(ui, x0 + 80.0, y0 + 90.0, 160.0, "eMail-Adresse", x0, &mut c.mail_adresse, false);
                let rx0 = x0 + 266.0;
                changed |= field(ui, rx0 + 92.0, y0 + 16.0, 160.0, "SMTP-Server", rx0, &mut c.smtp_server, false);
                changed |= field(ui, rx0 + 92.0, y0 + 41.0, 160.0, "Benutzername", rx0, &mut c.smtp_user, false);
                let mut pw = crate::mail::reveal(&c.smtp_pass);
                if field(ui, rx0 + 92.0, y0 + 66.0, 160.0, "Kennwort", rx0, &mut pw, true) {
                    c.smtp_pass = crate::mail::hide(&pw);
                    changed = true;
                }
                label_at(ui, pos2(rx0, y0 + 100.0), "Port");
                changed |= ui.put(Rect::from_min_size(pos2(rx0 + 92.0, y0 + 90.0), vec2(50.0, 21.0)), egui::DragValue::new(&mut c.smtp_port).range(1..=65535)).changed();
                changed |= chk(ui, Rect::from_min_size(pos2(rx0 + 200.0, y0 + 90.0), vec2(60.0, 22.0)), &mut c.smtp_ssl, "SSL");
                let mail_addr = if c.mail_adresse.trim().is_empty() { c.email.clone() } else { c.mail_adresse.clone() };
                if c.mail_adresse.trim().is_empty() && !c.email.trim().is_empty() {
                    ui.painter().text(pos2(x0 + 84.0, y0 + 122.0), Align2::LEFT_CENTER, format!("leer = {}", mail_addr), reg(11.0), Color32::from_rgb(110, 120, 135));
                }
                let busy = self.mail_busy;
                let tr = Rect::from_min_size(pos2(rx0 + 266.0, y0 + 10.0), vec2(124.0, 96.0));
                let mut test = false;
                if button(ui, tr, Some(Icon::Check), if busy { "Bitte\nwarten …" } else { "Verbindung\ntesten" }, false).clicked() && !busy {
                    test = true;
                }
                ui.painter().text(pos2(rx0, y0 + 136.0), Align2::LEFT_CENTER, "Port 587 + SSL = STARTTLS · Port 465 + SSL = SSL/TLS", reg(11.0), Color32::from_rgb(110, 120, 135));

                // signatures
                let sy = y0 + 160.0;
                let c = &mut self.db.company;
                label_at(ui, pos2(x0, sy + 10.0), "Signatur");
                let cur = c.signaturen.iter().position(|s| s.name == c.signatur).unwrap_or(0);
                let mut name = c.signaturen[cur].name.clone();
                if ui.put(Rect::from_min_size(pos2(x0 + 80.0, sy), vec2(160.0, 21.0)), egui::TextEdit::singleline(&mut name).margin(vec2(4.0, 2.0))).changed() && !name.trim().is_empty() {
                    c.signaturen[cur].name = name.clone();
                    c.signatur = name;
                    changed = true;
                }
                if button_sized(ui, Rect::from_min_size(pos2(x0 + 246.0, sy - 1.0), vec2(26.0, 23.0)), Some(Icon::Plus), "", 11.0).on_hover_text("Neue Signatur").clicked() {
                    let mut n = 2;
                    while c.signaturen.iter().any(|s| s.name == format!("Signatur {}", n)) {
                        n += 1;
                    }
                    let nm = format!("Signatur {}", n);
                    c.signaturen.push(Signature { name: nm.clone(), text: crate::mail::default_signature(c) });
                    c.signatur = nm;
                    changed = true;
                }
                label_at(ui, pos2(x0, sy + 35.0), "Auswählen");
                {
                    let mut sel = c.signatur.clone();
                    let mut cu = ui.child_ui(Rect::from_min_size(pos2(x0 + 80.0, sy + 25.0), vec2(160.0, 22.0)), egui::Layout::left_to_right(egui::Align::Center), None);
                    egui::ComboBox::from_id_salt("sig_sel").width(156.0).selected_text(sel.clone()).show_ui(&mut cu, |ui| {
                        for s in &c.signaturen {
                            ui.selectable_value(&mut sel, s.name.clone(), s.name.clone());
                        }
                    });
                    if sel != c.signatur {
                        c.signatur = sel;
                        changed = true;
                    }
                }
                if button_sized(ui, Rect::from_min_size(pos2(x0 + 246.0, sy + 24.0), vec2(26.0, 23.0)), Some(Icon::Cancel), "", 11.0).on_hover_text("Signatur löschen").clicked() && c.signaturen.len() > 1 {
                    let cur = c.signaturen.iter().position(|s| s.name == c.signatur).unwrap_or(0);
                    c.signaturen.remove(cur);
                    c.signatur = c.signaturen[0].name.clone();
                    changed = true;
                }
                let cur = c.signaturen.iter().position(|s| s.name == c.signatur).unwrap_or(0);
                let bottom = ui.max_rect().bottom();
                let tb = Rect::from_min_max(pos2(x0 + 11.0, sy + 54.0), pos2(x0 + 686.0, (sy + 190.0).min(bottom - 230.0).max(sy + 120.0)));
                changed |= ui.put(tb, egui::TextEdit::multiline(&mut c.signaturen[cur].text).margin(vec2(6.0, 4.0))).changed();

                // message template
                let my = tb.bottom() + 14.0;
                label_at(ui, pos2(x0, my + 10.0), "Betreff");
                changed |= ui.put(Rect::from_min_size(pos2(x0 + 80.0, my), vec2(400.0, 21.0)), egui::TextEdit::singleline(&mut c.mail_betreff).margin(vec2(4.0, 2.0))).changed();
                label_at(ui, pos2(x0, my + 36.0), "Nachricht");
                let mr = Rect::from_min_max(pos2(x0 + 80.0, my + 26.0), pos2(x0 + 686.0, (my + 130.0).min(bottom - 60.0)));
                changed |= ui.put(mr, egui::TextEdit::multiline(&mut c.mail_text).margin(vec2(6.0, 4.0))).changed();
                ui.painter().text(pos2(x0 + 80.0, mr.bottom() + 12.0), Align2::LEFT_CENTER, "Platzhalter: {Dokument} {Nummer} {Betreff} – die gewählte Signatur wird unten angefügt.", reg(11.0), Color32::from_rgb(110, 120, 135));
                if button(ui, Rect::from_min_size(pos2(x0 + 590.0, mr.bottom() + 6.0), vec2(96.0, 34.0)), Some(Icon::Save), "Speichern", false).clicked() {
                    changed = true;
                    let ctx = ui.ctx().clone();
                    self.toast(&ctx, "E-Mail-Einstellungen gespeichert");
                }
                if test {
                    let ctx = ui.ctx().clone();
                    self.save();
                    self.test_mail_connection(&ctx);
                }
            }
            6 => {
                label_at(ui, pos2(o.x + 176.0, y + 10.0), "Skonto %");
                changed |= ui.put(Rect::from_min_size(pos2(fx, y), vec2(80.0, 21.0)), egui::DragValue::new(&mut c.skonto_prozent).range(0.0..=20.0).speed(0.1)).changed();
                y += 26.0;
                label_at(ui, pos2(o.x + 176.0, y + 10.0), "innerhalb");
                changed |= ui.put(Rect::from_min_size(pos2(fx, y), vec2(80.0, 21.0)), egui::DragValue::new(&mut c.skonto_tage).range(0..=90).suffix(" Tage")).changed();
            }
            _ => {
                let ctx = ui.ctx().clone();
                let std = crate::output_dir();
                label_at(ui, pos2(o.x + 176.0, y + 10.0), "Hier legen Sie fest, wohin PDF- und XML-Dateien der Dokumente gespeichert werden.");
                label_at(ui, pos2(o.x + 176.0, y + 28.0), &format!("Feld leer lassen = Standardordner {}", std.display()));
                y += 54.0;
                let mut msg: Option<String> = None;
                for t in [DocType::Rechnung, DocType::Angebot, DocType::Lieferschein] {
                    label_at(ui, pos2(o.x + 176.0, y + 11.0), t.plural());
                    let mut v = c.ablage.get(t.name()).cloned().unwrap_or_default();
                    if ui.put(Rect::from_min_size(pos2(o.x + 276.0, y), vec2(420.0, 22.0)), egui::TextEdit::singleline(&mut v).margin(vec2(4.0, 2.0))).changed() {
                        c.ablage.insert(t.name().into(), v.clone());
                        changed = true;
                    }
                    if button(ui, Rect::from_min_size(pos2(o.x + 704.0, y - 2.0), vec2(130.0, 26.0)), Some(Icon::Folder), "Ordner wählen", false).clicked() {
                        let start = if v.trim().is_empty() { std.clone() } else { crate::resolve_path(&v) };
                        let _ = std::fs::create_dir_all(&start);
                        if let Some(dir) = rfd::FileDialog::new().set_title(format!("Speicherort für {}", t.plural())).set_directory(&start).pick_folder() {
                            c.ablage.insert(t.name().into(), crate::store_path(&dir));
                            changed = true;
                        }
                    }
                    if button(ui, Rect::from_min_size(pos2(o.x + 840.0, y - 2.0), vec2(80.0, 26.0)), None, "Öffnen", false).clicked() {
                        let d = if v.trim().is_empty() { std.clone() } else { crate::resolve_path(&v) };
                        if std::fs::create_dir_all(&d).is_ok() {
                            crate::open_path(&d);
                        } else {
                            msg = Some(format!("Ordner kann nicht angelegt werden: {}", d.display()));
                        }
                    }
                    if !v.trim().is_empty() && !std::path::Path::new(v.trim()).is_absolute() {
                        label_at(ui, pos2(o.x + 276.0, y + 34.0), &format!("= {}   (relativ zum Programmordner)", crate::resolve_path(&v).display()));
                        y += 18.0;
                    }
                    y += 40.0;
                }
                y += 10.0;
                section_title(ui, pos2(o.x + 176.0, y), None, "Portable Version (USB-Stick)", &self.pal(), 22.0);
                y += 40.0;
                if crate::portable() {
                    label_at(ui, pos2(o.x + 176.0, y), &format!("Aktiv: Daten und Dokumente liegen im Programmordner {}", crate::exe_dir().display()));
                    label_at(ui, pos2(o.x + 176.0, y + 18.0), "Ordner innerhalb des Programmordners werden relativ gespeichert – ein anderer Laufwerksbuchstabe stört nicht.");
                } else {
                    label_at(ui, pos2(o.x + 176.0, y), "Kopieren Sie das Programm auf den Stick und starten Sie es dort. Mit dem Knopf unten werden Ihre Daten");
                    label_at(ui, pos2(o.x + 176.0, y + 18.0), "in den Programmordner übernommen; danach arbeitet diese Kopie ohne Spuren auf dem PC.");
                    if button(ui, Rect::from_min_size(pos2(o.x + 176.0, y + 36.0), vec2(300.0, 32.0)), Some(Icon::Save), "Daten in den Programmordner legen", false).clicked() {
                        let dir = crate::exe_dir().join("Daten");
                        let ok = std::fs::create_dir_all(&dir).is_ok()
                            && serde_json::to_string_pretty(&self.db).ok().map(|j| std::fs::write(dir.join("daten.json"), j).is_ok()).unwrap_or(false)
                            && std::fs::write(crate::exe_dir().join("portable.txt"), "Diese Kopie von Rechnungswerk speichert alle Daten im Ordner \"Daten\" neben dem Programm.\r\n").is_ok();
                        msg = Some(if ok { "Fertig – bitte das Programm neu starten, dann läuft es portabel.".into() } else { "Der Programmordner ist schreibgeschützt.".into() });
                    }
                }
                if let Some(m) = msg {
                    self.toast(&ctx, m);
                }
            }
        }
        if changed {
            self.save();
        }
    }

    pub fn templates_screen(&mut self, ui: &mut Ui) {
        if self.settings_frame(ui, "Meine Druckvorlagen") {
            self.back();
            return;
        }
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let o = full.min;
        let sel_key = egui::Id::new("tmpl_sel");
        let mut sel: usize = ui.data(|d| d.get_temp(sel_key)).unwrap_or(3);
        let lr = Rect::from_min_size(o + vec2(12.0, 104.0), vec2(199.0, 27.0 * 6.0 + 2.0));
        ui.painter().rect_filled(lr, 0.0, Color32::WHITE);
        ui.painter().rect_stroke(lr, 0.0, Stroke::new(1.0, Color32::from_rgb(130, 160, 200)));
        for (i, t) in DocType::ALL.iter().enumerate() {
            let r = Rect::from_min_size(lr.min + vec2(1.0, 1.0 + i as f32 * 27.0), vec2(197.0, 27.0));
            let resp = ui.allocate_rect(r, egui::Sense::click());
            if i == sel {
                vgrad(ui.painter(), r, Color32::from_rgb(255, 246, 196), Color32::from_rgb(252, 230, 150));
            } else if resp.hovered() {
                ui.painter().rect_filled(r, 0.0, Color32::from_rgb(255, 246, 196));
            }
            ui.painter().text(r.left_center() + vec2(7.0, 0.0), Align2::LEFT_CENTER, format!("{}-Vorlage", t.name()), reg(12.5), TEXT);
            if resp.clicked() {
                sel = i;
            }
        }
        ui.data_mut(|d| d.insert_temp(sel_key, sel));
        if button(ui, Rect::from_min_size(o + vec2(117.0, 280.0), vec2(94.0, 24.0)), Some(Icon::Pencil), "Bearbeiten", false).clicked() {
            self.company_page = 0;
            self.go(Screen::Company);
        }
        label_at(ui, o + vec2(12.0, 330.0), "Kopf, Fuß und Bankdaten");
        label_at(ui, o + vec2(12.0, 348.0), "kommen aus \"Meine Firma\".");

        // sample document with placeholders
        let t = DocType::ALL[sel];
        let mut doc = self.db.new_document(t);
        doc.betreff = "Betreff".into();
        doc.referenz = "Referenz".into();
        doc.leistungszeitraum = "Leistungszeitraum".into();
        doc.bearbeiter = "Bearbeiter".into();
        doc.adresse = Address { anrede: "Kunde.Anrede".into(), firma: "Kunde.Firma".into(), name: "Kunde.Kontaktperson".into(), strasse: "Kunde.Adresse".into(), plz: "Kunde.Plz".into(), ort: "Kunde.Ort".into(), land: String::new() };
        doc.vortext = "Vortext".into();
        doc.zahlungsbedingungen = "Zahlungsbedingungen".into();
        doc.schlusstext = "Schlusstext".into();
        doc.positionen = vec![Position { artikel_nr: "Art.-Nr.".into(), text: "Artikelname".into(), beschreibung: "Artikelbeschreibung".into(), menge: 2.0, einheit: "Einheit".into(), preis: 100.0, mwst: self.db.company.std_mwst, rabatt: 0.0, kapitel: "Kapitelname".into(), unterkapitel: "Unterkapitel".into(), ..Default::default() }];
        let pages = render::layout(&doc, &self.db.company, &render::Opts { logo: true, summe: true, template: true });

        let view = Rect::from_min_max(o + vec2(218.0, 104.0), pos2(full.right() - 90.0, full.bottom() - 14.0));
        ui.painter().rect_filled(view, 0.0, Color32::from_rgb(238, 238, 240));
        ui.painter().rect_stroke(view, 0.0, Stroke::new(1.0, Color32::from_rgb(180, 190, 210)));
        let ph = view.height() - 40.0;
        let pw = (ph * render::PAGE_W / render::PAGE_H).min(view.width() - 20.0);
        let ph = pw * render::PAGE_H / render::PAGE_W;
        let page = Rect::from_min_size(pos2(view.center().x - pw / 2.0, view.top() + 20.0), vec2(pw, ph));
        ui.painter().rect_stroke(page.expand(3.0), 2.0, Stroke::new(2.0, Color32::from_rgb(120, 180, 240)));
        render::paint_page(&ui.painter().with_clip_rect(view), page, &pages[0], self.logo_tex.as_ref(), &self.db.company.firmenname);

        let acts = [(Icon::Printer, "Probedruck"), (Icon::Pdf, "Als PDF"), (Icon::Excel, ""), (Icon::Mail, ""), (Icon::Pencil, "Bearbeiten")];
        for (i, (ic, tip)) in acts.iter().enumerate() {
            let r = Rect::from_min_size(pos2(full.right() - 70.0, o.y + 104.0 + i as f32 * 50.0), vec2(50.0, 44.0));
            let mut resp = button(ui, r, Some(*ic), "", false);
            if !tip.is_empty() {
                resp = resp.on_hover_text(*tip);
            }
            if resp.clicked() {
                match i {
                    0 | 1 => {
                        let p = crate::output_dir().join(format!("{}-Vorlage.pdf", t.name()));
                        if std::fs::write(&p, render::pdf(&pages, self.logo_img.as_ref(), &self.db.company.firmenname)).is_ok() {
                            crate::open_path(&p);
                        }
                    }
                    4 => {
                        self.company_page = 0;
                        self.go(Screen::Company);
                    }
                    _ => self.toast(&ctx, "In der Vorlage nicht nötig – direkt im Dokument verfügbar"),
                }
            }
        }
    }

    pub fn texts_screen(&mut self, ui: &mut Ui) {
        if self.settings_frame(ui, "Textbausteine") {
            self.save();
            self.back();
            return;
        }
        let o = ui.max_rect().min;
        if button(ui, Rect::from_min_size(o + vec2(176.0, 70.0), vec2(80.0, 28.0)), Some(Icon::Plus), "Neu", false).clicked() {
            self.db.textblocks.push(TextBlock { titel: "Neuer Baustein".into(), text: String::new() });
            self.text_sel = self.db.textblocks.len() - 1;
            self.save();
        }
        if button(ui, Rect::from_min_size(o + vec2(262.0, 70.0), vec2(96.0, 28.0)), Some(Icon::Trash), "Löschen", false).clicked() && self.text_sel < self.db.textblocks.len() {
            self.db.textblocks.remove(self.text_sel);
            self.text_sel = self.text_sel.saturating_sub(1);
            self.save();
        }
        let lr = Rect::from_min_size(o + vec2(176.0, 106.0), vec2(220.0, 27.0 * self.db.textblocks.len().max(1) as f32 + 2.0));
        ui.painter().rect_filled(lr, 0.0, Color32::WHITE);
        ui.painter().rect_stroke(lr, 0.0, Stroke::new(1.0, Color32::from_rgb(130, 160, 200)));
        for i in 0..self.db.textblocks.len() {
            let r = Rect::from_min_size(lr.min + vec2(1.0, 1.0 + i as f32 * 27.0), vec2(218.0, 27.0));
            let resp = ui.allocate_rect(r, egui::Sense::click());
            if i == self.text_sel {
                vgrad(ui.painter(), r, Color32::from_rgb(255, 246, 196), Color32::from_rgb(252, 230, 150));
            }
            ui.painter().text(r.left_center() + vec2(7.0, 0.0), Align2::LEFT_CENTER, &self.db.textblocks[i].titel, reg(12.5), TEXT);
            if resp.clicked() {
                self.text_sel = i;
            }
        }
        if let Some(tb) = self.db.textblocks.get_mut(self.text_sel) {
            label_at(ui, o + vec2(416.0, 116.0), "Titel");
            let a = ui.put(Rect::from_min_size(o + vec2(460.0, 106.0), vec2(360.0, 22.0)), egui::TextEdit::singleline(&mut tb.titel)).changed();
            label_at(ui, o + vec2(416.0, 146.0), "Text");
            let b = ui.put(Rect::from_min_size(o + vec2(460.0, 136.0), vec2(360.0, 200.0)), egui::TextEdit::multiline(&mut tb.text)).changed();
            if a || b {
                self.save();
            }
        }
    }

    pub fn dunning_settings_screen(&mut self, ui: &mut Ui) {
        if self.settings_frame(ui, "Mahnungen") {
            self.save();
            self.back();
            return;
        }
        let o = ui.max_rect().min;
        let mut changed = false;
        for i in 0..3 {
            let y = o.y + 80.0 + i as f32 * 140.0;
            let t = if i == 0 { "Stufe 1 – Zahlungserinnerung".to_string() } else { format!("Stufe {} – {}. Mahnung", i + 1, i) };
            ui.painter().text(pos2(o.x + 176.0, y), Align2::LEFT_TOP, t, bold(14.0), TEXT);
            label_at(ui, pos2(o.x + 176.0, y + 34.0), "Gebühr €");
            changed |= ui.put(Rect::from_min_size(pos2(o.x + 250.0, y + 23.0), vec2(80.0, 22.0)), egui::DragValue::new(&mut self.db.mahngebuehr[i]).range(0.0..=1000.0).speed(0.5).fixed_decimals(2)).changed();
            changed |= ui.put(Rect::from_min_size(pos2(o.x + 350.0, y + 23.0), vec2(460.0, 80.0)), egui::TextEdit::multiline(&mut self.db.mahntexte[i])).changed();
        }
        if changed {
            self.save();
        }
    }

    pub fn styles_screen(&mut self, ui: &mut Ui) {
        if self.settings_frame(ui, "Styles") {
            self.back();
            return;
        }
        let o = ui.max_rect().min;
        for (i, name) in STYLE_NAMES.iter().enumerate() {
            let r = Rect::from_min_size(o + vec2(176.0 + i as f32 * 164.0, 73.0), vec2(140.0, 120.0));
            let resp = ui.allocate_rect(r, egui::Sense::click());
            let pal = palette(i as u8);
            vgrad(ui.painter(), r, pal.top, pal.bottom);
            vgrad(ui.painter(), Rect::from_min_size(r.min, vec2(r.width(), 26.0)), pal.bar_top, pal.bar_bottom);
            ui.painter().rect_filled(Rect::from_min_size(r.min + vec2(12.0, 40.0), vec2(56.0, 20.0)), pal.rounding, pal.btn_top);
            ui.painter().rect_stroke(Rect::from_min_size(r.min + vec2(12.0, 40.0), vec2(56.0, 20.0)), pal.rounding, Stroke::new(1.0, pal.btn_border));
            ui.painter().rect_filled(Rect::from_min_size(r.min + vec2(12.0, 70.0), vec2(116.0, 10.0)), 2.0, pal.accent);
            let chosen = self.db.style == i as u8;
            ui.painter().rect_stroke(r, 6.0, Stroke::new(if chosen { 3.0 } else { 1.0 }, if chosen { cur().accent } else { navy() }));
            ui.painter().text(pos2(r.center().x, r.bottom() + 14.0), Align2::CENTER_CENTER, *name, reg(12.5), TEXT);
            if resp.clicked() {
                self.db.style = i as u8;
                self.save();
            }
        }
    }

    pub fn info_screen(&mut self, ui: &mut Ui, title: &'static str) {
        if self.settings_frame(ui, title) {
            self.save();
            self.back();
            return;
        }
        let o = ui.max_rect().min;
        let at = |y: f32| o + vec2(176.0, y);
        match title {
            "Listen" => {
                label_at(ui, at(90.0), "Einheiten, die bei neuen Artikeln und freien Positionen vorgeschlagen werden:");
                ui.put(Rect::from_min_size(at(104.0), vec2(200.0, 22.0)), egui::TextEdit::singleline(&mut self.db.company.std_einheit));
                label_at(ui, at(150.0), "Listen lassen sich durch Klick auf eine Spaltenüberschrift sortieren.");
                label_at(ui, at(170.0), "Jede Liste kann als CSV-Tabelle (Excel) exportiert werden.");
            }
            "Druck-Standards" => {
                label_at(ui, at(90.0), "Gedruckt wird über PDF: Das Dokument wird gespeichert und im PDF-Programm geöffnet.");
                label_at(ui, at(110.0), &format!("Ablageordner: {}", crate::output_dir().display()));
                if button(ui, Rect::from_min_size(at(130.0), vec2(160.0, 30.0)), Some(Icon::Folder), "Ordner öffnen", false).clicked() {
                    crate::open_path(&crate::output_dir());
                }
            }
            "Netzwerk" => {
                label_at(ui, at(90.0), "Alle Daten liegen in einer Datei auf diesem Computer:");
                label_at(ui, at(110.0), &self.data_path.display().to_string());
                label_at(ui, at(140.0), "Ein gemeinsamer Netzwerkbetrieb mit mehreren Arbeitsplätzen ist in dieser Version nicht enthalten.");
                if button(ui, Rect::from_min_size(at(160.0), vec2(160.0, 30.0)), Some(Icon::Folder), "Datenordner öffnen", false).clicked() {
                    if let Some(d) = self.data_path.parent() {
                        crate::open_path(d);
                    }
                }
            }
            "Kassenbuch" => {
                label_at(ui, at(90.0), "Anfangsbestand der Kasse (€):");
                if ui.put(Rect::from_min_size(at(104.0), vec2(120.0, 22.0)), egui::DragValue::new(&mut self.db.kasse_anfang).speed(1.0).fixed_decimals(2)).changed() {
                    self.save();
                }
            }
            "Ausgaben" => {
                let mut cats: Vec<String> = self.db.expenses.iter().map(|e| e.kategorie.clone()).filter(|k| !k.is_empty()).collect();
                cats.sort();
                cats.dedup();
                label_at(ui, at(90.0), "Verwendete Kategorien (frei eintragbar beim Erfassen):");
                for (i, c) in cats.iter().enumerate() {
                    label_at(ui, at(114.0 + i as f32 * 18.0), &format!("• {}", c));
                }
            }
            _ => {
                label_at(ui, at(90.0), "In dieser Version wird eine Firma (ein Mandant) verwaltet.");
                label_at(ui, at(110.0), &format!("Aktive Firma: {}", self.db.company.firmenname));
            }
        }
    }
}

/// Background for settings pages: gradient without the tool bar.
pub fn backdrop_plain(ui: &Ui, pal: &Palette) {
    let full = ui.max_rect();
    vgrad(ui.painter(), full, pal.top, pal.bottom);
}
