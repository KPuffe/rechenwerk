//! Lays out a printed document on A4 (in millimetres) once, then draws it on screen or into a PDF.
use crate::kit::money;
use crate::models::*;
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Stroke};

#[derive(Clone, Copy, PartialEq)]
pub enum Al {
    L,
    R,
}

#[derive(Clone)]
pub enum Op {
    Text { x: f32, y: f32, size: f32, bold: bool, al: Al, text: String, rgb: [u8; 3], underline: bool },
    Line { x1: f32, y1: f32, x2: f32, y2: f32, w: f32 },
    Rect { x: f32, y: f32, w: f32, h: f32, rgb: [u8; 3] },
    Logo { x: f32, y: f32, w: f32, h: f32 },
}

pub struct Opts {
    pub logo: bool,
    pub summe: bool,
    pub template: bool,
}

pub const PAGE_W: f32 = 210.0;
pub const PAGE_H: f32 = 297.0;
const LEFT: f32 = 22.0;
const RIGHT: f32 = 190.0;

/// Approximate Helvetica width in mm.
pub fn text_w(t: &str, size: f32, bold: bool) -> f32 {
    let mut em = 0.0;
    for c in t.chars() {
        em += match c {
            'i' | 'j' | 'l' | '.' | ',' | ':' | ';' | '\'' | '!' | '|' => 0.24,
            ' ' | 'f' | 't' | 'r' | 'I' | '(' | ')' | '/' | '-' => 0.32,
            'm' | 'w' | 'M' | 'W' => 0.84,
            'A'..='Z' | '€' | '%' => 0.68,
            '0'..='9' => 0.556,
            _ => 0.53,
        };
    }
    em * size * 0.3528 * if bold { 1.06 } else { 1.0 }
}

fn wrap(t: &str, size: f32, width: f32) -> Vec<String> {
    let mut out = vec![];
    for para in t.split('\n') {
        let mut line = String::new();
        for w in para.split(' ') {
            let cand = if line.is_empty() { w.to_string() } else { format!("{} {}", line, w) };
            if text_w(&cand, size, false) > width && !line.is_empty() {
                out.push(std::mem::take(&mut line));
                line = w.to_string();
            } else {
                line = cand;
            }
        }
        out.push(line);
    }
    out
}

struct Pages {
    pages: Vec<Vec<Op>>,
}
impl Pages {
    fn cur(&mut self) -> &mut Vec<Op> {
        self.pages.last_mut().unwrap()
    }
    fn t(&mut self, x: f32, y: f32, size: f32, bold: bool, al: Al, text: impl Into<String>) {
        self.cur().push(Op::Text { x, y, size, bold, al, text: text.into(), rgb: [0, 0, 0], underline: false });
    }
    fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32) {
        self.cur().push(Op::Line { x1, y1, x2, y2, w });
    }
}

fn header_footer(pg: &mut Pages, co: &Company, opts: &Opts) {
    if opts.logo {
        pg.cur().push(Op::Logo { x: LEFT - 2.0, y: 13.0, w: 28.0, h: 24.0 });
    }
    let nx = if opts.logo { LEFT + 30.0 } else { LEFT };
    pg.t(nx, 26.0, 12.0, false, Al::L, co.firmenname.clone());
    pg.t(nx, 30.5, 8.0, false, Al::L, co.owner());
    let mut y = 20.0;
    for l in [co.adresse.clone(), format!("{} {}", co.plz, co.ort), format!("Tel: {}", co.telefon)] {
        pg.t(RIGHT, y, 8.0, false, Al::R, l);
        y += 3.6;
    }
    pg.t(RIGHT, y + 2.5, 8.0, false, Al::R, co.email.clone());
    pg.line(LEFT, 42.0, RIGHT, 42.0, 0.3);
    // footer
    pg.line(LEFT, 272.0, RIGHT, 272.0, 0.3);
    let mut y = 276.0;
    for (i, l) in [
        "Bankverbindung".to_string(),
        format!("Bank: {}", co.bank),
        format!("Inhaber: {}", co.inhaber),
        format!("IBAN: {}", co.iban),
        format!("BIC: {}", co.bic),
    ]
    .iter()
    .enumerate()
    {
        pg.t(LEFT, y, if i == 0 { 7.0 } else { 6.0 }, false, Al::L, l.clone());
        y += 2.7;
    }
    pg.t(LEFT + 70.0, 276.0, 7.0, false, Al::L, format!("Steuernummer {}", co.steuernummer));
    if !co.uid.is_empty() {
        pg.t(LEFT + 70.0, 279.0, 6.0, false, Al::L, format!("USt-IdNr. {}", co.uid));
    }
}

