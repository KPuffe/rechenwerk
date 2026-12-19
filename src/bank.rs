//! Bank account: import the account transactions the bank offers as CSV download
//! (Sparkasse "CSV-CAMT" / "CSV-MT940" and similar layouts of other banks) and show them in
//! an own window, matched against the invoices and the open items.

use crate::kit::*;
use crate::models::*;
use crate::{App, Screen};
use egui::{pos2, vec2, Align2, Color32, Context, Rect, Sense, Stroke};

// ------------------------------------------------------------------------------------------------
// CSV reading

/// Text of the file: UTF-8, else Windows-1252 (what German banks usually write).
fn decode(bytes: &[u8]) -> String {
    let b = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => b
            .iter()
            .map(|&c| match c {
                0x80 => '€',
                0x84 => '„',
                0x93 => '“',
                0x96 => '–',
                _ => c as char,
            })
            .collect(),
    }
}

/// Splits CSV text into rows of fields (quotes may contain separators and line breaks).
fn records(text: &str, sep: char) -> Vec<Vec<String>> {
    let mut rows = vec![];
    let mut row = vec![];
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            quoted = true;
        } else if c == sep {
            row.push(std::mem::take(&mut cur));
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut cur));
            if row.iter().any(|f| !f.trim().is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else {
            cur.push(c);
        }
    }
    row.push(cur);
    if row.iter().any(|f| !f.trim().is_empty()) {
        rows.push(row);
    }
    rows
}

fn norm(h: &str) -> String {
    h.trim().to_lowercase().replace('ä', "ae").replace('ö', "oe").replace('ü', "ue").replace('ß', "ss")
}

fn parse_day(s: &str) -> Option<chrono::NaiveDate> {
    let s = s.trim();
    // "05.11.26" has a two-digit year, "05.11.2026" a full one
    let short = s.rsplit(['.', '/']).next().map(|y| y.len() == 2).unwrap_or(false);
    let forms: &[&str] = if short { &["%d.%m.%y", "%d/%m/%y"] } else { &["%d.%m.%Y", "%Y-%m-%d", "%d/%m/%Y"] };
    for f in forms {
        if let Ok(d) = chrono::NaiveDate::parse_from_str(s, f) {
            return Some(d);
        }
    }
    None
}

fn parse_amount(s: &str) -> Option<f64> {
    let mut t: String = s.trim().replace(['€', ' ', '\u{a0}'], "").replace("EUR", "");
    if t.contains(',') {
        t = t.replace('.', "").replace(',', ".");
    }
    let neg = t.ends_with('-');
    let t = t.trim_end_matches('-').trim_start_matches('+');
    t.parse::<f64>().ok().map(|v| if neg { -v } else { v })
}

/// Reads the transactions of a bank CSV file.
pub fn parse_csv(bytes: &[u8]) -> Result<Vec<BankTx>, String> {
    let text = decode(bytes);
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let sep = [';', '\t', ','].into_iter().max_by_key(|c| first.matches(*c).count()).unwrap_or(';');
    let rows = records(&text, sep);
    // header: the first row naming a date and an amount column
    let hi = rows
        .iter()
        .position(|r| {
            let n: Vec<String> = r.iter().map(|h| norm(h)).collect();
            n.iter().any(|h| h.contains("buchungstag") || h.contains("buchungsdatum") || h == "datum") && n.iter().any(|h| h.starts_with("betrag") || h == "umsatz")
        })
        .ok_or("In der Datei wurde keine Kopfzeile mit Buchungstag und Betrag gefunden. Bitte im Online-Banking das Format CSV (z. B. CSV-CAMT) wählen.")?;
    let head: Vec<String> = rows[hi].iter().map(|h| norm(h)).collect();
    let find = |pred: &dyn Fn(&str) -> bool| head.iter().position(|h| pred(h));
    let c_datum = find(&|h| h.contains("buchungstag") || h.contains("buchungsdatum")).or_else(|| find(&|h| h == "datum"));
    let c_valuta = find(&|h| h.contains("valuta") || h.contains("wertstellung"));
    let c_konto = find(&|h| h.contains("auftragskonto"));
    let c_art = find(&|h| h == "buchungstext" || h.contains("umsatzart") || h == "vorgang" || h.contains("buchungsart"));
    let c_zweck = find(&|h| h.contains("verwendungszweck"));
    let c_name = find(&|h| h.contains("beguenstigter") || h.contains("zahlungspflichtiger") || h.contains("zahlungsbeteiligte") || h.contains("empfaenger") || h.contains("auftraggeber") || h == "name");
    let c_iban = find(&|h| h.contains("iban") && !h.contains("auftragskonto")).or_else(|| find(&|h| h == "kontonummer"));
    let c_betrag = find(&|h| h.starts_with("betrag") || h == "umsatz");
    let c_wae = find(&|h| h.starts_with("waehrung"));
    let (Some(c_datum), Some(c_betrag)) = (c_datum, c_betrag) else { return Err("Spalten Buchungstag/Betrag fehlen.".into()) };
    let get = |r: &Vec<String>, c: Option<usize>| c.and_then(|i| r.get(i)).map(|s| s.trim().to_string()).unwrap_or_default();
    let mut out = vec![];
    for r in rows.iter().skip(hi + 1) {
        let Some(datum) = parse_day(&get(r, Some(c_datum))) else { continue };
        let Some(betrag) = parse_amount(&get(r, Some(c_betrag))) else { continue };
        out.push(BankTx {
            id: 0,
            datum,
            valuta: parse_day(&get(r, c_valuta)),
            konto: get(r, c_konto),
            art: get(r, c_art),
            name: get(r, c_name),
            iban: get(r, c_iban),
            zweck: get(r, c_zweck).split_whitespace().collect::<Vec<_>>().join(" "),
            betrag,
            waehrung: { let w = get(r, c_wae); if w.is_empty() { "EUR".into() } else { w } },
            doc: None,
            ausgabe: None,
            kasse: None,
        });
    }
    if out.is_empty() {
        return Err("Die Datei enthält keine Umsätze.".into());
    }
    Ok(out)
}

