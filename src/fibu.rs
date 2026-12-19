//! Bookkeeping export: invoice data and booking records as CSV files (German date and
//! number format everywhere) plus one Excel workbook with real date cells.

use crate::models::*;
use chrono::{Datelike, NaiveDate};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

#[derive(Clone)]
pub enum Cell {
    T(String),
    D(NaiveDate),
    N(f64),
    I(i64),
    E,
}

fn t(s: impl Into<String>) -> Cell {
    Cell::T(s.into())
}
fn n(v: f64) -> Cell {
    Cell::N(round2(v))
}
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
fn konto(k: u32) -> Cell {
    Cell::I(k as i64)
}

pub struct Sheet {
    pub name: &'static str,
    pub header: Vec<&'static str>,
    pub rows: Vec<Vec<Cell>>,
}

/// Export period: a year and any set of months (bit 0 = January).
#[derive(Clone, Copy)]
pub struct Period {
    pub year: i32,
    pub months: u16,
}

pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez"];

impl Period {
    pub fn has(&self, d: NaiveDate) -> bool {
        d.year() == self.year && self.months & (1 << d.month0()) != 0
    }
    /// "2026", "2026 Q1", "2026 03" or "2026 01-02, 05"
    pub fn label(&self) -> String {
        let m = self.months & 0xfff;
        if m == 0xfff {
            return self.year.to_string();
        }
        for q in 0..4 {
            if m == 0b111 << (q * 3) {
                return format!("{} Q{}", self.year, q + 1);
            }
        }
        let mut parts = vec![];
        let mut i = 0;
        while i < 12 {
            if m & (1 << i) != 0 {
                let a = i;
                while i + 1 < 12 && m & (1 << (i + 1)) != 0 {
                    i += 1;
                }
                parts.push(if a == i { format!("{:02}", a + 1) } else { format!("{:02}-{:02}", a + 1, i + 1) });
            }
            i += 1;
        }
        format!("{} {}", self.year, parts.join(", "))
    }
    pub fn text(&self) -> String {
        let m = self.months & 0xfff;
        if m == 0xfff {
            return format!("Geschäftsjahr {}", self.year);
        }
        for q in 0..4 {
            if m == 0b111 << (q * 3) {
                return format!("{}. Quartal {}", q + 1, self.year);
            }
        }
        let names: Vec<&str> = (0..12).filter(|i| m & (1 << i) != 0).map(|i| MONTHS[i]).collect();
        format!("{} {}", names.join(", "), self.year)
    }
}

impl Cell {
    /// Text for CSV files: dates always TT.MM.JJJJ, amounts with comma and without thousands dots.
    fn csv(&self) -> String {
        self.csv_as(false)
    }
    /// `excel`: dates as ="TT.MM.JJJJ" so Excel shows them unchanged in every language setting
    fn csv_as(&self, excel: bool) -> String {
        match self {
            Cell::T(s) => s.clone(),
            Cell::D(d) if excel => format!("=\"{}\"", d.format("%d.%m.%Y")),
            Cell::D(d) => d.format("%d.%m.%Y").to_string(),
            Cell::N(v) => format!("{:.2}", v).replace('.', ","),
            Cell::I(i) => i.to_string(),
            Cell::E => String::new(),
        }
    }
}

// ------------------------------------------------------------------------------------------------
// accounts

/// Booking account of an expense: its own account, else the suggestion from the category.
/// Returns the number and whether it was suggested automatically.
pub fn expense_account(skr: u8, e: &Expense) -> (u32, bool) {
    match e.konto.trim().parse::<u32>() {
        Ok(n) => (n, false),
        Err(_) => (Accounts::new(skr).expense(&e.kategorie), true),
    }
}

pub struct Accounts {
    skr: u8,
    pub bank: u32,
    pub kasse: u32,
    erl19: u32,
    erl7: u32,
    erl0: u32,
    igl: u32,
    aufwand: u32,
    ware: u32,
    buero: u32,
    miete: u32,
    kfz: u32,
    telefon: u32,
    werbung: u32,
    reise: u32,
    porto: u32,
}

pub const SKR: [&str; 2] = ["SKR 03", "SKR 04"];