pub fn layout(doc: &Document, co: &Company, opts: &Opts) -> Vec<Vec<Op>> {
    let mut pg = Pages { pages: vec![vec![]] };
    header_footer(&mut pg, co, opts);
    address_block(&mut pg, doc, co);
    layout_body(pg, doc, co, opts)
}

fn address_block(pg: &mut Pages, doc: &Document, co: &Company) {
    // sender line + address
    pg.cur().push(Op::Text {
        x: LEFT,
        y: 54.0,
        size: 5.5,
        bold: false,
        al: Al::L,
        text: format!("{} • {} • {} {}", co.owner(), co.adresse, co.plz, co.ort),
        rgb: [0, 0, 0],
        underline: true,
    });
    let a = &doc.adresse;
    let mut y = 60.0;
    for l in [&a.anrede, &a.firma, &a.name, &a.strasse] {
        if !l.is_empty() {
            pg.t(LEFT, y, 9.0, false, Al::L, l.clone());
            y += 4.0;
        }
    }
    if !a.plz.is_empty() || !a.ort.is_empty() {
        pg.t(LEFT, y, 9.0, false, Al::L, format!("{} {}", a.plz, a.ort));
    }
    // fold mark
    pg.line(10.0, 105.0, 15.0, 105.0, 0.2);
}

