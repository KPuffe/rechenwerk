//! Charts of accounts (SKR 03 / SKR 04): the accounts a small business uses most,
//! offered as a quick pick with number and name. Own selection, meant as suggestions.

use crate::kit::*;
use egui::{pos2, vec2, Align2, Rect, Sense, Stroke, Ui};

pub struct Konto {
    pub nr: u32,
    pub name: &'static str,
    pub gruppe: &'static str,
}

const fn k(nr: u32, name: &'static str, gruppe: &'static str) -> Konto {
    Konto { nr, name, gruppe }
}

pub const NAMES: [&str; 2] = ["SKR 03", "SKR 04"];

const GELD: &str = "Kasse, Bank und Verrechnung";
const ERL: &str = "Erlöse";
const WARE: &str = "Wareneingang";
const KOST: &str = "Betriebliche Kosten";
const STEU: &str = "Steuerkonten";
const PRIV: &str = "Privat";

static SKR03: &[Konto] = &[
    k(1000, "Kasse", GELD),
    k(1200, "Bank", GELD),
    k(1360, "Geldtransit", GELD),
    k(1400, "Forderungen aus Lieferungen und Leistungen", GELD),
    k(1600, "Verbindlichkeiten aus Lieferungen und Leistungen", GELD),
    k(8120, "Steuerfreie Umsätze § 4 Nr. 1a UStG", ERL),
    k(8125, "Steuerfreie innergemeinschaftliche Lieferungen", ERL),
    k(8195, "Erlöse ohne USt (Kleinunternehmer)", ERL),
    k(8200, "Erlöse", ERL),
    k(8300, "Erlöse 7 % USt", ERL),
    k(8400, "Erlöse 19 % USt", ERL),
    k(8736, "Gewährte Skonti 19 % USt", ERL),
    k(3200, "Wareneingang", WARE),
    k(3300, "Wareneingang 7 % Vorsteuer", WARE),
    k(3400, "Wareneingang 19 % Vorsteuer", WARE),
    k(4100, "Löhne und Gehälter", KOST),
    k(4210, "Miete", KOST),
    k(4240, "Gas, Strom, Wasser", KOST),
    k(4360, "Versicherungen", KOST),
    k(4380, "Beiträge", KOST),
    k(4500, "Fahrzeugkosten", KOST),
    k(4530, "Laufende Kfz-Betriebskosten", KOST),
    k(4540, "Kfz-Reparaturen", KOST),
    k(4600, "Werbekosten", KOST),
    k(4650, "Bewirtungskosten", KOST),
    k(4660, "Reisekosten Arbeitnehmer", KOST),
    k(4670, "Reisekosten Unternehmer", KOST),
    k(4805, "Reparaturen und Instandhaltung", KOST),
    k(4855, "Sofortabschreibung geringwertiger Wirtschaftsgüter", KOST),
    k(4900, "Sonstige betriebliche Aufwendungen", KOST),
    k(4910, "Porto", KOST),
    k(4920, "Telefon", KOST),
    k(4925, "Internetkosten", KOST),
    k(4930, "Bürobedarf", KOST),
    k(4940, "Zeitschriften, Bücher", KOST),
    k(4950, "Rechts- und Beratungskosten", KOST),
    k(4955, "Buchführungskosten", KOST),
    k(4970, "Nebenkosten des Geldverkehrs", KOST),
    k(4980, "Sonstiger Betriebsbedarf", KOST),
    k(1571, "Abziehbare Vorsteuer 7 %", STEU),
    k(1576, "Abziehbare Vorsteuer 19 %", STEU),
    k(1771, "Umsatzsteuer 7 %", STEU),
    k(1776, "Umsatzsteuer 19 %", STEU),
    k(1800, "Privatentnahmen", PRIV),
    k(1890, "Privateinlagen", PRIV),
];