impl Accounts {
    pub fn new(skr: u8) -> Self {
        if skr == 1 {
            Accounts { skr, bank: 1800, kasse: 1600, erl19: 4400, erl7: 4300, erl0: 4185, igl: 4125, aufwand: 6850, ware: 5400, buero: 6815, miete: 6310, kfz: 6530, telefon: 6805, werbung: 6600, reise: 6650, porto: 6800 }
        } else {
            Accounts { skr, bank: 1200, kasse: 1000, erl19: 8400, erl7: 8300, erl0: 8195, igl: 8125, aufwand: 4980, ware: 3400, buero: 4930, miete: 4210, kfz: 4530, telefon: 4920, werbung: 4600, reise: 4660, porto: 4910 }
        }
    }
    fn revenue(&self, rate: f64, doc: Option<&Document>) -> u32 {
        if rate >= 18.0 {
            self.erl19
        } else if rate > 0.0 {
            self.erl7
        } else if doc.map(|d| d.keine_mwst && !d.uid.trim().is_empty()).unwrap_or(false) {
            self.igl
        } else {
            self.erl0
        }
    }
    fn expense(&self, kategorie: &str) -> u32 {
        let k = kategorie.to_lowercase();
        let has = |w: &[&str]| w.iter().any(|x| k.contains(x));
        if has(&["ware", "material", "einkauf"]) {
            self.ware
        } else if has(&["büro", "buero"]) {
            self.buero
        } else if has(&["miete", "raum", "pacht"]) {
            self.miete
        } else if has(&["kfz", "auto", "tank", "fahrzeug", "sprit"]) {
            self.kfz
        } else if has(&["telefon", "internet", "handy", "mobil"]) {
            self.telefon
        } else if has(&["werb", "marketing", "anzeige"]) {
            self.werbung
        } else if has(&["reise", "hotel", "fahrt"]) {
            self.reise
        } else if has(&["porto", "versand", "post"]) {
            self.porto
        } else {
            self.aufwand
        }
    }
    fn name(&self, k: u32) -> &'static str {
        if let Some(n) = crate::konten::name(self.skr, k) {
            return n;
        }
        match k {
            _ if k == self.bank => "Bank",
            _ if k == self.kasse => "Kasse",
            _ if k == self.erl19 => "Erlöse 19 % USt",
            _ if k == self.erl7 => "Erlöse 7 % USt",
            _ if k == self.erl0 => "Erlöse ohne USt",
            _ if k == self.igl => "Steuerfreie innergemeinschaftliche Lieferungen",
            _ if k == self.ware => "Wareneingang",
            _ if k == self.buero => "Bürobedarf",
            _ if k == self.miete => "Miete",
            _ if k == self.kfz => "Kfz-Kosten",
            _ if k == self.telefon => "Telefon / Internet",
            _ if k == self.werbung => "Werbekosten",
            _ if k == self.reise => "Reisekosten",
            _ if k == self.porto => "Porto",
            _ => "Sonstiger Betriebsbedarf",
        }
    }
}

/// Readable tax mark: USt19 / USt7 for sales, VSt19 / VSt7 for purchases, else frei / igL.
fn tax_mark(rate: f64, sale: bool, doc: Option<&Document>) -> String {
    if rate <= 0.0 {
        return if doc.map(|d| d.keine_mwst && !d.uid.trim().is_empty()).unwrap_or(false) { "igL".into() } else { "frei".into() };
    }
    format!("{}{}", if sale { "USt" } else { "VSt" }, fmt_rate(rate))
}
fn fmt_rate(r: f64) -> String {
    if (r - r.round()).abs() < 0.001 {
        format!("{}", r.round() as i64)
    } else {
        format!("{:.1}", r).replace('.', ",")
    }
}
fn tax_kind(doc: &Document) -> &'static str {
    if doc.keine_mwst {
        if doc.uid.trim().is_empty() {
            "steuerfrei"
        } else {
            "innergemeinschaftlich / Reverse-Charge"
        }
    } else {
        "Umsatzsteuer (Regelbesteuerung)"
    }
}

/// net and tax per tax rate of a document (alternatives left out)
fn parts(doc: &Document) -> Vec<(f64, f64, f64)> {
    let mut base: BTreeMap<i64, f64> = BTreeMap::new();
    for p in doc.positionen.iter().filter(|p| !p.alternativ) {
        let r = doc.rate(p);
        let b = if doc.brutto_preise { p.net() / (1.0 + r / 100.0) } else { p.net() };
        *base.entry((r * 100.0).round() as i64).or_insert(0.0) += b;
    }
    let taxes = doc.taxes();
    base.into_iter().map(|(k, b)| (k as f64 / 100.0, round2(b), taxes.get(&k).copied().unwrap_or(0.0))).collect()
}

fn safe_file(s: &str) -> String {
    s.chars().map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() { '_' } else { c }).collect::<String>().trim().to_string()
}

/// file of an outgoing invoice inside the export folder
fn invoice_file(d: &Document) -> String {
    format!("Ausgangsrechnungen/{} {}.pdf", invoice_kind(d), safe_file(&d.number_text()))
}

/// file of a linked receipt inside the export folder ("" when no receipt is linked)
fn receipt_file(beleg: &str, file: &str) -> String {
    if file.trim().is_empty() {
        String::new()
    } else {
        format!("Belege/{} {}", beleg, safe_file(file))
    }
}

fn debitor(db: &Db, doc: &Document) -> u32 {
    let nr = doc.kunde_id.and_then(|id| db.contact(id)).map(|c| c.nummer).or_else(|| doc.kundennr.trim().parse().ok());
    10000 + nr.unwrap_or(9999).min(9999)
}

