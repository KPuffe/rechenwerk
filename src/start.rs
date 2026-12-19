use crate::kit::*;
use crate::models::*;
use crate::{App, Confirm, Screen};
use egui::{pos2, vec2, Align2, Color32, Rect, Stroke, Ui};

impl App {
    pub fn start_screen(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        backdrop(ui, &pal);
        let o = ui.max_rect().min;
        let full = ui.max_rect();
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(x, y), vec2(w, h));

        // --- top bar
        if button(ui, at(12.0, 12.0, 100.0, 44.0), Some(Icon::Exit), "Beenden", false).clicked() {
            self.confirm = Some(("Programm beenden?".into(), Confirm::Quit));
        }
        if bar_item(ui, o + vec2(266.0, 14.0), Icon::Book, "Handbuch\nöffnen").clicked() {
            self.show_help = true;
        }
        if bar_item(ui, o + vec2(380.0, 14.0), Icon::Gear, "Einstellungen\nändern").clicked() {
            self.go(Screen::Settings);
        }
        if bar_item(ui, o + vec2(510.0, 14.0), Icon::Backup, "Daten sichern\nund wiederherstellen").clicked() {
            self.go(Screen::Backup);
        }
        if bar_item(ui, o + vec2(680.0, 14.0), Icon::Import, "Programm-\nUpdates").on_hover_text("Nach einer neueren Version suchen und das Programm aktualisieren").clicked() {
            self.upd.open = true;
        }

        // --- small buttons on the left
        if button(ui, at(12.0, 124.0, 36.0, 34.0), Some(Icon::Pencil), "", false).on_hover_text("Notizen").clicked() {
            self.show_notes = true;
        }
        if button(ui, at(12.0, 164.0, 36.0, 34.0), Some(Icon::Doc), "", false).on_hover_text("Alle Rechnungen").clicked() {
            self.doc_query.clear();
            self.go(Screen::Docs(DocType::Rechnung));
        }