static SKR04: &[Konto] = &[
    k(1600, "Kasse", GELD),
    k(1800, "Bank", GELD),
    k(1460, "Geldtransit", GELD),
    k(1200, "Forderungen aus Lieferungen und Leistungen", GELD),
    k(3300, "Verbindlichkeiten aus Lieferungen und Leistungen", GELD),
    k(4120, "Steuerfreie Umsätze § 4 Nr. 1a UStG", ERL),
    k(4125, "Steuerfreie innergemeinschaftliche Lieferungen", ERL),
    k(4185, "Erlöse ohne USt (Kleinunternehmer)", ERL),
    k(4200, "Erlöse", ERL),
    k(4300, "Erlöse 7 % USt", ERL),
    k(4400, "Erlöse 19 % USt", ERL),
    k(4736, "Gewährte Skonti 19 % USt", ERL),
    k(5200, "Wareneingang", WARE),
    k(5300, "Wareneingang 7 % Vorsteuer", WARE),
    k(5400, "Wareneingang 19 % Vorsteuer", WARE),
    k(6000, "Löhne und Gehälter", KOST),
    k(6310, "Miete", KOST),
    k(6325, "Gas, Strom, Wasser", KOST),
    k(6400, "Versicherungen", KOST),
    k(6420, "Beiträge", KOST),
    k(6500, "Fahrzeugkosten", KOST),
    k(6530, "Laufende Kfz-Betriebskosten", KOST),
    k(6540, "Kfz-Reparaturen", KOST),
    k(6600, "Werbekosten", KOST),
    k(6640, "Bewirtungskosten", KOST),
    k(6650, "Reisekosten Arbeitnehmer", KOST),
    k(6670, "Reisekosten Unternehmer", KOST),
    k(6470, "Reparaturen und Instandhaltung", KOST),
    k(6260, "Sofortabschreibung geringwertiger Wirtschaftsgüter", KOST),
    k(6300, "Sonstige betriebliche Aufwendungen", KOST),
    k(6800, "Porto", KOST),
    k(6805, "Telefon", KOST),
    k(6810, "Internetkosten", KOST),
    k(6815, "Bürobedarf", KOST),
    k(6820, "Zeitschriften, Bücher", KOST),
    k(6825, "Rechts- und Beratungskosten", KOST),
    k(6830, "Buchführungskosten", KOST),
    k(6855, "Nebenkosten des Geldverkehrs", KOST),
    k(6850, "Sonstiger Betriebsbedarf", KOST),
    k(1401, "Abziehbare Vorsteuer 7 %", STEU),
    k(1406, "Abziehbare Vorsteuer 19 %", STEU),
    k(3801, "Umsatzsteuer 7 %", STEU),
    k(3806, "Umsatzsteuer 19 %", STEU),
    k(2100, "Privatentnahmen", PRIV),
    k(2180, "Privateinlagen", PRIV),
];

pub fn list(skr: u8) -> &'static [Konto] {
    if skr == 1 {
        SKR04
    } else {
        SKR03
    }
}

pub fn name(skr: u8, nr: u32) -> Option<&'static str> {
    list(skr).iter().find(|k| k.nr == nr).map(|k| k.name)
}

/// "4930 Bürobedarf" for a stored account number (or the stored text as it is)
pub fn label(skr: u8, stored: &str) -> String {
    let s = stored.trim();
    match s.parse::<u32>().ok().and_then(|n| name(skr, n)) {
        Some(n) => format!("{} {}", s, n),
        None => s.to_string(),
    }
}