fn invoice_kind(doc: &Document) -> &'static str {
    match (doc.typ, doc.status) {
        (_, DocStatus::Storniert) => "Storniert",
        (DocType::Gutschrift, _) => "Gutschrift",
        _ => "Rechnung",
    }
}

fn pay_status(doc: &Document) -> String {
    if doc.status == DocStatus::Storniert {
        return "storniert".into();
    }
    if doc.status == DocStatus::Bezahlt || doc.status == DocStatus::Erledigt {
        return "bezahlt".into();
    }
    let paid = doc.paid();
    if paid > 0.005 {
        "teilweise bezahlt".into()
    } else if doc.typ == DocType::Rechnung && doc.faellig < today() {
        "überfällig".into()
    } else {
        "offen".into()
    }
}

/// payments of a document; paid documents without recorded payment get one at the due date
fn payments(doc: &Document) -> Vec<(NaiveDate, f64, String)> {
    let mut v: Vec<(NaiveDate, f64, String)> = doc.zahlungen.iter().map(|z| (z.datum, z.betrag, z.kommentar.clone())).collect();
    let rest = round2(doc.gross() - doc.paid());
    if doc.status == DocStatus::Bezahlt && rest > 0.005 {
        v.push((doc.faellig.min(today()), rest, "als bezahlt markiert (ohne Zahlungsdatum)".into()));
    }
    v
}

// ------------------------------------------------------------------------------------------------