/// Same transaction? Tolerant of the differences between the bank's CSV formats
/// (CAMT / MT940: spaces, punctuation, shortened purpose texts, missing name).
fn same(a: &BankTx, b: &BankTx) -> bool {
    if a.datum != b.datum || (a.betrag - b.betrag).abs() >= 0.005 {
        return false;
    }
    let (na, nb) = (squash(&a.name), squash(&b.name));
    let name_ok = na.is_empty() || nb.is_empty() || na == nb || na.starts_with(&nb) || nb.starts_with(&na);
    let (za, zb) = (squash(&a.zweck), squash(&b.zweck));
    let n = za.chars().count().min(zb.chars().count()).min(30);
    let zweck_ok = za == zb || (n >= 8 && za.chars().take(n).eq(zb.chars().take(n)));
    name_ok && zweck_ok
}

/// Adds new transactions; ones already in the list are skipped. A transaction that really
/// occurs twice (same day, amount and text) is kept twice, but importing the file again or an
/// overlapping period adds nothing. Returns (new, skipped).
pub fn merge(db: &mut Db, txs: Vec<BankTx>) -> (usize, usize) {
    let mut n = 0;
    let mut skip = 0;
    let mut used: std::collections::HashSet<u64> = std::collections::HashSet::new();
    for mut t in txs {
        if let Some(b) = db.bank.iter().find(|b| !used.contains(&b.id) && same(b, &t)) {
            used.insert(b.id);
            skip += 1;
            continue;
        }
        t.id = db.new_id();
        used.insert(t.id);
        db.bank.push(t);
        n += 1;
    }
    db.bank.sort_by(|a, b| b.datum.cmp(&a.datum).then(b.id.cmp(&a.id)));
    (n, skip)
}

// ------------------------------------------------------------------------------------------------
// matching with invoices

fn squash(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase()
}

/// Suggested open invoice for an incoming payment and the reason.
pub fn suggest(db: &Db, t: &BankTx) -> Option<(u64, &'static str)> {
    if t.betrag <= 0.0 || t.doc.is_some() {
        return None;
    }
    let open: Vec<&Document> = db.documents.iter().filter(|d| d.typ == DocType::Rechnung && d.status != DocStatus::Storniert && d.open_amount() > 0.005).collect();
    let z = squash(&t.zweck);
    // invoice number in the purpose (e.g. "Rechnung 2026-0354", "RE 20260354")
    let by_nr: Vec<&&Document> = open.iter().filter(|d| { let n = squash(&d.number_text()); n.len() >= 5 && z.contains(&n) }).collect();
    if by_nr.len() == 1 {
        let d = by_nr[0];
        return Some((d.id, if (d.open_amount() - t.betrag).abs() < 0.01 { "Rechnungsnummer und Betrag passen" } else { "Rechnungsnummer im Verwendungszweck" }));
    }
    let by_amount: Vec<&&Document> = open.iter().filter(|d| (d.open_amount() - t.betrag).abs() < 0.01).collect();
    let name = squash(&t.name);
    let with_name: Vec<&&&Document> = by_amount
        .iter()
        .filter(|d| {
            let f = squash(&d.adresse.firma);
            let n = squash(&d.adresse.name);
            (!f.is_empty() && f.len() >= 4 && (name.contains(&f) || f.contains(&name) && name.len() >= 4)) || (!n.is_empty() && n.len() >= 4 && name.contains(&n))
        })
        .collect();
    if with_name.len() == 1 {
        return Some((with_name[0].id, "Betrag und Name passen"));
    }
    if by_amount.len() == 1 {
        return Some((by_amount[0].id, "Betrag passt"));
    }
    None
}

fn bank_note(t: &BankTx) -> String {
    let n = if t.name.is_empty() { "Überweisung".to_string() } else { t.name.clone() };
    format!("Bank: {}", n)
}