fn layout_body(mut pg: Pages, doc: &Document, co: &Company, opts: &Opts) -> Vec<Vec<Op>> {
    let mut y = 102.0;
    pg.t(LEFT, y, 11.0, true, Al::L, doc.betreff.clone());
    pg.t(RIGHT, y, 8.0, false, Al::R, format!("Datum: {}", fmt_date(doc.datum)));
    if !doc.leistungszeitraum.is_empty() {
        y += 4.0;
        pg.t(RIGHT, y, 8.0, false, Al::R, format!("Leistungszeitraum: {}", doc.leistungszeitraum));
    }
    if !doc.kundennr.is_empty() {
        y += 4.0;
        pg.t(RIGHT, y, 8.0, false, Al::R, format!("Kunden-Nr.: {}", doc.kundennr));
    }
    if !doc.bearbeiter.is_empty() {
        y += 4.0;
        pg.t(RIGHT, y, 8.0, false, Al::R, format!("Bearbeiter: {}", doc.bearbeiter));
    }
    if !doc.referenz.is_empty() {
        pg.t(LEFT, 106.0, 8.0, false, Al::L, format!("zu {}", doc.referenz));
    }
    if !doc.projekt.is_empty() {
        pg.t(LEFT, 110.0, 8.0, false, Al::L, doc.projekt.clone());
    }
    y = y.max(112.0) + 6.0;
    if !doc.lieferadresse.trim().is_empty() {
        pg.t(LEFT, y, 7.5, true, Al::L, "Lieferadresse:");
        for l in doc.lieferadresse.trim().lines() {
            y += 3.4;
            pg.t(LEFT, y, 7.5, false, Al::L, l.to_string());
        }
        y += 6.0;
    }
    for l in wrap(&doc.vortext, 8.0, RIGHT - LEFT) {
        pg.t(LEFT, y, 8.0, false, Al::L, l);
        y += 3.6;
    }
    y += 2.0;

    let show_prices = doc.typ != DocType::Lieferschein;
    let table_head = |pg: &mut Pages, y: f32| {
        pg.cur().push(Op::Rect { x: LEFT, y: y - 3.8, w: RIGHT - LEFT, h: 5.4, rgb: [222, 222, 222] });
        pg.t(LEFT + 1.0, y, 8.0, true, Al::L, "Pos");
        pg.t(LEFT + 15.0, y, 8.0, true, Al::L, "Beschreibung");
        if show_prices {
            pg.t(RIGHT - 52.0, y, 8.0, true, Al::R, "Einzelpreis €");
            pg.t(RIGHT - 24.0, y, 8.0, true, Al::R, "Menge");
            pg.t(RIGHT - 1.0, y, 8.0, true, Al::R, "Summe €");
        } else {
            pg.t(RIGHT - 1.0, y, 8.0, true, Al::R, "Menge");
        }
    };
    table_head(&mut pg, y);
    y += 7.0;
    if doc.positionen.is_empty() {
        pg.t(LEFT + 15.0, y + 1.0, 7.5, false, Al::L, "kein Artikel gewählt");
        y += 6.0;
    }
    let mut cur_kap = String::new();
    let mut cur_ukap = String::new();
    let mut sum_kap = 0.0;
    let mut sum_ukap = 0.0;
    let new_page = |pg: &mut Pages, y: &mut f32| {
        pg.t(RIGHT, 262.0, 7.0, false, Al::R, "Fortsetzung auf der nächsten Seite");
        pg.pages.push(vec![]);
        header_footer(pg, co, opts);
        *y = 52.0;
        table_head(pg, *y);
        *y += 7.0;
    };
    let subtotal = |pg: &mut Pages, y: &mut f32, name: &str, v: f64| {
        if show_prices {
            pg.line(LEFT, *y - 2.6, RIGHT, *y - 2.6, 0.2);
            pg.t(LEFT + 1.0, *y + 1.0, 8.0, true, Al::L, format!("Zwischensumme {}", name));
            pg.t(RIGHT - 1.0, *y + 1.0, 8.0, true, Al::R, format!("€ {}", money(v)));
            *y += 8.0;
        }
    };
    for (i, p) in doc.positionen.iter().enumerate() {
        // chapter / sub-chapter changes print subtotals and headings
        if p.unterkapitel != cur_ukap || p.kapitel != cur_kap {
            if !cur_ukap.is_empty() {
                subtotal(&mut pg, &mut y, &cur_ukap.clone(), sum_ukap);
            }
            sum_ukap = 0.0;
        }
        if p.kapitel != cur_kap {
            if !cur_kap.is_empty() {
                subtotal(&mut pg, &mut y, &cur_kap.clone(), sum_kap);
            }
            sum_kap = 0.0;
            cur_kap = p.kapitel.clone();
            if !cur_kap.is_empty() {
                if y > 245.0 {
                    new_page(&mut pg, &mut y);
                }
                pg.t(LEFT + 1.0, y + 1.0, 9.5, true, Al::L, cur_kap.clone());
                y += 7.0;
            }
            cur_ukap.clear();
        }
        if p.unterkapitel != cur_ukap {
            cur_ukap = p.unterkapitel.clone();
            if !cur_ukap.is_empty() {
                pg.t(LEFT + 1.0, y, 8.0, true, Al::L, cur_ukap.clone());
                y += 5.0;
            }
        }
        let desc_lines = wrap(&p.beschreibung, 7.0, RIGHT - LEFT - 80.0);
        let needed = 4.0 + desc_lines.len() as f32 * 3.2 + 2.0;
        if y + needed > 255.0 {
            new_page(&mut pg, &mut y);
        }
        pg.t(LEFT + 1.0, y, 8.0, false, Al::L, format!("{}", i + 1));
        pg.t(LEFT + 15.0, y, 8.0, true, Al::L, if p.alternativ { format!("{} (Alternativposition)", p.text) } else { p.text.clone() });
        let menge = format!("{} {}", money(p.menge), p.einheit);
        if show_prices {
            pg.t(RIGHT - 52.0, y, 8.0, false, Al::R, money(p.preis));
            pg.t(RIGHT - 24.0, y, 8.0, false, Al::R, menge);
            let sum = if p.alternativ { format!("({})", money(p.net())) } else { money(p.net()) };
            pg.t(RIGHT - 1.0, y, 8.0, false, Al::R, sum);
        } else {
            pg.t(RIGHT - 1.0, y, 8.0, false, Al::R, menge);
        }
        if !p.alternativ {
            sum_kap += p.net();
            sum_ukap += p.net();
        }
        let mut yy = y;
        if !p.artikel_nr.is_empty() && p.artikel_nr != "0" {
            yy += 3.4;
            pg.t(LEFT + 15.0, yy, 7.0, true, Al::L, format!("Art.-Nr.: {}", p.artikel_nr));
        }
        if p.rabatt > 0.0 {
            pg.t(RIGHT - 52.0, yy + 3.4, 6.5, false, Al::R, format!("Rabatt {} %", money(p.rabatt)));
        }
        for l in desc_lines {
            if l.is_empty() {
                continue;
            }
            yy += 3.4;
            pg.t(LEFT + 15.0, yy, 7.0, false, Al::L, l);
        }
        y = yy + 5.0;
    }
    if !cur_ukap.is_empty() {
        subtotal(&mut pg, &mut y, &cur_ukap.clone(), sum_ukap);
    }
    if !cur_kap.is_empty() {
        subtotal(&mut pg, &mut y, &cur_kap.clone(), sum_kap);
    }
    pg.line(LEFT, y - 2.0, RIGHT, y - 2.0, 0.3);
    y += 4.0;
    if show_prices && opts.summe {
        if y > 235.0 {
            pg.pages.push(vec![]);
            header_footer(&mut pg, co, opts);
            y = 56.0;
        }
        let lx = RIGHT - 60.0;
        pg.t(lx, y, 8.0, false, Al::L, "Netto");
        pg.t(RIGHT - 1.0, y, 8.0, false, Al::R, money(doc.net()));
        y += 4.0;
        let taxes = doc.taxes();
        if taxes.is_empty() {
            pg.t(lx, y, 8.0, false, Al::L, "0% MwSt");
            pg.t(RIGHT - 1.0, y, 8.0, false, Al::R, "0,00");
            y += 4.0;
        }
        for (rate, v) in taxes {
            pg.t(lx, y, 8.0, false, Al::L, format!("{}% MwSt", rate as f64 / 100.0));
            pg.t(RIGHT - 1.0, y, 8.0, false, Al::R, money(v));
            y += 4.0;
        }
        pg.t(lx, y, 8.0, true, Al::L, "Gesamtbetrag €");
        pg.t(RIGHT - 1.0, y, 8.0, true, Al::R, money(doc.gross()));
        pg.line(lx, y + 1.2, RIGHT, y + 1.2, 0.5);
        y += 4.0;
        if doc.keine_mwst {
            y += 2.0;
            pg.t(lx, y, 6.5, false, Al::L, "Es wird keine Umsatzsteuer berechnet.");
            y += 3.5;
        }
        if !doc.zahlungen.is_empty() {
            y += 3.0;
            pg.t(lx, y, 8.0, false, Al::L, "Bereits bezahlt");
            pg.t(RIGHT - 1.0, y, 8.0, false, Al::R, money(doc.paid()));
            y += 4.0;
            pg.t(lx, y, 8.0, true, Al::L, "Offener Betrag €");
            pg.t(RIGHT - 1.0, y, 8.0, true, Al::R, money(doc.open_amount()));
            y += 4.0;
        }
    }
    y += 8.0;
    if doc.faelligkeit_anzeigen && doc.typ == DocType::Rechnung {
        pg.t(LEFT, y, 7.5, false, Al::L, format!("Fällig am: {}", fmt_date(doc.faellig)));
        y += 4.0;
    }
    if doc.skonto_prozent > 0.0 {
        pg.t(LEFT, y, 7.5, false, Al::L, format!(
            "Bei Zahlung bis {} gewähren wir {} % Skonto ({} €).",
            fmt_date(doc.datum + chrono::Days::new(doc.skonto_tage as u64)),
            money(doc.skonto_prozent),
            money(doc.gross() * (1.0 - doc.skonto_prozent / 100.0))
        ));
        y += 4.0;
    }
    for txt in [&doc.zahlungsbedingungen, &doc.schlusstext] {
        for l in wrap(txt, 7.5, RIGHT - LEFT) {
            if y > 266.0 {
                pg.pages.push(vec![]);
                header_footer(&mut pg, co, opts);
                y = 52.0;
            }
            pg.t(LEFT, y, 7.5, false, Al::L, l);
            y += 3.4;
        }
        y += 1.0;
    }
    if doc.typ == DocType::Rechnung && doc.qr_code && !opts.template {
        if let Some(code) = transfer_qr(doc, co) {
            let side = 28.0;
            if y + side + 4.0 > 268.0 {
                pg.pages.push(vec![]);
                header_footer(&mut pg, co, opts);
                y = 52.0;
            }
            y += 3.0;
            qr_ops(pg.cur(), &code, LEFT, y, side);
            let tx = LEFT + side + 5.0;
            pg.t(tx, y + 5.0, 8.0, true, Al::L, "Bequem bezahlen mit Ihrer Banking-App");
            pg.t(tx, y + 9.5, 7.0, false, Al::L, "QR-Code scannen – Empfänger, Betrag und Verwendungszweck");
            pg.t(tx, y + 13.0, 7.0, false, Al::L, "werden automatisch übernommen.");
            pg.t(tx, y + 18.5, 7.0, false, Al::L, format!("Betrag: {} €   ·   Verwendungszweck: {}", money(doc.open_amount()), doc.betreff));
            pg.t(tx, y + 22.0, 7.0, false, Al::L, format!("IBAN: {}", co.iban));
        }
    }
    info_box(&mut pg, doc, opts.template);
    let n = pg.pages.len();
    if n > 1 {
        for (i, p) in pg.pages.iter_mut().enumerate() {
            p.push(Op::Text { x: RIGHT, y: 268.0, size: 7.0, bold: false, al: Al::R, text: format!("Seite {} von {}", i + 1, n), rgb: [0, 0, 0], underline: false });
        }
    }
    pg.pages
}