pub fn build(db: &Db, per: Period) -> Vec<Sheet> {
    let acc = Accounts::new(db.company.kontenrahmen);
    let invoices: Vec<&Document> = {
        let mut v: Vec<&Document> = db.documents.iter().filter(|d| matches!(d.typ, DocType::Rechnung | DocType::Gutschrift) && per.has(d.datum)).collect();
        v.sort_by_key(|d| (d.datum, d.nummer));
        v
    };

    // creditors: supplier contacts plus suppliers that only appear in expenses
    let mut kreditor: BTreeMap<String, (u32, Option<&Contact>)> = BTreeMap::new();
    for c in db.contacts.iter().filter(|c| c.kind == ContactKind::Lieferant) {
        kreditor.insert(c.list_name().to_lowercase(), (70000 + c.nummer.min(9999), Some(c)));
    }
    let mut next = kreditor.values().map(|k| k.0).max().unwrap_or(70000).max(70000) + 1;
    for e in db.expenses.iter().filter(|e| per.has(e.datum)) {
        let key = e.lieferant.trim().to_lowercase();
        if !kreditor.contains_key(&key) {
            kreditor.insert(key, (next, None));
            next += 1;
        }
    }
    let kred = |name: &str| kreditor.get(&name.trim().to_lowercase()).map(|k| k.0).unwrap_or(79999);

    // ---- Buchungsliste (overview, like before)
    let mut liste = vec![];
    for d in &invoices {
        let s = if d.typ == DocType::Gutschrift { -1.0 } else { 1.0 };
        let tax: f64 = d.taxes().values().sum();
        liste.push(vec![Cell::D(d.datum), t(d.number_text()), t(invoice_kind(d)), t(d.adresse.firma.clone()), t(d.kundennr.clone()), n(s * d.net()), n(s * tax), n(s * d.gross()), t(pay_status(d))]);
    }
    for e in db.expenses.iter().filter(|e| per.has(e.datum)) {
        let net = e.brutto / (1.0 + e.mwst / 100.0);
        liste.push(vec![Cell::D(e.datum), Cell::E, t(format!("Ausgabe {}", e.kategorie)), t(e.lieferant.clone()), Cell::E, n(-net), n(-(e.brutto - net)), n(-e.brutto), t(if e.bezahlt { "bezahlt" } else { "offen" })]);
    }

    // ---- A: invoices, positions
    let mut rech = vec![];
    let mut pos = vec![];
    for d in &invoices {
        let s = if d.typ == DocType::Gutschrift { -1.0 } else { 1.0 };
        let pr = parts(d);
        let tax: f64 = pr.iter().map(|p| p.2).sum();
        let rates = pr.iter().map(|p| format!("{} %", fmt_rate(p.0))).collect::<Vec<_>>().join(" / ");
        let leistung = if d.leistungszeitraum.trim().is_empty() { Cell::D(d.datum) } else { t(d.leistungszeitraum.trim()) };
        let a = &d.adresse;
        rech.push(vec![
            t(d.betreff.clone()),
            t(d.number_text()),
            t(invoice_kind(d)),
            Cell::D(d.datum),
            leistung,
            t(d.kundennr.clone()),
            konto(debitor(db, d)),
            t(a.firma.clone()),
            t(format!("{} {}", a.anrede, a.name).trim().to_string()),
            t(a.strasse.clone()),
            t(a.plz.clone()),
            t(a.ort.clone()),
            t(a.land.clone()),
            t(d.uid.clone()),
            n(s * d.net()),
            n(s * tax),
            n(s * d.gross()),
            t(rates),
            t(tax_kind(d)),
            Cell::D(d.faellig),
            Cell::I((d.faellig - d.datum).num_days()),
            n(s * d.paid().min(d.gross()).max(if d.status == DocStatus::Bezahlt { d.gross() } else { 0.0 })),
            n(s * d.open_amount()),
            t(pay_status(d)),
            t(d.referenz.clone()),
        ]);
        let mut i = 0;
        for p in d.positionen.iter().filter(|p| !p.alternativ) {
            i += 1;
            pos.push(vec![
                t(d.number_text()),
                t(d.betreff.clone()),
                t(invoice_kind(d)),
                Cell::D(d.datum),
                Cell::I(i),
                t(p.artikel_nr.clone()),
                t(p.text.clone()),
                t(p.beschreibung.replace(['\r', '\n'], " ")),
                Cell::N(p.menge),
                t(p.einheit.clone()),
                n(p.preis),
                Cell::N(p.rabatt),
                t(format!("{} %", fmt_rate(d.rate(p)))),
                n(s * p.net()),
            ]);
        }
    }

    // ---- B: bookings
    let mut used: BTreeMap<u32, &'static str> = BTreeMap::new();
    let mut buch: Vec<Vec<Cell>> = vec![];
    let mut book = |used: &mut BTreeMap<u32, &'static str>, datum: NaiveDate, beleg: &str, text: &str, betrag: f64, soll: u32, haben: u32, mark: String, rate: f64, steuer: f64, zuordnung: &str, datei: &str| {
        if betrag.abs() < 0.005 {
            return;
        }
        let (soll, haben, betrag, steuer) = if betrag < 0.0 { (haben, soll, -betrag, -steuer) } else { (soll, haben, betrag, steuer) };
        for k in [soll, haben] {
            if (10000..100000).contains(&k) {
                continue;
            }
            used.insert(k, acc.name(k));
        }
        buch.push(vec![
            Cell::D(datum),
            t(beleg),
            t(text),
            n(betrag),
            konto(soll),
            konto(haben),
            konto(soll),
            konto(haben),
            t("S"),
            t(mark),
            t(if rate > 0.0 { format!("{} %", fmt_rate(rate)) } else { String::new() }),
            n(steuer),
            t(zuordnung),
            t(datei),
        ]);
    };
    for d in &invoices {
        let deb = debitor(db, d);
        let s = if d.typ == DocType::Gutschrift { -1.0 } else { 1.0 };
        let who = if d.adresse.firma.is_empty() { d.adresse.name.clone() } else { d.adresse.firma.clone() };
        for (rate, base, tax) in parts(d) {
            let text = format!("{} {} {}", if s < 0.0 { "Gutschrift" } else { "Rechnung" }, d.number_text(), who);
            book(&mut used, d.datum, &d.number_text(), &text, s * (base + tax), deb, acc.revenue(rate, Some(d)), tax_mark(rate, true, Some(d)), rate, s * tax, "", &invoice_file(d));
            if d.status == DocStatus::Storniert {
                let text = format!("Storno {} {}", d.number_text(), who);
                book(&mut used, d.datum, &format!("ST{}", d.number_text()), &text, -s * (base + tax), deb, acc.revenue(rate, Some(d)), tax_mark(rate, true, Some(d)), rate, -s * tax, &d.number_text(), &invoice_file(d));
            }
        }
    }
    for d in db.documents.iter().filter(|d| matches!(d.typ, DocType::Rechnung | DocType::Gutschrift)) {
        let deb = debitor(db, d);
        let s = if d.typ == DocType::Gutschrift { -1.0 } else { 1.0 };
        let who = if d.adresse.firma.is_empty() { d.adresse.name.clone() } else { d.adresse.firma.clone() };
        if d.status != DocStatus::Storniert {
            for (dt, betrag, _) in payments(d).into_iter().filter(|p| per.has(p.0)) {
                let text = format!("Zahlung {} {}", d.number_text(), who);
                book(&mut used, dt, &d.number_text(), &text, s * betrag, acc.bank, deb, String::new(), 0.0, 0.0, &d.number_text(), "");
            }
        }
    }
    for e in db.expenses.iter().filter(|e| per.has(e.datum)) {
        let k = kred(&e.lieferant);
        let beleg = format!("A{}", e.id);
        let tax = e.brutto - e.brutto / (1.0 + e.mwst / 100.0);
        let text = format!("{} {}", e.kategorie, e.lieferant).trim().to_string();
        let datei = receipt_file(&beleg, &e.beleg);
        book(&mut used, e.datum, &beleg, &text, e.brutto, e.konto.trim().parse().unwrap_or(acc.expense(&e.kategorie)), k, tax_mark(e.mwst, false, None), e.mwst, tax, "", &datei);
        if e.bezahlt {
            book(&mut used, e.datum, &beleg, &format!("Zahlung {}", text), e.brutto, k, acc.bank, String::new(), 0.0, 0.0, &beleg, &datei);
        }
    }
    for c in db.cash.iter().filter(|c| per.has(c.datum)) {
        let beleg = if c.nummer > 0 { format!("K{}", c.nummer) } else { format!("K{}", c.id) };
        let tax = c.betrag - c.betrag / (1.0 + c.mwst / 100.0);
        let own: Option<u32> = c.konto.trim().parse().ok();
        let datei = receipt_file(&beleg, &c.beleg);
        if c.einnahme {
            let gk = own.unwrap_or(acc.revenue(c.mwst, None));
            book(&mut used, c.datum, &beleg, &c.text, c.betrag, acc.kasse, gk, tax_mark(c.mwst, true, None), c.mwst, tax, "", &datei);
        } else {
            let gk = own.unwrap_or(acc.expense(&c.text));
            book(&mut used, c.datum, &beleg, &c.text, c.betrag, gk, acc.kasse, tax_mark(c.mwst, false, None), c.mwst, tax, "", &datei);
        }
    }
    buch.sort_by(|a, b| match (&a[0], &b[0]) {
        (Cell::D(x), Cell::D(y)) => x.cmp(y),
        _ => std::cmp::Ordering::Equal,
    });

    // ---- payment assignments
    let mut zahl = vec![];
    for d in db.documents.iter().filter(|d| matches!(d.typ, DocType::Rechnung | DocType::Gutschrift) && d.status != DocStatus::Storniert) {
        let mut rest = d.gross();
        for (dt, betrag, kommentar) in payments(d) {
            rest = round2(rest - betrag);
            if !per.has(dt) {
                continue;
            }
            zahl.push(vec![
                Cell::D(dt),
                n(betrag),
                t(d.number_text()),
                t(d.betreff.clone()),
                konto(debitor(db, d)),
                t(if d.adresse.firma.is_empty() { d.adresse.name.clone() } else { d.adresse.firma.clone() }),
                n(d.gross()),
                n(rest.max(0.0)),
                t(if rest <= 0.005 { "ausgeglichen" } else { "Teilzahlung" }),
                konto(acc.bank),
                t(kommentar),
            ]);
        }
    }
    for e in db.expenses.iter().filter(|e| per.has(e.datum) && e.bezahlt) {
        zahl.push(vec![Cell::D(e.datum), n(-e.brutto), t(format!("A{}", e.id)), t(e.kategorie.clone()), konto(kred(&e.lieferant)), t(e.lieferant.clone()), n(e.brutto), n(0.0), t("ausgeglichen"), konto(acc.bank), t("Ausgabe")]);
    }

    // ---- debtors / creditors / ledger accounts
    let mut deb = vec![];
    let mut kunden: Vec<&Contact> = db.contacts.iter().filter(|c| c.kind == ContactKind::Kunde).collect();
    kunden.sort_by_key(|c| c.nummer);
    for c in kunden {
        deb.push(vec![
            konto(10000 + c.nummer.min(9999)),
            t(c.number_text()),
            t(c.firma.clone()),
            t(format!("{} {} {}", c.anrede, c.vorname, c.nachname).split_whitespace().collect::<Vec<_>>().join(" ")),
            t(c.strasse.clone()),
            t(c.plz.clone()),
            t(c.ort.clone()),
            t(c.land.clone()),
            t(c.uid.clone()),
            t(c.email.clone()),
            Cell::I(c.zahlungsziel as i64),
        ]);
    }
    let mut kre = vec![];
    let mut ks: Vec<(&String, &(u32, Option<&Contact>))> = kreditor.iter().collect();
    ks.sort_by_key(|k| k.1 .0);
    for (name, (k, c)) in ks {
        match c {
            Some(c) => kre.push(vec![konto(*k), t(c.number_text()), t(c.list_name()), t(c.strasse.clone()), t(c.plz.clone()), t(c.ort.clone()), t(c.land.clone()), t(c.uid.clone()), t(c.email.clone())]),
            None => {
                let shown = db.expenses.iter().find(|e| e.lieferant.trim().to_lowercase() == *name).map(|e| e.lieferant.clone()).unwrap_or_default();
                kre.push(vec![konto(*k), Cell::E, t(shown), Cell::E, Cell::E, Cell::E, Cell::E, Cell::E, Cell::E]);
            }
        }
    }
    let mut sach = vec![];
    for (k, name) in &used {
        let art = if *k == acc.bank || *k == acc.kasse {
            "Finanzkonto"
        } else if [acc.erl19, acc.erl7, acc.erl0, acc.igl].contains(k) {
            "Erlöskonto"
        } else {
            "Aufwandskonto"
        };
        sach.push(vec![konto(*k), t(*name), t(art), t(SKR[db.company.kontenrahmen.min(1) as usize])]);
    }

    vec![
        Sheet { name: "Buchungsliste", header: vec!["Datum", "Belegnummer", "Art", "Partner", "Kundennummer", "Netto", "Steuer", "Brutto", "Status"], rows: liste },
        Sheet {
            name: "Rechnungen",
            header: vec!["Rechnungsnummer", "Belegnummer", "Art", "Rechnungsdatum", "Leistungsdatum", "Kundennummer", "Debitor", "Firma", "Name", "Straße", "PLZ", "Ort", "Land", "USt-IdNr", "Netto", "Umsatzsteuer", "Brutto", "Steuersatz", "Steuerart", "Zahlungsziel", "Ziel Tage", "Bezahlt", "Offen", "Zahlungsstatus", "Bezug"],
            rows: rech,
        },
        Sheet { name: "Positionen", header: vec!["Belegnummer", "Rechnungsnummer", "Art", "Datum", "Pos", "Artikelnummer", "Bezeichnung", "Beschreibung", "Menge", "Einheit", "Einzelpreis", "Rabatt %", "Steuersatz", "Netto"], rows: pos },
        Sheet {
            name: "Buchungssätze",
            header: vec!["Buchungsdatum", "Belegnummer", "Buchungstext", "Betrag", "Soll-Konto", "Haben-Konto", "Konto", "Gegenkonto", "S/H", "USt-Kennzeichen", "Steuersatz", "Steuerbetrag", "Zuordnung", "Belegdatei"],
            rows: buch,
        },
        Sheet { name: "Zahlungszuordnungen", header: vec!["Zahlungsdatum", "Betrag", "Belegnummer", "Rechnungsnummer", "Personenkonto", "Partner", "Belegbetrag", "Restbetrag", "Status", "Finanzkonto", "Hinweis"], rows: zahl },
        Sheet { name: "Debitoren", header: vec!["Konto", "Kundennummer", "Firma", "Name", "Straße", "PLZ", "Ort", "Land", "USt-IdNr", "E-Mail", "Zahlungsziel Tage"], rows: deb },
        Sheet { name: "Kreditoren", header: vec!["Konto", "Lieferantennummer", "Name", "Straße", "PLZ", "Ort", "Land", "USt-IdNr", "E-Mail"], rows: kre },
        Sheet { name: "Sachkonten", header: vec!["Konto", "Bezeichnung", "Kontenart", "Kontenrahmen"], rows: sach },
    ]
}