impl App {
    /// Books an incoming payment on an invoice and links both.
    pub fn bank_book(&mut self, tx_id: u64, doc_id: u64) -> Option<String> {
        let t = self.db.bank.iter().find(|t| t.id == tx_id)?.clone();
        let d = self.db.documents.iter_mut().find(|d| d.id == doc_id)?;
        d.zahlungen.push(Payment { datum: t.datum, betrag: t.betrag, kommentar: bank_note(&t) });
        if d.gross() - d.paid() <= 0.005 {
            d.status = DocStatus::Bezahlt;
        }
        let msg = format!("{:.2} € auf {} gebucht", t.betrag, d.betreff).replace('.', ",");
        if let Some(x) = self.db.bank.iter_mut().find(|x| x.id == tx_id) {
            x.doc = Some(doc_id);
        }
        self.save();
        Some(msg)
    }

    /// Takes a booked payment back off the invoice.
    pub fn bank_unbook(&mut self, tx_id: u64) {
        let Some(t) = self.db.bank.iter().find(|t| t.id == tx_id).cloned() else { return };
        if let Some(doc_id) = t.doc {
            if let Some(d) = self.db.documents.iter_mut().find(|d| d.id == doc_id) {
                let note = bank_note(&t);
                if let Some(i) = d.zahlungen.iter().position(|z| z.datum == t.datum && (z.betrag - t.betrag).abs() < 0.005 && z.kommentar == note) {
                    d.zahlungen.remove(i);
                }
                if d.status == DocStatus::Bezahlt && d.gross() - d.paid() > 0.005 {
                    d.status = DocStatus::Offen;
                }
            }
        }
        if let Some(x) = self.db.bank.iter_mut().find(|x| x.id == tx_id) {
            x.doc = None;
        }
        self.save();
    }
}

// ------------------------------------------------------------------------------------------------
// window

pub struct BankView {
    pub open: bool,
    /// 0 = all, 1 = incoming, 2 = outgoing
    pub kind: u8,
    pub only_open: bool,
    pub search: String,
    pub sel: Option<u64>,
    pub pick: Option<u64>,
    pos: Option<egui::Pos2>,
    /// takeover form: VAT rate and booking account for the selected transaction
    ust: String,
    konto: String,
    form_for: Option<u64>,
    /// column being dragged (index) – widths are saved when the drag ends
    dragging: bool,
}

impl Default for BankView {
    fn default() -> Self {
        BankView { open: false, kind: 0, only_open: false, search: String::new(), sel: None, pick: None, pos: None, ust: String::new(), konto: String::new(), form_for: None, dragging: false }
    }
}

const COLS: [(&str, bool); 5] = [("Datum", false), ("Name", false), ("Verwendungszweck", false), ("Betrag €", true), ("Abgleich", false)];
const DEFAULT_W: [f32; 5] = [90.0, 230.0, 420.0, 100.0, 260.0];
const MIN_W: f32 = 50.0;

fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{} …", s.chars().take(n).collect::<String>().trim_end())
    }
}

impl App {
    /// Fills the expense form with a bank transaction and shows the expense screen;
    /// the expense is created (and linked) when "Erfassen" is clicked there.
    pub fn bank_to_expense(&mut self, tx_id: u64, ust: f64, konto: &str) -> Option<String> {
        let t = self.db.bank.iter().find(|t| t.id == tx_id)?.clone();
        let skr = self.db.company.kontenrahmen.min(1);
        let kat = konto.trim().parse::<u32>().ok().and_then(|n| crate::konten::name(skr, n)).map(|s| s.to_string()).unwrap_or_default();
        self.exp_form = (fmt_date(t.datum), if t.name.is_empty() { t.art.clone() } else { t.name.clone() }, kat, money(t.betrag.abs()), true);
        self.exp = crate::finance::ExpEdit { edit: None, beschreibung: short(&t.zweck, 120), ust: money(ust), konto: konto.trim().to_string(), bank_tx: Some(tx_id) };
        if self.screen != Screen::Expenses {
            self.go(Screen::Expenses);
        }
        Some("In die Eingabemaske der Ausgaben übernommen – bitte prüfen und „Erfassen“ klicken".into())
    }

    /// Fills the cash book form with a bank transaction and shows the cash book;
    /// the booking is created (and linked) when "Speichern" is clicked there.
    pub fn bank_to_cash(&mut self, tx_id: u64, ust: f64, konto: &str) -> Option<String> {
        let t = self.db.bank.iter().find(|t| t.id == tx_id)?.clone();
        let who = if t.name.is_empty() { t.art.clone() } else { t.name.clone() };
        let text = if t.zweck.is_empty() { who } else { short(&format!("{} – {}", who, t.zweck), 140) };
        let f = &mut self.cash_form;
        f.clear();
        f.sel = None;
        f.datum = t.datum;
        f.month = (chrono::Datelike::year(&t.datum), chrono::Datelike::month(&t.datum));
        f.all = false;
        f.text = text;
        f.ein = if t.betrag > 0.0 { money(t.betrag) } else { "0,00".into() };
        f.aus = if t.betrag < 0.0 { money(-t.betrag) } else { "0,00".into() };
        f.ust = money(ust);
        f.konto = konto.trim().to_string();
        f.bank_tx = Some(tx_id);
        if f.kasse.trim().is_empty() {
            f.kasse = "Standardkasse".into();
        }
        if self.screen != Screen::Cashbook {
            self.go(Screen::Cashbook);
        }
        Some("In die Eingabemaske des Kassenbuchs übernommen – bitte prüfen und „Speichern“ klicken".into())
    }