/// Customer info box at the top right of the first page.
fn info_box(pg: &mut Pages, doc: &Document, template: bool) {
    let info: Vec<String> = if template {
        vec!["Kunden-Nr.: Kunde.Nummer".into(), "Telefon: Kunde.Telefon".into(), "eMail: Kunde.Email".into(), "UID-Nr.: Kunde.UID".into()]
    } else {
        let mut v = vec![];
        if !doc.kundennr.is_empty() {
            v.push(format!("Kunden-Nr.: {}", doc.kundennr));
        }
        if !doc.kunde_email.is_empty() {
            v.push(format!("eMail: {}", doc.kunde_email));
        }
        if !doc.uid.is_empty() {
            v.push(format!("UID-Nr.: {}", doc.uid));
        }
        v
    };
    if !info.is_empty() {
        let first = &mut pg.pages[0];
        first.push(Op::Rect { x: RIGHT - 55.0, y: 52.0, w: 55.0, h: 9.0 + info.len() as f32 * 4.0, rgb: [242, 242, 242] });
        first.push(Op::Text { x: RIGHT - 53.0, y: 57.0, size: 7.0, bold: true, al: Al::L, text: "Kundeninfo".into(), rgb: [0, 0, 0], underline: false });
        for (k, l) in info.iter().enumerate() {
            first.push(Op::Text { x: RIGHT - 53.0, y: 61.0 + k as f32 * 4.0, size: 6.0, bold: false, al: Al::L, text: l.clone(), rgb: [0, 0, 0], underline: false });
        }
    }
}