// ------------------------------------------------------------------------------------------------
// writers

pub fn csv_text(sheet: &Sheet, excel: bool) -> String {
    let mut s = String::from("\u{feff}");
    s.push_str(&sheet.header.join(";"));
    s.push_str("\r\n");
    for r in &sheet.rows {
        s.push_str(&r.iter().map(|c| match c {
            // Excel reads ="TT.MM.JJJJ" as fixed text; it must stand without outer quotes
            Cell::D(_) if excel => c.csv_as(true),
            _ => format!("\"{}\"", c.csv_as(excel).replace('"', "\"\"")),
        }).collect::<Vec<_>>().join(";"));
        s.push_str("\r\n");
    }
    s
}

fn esc(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn col(mut i: usize) -> String {
    let mut s = String::new();
    i += 1;
    while i > 0 {
        let r = (i - 1) % 26;
        s.insert(0, (b'A' + r as u8) as char);
        i = (i - 1) / 26;
    }
    s
}

fn sheet_xml(sh: &Sheet) -> String {
    let mut width: Vec<usize> = sh.header.iter().map(|h| h.chars().count() + 2).collect();
    for r in &sh.rows {
        for (i, c) in r.iter().enumerate() {
            let l = match c {
                Cell::D(_) => 11,
                other => other.csv().chars().count() + 2,
            };
            if i < width.len() {
                width[i] = width[i].max(l).min(50);
            }
        }
    }
    let mut x = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><cols>"#);
    for (i, w) in width.iter().enumerate() {
        x.push_str(&format!(r#"<col min="{0}" max="{0}" width="{1}" customWidth="1"/>"#, i + 1, w));
    }
    x.push_str("</cols><sheetData><row r=\"1\">");
    for (i, h) in sh.header.iter().enumerate() {
        x.push_str(&format!(r#"<c r="{}1" t="inlineStr" s="3"><is><t>{}</t></is></c>"#, col(i), esc(h)));
    }
    x.push_str("</row>");
    let epoch = NaiveDate::from_ymd_opt(1899, 12, 30).unwrap();
    for (ri, r) in sh.rows.iter().enumerate() {
        let rn = ri + 2;
        x.push_str(&format!("<row r=\"{}\">", rn));
        for (ci, c) in r.iter().enumerate() {
            let at = format!("{}{}", col(ci), rn);
            match c {
                Cell::T(s) if !s.is_empty() => x.push_str(&format!(r#"<c r="{}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#, at, esc(s))),
                Cell::D(d) => x.push_str(&format!(r#"<c r="{}" s="1"><v>{}</v></c>"#, at, (*d - epoch).num_days())),
                Cell::N(v) => x.push_str(&format!(r#"<c r="{}" s="2"><v>{}</v></c>"#, at, v)),
                Cell::I(i) => x.push_str(&format!(r#"<c r="{}"><v>{}</v></c>"#, at, i)),
                _ => {}
            }
        }
        x.push_str("</row>");
    }
    x.push_str("</sheetData></worksheet>");
    x
}

/// Minimal Excel workbook: dates are real date cells shown as TT.MM.JJJJ in every Excel language.
pub fn write_xlsx(path: &Path, sheets: &[Sheet]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut put = |zip: &mut zip::ZipWriter<std::fs::File>, name: &str, s: &str| -> Result<(), String> {
        zip.start_file(name, opt).map_err(|e| e.to_string())?;
        zip.write_all(s.as_bytes()).map_err(|e| e.to_string())
    };
    let mut types = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>"#);
    let mut wb = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets>"#);
    let mut rels = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#);
    for (i, sh) in sheets.iter().enumerate() {
        types.push_str(&format!(r#"<Override PartName="/xl/worksheets/sheet{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#, i + 1));
        wb.push_str(&format!(r#"<sheet name="{}" sheetId="{}" r:id="rId{}"/>"#, esc(sh.name), i + 1, i + 1));
        rels.push_str(&format!(r#"<Relationship Id="rId{0}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet{0}.xml"/>"#, i + 1));
    }
    types.push_str("</Types>");
    wb.push_str("</sheets></workbook>");
    rels.push_str(&format!(r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#, sheets.len() + 1));
    put(&mut zip, "[Content_Types].xml", &types)?;
    put(&mut zip, "_rels/.rels", r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#)?;
    put(&mut zip, "xl/workbook.xml", &wb)?;
    put(&mut zip, "xl/_rels/workbook.xml.rels", &rels)?;
    put(
        &mut zip,
        "xl/styles.xml",
        r##"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts count="2"><numFmt numFmtId="164" formatCode="DD.MM.YYYY"/><numFmt numFmtId="165" formatCode="#,##0.00"/></numFmts><fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Calibri"/></font></fonts><fills count="3"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FFDDE7F3"/></patternFill></fill></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf/></cellStyleXfs><cellXfs count="4"><xf/><xf numFmtId="164" applyNumberFormat="1"/><xf numFmtId="165" applyNumberFormat="1"/><xf fontId="1" fillId="2" applyFont="1" applyFill="1"/></cellXfs></styleSheet>"##,
    )?;
    for (i, sh) in sheets.iter().enumerate() {
        put(&mut zip, &format!("xl/worksheets/sheet{}.xml", i + 1), &sheet_xml(sh))?;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

/// Writes the folder "FiBu-Export <period>" with one CSV per sheet, the Excel workbook,
/// the linked receipts of the period ("Belege") and the outgoing invoices ("Ausgangsrechnungen").
pub fn export(db: &Db, per: Period, excel: bool, dir: &Path, invoice_pdf: &dyn Fn(&Document) -> Vec<u8>) -> Result<std::path::PathBuf, String> {
    let sheets = build(db, per);
    let folder = dir.join(format!("FiBu-Export {}", per.label()));
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    for (i, sh) in sheets.iter().enumerate() {
        std::fs::write(folder.join(format!("{:02} {}.csv", i + 1, sh.name)), csv_text(sh, excel)).map_err(|e| e.to_string())?;
    }

    // outgoing invoices and credit notes of the period as PDF (e-invoice)
    let mut n_inv = 0;
    let invoices: Vec<&Document> = db.documents.iter().filter(|d| matches!(d.typ, DocType::Rechnung | DocType::Gutschrift) && per.has(d.datum)).collect();
    if !invoices.is_empty() {
        let ad = folder.join("Ausgangsrechnungen");
        std::fs::create_dir_all(&ad).map_err(|e| e.to_string())?;
        for d in invoices {
            std::fs::write(folder.join(invoice_file(d)), invoice_pdf(d)).map_err(|e| e.to_string())?;
            n_inv += 1;
        }
    }

    // receipts linked to the bookings of the period
    let mut wanted: Vec<(String, String, String)> = vec![]; // (target, source file, booking)
    for c in db.cash.iter().filter(|c| per.has(c.datum) && !c.beleg.trim().is_empty()) {
        let beleg = if c.nummer > 0 { format!("K{}", c.nummer) } else { format!("K{}", c.id) };
        wanted.push((receipt_file(&beleg, &c.beleg), c.beleg.clone(), format!("Kasse {} vom {}", beleg, c.datum.format("%d.%m.%Y"))));
    }
    for e in db.expenses.iter().filter(|e| per.has(e.datum) && !e.beleg.trim().is_empty()) {
        let beleg = format!("A{}", e.id);
        wanted.push((receipt_file(&beleg, &e.beleg), e.beleg.clone(), format!("Ausgabe {} {} vom {}", beleg, e.lieferant, e.datum.format("%d.%m.%Y"))));
    }
    let mut n_bel = 0;
    let mut missing = vec![];
    if !wanted.is_empty() {
        std::fs::create_dir_all(folder.join("Belege")).map_err(|e| e.to_string())?;
        for (target, src, what) in &wanted {
            match std::fs::copy(crate::belege::path(src), folder.join(target)) {
                Ok(_) => n_bel += 1,
                Err(_) => missing.push(format!("  {}: {} (Datei fehlt im Belegordner)", what, src)),
            }
        }
    }
    let without: Vec<String> = db
        .cash
        .iter()
        .filter(|c| per.has(c.datum) && c.beleg.trim().is_empty())
        .map(|c| format!("  Kasse K{} vom {} – {}", c.nummer, c.datum.format("%d.%m.%Y"), c.text.lines().next().unwrap_or("")))
        .chain(db.expenses.iter().filter(|e| per.has(e.datum) && e.beleg.trim().is_empty()).map(|e| format!("  Ausgabe A{} vom {} – {}", e.id, e.datum.format("%d.%m.%Y"), e.lieferant)))
        .collect();

    let mut info = format!(
        "FiBu-Export {}\r\nErstellt am {}\r\nKontenrahmen: {}\r\n\r\nAlle Datumsangaben im Format TT.MM.JJJJ, Beträge mit Komma (ohne Tausenderpunkt), Trennzeichen Semikolon.\r\n{}\r\nDebitoren = 10000 + Kundennummer, Kreditoren ab 70000.\r\nUSt-Kennzeichen: USt19/USt7 = Umsatzsteuer, VSt19/VSt7 = Vorsteuer, frei = ohne Steuer, igL = innergemeinschaftliche Lieferung.\r\nDie Sachkonten sind Vorschläge – bitte mit der Steuerberatung abstimmen.\r\n",
        per.text(),
        today().format("%d.%m.%Y"),
        SKR[db.company.kontenrahmen.min(1) as usize],
        if excel { "CSV-Dateien für Excel: Datum als Text (=\"TT.MM.JJJJ\"), damit Excel es nicht umstellt." } else { "CSV-Dateien für Buchhaltungsprogramme: Datum als reiner Text TT.MM.JJJJ." }
    );
    info.push_str(&format!(
        "\r\nOrdner „Ausgangsrechnungen“: {} Rechnungen/Gutschriften als PDF (E-Rechnung ZUGFeRD).\r\nOrdner „Belege“: {} Belege zu Kassenbuchungen und Ausgaben. Die Spalte „Belegdatei“ in den Buchungssätzen nennt die Datei zur Buchung.\r\n",
        n_inv, n_bel
    ));
    if !missing.is_empty() {
        info.push_str(&format!("\r\nVerknüpfte Belege, die nicht gefunden wurden:\r\n{}\r\n", missing.join("\r\n")));
    }
    if !without.is_empty() {
        info.push_str(&format!("\r\nBuchungen ohne verknüpften Beleg ({}):\r\n{}\r\n", without.len(), without.join("\r\n")));
    }
    std::fs::write(folder.join("Hinweise.txt"), info).map_err(|e| e.to_string())?;
    let xlsx = folder.join(format!("FiBu-Export {}.xlsx", per.label()));
    write_xlsx(&xlsx, &sheets)?;
    Ok(xlsx)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn export_sample() {
        let db = crate::sample::sample_db();
        let per = Period { year: today().year(), months: 0xfff };
        assert_eq!(Period { year: 2026, months: 0b111000 }.label(), "2026 Q2");
        assert_eq!(Period { year: 2026, months: 0b10011 }.label(), "2026 01-02, 05");
        let sheets = build(&db, per);
        assert!(sheets.iter().any(|s| !s.rows.is_empty()));
        for s in &sheets {
            for r in &s.rows {
                assert_eq!(r.len(), s.header.len(), "{}", s.name);
                for c in r {
                    if let Cell::D(_) = c {
                        let x = c.csv();
                        assert_eq!(x.len(), 10);
                        assert_eq!(&x[2..3], ".");
                    }
                }
            }
        }
        let dir = std::env::temp_dir().join("rw_fibu_test");
        let _ = std::fs::remove_dir_all(&dir);
        let mut db = db;
        db.cash[0].beleg = "gibt es nicht.pdf".into();
        let xlsx = export(&db, per, true, &dir, &|_| b"%PDF-1.4 test".to_vec()).unwrap();
        let folder = xlsx.parent().unwrap();
        let inv = std::fs::read_dir(folder.join("Ausgangsrechnungen")).unwrap().count();
        assert!(inv > 0);
        let hint = std::fs::read_to_string(folder.join("Hinweise.txt")).unwrap();
        assert!(hint.contains("gibt es nicht.pdf"));
        let q = Period { year: today().year(), months: 0b111 };
        for s in build(&db, q) {
            if s.name == "Buchungssätze" {
                for r in &s.rows {
                    if let Cell::D(d) = r[0] {
                        assert!(q.has(d));
                    }
                }
            }
        }
    }
}