    /// Removes the expense / cash entry that was made from a bank transaction.
    pub fn bank_undo_takeover(&mut self, tx_id: u64) {
        let Some(t) = self.db.bank.iter().find(|t| t.id == tx_id).cloned() else { return };
        if let Some(e) = t.ausgabe {
            self.db.expenses.retain(|x| x.id != e);
        }
        if let Some(c) = t.kasse {
            self.db.cash.retain(|x| x.id != c);
        }
        if let Some(x) = self.db.bank.iter_mut().find(|x| x.id == tx_id) {
            x.ausgabe = None;
            x.kasse = None;
        }
        self.save();
    }
}

const VIEW_ID: &str = "bank_fenster";

impl App {
    pub fn open_bank(&mut self, ctx: &Context) {
        if !self.bank.open {
            let r = ctx.input(|i| i.viewport().outer_rect).unwrap_or(Rect::from_min_size(pos2(100.0, 60.0), vec2(1200.0, 800.0)));
            let mon = ctx.input(|i| i.viewport().monitor_size).unwrap_or(vec2(1920.0, 1080.0));
            let x = if r.right() + 700.0 <= mon.x { r.right() + 4.0 } else { (mon.x - 1000.0).max(0.0) };
            self.bank.pos = Some(pos2(x, r.top().max(0.0)));
        } else {
            ctx.send_viewport_cmd_to(egui::ViewportId::from_hash_of(VIEW_ID), egui::ViewportCommand::Focus);
        }
        self.bank.open = true;
    }