/// Everything that can be set on the "Mahnung schreiben" page.
#[derive(Clone)]
pub struct Reminder {
    pub doc_id: u64,
    pub stufe: u8,
    pub bezeichnung: String,
    pub mahndatum: chrono::NaiveDate,
    pub faellig: chrono::NaiveDate,
    pub faellig_anzeigen: bool,
    pub spesen: f64,
    /// interest in percent per year
    pub zinsen: f64,
    pub bearbeiter: String,
    pub zahlungsbedingungen: String,
    pub vortext: String,
}

impl Reminder {
    pub fn interest(&self, doc: &Document) -> f64 {
        let days = (self.mahndatum - doc.faellig).num_days().max(0) as f64;
        round2(doc.open_amount() * self.zinsen / 100.0 * days / 365.0)
    }
    pub fn total(&self, doc: &Document) -> f64 {
        doc.open_amount() + self.spesen + self.interest(doc)
    }
}

/// A reminder letter for an overdue invoice: intro, payments so far, the open claim and the closing text.
pub fn reminder_layout(doc: &Document, co: &Company, r: &Reminder, logo: bool) -> Vec<Vec<Op>> {
    let opts = Opts { logo, summe: true, template: false };
    let mut pg = Pages { pages: vec![vec![]] };
    header_footer(&mut pg, co, &opts);
    address_block(&mut pg, doc, co);
    let mut y = 102.0;
    pg.t(LEFT, y, 9.5, true, Al::L, r.bezeichnung.clone());
    pg.t(RIGHT, y, 8.0, false, Al::R, format!("Datum: {}", fmt_date(r.mahndatum)));
    y += 4.2;
    pg.t(LEFT, y, 9.5, true, Al::L, format!("{} vom {}", doc.betreff, fmt_date(doc.datum)));
    if !r.bearbeiter.is_empty() {
        pg.t(RIGHT, y, 8.0, false, Al::R, format!("Bearbeiter: {}", r.bearbeiter));
    }
    y += 6.0;
    for l in wrap(&r.vortext, 7.5, RIGHT - LEFT - 2.0) {
        pg.t(LEFT + 1.0, y, 7.5, false, Al::L, l);
        y += 3.4;
    }
    y += 5.0;
    // payments so far
    pg.t(LEFT + 1.0, y, 7.0, false, Al::L, "Bisherige Zahlungen");
    y += 4.0;
    pg.cur().push(Op::Rect { x: LEFT, y: y - 3.0, w: 70.0, h: 4.2, rgb: [222, 222, 222] });
    pg.t(LEFT + 1.0, y, 7.0, false, Al::L, "Datum");
    pg.t(LEFT + 69.0, y, 7.0, false, Al::R, "Betrag €");
    y += 4.2;
    if doc.zahlungen.is_empty() {
        pg.t(LEFT + 1.0, y, 7.0, false, Al::L, format!("Bis zum {} keine", fmt_date(r.mahndatum)));
        y += 3.2;
        pg.t(LEFT + 1.0, y, 7.0, false, Al::L, "Zahlungseingänge registriert");
        y += 4.0;
    }
    for z in &doc.zahlungen {
        pg.t(LEFT + 1.0, y, 7.0, false, Al::L, fmt_date(z.datum));
        pg.t(LEFT + 69.0, y, 7.0, false, Al::R, money(z.betrag));
        y += 3.6;
    }
    y += 3.0;
    // amounts
    let lx = RIGHT - 60.0;
    let row = |pg: &mut Pages, y: &mut f32, t: &str, v: f64, b: bool| {
        pg.t(lx, *y, 7.0, b, Al::L, t);
        pg.t(RIGHT - 1.0, *y, 7.0, b, Al::R, format!("€ {}", money(v)));
        *y += 3.6;
    };
    row(&mut pg, &mut y, "Rechnungsbetrag", doc.gross(), false);
    row(&mut pg, &mut y, "Summe Eingänge", doc.paid(), false);
    row(&mut pg, &mut y, "Offener Betrag", doc.open_amount(), false);
    y += 3.6;
    row(&mut pg, &mut y, "Mahnspesen", r.spesen, false);
    row(&mut pg, &mut y, "Verzugszinsen", r.interest(doc), false);
    pg.line(lx, y - 2.6, RIGHT, y - 2.6, 0.2);
    row(&mut pg, &mut y, "Offene Forderung", r.total(doc), true);
    y += 6.0;
    if r.faellig_anzeigen {
        pg.t(LEFT + 1.0, y, 7.5, false, Al::L, format!("Bitte begleichen Sie den offenen Betrag bis zum {}.", fmt_date(r.faellig)));
        y += 5.0;
    }
    for l in wrap(&r.zahlungsbedingungen, 7.5, RIGHT - LEFT - 2.0) {
        if y > 266.0 {
            pg.pages.push(vec![]);
            header_footer(&mut pg, co, &opts);
            y = 52.0;
        }
        pg.t(LEFT + 1.0, y, 7.5, false, Al::L, l);
        y += 3.4;
    }
    info_box(&mut pg, doc, false);
    pg.pages
}