/// Account field with quick pick: shows "number name", the popup lists the accounts of the
/// chosen chart grouped and filtered by what is typed. Any other number can be taken over too.
/// Returns true when the value changed.
pub fn picker(ui: &mut Ui, rect: Rect, id: &str, skr: u8, value: &mut String, auto_hint: &str) -> bool {
    let pid = ui.make_persistent_id(("konto_pick", id));
    let fid = ui.make_persistent_id(("konto_filter", id));
    let resp = ui.allocate_rect(rect, Sense::click());
    let open = ui.memory(|m| m.is_popup_open(pid));
    let vis = ui.visuals().clone();
    let stroke = if open || resp.hovered() { vis.widgets.hovered.bg_stroke } else { vis.widgets.inactive.bg_stroke };
    let p = ui.painter();
    p.rect(rect, 3.0, vis.extreme_bg_color, Stroke::new(stroke.width.max(1.0), stroke.color));
    let shown = if value.trim().is_empty() { auto_hint.to_string() } else { label(skr, value) };
    let col = if value.trim().is_empty() { vis.weak_text_color() } else { vis.text_color() };
    let clip = Rect::from_min_max(rect.min, pos2(rect.right() - 20.0, rect.bottom()));
    p.with_clip_rect(clip).text(pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, shown, reg(12.5), col);
    let c = pos2(rect.right() - 11.0, rect.center().y);
    p.add(egui::Shape::convex_polygon(vec![c + vec2(-4.0, -2.0), c + vec2(4.0, -2.0), c + vec2(0.0, 3.0)], vis.text_color(), Stroke::NONE));
    let resp = resp.on_hover_text(if value.trim().is_empty() { "Buchungskonto wählen".to_string() } else { label(skr, value) });
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(pid));
        ui.data_mut(|d| d.insert_temp(fid, String::new()));
    }
    let mut changed = false;
    egui::popup_below_widget(ui, pid, &resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
        ui.set_min_width(340.0);
        let mut filter: String = ui.data(|d| d.get_temp(fid)).unwrap_or_default();
        let fr = ui.add(egui::TextEdit::singleline(&mut filter).hint_text("Nummer oder Bezeichnung suchen …").desired_width(330.0));
        if !fr.has_focus() && filter.is_empty() {
            fr.request_focus();
        }
        ui.data_mut(|d| d.insert_temp(fid, filter.clone()));
        let fl = filter.trim().to_lowercase();
        let mut pick: Option<String> = None;
        egui::ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
            if fl.is_empty() && ui.selectable_label(value.trim().is_empty(), format!("— {} —", auto_hint)).clicked() {
                pick = Some(String::new());
            }
            let mut group = "";
            let mut any = false;
            for kt in list(skr) {
                let nr = kt.nr.to_string();
                if !fl.is_empty() && !nr.starts_with(&fl) && !kt.name.to_lowercase().contains(&fl) {
                    continue;
                }
                any = true;
                if kt.gruppe != group {
                    group = kt.gruppe;
                    ui.add_space(2.0);
                    ui.label(egui::RichText::new(group).strong().size(11.5));
                }
                if ui.selectable_label(value.trim() == nr, format!("{}   {}", nr, kt.name)).clicked() {
                    pick = Some(nr);
                }
            }
            let digits = !fl.is_empty() && fl.chars().all(|c| c.is_ascii_digit());
            if digits && !list(skr).iter().any(|k| k.nr.to_string() == fl) {
                if ui.selectable_label(false, format!("Konto {} übernehmen", fl)).clicked() {
                    pick = Some(fl.clone());
                }
            } else if !any {
                ui.label("Kein passendes Konto – Kontonummer eintippen");
            }
        });
        if fr.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && pick.is_none() {
            let first = list(skr).iter().find(|k| k.nr.to_string().starts_with(&fl) || k.name.to_lowercase().contains(&fl));
            if fl.chars().all(|c| c.is_ascii_digit()) && !fl.is_empty() {
                pick = Some(first.filter(|k| k.nr.to_string() == fl).map(|k| k.nr.to_string()).unwrap_or(fl.clone()));
            } else if let Some(k) = first {
                pick = Some(k.nr.to_string());
            }
        }
        if let Some(v) = pick {
            changed = *value != v;
            *value = v;
            ui.memory_mut(|m| m.close_popup());
        }
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unique_numbers() {
        for skr in 0..2 {
            let l = list(skr);
            for (i, a) in l.iter().enumerate() {
                assert!(l.iter().skip(i + 1).all(|b| b.nr != a.nr), "{} doppelt", a.nr);
            }
        }
        assert_eq!(label(0, "4930"), "4930 Bürobedarf");
        assert_eq!(label(1, "6815"), "6815 Bürobedarf");
    }
}