        // --- Dokumente
        section_title(ui, o + vec2(264.0, 114.0), Some(Icon::Doc), "Dokumente", &pal, 29.0);
        for (i, t) in DocType::ALL.iter().enumerate() {
            let y = 158.0 + i as f32 * 36.0;
            let has_menu = *t == DocType::Rechnung;
            let nw = if has_menu { 140.0 } else { 154.0 };
            if button(ui, at(262.0, y, nw, 32.0), Some(Icon::DocNew), t.new_label(), false).clicked() {
                self.new_doc(*t);
            }
            if has_menu {
                let r = at(402.0, y, 14.0, 32.0);
                let resp = button(ui, r, None, "", false);
                let c = r.center();
                ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(-3.5, -2.0), c + vec2(3.5, -2.0), c + vec2(0.0, 2.5)], TEXT, Stroke::NONE));
                let popup = ui.make_persistent_id("rechnung_menu");
                if resp.clicked() {
                    ui.memory_mut(|m| m.toggle_popup(popup));
                }
                egui::popup_below_widget(ui, popup, &resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                    ui.set_min_width(220.0);
                    if ui.button("Leere Rechnung").clicked() {
                        self.new_doc(DocType::Rechnung);
                    }
                    if ui.button("Rechnung aus Auftrag übernehmen …").clicked() {
                        self.go(Screen::Docs(DocType::Auftrag));
                        self.toast(ui.ctx(), "Auftrag wählen und \"Kopieren in … Rechnung\" klicken");
                    }
                    if ui.button("Rechnung aus Angebot übernehmen …").clicked() {
                        self.go(Screen::Docs(DocType::Angebot));
                        self.toast(ui.ctx(), "Angebot wählen und \"Kopieren in … Rechnung\" klicken");
                    }
                });
            }
            let fr = at(422.0, y + 1.0, 91.0, 30.0);
            let resp = field(ui, fr, &mut self.start_search[i], "Suche ...");
            let enter = resp.lost_focus() && ui.input(|inp| inp.key_pressed(egui::Key::Enter));
            if button(ui, at(519.0, y, 135.0, 32.0), Some(Icon::Search), &t.search_label(), false).clicked() || enter {
                self.doc_query = self.start_search[i].clone();
                self.doc_sel = None;
                self.go(Screen::Docs(*t));
            }
        }

        // --- Kunden
        section_title(ui, o + vec2(684.0, 114.0), Some(Icon::Person), "Kunden", &pal, 29.0);
        let resp = field(ui, at(682.0, 161.0, 187.0, 22.0), &mut self.cust_search, "Suche ...");
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if button(ui, at(875.0, 160.0, 31.0, 24.0), Some(Icon::Search), "", false).clicked() || enter {
            self.contact_query = self.cust_search.clone();
            self.go(Screen::Contacts(ContactKind::Kunde));
        }
        if button(ui, at(682.0, 188.0, 109.0, 32.0), Some(Icon::PersonNew), "Neuer Kunde", false).clicked() {
            self.new_contact(ContactKind::Kunde);
        }
        if button(ui, at(797.0, 188.0, 109.0, 32.0), Some(Icon::ListSearch), "Kundenliste", false).clicked() {
            self.contact_query.clear();
            self.go(Screen::Contacts(ContactKind::Kunde));
        }

        // --- Artikel
        section_title(ui, o + vec2(684.0, 245.0), Some(Icon::BoxIcon), "Artikel", &pal, 29.0);
        let resp = field(ui, at(682.0, 292.0, 187.0, 22.0), &mut self.art_search, "Suche ...");
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if button(ui, at(875.0, 291.0, 31.0, 24.0), Some(Icon::Search), "", false).clicked() || enter {
            self.article_query = self.art_search.clone();
            self.go(Screen::Articles);
        }
        if button(ui, at(682.0, 319.0, 109.0, 32.0), Some(Icon::BoxNew), "Neuer Artikel", false).clicked() {
            self.new_article();
        }
        if button(ui, at(797.0, 319.0, 109.0, 32.0), Some(Icon::ListSearch), "Artikelliste", false).clicked() {
            self.article_query.clear();
            self.go(Screen::Articles);
        }
        if button(ui, at(682.0, 356.0, 109.0, 32.0), Some(Icon::Supplier), "Lieferanten", false).clicked() {
            self.contact_query.clear();
            self.go(Screen::Contacts(ContactKind::Lieferant));
        }
        if button(ui, at(797.0, 356.0, 109.0, 32.0), Some(Icon::Truck), "Spediteure", false).clicked() {
            self.contact_query.clear();
            self.go(Screen::Contacts(ContactKind::Spediteur));
        }

        // --- Finanzen
        section_title(ui, o + vec2(264.0, 416.0), Some(Icon::Coin), "Finanzen", &pal, 29.0);
        let open_n = self.db.documents.iter().filter(|d| d.is_open_invoice()).count();
        let overdue_n = self.db.documents.iter().filter(|d| d.overdue()).count();
        let items: [(Icon, &str, Screen); 9] = [
            (Icon::Coins, "Offene Posten", Screen::OpenItems),
            (Icon::BinderRed, "Mahnungen", Screen::Dunning),
            (Icon::Clock, "Wiederholungen", Screen::Recurring),
            (Icon::Pie, "Umsatzstatistik", Screen::Stats),
            (Icon::Cashier, "Kassenbuch", Screen::Cashbook),
            (Icon::BinderYellow, "Ausgaben", Screen::Expenses),
            (Icon::Person, "Provisionen", Screen::Commissions),
            (Icon::Fibu, "FiBu Schnittstelle", Screen::Fibu),
            (Icon::Bank, "Bankkonto", Screen::Start),
        ];
        for (i, (ic, label, scr)) in items.iter().enumerate() {
            let x = if i % 2 == 0 { 262.0 } else { 432.0 };
            let y = 458.0 + (i / 2) as f32 * 50.0;
            let resp = button(ui, at(x, y, 154.0, 40.0), Some(*ic), label, false);
            if *ic == Icon::Bank {
                let resp = resp.on_hover_text("Kontoumsätze (CSV der Bank) importieren und in eigenem Fenster mit Rechnungen und offenen Posten abgleichen");
                if resp.clicked() {
                    let ctx = ui.ctx().clone();
                    self.open_bank(&ctx);
                }
            } else if resp.clicked() {
                self.go(*scr);
            }
        }
        if open_n > 0 {
            badge(ui, o + vec2(415.0, 460.0), open_n);
        }
        if overdue_n > 0 {
            badge(ui, o + vec2(585.0, 460.0), overdue_n);
        }

        // --- own wordmark bottom-left
        let wm = pos2(full.left() + 32.0, full.bottom() - 112.0);
        let pill = Rect::from_min_size(wm, vec2(176.0, 42.0));
        if pal.classic {
            ui.painter().rect_filled(pill.expand(4.0), 21.0, Color32::from_rgba_unmultiplied(255, 255, 255, 60));
            vgrad(ui.painter(), pill, Color32::from_rgb(120, 170, 240), Color32::from_rgb(30, 90, 190));
            ui.painter().rect_stroke(pill, 8.0, Stroke::new(2.0, Color32::WHITE));
        } else {
            ui.painter().rect_filled(pill, 10.0, pal.accent);
        }
        ui.painter().text(pill.center(), Align2::CENTER_CENTER, crate::APP_NAME, bold(21.0), Color32::WHITE);
        let sub = if pal.classic { Color32::from_rgba_unmultiplied(225, 232, 245, 200) } else { Color32::from_rgb(100, 116, 139) };
        ui.painter().text(pos2(wm.x, pill.bottom() + 22.0), Align2::LEFT_CENTER, "2026", bold(26.0), sub);

        // --- company logo bottom-right
        let lr = Rect::from_min_size(pos2(full.right() - 272.0, full.bottom() - 250.0), vec2(252.0, 200.0));
        if pal.classic {
            ui.painter().rect_filled(lr, 0.0, Color32::from_rgba_unmultiplied(190, 210, 240, 60));
        } else {
            ui.painter().rect_filled(lr, 10.0, Color32::from_rgba_unmultiplied(255, 255, 255, 150));
            ui.painter().rect_stroke(lr, 10.0, Stroke::new(1.0, pal.card_border));
        }
        if let Some(t) = &self.logo_tex {
            let sz = t.size_vec2();
            let k = (lr.width() / sz.x).min(lr.height() / sz.y) * 0.9;
            let ir = Rect::from_center_size(lr.center(), sz * k);
            ui.painter().image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::from_rgba_unmultiplied(255, 255, 255, 170));
        } else {
            let mut p = ui.painter().clone();
            p.set_opacity(0.55);
            crate::render::logo_placeholder(&p, lr.shrink(18.0), &self.db.company.firmenname);
        }
    }

    pub fn new_doc(&mut self, t: DocType) {
        let doc = self.db.new_document(t);
        self.open_editor(doc, true);
    }
}
