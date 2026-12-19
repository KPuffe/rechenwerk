use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap_or_default()
}
pub fn fmt_date(x: NaiveDate) -> String {
    x.format("%d.%m.%Y").to_string()
}
pub fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%d.%m.%Y").ok()
}
pub fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Hash, PartialOrd, Ord)]
pub enum DocType {
    Angebot,
    Auftrag,
    Lieferschein,
    Rechnung,
    Gutschrift,
    Bestellung,
}

impl DocType {
    pub const ALL: [DocType; 6] = [
        DocType::Angebot,
        DocType::Auftrag,
        DocType::Lieferschein,
        DocType::Rechnung,
        DocType::Gutschrift,
        DocType::Bestellung,
    ];
    pub fn name(self) -> &'static str {
        match self {
            DocType::Angebot => "Angebot",
            DocType::Auftrag => "Auftrag",
            DocType::Lieferschein => "Lieferschein",
            DocType::Rechnung => "Rechnung",
            DocType::Gutschrift => "Gutschrift",
            DocType::Bestellung => "Bestellung",
        }
    }
    pub fn plural(self) -> &'static str {
        match self {
            DocType::Angebot => "Angebote",
            DocType::Auftrag => "Aufträge",
            DocType::Lieferschein => "Lieferscheine",
            DocType::Rechnung => "Rechnungen",
            DocType::Gutschrift => "Gutschriften",
            DocType::Bestellung => "Bestellungen",
        }
    }
    pub fn new_label(self) -> &'static str {
        match self {
            DocType::Angebot => "Neues Angebot",
            DocType::Auftrag => "Neuer Auftrag",
            DocType::Lieferschein => "Neuer Lieferschein",
            DocType::Rechnung => "Neue Rechnung",
            DocType::Gutschrift => "Neue Gutschrift",
            DocType::Bestellung => "Neue Bestellung",
        }
    }
    pub fn search_label(self) -> String {
        format!("{} suchen", self.name())
    }
    pub fn intro(self) -> &'static str {
        match self {
            DocType::Angebot => "Vielen Dank für Ihre Anfrage. Gerne unterbreiten wir Ihnen folgendes Angebot:",
            DocType::Auftrag => "Wir bestätigen Ihren Auftrag wie folgt:",
            DocType::Lieferschein => "Wir liefern Ihnen folgende Waren:",
            DocType::Rechnung => "Herzlichen Dank für Ihr Vertrauen. Wir erlauben uns folgende Beträge in Rechnung zu stellen und freuen uns, wenn Sie sich wieder bei uns melden.",
            DocType::Gutschrift => "Wir schreiben Ihnen folgende Beträge gut:",
            DocType::Bestellung => "Hiermit bestellen wir folgende Artikel:",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum DocStatus {
    Offen,
    Bezahlt,
    Erledigt,
    Storniert,
}

impl DocStatus {
    pub fn label(self) -> &'static str {
        match self {
            DocStatus::Offen => "Offen",
            DocStatus::Bezahlt => "Bezahlt",
            DocStatus::Erledigt => "Erledigt",
            DocStatus::Storniert => "Storniert",
        }
    }
    pub fn color(self) -> egui::Color32 {
        match self {
            DocStatus::Offen => egui::Color32::from_rgb(244, 200, 30),
            DocStatus::Bezahlt => egui::Color32::from_rgb(60, 190, 60),
            DocStatus::Erledigt => egui::Color32::from_rgb(90, 150, 230),
            DocStatus::Storniert => egui::Color32::from_rgb(220, 50, 40),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct Position {
    pub artikel_nr: String,
    pub text: String,
    pub beschreibung: String,
    pub menge: f64,
    pub einheit: String,
    pub preis: f64,
    pub mwst: f64,
    pub rabatt: f64,
    #[serde(default)]
    pub kapitel: String,
    #[serde(default)]
    pub unterkapitel: String,
    #[serde(default)]
    pub alternativ: bool,
}

impl Position {
    pub fn net(&self) -> f64 {
        round2(self.menge * self.preis * (1.0 - self.rabatt / 100.0))
    }
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Payment {
    pub datum: NaiveDate,
    pub betrag: f64,
    pub kommentar: String,
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct Address {
    pub anrede: String,
    pub firma: String,
    pub name: String,
    pub strasse: String,
    pub plz: String,
    pub ort: String,
    pub land: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Document {
    pub id: u64,
    pub typ: DocType,
    pub nummer: u32,
    pub jahr: i32,
    pub betreff: String,
    pub datum: NaiveDate,
    pub faellig: NaiveDate,
    pub faelligkeit_anzeigen: bool,
    pub leistungszeitraum: String,
    pub referenz: String,
    pub bearbeiter: String,
    pub kunde_id: Option<u64>,
    pub kundennr: String,
    pub adresse: Address,
    pub projekt: String,
    pub kommentar: String,
    pub positionen: Vec<Position>,
    pub zahlungsbedingungen: String,
    pub vortext: String,
    pub schlusstext: String,
    pub skonto_prozent: f64,
    pub skonto_tage: u32,
    pub brutto_preise: bool,
    pub status: DocStatus,
    pub zahlungen: Vec<Payment>,
    pub mahnstufe: u8,
    pub wiederholung_monate: u32,
    pub naechste_wiederholung: Option<NaiveDate>,
    #[serde(default)]
    pub uid: String,
    #[serde(default)]
    pub keine_mwst: bool,
    #[serde(default)]
    pub lieferadresse: String,
    #[serde(default)]
    pub kunde_email: String,
    /// print a transfer QR code (SEPA "GiroCode") at the end of an invoice
    #[serde(default = "yes")]
    pub qr_code: bool,
}

fn yes() -> bool {
    true
}

impl Document {
    pub fn number_text(&self) -> String {
        format!("{}-{:04}", self.jahr, self.nummer)
    }
    /// Tax rate that applies to a position (0 when the document is free of VAT).
    pub fn rate(&self, p: &Position) -> f64 {
        if self.keine_mwst {
            0.0
        } else {
            p.mwst
        }
    }
    fn billable(&self) -> impl Iterator<Item = &Position> {
        self.positionen.iter().filter(|p| !p.alternativ)
    }
    pub fn net(&self) -> f64 {
        if self.brutto_preise {
            round2(self.billable().map(|p| p.net() / (1.0 + self.rate(p) / 100.0)).sum())
        } else {
            round2(self.billable().map(|p| p.net()).sum())
        }
    }
    pub fn taxes(&self) -> BTreeMap<i64, f64> {
        let mut m = BTreeMap::new();
        for p in self.billable() {
            let r = self.rate(p);
            let base = if self.brutto_preise { p.net() / (1.0 + r / 100.0) } else { p.net() };
            *m.entry((r * 100.0).round() as i64).or_insert(0.0) += base * r / 100.0;
        }
        for v in m.values_mut() {
            *v = round2(*v);
        }
        m
    }
    pub fn gross(&self) -> f64 {
        if self.brutto_preise {
            round2(self.billable().map(|p| p.net()).sum())
        } else {
            round2(self.net() + self.taxes().values().sum::<f64>())
        }
    }
    pub fn paid(&self) -> f64 {
        self.zahlungen.iter().map(|z| z.betrag).sum()
    }
    pub fn open_amount(&self) -> f64 {
        if self.status == DocStatus::Storniert || self.status == DocStatus::Bezahlt {
            0.0
        } else {
            round2(self.gross() - self.paid()).max(0.0)
        }
    }
    pub fn is_open_invoice(&self) -> bool {
        self.typ == DocType::Rechnung && self.status == DocStatus::Offen
    }
    pub fn overdue(&self) -> bool {
        self.is_open_invoice() && self.faellig < today()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum ContactKind {
    Kunde,
    Lieferant,
    Spediteur,
}

impl ContactKind {
    pub fn plural(self) -> &'static str {
        match self {
            ContactKind::Kunde => "Kunden",
            ContactKind::Lieferant => "Lieferanten",
            ContactKind::Spediteur => "Spediteure",
        }
    }
    pub fn singular(self) -> &'static str {
        match self {
            ContactKind::Kunde => "Kunde",
            ContactKind::Lieferant => "Lieferant",
            ContactKind::Spediteur => "Spediteur",
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Contact {
    pub id: u64,
    pub kind: ContactKind,
    pub nummer: u32,
    pub anrede: String,
    pub firma: String,
    pub vorname: String,
    pub nachname: String,
    pub kontaktperson: String,
    pub strasse: String,
    pub plz: String,
    pub ort: String,
    pub land: String,
    pub telefon: String,
    pub mobil: String,
    pub email: String,
    pub kommentar: String,
    pub gruppe: String,
    pub uid: String,
    pub zahlungsziel: u32,
    pub aktiv: bool,
}

impl Contact {
    pub fn new(kind: ContactKind, id: u64, nummer: u32) -> Self {
        Contact {
            id,
            kind,
            nummer,
            anrede: String::new(),
            firma: String::new(),
            vorname: String::new(),
            nachname: String::new(),
            kontaktperson: String::new(),
            strasse: String::new(),
            plz: String::new(),
            ort: String::new(),
            land: "Deutschland".into(),
            telefon: String::new(),
            mobil: String::new(),
            email: String::new(),
            kommentar: String::new(),
            gruppe: String::new(),
            uid: String::new(),
            zahlungsziel: 7,
            aktiv: true,
        }
    }
    pub fn list_name(&self) -> String {
        if !self.firma.is_empty() {
            self.firma.clone()
        } else {
            format!("{} {}", self.nachname, self.vorname).trim().to_string()
        }
    }
    pub fn letter_name(&self) -> String {
        if !self.firma.is_empty() {
            self.firma.clone()
        } else {
            format!("{} {}", self.vorname, self.nachname).trim().to_string()
        }
    }
    pub fn number_text(&self) -> String {
        format!("{:04}", self.nummer)
    }
    pub fn address(&self) -> Address {
        Address {
            anrede: self.anrede.clone(),
            firma: self.letter_name(),
            name: if self.firma.is_empty() { String::new() } else { self.kontaktperson.clone() },
            strasse: self.strasse.clone(),
            plz: self.plz.clone(),
            ort: self.ort.clone(),
            land: self.land.clone(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct Article {
    pub id: u64,
    pub nummer: String,
    pub name: String,
    pub beschreibung: String,
    pub einheit: String,
    pub preis: f64,
    pub mwst: f64,
    pub einkauf: f64,
    pub bestand: f64,
    pub gruppe: String,
    #[serde(default)]
    pub kommentar: String,
    /// path of a picture chosen for the article
    #[serde(default)]
    pub bild: String,
    #[serde(default)]
    pub mindestbestand: f64,
    #[serde(default)]
    pub lagerort: String,
    #[serde(default)]
    pub bewegungen: Vec<StockMove>,
    /// special prices: (customer / group, net price)
    #[serde(default)]
    pub sonderpreise: Vec<(String, f64)>,
    /// free extra fields: (name, value)
    #[serde(default)]
    pub zusatzfelder: Vec<(String, String)>,
    #[serde(default)]
    pub dateien: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct StockMove {
    pub datum: NaiveDate,
    pub menge: f64,
    pub text: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Employee {
    pub name: String,
    pub provision: f64,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Company {
    pub anrede: String,
    pub firmenname: String,
    pub vorname: String,
    pub nachname: String,
    pub adresse: String,
    pub plz: String,
    pub ort: String,
    pub land: String,
    pub telefon: String,
    pub fax: String,
    pub email: String,
    pub homepage: String,
    pub firmenbuch: String,
    pub uid: String,
    pub steuernummer: String,
    pub bank: String,
    pub inhaber: String,
    pub iban: String,
    pub bic: String,
    pub logo_path: String,
    pub mitarbeiter: Vec<Employee>,
    pub std_mwst: f64,
    pub std_zahlungsziel: u32,
    pub std_zahlungsbedingungen: String,
    pub std_einheit: String,
    pub naechste_nummer: BTreeMap<String, u32>,
    /// heading text before the number per document type; "{Jahr}" becomes the current year
    #[serde(default)]
    pub betreff_vorlage: BTreeMap<String, String>,
    /// storage folder per document type (empty = standard folder); relative paths count
    /// from the program folder, so a portable copy on a USB stick keeps working
    #[serde(default)]
    pub ablage: BTreeMap<String, String>,
    pub mail_betreff: String,
    pub mail_text: String,
    pub skonto_prozent: f64,
    pub skonto_tage: u32,
    /// chart of accounts for the bookkeeping export: 0 = SKR 03, 1 = SKR 04
    #[serde(default)]
    pub kontenrahmen: u8,
    /// send e-mails directly from the program (SMTP) instead of the mail program
    #[serde(default)]
    pub mail_eigen: bool,
    #[serde(default)]
    pub mail_kopie: bool,
    #[serde(default)]
    pub mail_name: String,
    #[serde(default)]
    pub mail_adresse: String,
    #[serde(default)]
    pub smtp_server: String,
    #[serde(default)]
    pub smtp_user: String,
    /// stored obfuscated (see mail::hide), not in plain text
    #[serde(default)]
    pub smtp_pass: String,
    #[serde(default = "smtp_port")]
    pub smtp_port: u16,
    #[serde(default = "yes")]
    pub smtp_ssl: bool,
    #[serde(default)]
    pub signaturen: Vec<Signature>,
    #[serde(default)]
    pub signatur: String,
}

fn smtp_port() -> u16 {
    587
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct Signature {
    pub name: String,
    pub text: String,
}

impl Default for Company {
    fn default() -> Self {
        Company {
            anrede: String::new(),
            firmenname: "Muster Werkstatt".into(),
            vorname: "Max".into(),
            nachname: "Mustermann".into(),
            adresse: "Hauptstraße 1".into(),
            plz: "12345".into(),
            ort: "Musterstadt".into(),
            land: "Deutschland".into(),
            telefon: "01234-567890".into(),
            fax: String::new(),
            email: "info@muster-werkstatt.de".into(),
            homepage: String::new(),
            firmenbuch: String::new(),
            uid: String::new(),
            steuernummer: "123/456/78901".into(),
            bank: "Musterbank".into(),
            inhaber: "Max Mustermann".into(),
            iban: "DE00 1234 5678 9012 3456 78".into(),
            bic: "MUSTDEXXX".into(),
            logo_path: String::new(),
            mitarbeiter: vec![
                Employee { name: "Max Mustermann".into(), provision: 0.0 },
                Employee { name: "Anna Beispiel".into(), provision: 5.0 },
            ],
            std_mwst: 19.0,
            std_zahlungsziel: 7,
            std_zahlungsbedingungen: "Zahlbar sofort und ohne Abzug.\n\nBei Überweisung tragen Sie bitte im Feld \"Verwendungszweck\" die Rechnungsnummer ein.".into(),
            std_einheit: "Stück".into(),
            naechste_nummer: BTreeMap::new(),
            betreff_vorlage: BTreeMap::new(),
            ablage: BTreeMap::new(),
            mail_betreff: "{Dokument} {Nummer}".into(),
            mail_text: "Sehr geehrte Damen und Herren,\n\nanbei erhalten Sie unser Dokument {Dokument} {Nummer}.\n\nMit freundlichen Grüßen".into(),
            skonto_prozent: 2.0,
            skonto_tage: 7,
            kontenrahmen: 0,
            mail_eigen: false,
            mail_kopie: false,
            mail_name: String::new(),
            mail_adresse: String::new(),
            smtp_server: String::new(),
            smtp_user: String::new(),
            smtp_pass: String::new(),
            smtp_port: 587,
            smtp_ssl: true,
            signaturen: vec![],
            signatur: String::new(),
        }
    }
}

impl Company {
    pub fn owner(&self) -> String {
        format!("{} {}", self.vorname, self.nachname).trim().to_string()
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct CashEntry {
    pub id: u64,
    pub datum: NaiveDate,
    pub text: String,
    pub einnahme: bool,
    pub betrag: f64,
    pub mwst: f64,
    #[serde(default)]
    pub nummer: u32,
    #[serde(default)]
    pub bearbeiter: String,
    #[serde(default)]
    pub kasse: String,
    #[serde(default)]
    pub konto: String,
    /// file name of the linked receipt inside the receipt folder ("" = none)
    #[serde(default)]
    pub beleg: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Expense {
    pub id: u64,
    pub datum: NaiveDate,
    pub lieferant: String,
    pub kategorie: String,
    pub beschreibung: String,
    pub brutto: f64,
    pub mwst: f64,
    pub bezahlt: bool,
    /// file name of the linked receipt inside the receipt folder ("" = none)
    #[serde(default)]
    pub beleg: String,
    /// own booking account (number of the chart of accounts, "" = from the category)
    #[serde(default)]
    pub konto: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct TextBlock {
    pub titel: String,
    pub text: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Db {
    pub company: Company,
    pub contacts: Vec<Contact>,
    pub articles: Vec<Article>,
    pub documents: Vec<Document>,
    pub cash: Vec<CashEntry>,
    pub expenses: Vec<Expense>,
    pub textblocks: Vec<TextBlock>,
    pub mahngebuehr: [f64; 3],
    pub mahntexte: [String; 3],
    pub kasse_anfang: f64,
    pub style: u8,
    pub notizen: String,
    pub next_id: u64,
    /// time of the last backup, "TT.MM.JJJJ hh:mm:ss"
    #[serde(default)]
    pub letzte_sicherung: String,
    #[serde(default)]
    pub sicherung_erinnern: bool,
    #[serde(default = "seven")]
    pub sicherung_tage: u32,
    /// imported bank account transactions (CSV from the bank)
    #[serde(default)]
    pub bank: Vec<BankTx>,
    /// column widths of the bank account list (set by the person)
    #[serde(default)]
    pub bank_cols: Vec<f32>,
    /// column widths of the lists (key = list name)
    #[serde(default)]
    pub col_widths: std::collections::BTreeMap<String, Vec<f32>>,
    /// GitHub repository the program is published in ("owner/repo"), for updates
    #[serde(default)]
    pub update_repo: String,
}

/// One transaction of the bank account, as imported from the bank's CSV file.
#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct BankTx {
    pub id: u64,
    pub datum: NaiveDate,
    #[serde(default)]
    pub valuta: Option<NaiveDate>,
    /// own account (IBAN) the transaction belongs to
    #[serde(default)]
    pub konto: String,
    /// kind given by the bank, e.g. GUTSCHRIFT, LASTSCHRIFT
    #[serde(default)]
    pub art: String,
    /// payer or payee
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub iban: String,
    #[serde(default)]
    pub zweck: String,
    pub betrag: f64,
    #[serde(default)]
    pub waehrung: String,
    /// invoice the transaction was matched with
    #[serde(default)]
    pub doc: Option<u64>,
    /// expense created from this transaction
    #[serde(default)]
    pub ausgabe: Option<u64>,
    /// cash book entry created from this transaction
    #[serde(default)]
    pub kasse: Option<u64>,
}

fn seven() -> u32 {
    7
}

impl Db {
    pub fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
    pub fn contact(&self, id: u64) -> Option<&Contact> {
        self.contacts.iter().find(|c| c.id == id)
    }
    /// Heading text before the number, e.g. "Rechnung {Jahr}-".
    pub fn betreff_template(&self, typ: DocType) -> String {
        match self.company.betreff_vorlage.get(typ.name()) {
            Some(t) if !t.trim().is_empty() => t.clone(),
            _ => default_betreff_template(typ).into(),
        }
    }
    /// Full heading of a document, e.g. "Rechnung 2026-0397".
    pub fn betreff_for(&self, typ: DocType, jahr: i32, nummer: u32) -> String {
        format!("{}{:04}", self.betreff_template(typ).replace("{Jahr}", &jahr.to_string()), nummer)
    }
    /// Numbers run on across the years (only the year in the heading changes).
    pub fn next_doc_number(&self, typ: DocType, _jahr: i32) -> u32 {
        let used = self
            .documents
            .iter()
            .filter(|x| x.typ == typ)
            .map(|x| x.nummer)
            .max()
            .unwrap_or(0);
        let configured = self.company.naechste_nummer.get(typ.name()).copied().unwrap_or(1);
        (used + 1).max(configured)
    }
    pub fn next_contact_number(&self, kind: ContactKind) -> u32 {
        self.contacts.iter().filter(|c| c.kind == kind).map(|c| c.nummer).max().unwrap_or(0) + 1
    }
    pub fn new_document(&mut self, typ: DocType) -> Document {
        let dt = today();
        let jahr = dt.year();
        let nummer = self.next_doc_number(typ, jahr);
        let id = self.new_id();
        Document {
            id,
            typ,
            nummer,
            jahr,
            betreff: self.betreff_for(typ, jahr, nummer),
            datum: dt,
            faellig: dt + chrono::Days::new(self.company.std_zahlungsziel as u64),
            faelligkeit_anzeigen: typ == DocType::Rechnung,
            leistungszeitraum: String::new(),
            referenz: String::new(),
            bearbeiter: String::new(),
            kunde_id: None,
            kundennr: String::new(),
            adresse: Address::default(),
            projekt: String::new(),
            kommentar: String::new(),
            positionen: vec![],
            zahlungsbedingungen: if typ == DocType::Rechnung { self.company.std_zahlungsbedingungen.clone() } else { String::new() },
            vortext: typ.intro().into(),
            schlusstext: String::new(),
            skonto_prozent: 0.0,
            skonto_tage: 0,
            brutto_preise: false,
            status: DocStatus::Offen,
            zahlungen: vec![],
            mahnstufe: 0,
            wiederholung_monate: 0,
            naechste_wiederholung: None,
            uid: String::new(),
            keine_mwst: false,
            lieferadresse: String::new(),
            kunde_email: String::new(),
            qr_code: true,
        }
    }
    /// Copies a document into a new one of another type ("Kopieren in ...").
    pub fn copy_document(&mut self, src: &Document, typ: DocType) -> Document {
        let mut n = self.new_document(typ);
        n.kunde_id = src.kunde_id;
        n.kundennr = src.kundennr.clone();
        n.adresse = src.adresse.clone();
        n.projekt = src.projekt.clone();
        n.positionen = src.positionen.clone();
        n.leistungszeitraum = src.leistungszeitraum.clone();
        n.referenz = src.betreff.clone();
        n.bearbeiter = src.bearbeiter.clone();
        n.brutto_preise = src.brutto_preise;
        n.uid = src.uid.clone();
        n.keine_mwst = src.keine_mwst;
        n.lieferadresse = src.lieferadresse.clone();
        n.kunde_email = src.kunde_email.clone();
        n
    }
}

pub fn default_betreff_template(typ: DocType) -> &'static str {
    match typ {
        DocType::Angebot => "Angebot {Jahr}-",
        DocType::Auftrag => "Auftragsbestätigung {Jahr}-",
        DocType::Lieferschein => "Lieferschein {Jahr}-",
        DocType::Rechnung => "Rechnung {Jahr}-",
        DocType::Gutschrift => "Gutschrift {Jahr}-",
        DocType::Bestellung => "Bestellung {Jahr}-",
    }
}