/// A simple printable list (title + columns with widths in mm).
pub fn list_pages(title: &str, cols: &[(&str, f32)], rows: Vec<Vec<String>>) -> Vec<Vec<Op>> {
    let mut pg = Pages { pages: vec![vec![]] };
    let head = |pg: &mut Pages, y: f32| {
        pg.cur().push(Op::Rect { x: LEFT - 2.0, y: y - 3.8, w: RIGHT - LEFT + 4.0, h: 5.4, rgb: [222, 222, 222] });
        let mut x = LEFT;
        for (t, w) in cols {
            pg.t(x, y, 8.0, true, Al::L, *t);
            x += w;
        }
    };
    pg.t(LEFT, 20.0, 14.0, true, Al::L, title);
    pg.t(RIGHT, 20.0, 8.0, false, Al::R, fmt_date(today()));
    let mut y = 32.0;
    head(&mut pg, y);
    y += 6.0;
    for r in rows {
        if y > 280.0 {
            pg.pages.push(vec![]);
            y = 20.0;
            head(&mut pg, y);
            y += 6.0;
        }
        let mut x = LEFT;
        for (i, (_, w)) in cols.iter().enumerate() {
            let mut t = r.get(i).cloned().unwrap_or_default();
            while text_w(&t, 8.0, false) > w - 1.5 && !t.is_empty() {
                t.pop();
            }
            pg.t(x, y, 8.0, false, Al::L, t);
            x += w;
        }
        y += 4.6;
    }
    pg.pages
}

// ------------------------------------------------------------------------------------------------
// On screen