    pub fn bank_window(&mut self, ctx: &Context) {
        if !self.bank.open {
            return;
        }
        let mut b = egui::ViewportBuilder::default().with_title(format!("Bankkonto – {}", crate::APP_NAME)).with_inner_size([1000.0, 860.0]).with_min_inner_size([700.0, 420.0]);
        if let Some(p) = self.bank.pos {
            b = b.with_position(p);
        }
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of(VIEW_ID), b, |ctx, class| {
            if class == egui::ViewportClass::Embedded {
                let mut open = true;
                egui::Window::new("Bankkonto").open(&mut open).resizable(true).default_size([1100.0, 800.0]).min_size([600.0, 400.0]).default_pos([300.0, 60.0]).show(ctx, |ui| {
                    ui.set_min_height(760.0);
                    self.bank_ui(ui);
                });
                if !open {
                    self.bank.open = false;
                }
            } else {
                egui::CentralPanel::default().show(ctx, |ui| self.bank_ui(ui));
                if ctx.input(|i| i.viewport().close_requested()) {
                    self.bank.open = false;
                }
            }
        });
    }

    fn bank_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut note: Option<String> = None;
        let mut import = |app: &mut App, paths: Vec<std::path::PathBuf>| {
            let mut n = 0;
            let mut skip = 0;
            for p in paths {
                match std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| parse_csv(&b)) {
                    Ok(txs) => {
                        let (a, s) = merge(&mut app.db, txs);
                        n += a;
                        skip += s;
                    }
                    Err(e) => note = Some(format!("{}: {}", p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), e)),
                }
            }
            if n + skip > 0 {
                app.save();
                note = Some(if skip > 0 { format!("{} Umsätze importiert, {} schon vorhandene übersprungen", n, skip) } else { format!("{} Umsätze importiert", n) });
            }
        };
        let dropped: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !dropped.is_empty() {
            import(self, dropped);
        }

        // ---- tool bar
        let mut fit_all = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button("CSV importieren …").on_hover_text("Im Online-Banking der Sparkasse: Umsätze > Export > CSV-CAMT (oder CSV-MT940).\nDie Datei kann auch einfach in dieses Fenster gezogen werden.").clicked() {
                if let Some(files) = rfd::FileDialog::new().set_title("Kontoumsätze importieren").add_filter("CSV-Datei", &["csv", "CSV", "txt"]).pick_files() {
                    import(self, files);
                }
            }
            ui.separator();
            let v = &mut self.bank;
            ui.selectable_value(&mut v.kind, 0, "Alle");
            ui.selectable_value(&mut v.kind, 1, "Eingänge");
            ui.selectable_value(&mut v.kind, 2, "Ausgänge");
            ui.separator();
            ui.checkbox(&mut v.only_open, "nur noch nicht erledigte");
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut v.search).hint_text("Suchen (Name, Zweck, Betrag) …").desired_width(220.0));
            ui.separator();
            if ui.button("Spalten an Text anpassen").on_hover_text("Jede Spalte so breit machen, dass der ganze Text zu sehen ist.\nEinzelne Spalten: Trennstrich in der Kopfzeile ziehen, Doppelklick passt die Spalte an.").clicked() {
                fit_all = true;
            }
        });
        ui.separator();

        // ---- list of the shown transactions
        let fl = self.bank.search.trim().to_lowercase();
        let shown: Vec<BankTx> = self
            .db
            .bank
            .iter()
            .filter(|t| match self.bank.kind {
                1 => t.betrag > 0.0,
                2 => t.betrag < 0.0,
                _ => true,
            })
            .filter(|t| !self.bank.only_open || (t.doc.is_none() && t.ausgabe.is_none() && t.kasse.is_none()))
            .filter(|t| fl.is_empty() || t.name.to_lowercase().contains(&fl) || t.zweck.to_lowercase().contains(&fl) || money(t.betrag).contains(&fl) || t.art.to_lowercase().contains(&fl))
            .cloned()
            .collect();
        let ein: f64 = shown.iter().filter(|t| t.betrag > 0.0).map(|t| t.betrag).sum();
        let aus: f64 = shown.iter().filter(|t| t.betrag < 0.0).map(|t| t.betrag).sum();
        let first = shown.iter().map(|t| t.datum).min();
        let last = shown.iter().map(|t| t.datum).max();
        let open_n = shown.iter().filter(|t| t.betrag > 0.0 && t.doc.is_none()).count();
        ui.horizontal(|ui| {
            if let (Some(a), Some(b)) = (first, last) {
                ui.label(format!("{} Umsätze vom {} bis {}", shown.len(), fmt_date(a), fmt_date(b)));
            } else {
                ui.label("Noch keine Umsätze – mit „CSV importieren …“ die Datei aus dem Online-Banking laden.");
            }
            ui.separator();
            ui.label(egui::RichText::new(format!("Eingänge {} €", money(ein))).color(Color32::from_rgb(30, 140, 60)));
            ui.label(egui::RichText::new(format!("Ausgänge {} €", money(aus))).color(Color32::from_rgb(200, 50, 40)));
            ui.separator();
            ui.label(format!("{} Eingänge ohne Rechnung", open_n));
        });

        // ---- detail and matching (bottom)
        let sel = self.bank.sel.and_then(|id| self.db.bank.iter().find(|t| t.id == id)).cloned();
        let mut book: Option<(u64, u64)> = None;
        let mut unbook: Option<u64> = None;
        let mut show_op: Option<u64> = None;
        let mut delete: Option<u64> = None;
        let mut undo: Option<u64> = None;
        let mut take: Option<(u64, bool, f64, String)> = None;
        let mut goto: Option<Screen> = None;
        egui::TopBottomPanel::bottom(egui::Id::new("bank_detail")).min_height(120.0).show_inside(ui, |ui| {
            ui.add_space(4.0);
            let Some(t) = &sel else {
                ui.label("Einen Umsatz anklicken, um ihn mit einer Rechnung abzugleichen.");
                ui.add_space(4.0);
                return;
            };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("{}  {}", fmt_date(t.datum), if t.name.is_empty() { "—" } else { &t.name })).strong());
                ui.label(egui::RichText::new(format!("{} €", money(t.betrag))).strong().color(if t.betrag < 0.0 { Color32::from_rgb(200, 50, 40) } else { Color32::from_rgb(30, 140, 60) }));
                if !t.art.is_empty() {
                    ui.label(egui::RichText::new(&t.art).weak());
                }
            });
            if !t.zweck.is_empty() {
                ui.label(&t.zweck);
            }
            if !t.iban.is_empty() {
                ui.label(egui::RichText::new(format!("IBAN {}", t.iban)).weak());
            }
            ui.add_space(4.0);
            match t.doc.and_then(|id| self.db.documents.iter().find(|d| d.id == id)) {
                Some(d) => {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("✔ Als Zahlung gebucht auf {} – {}", d.betreff, d.adresse.firma)).color(Color32::from_rgb(30, 140, 60)));
                        if ui.button("Zuordnung lösen").on_hover_text("Nimmt die Zahlung wieder von der Rechnung").clicked() {
                            unbook = Some(t.id);
                        }
                        if ui.button("Rechnung in Offenen Posten zeigen").clicked() {
                            show_op = Some(d.id);
                        }
                    });
                }
                None if t.betrag > 0.0 => {
                    let open: Vec<&Document> = self.db.documents.iter().filter(|d| d.typ == DocType::Rechnung && d.status != DocStatus::Storniert && d.open_amount() > 0.005).collect();
                    let sug = suggest(&self.db, t);
                    if self.bank.pick.map(|p| !open.iter().any(|d| d.id == p)).unwrap_or(true) {
                        self.bank.pick = sug.map(|s| s.0);
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Rechnung:");
                        let shown_txt = self.bank.pick.and_then(|p| open.iter().find(|d| d.id == p)).map(|d| format!("{} – {} – offen {} €", d.number_text(), d.adresse.firma, money(d.open_amount()))).unwrap_or_else(|| "bitte wählen".into());
                        egui::ComboBox::from_id_salt(("bank_pick", t.id)).width(380.0).selected_text(shown_txt).show_ui(ui, |ui| {
                            for d in &open {
                                ui.selectable_value(&mut self.bank.pick, Some(d.id), format!("{} – {} – offen {} €", d.number_text(), d.adresse.firma, money(d.open_amount())));
                            }
                        });
                        if let Some((_, why)) = sug {
                            ui.label(egui::RichText::new(format!("Vorschlag: {}", why)).color(Color32::from_rgb(40, 110, 200)));
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.add_enabled(self.bank.pick.is_some(), egui::Button::new("Zahlung auf Rechnung buchen")).clicked() {
                            book = self.bank.pick.map(|p| (t.id, p));
                        }
                        if ui.add_enabled(self.bank.pick.is_some(), egui::Button::new("Rechnung in Offenen Posten zeigen")).clicked() {
                            show_op = self.bank.pick;
                        }
                    });
                }
                None => {}
            }
            // ---- take over into expenses or cash book
            if t.doc.is_none() {
                ui.add_space(2.0);
                let made_exp = t.ausgabe.filter(|id| self.db.expenses.iter().any(|e| e.id == *id));
                let made_cash = t.kasse.and_then(|id| self.db.cash.iter().find(|c| c.id == id)).map(|c| (c.nummer, c.kasse.clone()));
                if made_exp.is_some() || made_cash.is_some() {
                    ui.horizontal(|ui| {
                        let what = match &made_cash {
                            Some((n, k)) => format!("✔ Ins Kassenbuch übernommen ({}, Nr. {})", if k.is_empty() { "Standardkasse" } else { k }, n),
                            None => "✔ In die Ausgaben übernommen".to_string(),
                        };
                        ui.label(egui::RichText::new(what).color(Color32::from_rgb(30, 140, 60)));
                        if ui.button("Übernahme rückgängig").on_hover_text("Löscht die daraus angelegte Ausgabe bzw. Kassenbuchung wieder").clicked() {
                            undo = Some(t.id);
                        }
                        if ui.button(if made_cash.is_some() { "Kassenbuch öffnen" } else { "Ausgaben öffnen" }).clicked() {
                            goto = Some(if made_cash.is_some() { Screen::Cashbook } else { Screen::Expenses });
                        }
                    });
                } else {
                    if self.bank.form_for != Some(t.id) {
                        self.bank.form_for = Some(t.id);
                        self.bank.ust = money(if t.betrag < 0.0 { self.db.company.std_mwst } else { 0.0 });
                        self.bank.konto.clear();
                    }
                    let skr = self.db.company.kontenrahmen.min(1);
                    ui.horizontal(|ui| {
                        ui.label("Übernehmen mit USt. %");
                        egui::ComboBox::from_id_salt("bank_ust").width(70.0).selected_text(self.bank.ust.clone()).show_ui(ui, |ui| {
                            for v in ["0,00", "7,00", "19,00"] {
                                ui.selectable_value(&mut self.bank.ust, v.to_string(), v);
                            }
                        });
                        ui.label("Konto");
                        let (r, _) = ui.allocate_exact_size(vec2(260.0, 22.0), Sense::hover());
                        crate::konten::picker(ui, r, "bank_konto", skr, &mut self.bank.konto, "automatisch");
                        let ust = parse_num(&self.bank.ust).unwrap_or(0.0);
                        if ui.add_enabled(t.betrag < 0.0, egui::Button::new("In Ausgaben-Maske übernehmen")).on_hover_text("Trägt Datum, Empfänger, Zweck und Betrag in die Eingabemaske der Ausgaben ein").clicked() {
                            take = Some((t.id, false, ust, self.bank.konto.clone()));
                        }
                        if ui.button("In Kassenbuch-Maske übernehmen").on_hover_text(if t.betrag < 0.0 { "Trägt den Umsatz als Ausgabe in die Eingabemaske des Kassenbuchs ein" } else { "Trägt den Umsatz als Einnahme in die Eingabemaske des Kassenbuchs ein" }).clicked() {
                            take = Some((t.id, true, ust, self.bank.konto.clone()));
                        }
                    });
                }
            }
            ui.horizontal(|ui| {
                if ui.small_button("Umsatz aus der Liste entfernen").on_hover_text("Nur aus dieser Liste – beim nächsten Import kommt er wieder").clicked() {
                    delete = Some(t.id);
                }
            });
            ui.add_space(4.0);
        });

        // ---- table: columns can be resized by dragging the dividers in the header
        egui::CentralPanel::default().frame(egui::Frame::none()).show_inside(ui, |ui| {
            let mut widths: [f32; 5] = DEFAULT_W;
            if self.db.bank_cols.len() == 5 {
                for k in 0..5 {
                    widths[k] = self.db.bank_cols[k].max(MIN_W);
                }
            }
            let ink = ui.visuals().text_color();
            let green = Color32::from_rgb(30, 140, 60);
            let texts: Vec<[(String, Color32); 5]> = shown
                .iter()
                .map(|t| {
                    let (abgleich, acol) = match t.doc.and_then(|id| self.db.documents.iter().find(|d| d.id == id)) {
                        Some(d) => (format!("✔ {}", d.number_text()), green),
                        None => {
                            if let Some(c) = t.kasse.and_then(|id| self.db.cash.iter().find(|c| c.id == id)) {
                                (format!("✔ Kassenbuch Nr. {}", c.nummer), green)
                            } else if t.ausgabe.map(|id| self.db.expenses.iter().any(|e| e.id == id)).unwrap_or(false) {
                                ("✔ Ausgaben".to_string(), green)
                            } else if t.betrag > 0.0 {
                                match suggest(&self.db, t).and_then(|(id, _)| self.db.documents.iter().find(|d| d.id == id)) {
                                    Some(d) => (format!("Vorschlag: {}", d.number_text()), Color32::from_rgb(40, 110, 200)),
                                    None => ("offen – keine Rechnung gefunden".into(), Color32::from_rgb(190, 120, 20)),
                                }
                            } else {
                                ("noch nicht übernommen".into(), Color32::from_rgb(150, 155, 165))
                            }
                        }
                    };
                    [
                        (fmt_date(t.datum), ink),
                        (if t.name.is_empty() { t.art.clone() } else { t.name.clone() }, ink),
                        (t.zweck.clone(), ink),
                        (money(t.betrag), if t.betrag < 0.0 { Color32::from_rgb(200, 50, 40) } else { green }),
                        (abgleich, acol),
                    ]
                })
                .collect();
            let text_w = |ui: &egui::Ui, s: &str, b: bool| ui.fonts(|f| f.layout_no_wrap(s.to_string(), if b { bold(12.5) } else { reg(12.5) }, Color32::BLACK).size().x);
            let fit = |ui: &egui::Ui, k: usize| -> f32 {
                let mut m = text_w(ui, COLS[k].0, true);
                for r in &texts {
                    m = m.max(text_w(ui, &r[k].0, false));
                }
                (m + 22.0).clamp(MIN_W, 1400.0)
            };
            let mut changed = false;
            let mut save_now = false;
            if fit_all {
                for k in 0..5 {
                    widths[k] = fit(ui, k);
                }
                changed = true;
                save_now = true;
            }
            let rh = 24.0;
            let mut click = None;
            egui::ScrollArea::horizontal().id_salt("bank_h").auto_shrink([false, false]).show(ui, |ui| {
                let total: f32 = widths.iter().sum::<f32>() + 12.0;
                let w = total.max(ui.available_width());
                let (hr, _) = ui.allocate_exact_size(vec2(w, 26.0), Sense::hover());
                ui.painter().rect_filled(hr, 0.0, ui.visuals().faint_bg_color);
                let mut x = hr.left() + 6.0;
                for k in 0..5 {
                    let (name, right) = COLS[k];
                    let px = if right { x + widths[k] - 12.0 } else { x };
                    ui.painter().with_clip_rect(Rect::from_min_max(pos2(x, hr.top()), pos2(x + widths[k] - 8.0, hr.bottom()))).text(
                        pos2(px, hr.center().y),
                        if right { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER },
                        name,
                        bold(12.5),
                        ui.visuals().strong_text_color(),
                    );
                    x += widths[k];
                    // divider to drag
                    let hx = x - 4.0;
                    let hrect = Rect::from_center_size(pos2(hx, hr.center().y), vec2(10.0, hr.height()));
                    let resp = ui
                        .interact(hrect, ui.id().with(("bank_col", k)), Sense::click_and_drag())
                        .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
                        .on_hover_text("Ziehen ändert die Spaltenbreite · Doppelklick passt sie an den Text an");
                    let active = resp.hovered() || resp.dragged();
                    ui.painter().line_segment(
                        [pos2(hx, hr.top() + 4.0), pos2(hx, hr.bottom() - 4.0)],
                        Stroke::new(if active { 2.0 } else { 1.0 }, if active { ui.visuals().selection.stroke.color } else { ui.visuals().widgets.noninteractive.bg_stroke.color }),
                    );
                    if resp.dragged() {
                        widths[k] = (widths[k] + resp.drag_delta().x).max(MIN_W);
                        changed = true;
                    }
                    if resp.drag_stopped() {
                        save_now = true;
                    }
                    if resp.double_clicked() {
                        widths[k] = fit(ui, k);
                        changed = true;
                        save_now = true;
                    }
                }
                egui::ScrollArea::vertical().id_salt("bank_v").auto_shrink([false, false]).show_rows(ui, rh, shown.len(), |ui, range| {
                    for i in range {
                        let t = &shown[i];
                        let (r, resp) = ui.allocate_exact_size(vec2(w, rh), Sense::click());
                        let selected = self.bank.sel == Some(t.id);
                        let bg = if selected { ui.visuals().selection.bg_fill } else if resp.hovered() { ui.visuals().widgets.hovered.weak_bg_fill } else if i % 2 == 1 { ui.visuals().faint_bg_color } else { Color32::TRANSPARENT };
                        ui.painter().rect_filled(r, 0.0, bg);
                        let mut x = r.left() + 6.0;
                        let mut hidden: Option<String> = None;
                        let hover_x = resp.hover_pos().map(|p| p.x);
                        for (k, (txt, col)) in texts[i].iter().enumerate() {
                            let cell = Rect::from_min_max(pos2(x, r.top()), pos2(x + widths[k] - 8.0, r.bottom()));
                            let p = ui.painter().with_clip_rect(cell);
                            let g = p.layout_no_wrap(txt.clone(), reg(12.5), *col);
                            let tw = g.size().x;
                            let pos = if COLS[k].1 { pos2(cell.right() - 4.0 - tw, r.center().y - g.size().y / 2.0) } else { pos2(cell.left(), r.center().y - g.size().y / 2.0) };
                            p.galley(pos, g, *col);
                            if tw > cell.width() && hover_x.map(|hx| hx >= cell.left() && hx <= cell.right() + 8.0).unwrap_or(false) {
                                hidden = Some(txt.clone());
                            }
                            x += widths[k];
                        }
                        ui.painter().line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(0.5_f32, ui.visuals().widgets.noninteractive.bg_stroke.color));
                        let resp = match hidden {
                            Some(h) => resp.on_hover_text(h),
                            None => resp,
                        };
                        if resp.clicked() {
                            click = Some(t.id);
                        }
                    }
                });
            });
            if changed {
                self.db.bank_cols = widths.to_vec();
            }
            if save_now {
                self.save();
            }
            if let Some(id) = click {
                self.bank.sel = Some(id);
                self.bank.pick = None;
            }
        });

        if let Some((t, d)) = book {
            note = self.bank_book(t, d);
            self.bank.pick = None;
        }
        if let Some(t) = unbook {
            self.bank_unbook(t);
            note = Some("Zuordnung gelöst – die Rechnung ist wieder offen".into());
        }
        if let Some((id, cash, ust, konto)) = take {
            note = if cash { self.bank_to_cash(id, ust, &konto) } else { self.bank_to_expense(id, ust, &konto) };
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
        }
        if let Some(t) = undo {
            self.bank_undo_takeover(t);
            note = Some("Übernahme rückgängig gemacht".into());
        }
        if let Some(s) = goto {
            if self.screen != s {
                self.go(s);
            }
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
        }
        if let Some(t) = delete {
            self.db.bank.retain(|x| x.id != t);
            self.bank.sel = None;
            self.save();
        }
        if let Some(d) = show_op {
            self.op_sel = Some(d);
            self.op_only_open = false;
            if self.screen != Screen::OpenItems {
                self.go(Screen::OpenItems);
            }
            let main = egui::ViewportId::ROOT;
            ctx.send_viewport_cmd_to(main, egui::ViewportCommand::Focus);
        }
        if let Some(n) = note {
            self.toast(&ctx, n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparkasse_camt() {
        let csv = "\"Auftragskonto\";\"Buchungstag\";\"Valutadatum\";\"Buchungstext\";\"Verwendungszweck\";\"Glaeubiger ID\";\"Mandatsreferenz\";\"Kundenreferenz (End-to-End)\";\"Sammlerreferenz\";\"Lastschrift Ursprungsbetrag\";\"Auslagenersatz Ruecklastschrift\";\"Beguenstigter/Zahlungspflichtiger\";\"Kontonummer/IBAN\";\"BIC (SWIFT-Code)\";\"Betrag\";\"Waehrung\";\"Info\"\r\n\
\"DE00123\";\"05.11.26\";\"05.11.26\";\"GUTSCHR. UEBERWEISUNG\";\"Rechnung 2026-0354 Danke\";\"\";\"\";\"\";\"\";\"\";\"\";\"Klinikum am Wald GmbH\";\"DE99\";\"BIC\";\"66,05\";\"EUR\";\"Umsatz gebucht\"\r\n\
\"DE00123\";\"06.11.26\";\"06.11.26\";\"LASTSCHRIFT\";\"Strom November\";\"\";\"\";\"\";\"\";\"\";\"\";\"Stadtwerke\";\"DE98\";\"BIC\";\"-1.234,50\";\"EUR\";\"Umsatz gebucht\"\r\n";
        let mut bytes: Vec<u8> = vec![];
        for c in csv.chars() {
            bytes.push(c as u8);
        }
        let v = parse_csv(&bytes).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].datum, chrono::NaiveDate::from_ymd_opt(2026, 11, 5).unwrap());
        assert_eq!(v[0].name, "Klinikum am Wald GmbH");
        assert!((v[1].betrag + 1234.5).abs() < 0.001);
        let mut db = crate::sample::sample_db();
        let (n, s) = merge(&mut db, v.clone());
        assert_eq!((n, s), (2, 0));
        assert_eq!(merge(&mut db, v.clone()).0, 0);
        // the same transactions from another format: other spacing, shortened purpose
        let mut w = v.clone();
        w[0].zweck = "RECHNUNG 2026-0354  DANKE".into();
        w[1].name = String::new();
        assert_eq!(merge(&mut db, w).0, 0);
        // a real second, identical transaction in one file is kept
        let mut db2 = crate::sample::sample_db();
        let twice = vec![v[1].clone(), v[1].clone()];
        assert_eq!(merge(&mut db2, twice.clone()).0, 2);
        assert_eq!(merge(&mut db2, twice).0, 0);
    }
}