pub fn paint_page(p: &egui::Painter, page: Rect, ops: &[Op], logo: Option<&egui::TextureHandle>, co_name: &str) {
    let s = page.width() / PAGE_W;
    let at = |x: f32, y: f32| pos2(page.left() + x * s, page.top() + y * s);
    p.rect_filled(page, 0.0, Color32::WHITE);
    for op in ops {
        match op {
            Op::Text { x, y, size, bold, al, text, rgb, underline } => {
                let px = size * 0.3528 * s;
                if px < 1.5 {
                    continue;
                }
                let font = if *bold { crate::kit::bold(px) } else { FontId::proportional(px) };
                let anchor = match al {
                    Al::L => Align2::LEFT_BOTTOM,
                    Al::R => Align2::RIGHT_BOTTOM,
                };
                let r = p.text(at(*x, *y + size * 0.08), anchor, text, font, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                if *underline {
                    p.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(0.6, Color32::from_rgb(150, 20, 20)));
                }
            }
            Op::Line { x1, y1, x2, y2, w } => {
                p.line_segment([at(*x1, *y1), at(*x2, *y2)], Stroke::new((w * s * 0.7).max(0.7), Color32::BLACK));
            }
            Op::Rect { x, y, w, h, rgb } => {
                p.rect_filled(Rect::from_min_size(at(*x, *y), vec2(w * s, h * s)), 0.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
            }
            Op::Logo { x, y, w, h } => {
                let r = Rect::from_min_size(at(*x, *y), vec2(w * s, h * s));
                if let Some(t) = logo {
                    let sz = t.size_vec2();
                    let k = (r.width() / sz.x).min(r.height() / sz.y);
                    let ir = Rect::from_min_size(r.min, sz * k);
                    p.image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                } else {
                    logo_placeholder(p, r, co_name);
                }
            }
        }
    }
}

/// Simple monogram used when no logo picture has been chosen.
pub fn logo_placeholder(p: &egui::Painter, r: Rect, name: &str) {
    let k = r.height();
    let c = pos2(r.left() + k * 0.45, r.center().y);
    p.circle_filled(c, k * 0.42, Color32::from_rgb(120, 84, 50));
    p.circle_filled(c, k * 0.30, Color32::from_rgb(182, 138, 92));
    let ini: String = name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect();
    p.text(c, Align2::CENTER_CENTER, ini, crate::kit::bold(k * 0.34), Color32::WHITE);
    p.circle_filled(pos2(c.x + k * 0.42, c.y + k * 0.32), k * 0.07, Color32::from_rgb(220, 30, 30));
}

// ------------------------------------------------------------------------------------------------
// PDF

pub struct LogoImage {
    pub w: u32,
    pub h: u32,
    pub rgb: Vec<u8>,
}

pub(crate) fn latin1(s: &str) -> Vec<u8> {
    let mut out = vec![];
    for c in s.chars() {
        let b = match c {
            '€' => 0x80,
            '•' => 0x95,
            '–' => 0x96,
            '„' => 0x84,
            '“' => 0x93,
            c if (c as u32) < 256 => c as u32 as u8,
            _ => b'?',
        };
        if b == b'(' || b == b')' || b == b'\\' {
            out.push(b'\\');
        }
        out.push(b);
    }
    out
}

pub fn pdf(pages: &[Vec<Op>], logo: Option<&LogoImage>, co_name: &str) -> Vec<u8> {
    let mut objs: Vec<Vec<u8>> = vec![];
    // 1 catalog, 2 pages, 3 font, 4 bold font, 5 image (optional), then page/content pairs
    objs.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    objs.push(vec![]); // pages placeholder
    objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
    objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec());
    let img_obj = if let Some(l) = logo {
        let mut o = format!("<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length {} >>\nstream\n", l.w, l.h, l.rgb.len()).into_bytes();
        o.extend_from_slice(&l.rgb);
        o.extend_from_slice(b"\nendstream");
        objs.push(o);
        Some(objs.len())
    } else {
        None
    };
    let mut kids = vec![];
    for ops in pages {
        let c = page_stream(ops, logo, co_name, &text_w);
        let mut content = format!("<< /Length {} >>\nstream\n", c.len()).into_bytes();
        content.extend_from_slice(&c);
        content.extend_from_slice(b"\nendstream");
        objs.push(content);
        let content_id = objs.len();
        let xo = img_obj.map(|i| format!(" /XObject << /Im1 {} 0 R >>", i)).unwrap_or_default();
        objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595.28 841.89] /Resources << /Font << /F1 3 0 R /F2 4 0 R >>{} >> /Contents {} 0 R >>", xo, content_id).into_bytes());
        kids.push(objs.len());
    }
    objs[1] = format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.iter().map(|k| format!("{} 0 R", k)).collect::<Vec<_>>().join(" "), kids.len()).into_bytes();
    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offs = vec![];
    for (i, o) in objs.iter().enumerate() {
        offs.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(o);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offs {
        out.extend_from_slice(format!("{:010} 00000 n \n", o).as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n", objs.len() + 1, xref).as_bytes());
    out
}

/// Text of a SEPA transfer QR code ("GiroCode", EPC069-12): recipient, IBAN, amount and
/// the invoice as reference. None when there is no IBAN or nothing left to pay.
pub fn transfer_payload(doc: &Document, co: &Company) -> Option<String> {
    let iban: String = co.iban.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase();
    let amount = doc.open_amount();
    if iban.len() < 15 || amount <= 0.0 || amount > 999_999_999.99 {
        return None;
    }
    let bic: String = co.bic.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase();
    let name = if co.inhaber.trim().is_empty() { co.firmenname.trim() } else { co.inhaber.trim() };
    let name: String = name.chars().take(70).collect();
    let purpose: String = doc.betreff.trim().chars().take(140).collect();
    Some(format!("BCD\n002\n1\nSCT\n{}\n{}\n{}\nEUR{:.2}\n\n\n{}", bic, name, iban, amount, purpose))
}

pub fn transfer_qr(doc: &Document, co: &Company) -> Option<qrcodegen::QrCode> {
    let text = transfer_payload(doc, co)?;
    qrcodegen::QrCode::encode_text(&text, qrcodegen::QrCodeEcc::Medium).ok()
}

/// Draws a QR code as black squares (joined per row) at x/y with the given side length in mm.
fn qr_ops(ops: &mut Vec<Op>, code: &qrcodegen::QrCode, x: f32, y: f32, side: f32) {
    let n = code.size();
    let m = side / n as f32;
    for row in 0..n {
        let mut col = 0;
        while col < n {
            if code.get_module(col, row) {
                let start = col;
                while col < n && code.get_module(col, row) {
                    col += 1;
                }
                ops.push(Op::Rect { x: x + start as f32 * m, y: y + row as f32 * m, w: (col - start) as f32 * m + 0.02, h: m + 0.02, rgb: [0, 0, 0] });
            } else {
                col += 1;
            }
        }
    }
}

/// PDF content stream of one page; `width` measures text in mm for right alignment.
pub fn page_stream(ops: &[Op], logo: Option<&LogoImage>, co_name: &str, width: &dyn Fn(&str, f32, bool) -> f32) -> Vec<u8> {
    let k = 72.0 / 25.4;
    let mut c: Vec<u8> = vec![];
    for op in ops {
        match op {
            Op::Text { x, y, size, bold, al, text, underline, .. } => {
                let w = width(text, *size, *bold);
                let xx = if *al == Al::R { x - w } else { *x };
                c.extend_from_slice(format!("BT /{} {:.2} Tf {:.2} {:.2} Td (", if *bold { "F2" } else { "F1" }, size, xx * k, (PAGE_H - y) * k).as_bytes());
                c.extend_from_slice(&latin1(text));
                c.extend_from_slice(b") Tj ET\n");
                if *underline {
                    c.extend_from_slice(format!("0.3 w {:.2} {:.2} m {:.2} {:.2} l S\n", xx * k, (PAGE_H - y - 0.5) * k, (xx + w) * k, (PAGE_H - y - 0.5) * k).as_bytes());
                }
            }
            Op::Line { x1, y1, x2, y2, w } => {
                c.extend_from_slice(format!("{:.2} w {:.2} {:.2} m {:.2} {:.2} l S\n", w * k, x1 * k, (PAGE_H - y1) * k, x2 * k, (PAGE_H - y2) * k).as_bytes());
            }
            Op::Rect { x, y, w, h, rgb } => {
                c.extend_from_slice(format!("q {:.3} {:.3} {:.3} rg {:.2} {:.2} {:.2} {:.2} re f Q\n", rgb[0] as f32 / 255.0, rgb[1] as f32 / 255.0, rgb[2] as f32 / 255.0, x * k, (PAGE_H - y - h) * k, w * k, h * k).as_bytes());
            }
            Op::Logo { x, y, w, h } => {
                if let Some(l) = logo {
                    let sc = (w / l.w as f32).min(h / l.h as f32);
                    let (iw, ih) = (l.w as f32 * sc, l.h as f32 * sc);
                    c.extend_from_slice(format!("q {:.2} 0 0 {:.2} {:.2} {:.2} cm /Im1 Do Q\n", iw * k, ih * k, x * k, (PAGE_H - y - ih) * k).as_bytes());
                } else {
                    let ini: String = co_name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect();
                    c.extend_from_slice(format!("BT /F2 20 Tf {:.2} {:.2} Td (", (x + 3.0) * k, (PAGE_H - y - h * 0.65) * k).as_bytes());
                    c.extend_from_slice(&latin1(&ini));
                    c.extend_from_slice(b") Tj ET\n");
                }
            }
        }
    }
    c
}
