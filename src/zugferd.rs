//! E-Rechnung nach ZUGFeRD 2 / Factur-X (Profil EN 16931):
//! the invoice as CII XML ("factur-x.xml") embedded in a PDF/A-3b file with embedded fonts,
//! sRGB output intent and XMP metadata.

use crate::models::*;
use crate::render::{LogoImage, Op};
use std::collections::{BTreeMap, BTreeSet};

// ================================================================================================
// CII XML

fn esc(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn amt(v: f64) -> String {
    format!("{:.2}", round2(v) + 0.0)
}
fn price(v: f64) -> String {
    let s = format!("{:.4}", (v * 10000.0).round() / 10000.0 + 0.0);
    let s = s.trim_end_matches('0');
    let s = if s.ends_with('.') { format!("{}00", s) } else if s.split('.').nth(1).map(|d| d.len() < 2).unwrap_or(false) { format!("{}0", s) } else { s.to_string() };
    s
}
fn date102(d: chrono::NaiveDate) -> String {
    format!("<udt:DateTimeString format=\"102\">{}</udt:DateTimeString>", d.format("%Y%m%d"))
}

/// ISO country code from a country name (default Germany).
pub fn country(land: &str) -> String {
    let l = land.trim().to_lowercase();
    let map = [
        (&["deutschland", "germany", "brd", "de", ""][..], "DE"),
        (&["österreich", "oesterreich", "austria", "at"][..], "AT"),
        (&["schweiz", "switzerland", "ch"][..], "CH"),
        (&["niederlande", "holland", "nl"][..], "NL"),
        (&["belgien", "be"][..], "BE"),
        (&["frankreich", "france", "fr"][..], "FR"),
        (&["italien", "italy", "it"][..], "IT"),
        (&["luxemburg", "lu"][..], "LU"),
        (&["dänemark", "daenemark", "dk"][..], "DK"),
        (&["polen", "pl"][..], "PL"),
        (&["tschechien", "cz"][..], "CZ"),
        (&["spanien", "es"][..], "ES"),
        (&["liechtenstein", "li"][..], "LI"),
        (&["schweden", "se"][..], "SE"),
        (&["ungarn", "hu"][..], "HU"),
        (&["slowakei", "sk"][..], "SK"),
        (&["slowenien", "si"][..], "SI"),
        (&["kroatien", "hr"][..], "HR"),
        (&["portugal", "pt"][..], "PT"),
        (&["irland", "ie"][..], "IE"),
        (&["finnland", "fi"][..], "FI"),
        (&["griechenland", "gr"][..], "GR"),
        (&["vereinigtes königreich", "großbritannien", "england", "uk", "gb"][..], "GB"),
    ];
    for (names, code) in map {
        if names.contains(&l.as_str()) {
            return code.into();
        }
    }
    if l.len() == 2 && l.chars().all(|c| c.is_ascii_alphabetic()) {
        return l.to_uppercase();
    }
    "DE".into()
}

/// UN/ECE Rec. 20 unit code for a unit text.
pub fn unit_code(e: &str) -> &'static str {
    let u = e.trim().trim_end_matches('.').to_lowercase();
    match u.as_str() {
        "std" | "stunde" | "stunden" | "h" | "stde" => "HUR",
        "min" | "minute" | "minuten" => "MIN",
        "tag" | "tage" | "tg" => "DAY",
        "woche" | "wochen" => "WEE",
        "monat" | "monate" | "mon" => "MON",
        "jahr" | "jahre" => "ANN",
        "m" | "meter" | "lfm" | "lfdm" => "MTR",
        "cm" => "CMT",
        "mm" => "MMT",
        "km" => "KMT",
        "m²" | "m2" | "qm" => "MTK",
        "m³" | "m3" | "cbm" => "MTQ",
        "kg" => "KGM",
        "g" => "GRM",
        "t" | "tonne" | "tonnen" => "TNE",
        "l" | "liter" | "ltr" => "LTR",
        "pauschal" | "psch" | "pausch" | "pauschale" => "LS",
        "satz" | "set" => "SET",
        "paar" => "PR",
        "kwh" => "KWH",
        _ => "C62",
    }
}

struct Line {
    nr: usize,
    id: String,
    name: String,
    desc: String,
    qty: f64,
    unit: &'static str,
    gross: f64,
    allowance: f64,
    net: f64,
    total: f64,
    cat: &'static str,
    rate: f64,
}

/// tax category of the document: S standard, Z zero rate, E exempt, K intra-EU supply
fn category(doc: &Document, rate: f64, buyer_cc: &str, seller_cc: &str) -> &'static str {
    if doc.keine_mwst {
        if !doc.uid.trim().is_empty() && buyer_cc != seller_cc {
            "K"
        } else {
            "E"
        }
    } else if rate > 0.0 {
        "S"
    } else {
        "Z"
    }
}
fn exemption(cat: &str) -> Option<&'static str> {
    match cat {
        "E" => Some("Umsatzsteuerbefreit"),
        "K" => Some("Steuerfreie innergemeinschaftliche Lieferung"),
        _ => None,
    }
}

fn lines(doc: &Document, buyer_cc: &str, seller_cc: &str) -> Vec<Line> {
    let mut out = vec![];
    for p in doc.positionen.iter().filter(|p| !p.alternativ) {
        let rate = doc.rate(p);
        let mut unit = if doc.brutto_preise { p.preis / (1.0 + rate / 100.0) } else { p.preis };
        let mut qty = p.menge;
        if unit < 0.0 {
            unit = -unit;
            qty = -qty;
        }
        let gross = (unit * 10000.0).round() / 10000.0;
        let allowance = (gross * p.rabatt / 100.0 * 10000.0).round() / 10000.0;
        let total = if doc.brutto_preise { round2(p.menge * p.preis * (1.0 - p.rabatt / 100.0) / (1.0 + rate / 100.0)) } else { p.net() };
        let name = if p.text.trim().is_empty() { "Position".to_string() } else { p.text.trim().to_string() };
        out.push(Line {
            nr: out.len() + 1,
            id: p.artikel_nr.clone(),
            name,
            desc: p.beschreibung.clone(),
            qty,
            unit: unit_code(&p.einheit),
            gross,
            allowance,
            net: gross - allowance,
            total,
            cat: category(doc, rate, buyer_cc, seller_cc),
            rate,
        });
    }
    out
}

/// one date "29.10.2026", "29.10.26" or "29.10." (year taken from `year`)
fn loose_date(t: &str, year: i32) -> Option<chrono::NaiveDate> {
    let p: Vec<&str> = t.trim().trim_end_matches('.').split('.').map(|x| x.trim()).collect();
    let d: u32 = p.first()?.parse().ok()?;
    let m: u32 = p.get(1)?.parse().ok()?;
    let y: i32 = match p.get(2) {
        Some(y) if !y.is_empty() => {
            let v: i32 = y.parse().ok()?;
            if v < 100 { 2000 + v } else { v }
        }
        _ => year,
    };
    chrono::NaiveDate::from_ymd_opt(y, m, d)
}

/// whole month: "Oktober 2026", "Okt. 2026", "10/2026", "10.2026"
fn month_period(t: &str) -> Option<(chrono::NaiveDate, chrono::NaiveDate)> {
    const M: [&str; 12] = ["jan", "feb", "mär", "apr", "mai", "jun", "jul", "aug", "sep", "okt", "nov", "dez"];
    let l = t.trim().to_lowercase().replace("maerz", "märz");
    let (m, y) = if let Some((a, b)) = l.split_once(['/', '.']).filter(|(a, b)| a.trim().len() <= 2 && b.trim().len() == 4) {
        (a.trim().parse::<u32>().ok()?, b.trim().parse::<i32>().ok()?)
    } else {
        let mut it = l.split_whitespace();
        let name = it.next()?;
        let y: i32 = it.next()?.parse().ok()?;
        let m = M.iter().position(|k| name.starts_with(k))? as u32 + 1;
        (m, y)
    };
    let s = chrono::NaiveDate::from_ymd_opt(y, m, 1)?;
    let e = if m == 12 { chrono::NaiveDate::from_ymd_opt(y + 1, 1, 1)? } else { chrono::NaiveDate::from_ymd_opt(y, m + 1, 1)? } - chrono::Days::new(1);
    Some((s, e))
}

/// Leistungszeitraum / Leistungsdatum: (start, end) – start is None for a single date.
/// Understands "26.10.-29.10.2026", "01.10.2026 bis 31.10.2026", "Oktober 2026", "29.10.2026".
pub fn service_period(doc: &Document) -> (Option<chrono::NaiveDate>, chrono::NaiveDate) {
    let t = doc.leistungszeitraum.trim();
    let year = chrono::Datelike::year(&doc.datum);
    if t.is_empty() {
        return (None, doc.datum);
    }
    let norm = t.replace(" bis ", "-").replace('–', "-").replace('—', "-");
    let parts: Vec<&str> = norm.split('-').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    if parts.len() == 2 {
        if let Some(end) = loose_date(parts[1], year) {
            if let Some(s) = loose_date(parts[0], chrono::Datelike::year(&end)) {
                if s <= end {
                    return (Some(s), end);
                }
            }
            return (None, end);
        }
        if let (Some(a), Some(b)) = (month_period(parts[0]), month_period(parts[1])) {
            return (Some(a.0), b.1);
        }
    }
    if let Some((s, e)) = month_period(t) {
        return (Some(s), e);
    }
    (None, loose_date(t, year).unwrap_or(doc.datum))
}

pub struct Totals {
    pub line_total: f64,
    pub tax_total: f64,
    pub grand: f64,
    pub prepaid: f64,
    pub due: f64,
}

/// The invoice as UN/CEFACT Cross Industry Invoice (ZUGFeRD 2.x / Factur-X, EN 16931).
pub fn cii_xml(doc: &Document, co: &Company, buyer: Option<&Contact>) -> (String, Totals) {
    let seller_cc = country(&co.land);
    let a = &doc.adresse;
    let buyer_cc = country(if a.land.trim().is_empty() { buyer.map(|b| b.land.as_str()).unwrap_or("") } else { &a.land });
    let ls = lines(doc, &buyer_cc, &seller_cc);
    let mut x = String::with_capacity(8000);
    x += "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
    x += "<rsm:CrossIndustryInvoice xmlns:rsm=\"urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100\" xmlns:qdt=\"urn:un:unece:uncefact:data:standard:QualifiedDataType:100\" xmlns:ram=\"urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100\" xmlns:udt=\"urn:un:unece:uncefact:data:standard:UnqualifiedDataType:100\">\n";
    x += "  <rsm:ExchangedDocumentContext>\n    <ram:GuidelineSpecifiedDocumentContextParameter><ram:ID>urn:cen.eu:en16931:2017</ram:ID></ram:GuidelineSpecifiedDocumentContextParameter>\n  </rsm:ExchangedDocumentContext>\n";
    let type_code = if doc.typ == DocType::Gutschrift { "381" } else { "380" };
    x += &format!("  <rsm:ExchangedDocument>\n    <ram:ID>{}</ram:ID>\n    <ram:TypeCode>{}</ram:TypeCode>\n    <ram:IssueDateTime>{}</ram:IssueDateTime>\n", esc(&doc.number_text()), type_code, date102(doc.datum));
    if !doc.vortext.trim().is_empty() {
        x += &format!("    <ram:IncludedNote><ram:Content>{}</ram:Content></ram:IncludedNote>\n", esc(doc.vortext.trim()));
    }
    let (start, end) = service_period(doc);
    let period_text = match start {
        Some(s) => format!("Leistungszeitraum: {} bis {}", fmt_date(s), fmt_date(end)),
        None => format!("Leistungsdatum: {}", fmt_date(end)),
    };
    x += &format!("    <ram:IncludedNote><ram:Content>{}</ram:Content></ram:IncludedNote>\n", esc(&period_text));
    if doc.skonto_prozent > 0.0 && doc.skonto_tage > 0 {
        x += &format!("    <ram:IncludedNote><ram:Content>Skonto: {} % bei Zahlung innerhalb von {} Tagen</ram:Content></ram:IncludedNote>\n", doc.skonto_prozent, doc.skonto_tage);
    }
    x += "  </rsm:ExchangedDocument>\n  <rsm:SupplyChainTradeTransaction>\n";

    // ---- lines
    for l in &ls {
        x += "    <ram:IncludedSupplyChainTradeLineItem>\n";
        x += &format!("      <ram:AssociatedDocumentLineDocument><ram:LineID>{}</ram:LineID></ram:AssociatedDocumentLineDocument>\n", l.nr);
        x += "      <ram:SpecifiedTradeProduct>";
        if !l.id.trim().is_empty() {
            x += &format!("<ram:SellerAssignedID>{}</ram:SellerAssignedID>", esc(l.id.trim()));
        }
        x += &format!("<ram:Name>{}</ram:Name>", esc(&l.name));
        if !l.desc.trim().is_empty() {
            x += &format!("<ram:Description>{}</ram:Description>", esc(l.desc.trim()));
        }
        x += "</ram:SpecifiedTradeProduct>\n      <ram:SpecifiedLineTradeAgreement>\n";
        if l.allowance > 0.0 {
            x += &format!("        <ram:GrossPriceProductTradePrice><ram:ChargeAmount>{}</ram:ChargeAmount><ram:AppliedTradeAllowanceCharge><ram:ChargeIndicator><udt:Indicator>false</udt:Indicator></ram:ChargeIndicator><ram:ActualAmount>{}</ram:ActualAmount></ram:AppliedTradeAllowanceCharge></ram:GrossPriceProductTradePrice>\n", price(l.gross), price(l.allowance));
        }
        x += &format!("        <ram:NetPriceProductTradePrice><ram:ChargeAmount>{}</ram:ChargeAmount></ram:NetPriceProductTradePrice>\n      </ram:SpecifiedLineTradeAgreement>\n", price(l.net));
        x += &format!("      <ram:SpecifiedLineTradeDelivery><ram:BilledQuantity unitCode=\"{}\">{}</ram:BilledQuantity></ram:SpecifiedLineTradeDelivery>\n", l.unit, price(l.qty));
        x += &format!("      <ram:SpecifiedLineTradeSettlement>\n        <ram:ApplicableTradeTax><ram:TypeCode>VAT</ram:TypeCode><ram:CategoryCode>{}</ram:CategoryCode><ram:RateApplicablePercent>{}</ram:RateApplicablePercent></ram:ApplicableTradeTax>\n", l.cat, amt(l.rate));
        if let Some(s) = start {
            x += &format!("        <ram:BillingSpecifiedPeriod><ram:StartDateTime>{}</ram:StartDateTime><ram:EndDateTime>{}</ram:EndDateTime></ram:BillingSpecifiedPeriod>\n", date102(s), date102(end));
        }
        x += &format!("        <ram:SpecifiedTradeSettlementLineMonetarySummation><ram:LineTotalAmount>{}</ram:LineTotalAmount></ram:SpecifiedTradeSettlementLineMonetarySummation>\n      </ram:SpecifiedLineTradeSettlement>\n    </ram:IncludedSupplyChainTradeLineItem>\n", amt(l.total));
    }

    // ---- parties
    x += "    <ram:ApplicableHeaderTradeAgreement>\n";
    if !doc.referenz.trim().is_empty() && doc.typ != DocType::Gutschrift {
        x += &format!("      <ram:BuyerReference>{}</ram:BuyerReference>\n", esc(doc.referenz.trim()));
    }
    x += &format!("      <ram:SellerTradeParty>\n        <ram:Name>{}</ram:Name>\n", esc(co.firmenname.trim()));
    if !co.firmenbuch.trim().is_empty() {
        x += &format!("        <ram:SpecifiedLegalOrganization><ram:ID>{}</ram:ID></ram:SpecifiedLegalOrganization>\n", esc(co.firmenbuch.trim()));
    }
    let person = if doc.bearbeiter.trim().is_empty() { co.owner() } else { doc.bearbeiter.trim().to_string() };
    x += &format!("        <ram:DefinedTradeContact><ram:PersonName>{}</ram:PersonName>", esc(&person));
    if !co.telefon.trim().is_empty() {
        x += &format!("<ram:TelephoneUniversalCommunication><ram:CompleteNumber>{}</ram:CompleteNumber></ram:TelephoneUniversalCommunication>", esc(co.telefon.trim()));
    }
    if !co.email.trim().is_empty() {
        x += &format!("<ram:EmailURIUniversalCommunication><ram:URIID>{}</ram:URIID></ram:EmailURIUniversalCommunication>", esc(co.email.trim()));
    }
    x += "</ram:DefinedTradeContact>\n";
    x += &format!("        <ram:PostalTradeAddress><ram:PostcodeCode>{}</ram:PostcodeCode><ram:LineOne>{}</ram:LineOne><ram:CityName>{}</ram:CityName><ram:CountryID>{}</ram:CountryID></ram:PostalTradeAddress>\n", esc(co.plz.trim()), esc(co.adresse.trim()), esc(co.ort.trim()), seller_cc);
    if !co.email.trim().is_empty() {
        x += &format!("        <ram:URIUniversalCommunication><ram:URIID schemeID=\"EM\">{}</ram:URIID></ram:URIUniversalCommunication>\n", esc(co.email.trim()));
    }
    if !co.uid.trim().is_empty() {
        x += &format!("        <ram:SpecifiedTaxRegistration><ram:ID schemeID=\"VA\">{}</ram:ID></ram:SpecifiedTaxRegistration>\n", esc(&co.uid.replace(' ', "")));
    }
    if !co.steuernummer.trim().is_empty() {
        x += &format!("        <ram:SpecifiedTaxRegistration><ram:ID schemeID=\"FC\">{}</ram:ID></ram:SpecifiedTaxRegistration>\n", esc(co.steuernummer.trim()));
    }
    x += "      </ram:SellerTradeParty>\n      <ram:BuyerTradeParty>\n";
    if !doc.kundennr.trim().is_empty() {
        x += &format!("        <ram:ID>{}</ram:ID>\n", esc(doc.kundennr.trim()));
    }
    let buyer_name = if !a.firma.trim().is_empty() { a.firma.trim().to_string() } else { a.name.trim().to_string() };
    x += &format!("        <ram:Name>{}</ram:Name>\n", esc(&buyer_name));
    if !a.firma.trim().is_empty() && !a.name.trim().is_empty() {
        x += &format!("        <ram:DefinedTradeContact><ram:PersonName>{}</ram:PersonName></ram:DefinedTradeContact>\n", esc(a.name.trim()));
    }
    x += &format!("        <ram:PostalTradeAddress><ram:PostcodeCode>{}</ram:PostcodeCode><ram:LineOne>{}</ram:LineOne><ram:CityName>{}</ram:CityName><ram:CountryID>{}</ram:CountryID></ram:PostalTradeAddress>\n", esc(a.plz.trim()), esc(a.strasse.trim()), esc(a.ort.trim()), buyer_cc);
    let mail = if !doc.kunde_email.trim().is_empty() { doc.kunde_email.trim().to_string() } else { buyer.map(|b| b.email.trim().to_string()).unwrap_or_default() };
    if !mail.is_empty() {
        x += &format!("        <ram:URIUniversalCommunication><ram:URIID schemeID=\"EM\">{}</ram:URIID></ram:URIUniversalCommunication>\n", esc(&mail));
    }
    if !doc.uid.trim().is_empty() {
        x += &format!("        <ram:SpecifiedTaxRegistration><ram:ID schemeID=\"VA\">{}</ram:ID></ram:SpecifiedTaxRegistration>\n", esc(&doc.uid.replace(' ', "")));
    }
    x += "      </ram:BuyerTradeParty>\n    </ram:ApplicableHeaderTradeAgreement>\n";

    // ---- delivery
    x += &format!("    <ram:ApplicableHeaderTradeDelivery>\n      <ram:ActualDeliverySupplyChainEvent><ram:OccurrenceDateTime>{}</ram:OccurrenceDateTime></ram:ActualDeliverySupplyChainEvent>\n    </ram:ApplicableHeaderTradeDelivery>\n", date102(end));

    // ---- settlement
    let mut groups: BTreeMap<(&str, i64), f64> = BTreeMap::new();
    for l in &ls {
        *groups.entry((l.cat, (l.rate * 100.0).round() as i64)).or_insert(0.0) += l.total;
    }
    let line_total = round2(ls.iter().map(|l| l.total).sum());
    let mut tax_total = 0.0;
    let mut taxes = String::new();
    for ((cat, r), basis) in &groups {
        let rate = *r as f64 / 100.0;
        let tax = round2(round2(*basis) * rate / 100.0);
        tax_total += tax;
        taxes += &format!("      <ram:ApplicableTradeTax><ram:CalculatedAmount>{}</ram:CalculatedAmount><ram:TypeCode>VAT</ram:TypeCode>", amt(tax));
        if let Some(reason) = exemption(cat) {
            taxes += &format!("<ram:ExemptionReason>{}</ram:ExemptionReason>", reason);
        }
        taxes += &format!("<ram:BasisAmount>{}</ram:BasisAmount><ram:CategoryCode>{}</ram:CategoryCode>", amt(*basis), cat);
        if *cat == "K" {
            taxes += "<ram:ExemptionReasonCode>VATEX-EU-IC</ram:ExemptionReasonCode>";
        }
        taxes += &format!("<ram:RateApplicablePercent>{}</ram:RateApplicablePercent></ram:ApplicableTradeTax>\n", amt(rate));
    }
    let tax_total = round2(tax_total);
    let grand = round2(line_total + tax_total);
    let prepaid = round2(doc.paid().min(grand).max(0.0));
    let due = round2(grand - prepaid);

    x += "    <ram:ApplicableHeaderTradeSettlement>\n";
    x += &format!("      <ram:PaymentReference>{}</ram:PaymentReference>\n", esc(&doc.betreff));
    x += "      <ram:InvoiceCurrencyCode>EUR</ram:InvoiceCurrencyCode>\n";
    let iban: String = co.iban.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase();
    if !iban.is_empty() {
        x += &format!("      <ram:SpecifiedTradeSettlementPaymentMeans><ram:TypeCode>58</ram:TypeCode><ram:Information>SEPA-Überweisung</ram:Information><ram:PayeePartyCreditorFinancialAccount><ram:IBANID>{}</ram:IBANID>", esc(&iban));
        let holder = if co.inhaber.trim().is_empty() { co.firmenname.trim() } else { co.inhaber.trim() };
        x += &format!("<ram:AccountName>{}</ram:AccountName></ram:PayeePartyCreditorFinancialAccount>", esc(holder));
        if !co.bic.trim().is_empty() {
            x += &format!("<ram:PayeeSpecifiedCreditorFinancialInstitution><ram:BICID>{}</ram:BICID></ram:PayeeSpecifiedCreditorFinancialInstitution>", esc(&co.bic.replace(' ', "")));
        }
        x += "</ram:SpecifiedTradeSettlementPaymentMeans>\n";
    } else {
        x += "      <ram:SpecifiedTradeSettlementPaymentMeans><ram:TypeCode>1</ram:TypeCode></ram:SpecifiedTradeSettlementPaymentMeans>\n";
    }
    x += &taxes;
    if let Some(s) = start {
        x += &format!("      <ram:BillingSpecifiedPeriod><ram:StartDateTime>{}</ram:StartDateTime><ram:EndDateTime>{}</ram:EndDateTime></ram:BillingSpecifiedPeriod>\n", date102(s), date102(end));
    }
    let terms = doc.zahlungsbedingungen.split_whitespace().collect::<Vec<_>>().join(" ");
    x += "      <ram:SpecifiedTradePaymentTerms>";
    if !terms.is_empty() {
        x += &format!("<ram:Description>{}</ram:Description>", esc(&terms));
    }
    x += &format!("<ram:DueDateDateTime>{}</ram:DueDateDateTime></ram:SpecifiedTradePaymentTerms>\n", date102(doc.faellig));
    x += &format!(
        "      <ram:SpecifiedTradeSettlementHeaderMonetarySummation><ram:LineTotalAmount>{}</ram:LineTotalAmount><ram:TaxBasisTotalAmount>{}</ram:TaxBasisTotalAmount><ram:TaxTotalAmount currencyID=\"EUR\">{}</ram:TaxTotalAmount><ram:GrandTotalAmount>{}</ram:GrandTotalAmount><ram:TotalPrepaidAmount>{}</ram:TotalPrepaidAmount><ram:DuePayableAmount>{}</ram:DuePayableAmount></ram:SpecifiedTradeSettlementHeaderMonetarySummation>\n",
        amt(line_total),
        amt(line_total),
        amt(tax_total),
        amt(grand),
        amt(prepaid),
        amt(due)
    );
    if doc.typ == DocType::Gutschrift && !doc.referenz.trim().is_empty() {
        x += &format!("      <ram:InvoiceReferencedDocument><ram:IssuerAssignedID>{}</ram:IssuerAssignedID></ram:InvoiceReferencedDocument>\n", esc(doc.referenz.trim()));
    }
    x += "    </ram:ApplicableHeaderTradeSettlement>\n  </rsm:SupplyChainTradeTransaction>\n</rsm:CrossIndustryInvoice>\n";
    (x, Totals { line_total, tax_total, grand, prepaid, due })
}

/// Missing data that an e-invoice needs (empty = all fine).
pub fn missing(doc: &Document, co: &Company) -> Vec<&'static str> {
    let mut m = vec![];
    if !matches!(doc.typ, DocType::Rechnung | DocType::Gutschrift) {
        m.push("Nur Rechnungen und Gutschriften können E-Rechnungen sein");
    }
    if co.firmenname.trim().is_empty() || co.adresse.trim().is_empty() || co.plz.trim().is_empty() || co.ort.trim().is_empty() {
        m.push("Firmenanschrift unvollständig (Meine Firma)");
    }
    if co.uid.trim().is_empty() && co.steuernummer.trim().is_empty() {
        m.push("USt-IdNr. oder Steuernummer fehlt (Meine Firma)");
    }
    if co.iban.trim().is_empty() {
        m.push("IBAN fehlt (Bankverbindung)");
    }
    let a = &doc.adresse;
    if (a.firma.trim().is_empty() && a.name.trim().is_empty()) || a.plz.trim().is_empty() || a.ort.trim().is_empty() {
        m.push("Kundenanschrift unvollständig");
    }
    if doc.positionen.iter().all(|p| p.alternativ) {
        m.push("Keine Positionen");
    }
    if doc.keine_mwst && !doc.uid.trim().is_empty() && co.uid.trim().is_empty() {
        m.push("Für steuerfreie EU-Lieferungen wird die eigene USt-IdNr. benötigt");
    }
    m
}

// ================================================================================================
// embedded TrueType fonts

const WIN_ANSI_80: [u32; 32] = [
    0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0, 0x017D, 0, 0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178,
];

fn win_ansi(code: u8) -> Option<char> {
    match code {
        0..=31 => None,
        0x80..=0x9F => char::from_u32(WIN_ANSI_80[(code - 0x80) as usize]).filter(|c| *c != '\0'),
        _ => char::from_u32(code as u32),
    }
}

pub struct PdfFont {
    pub base: String,
    pub file: Vec<u8>,
    pub widths: [u16; 256],
    pub ascent: i32,
    pub descent: i32,
    pub cap: i32,
    pub bbox: [i32; 4],
    pub bold: bool,
}

impl PdfFont {
    pub fn load(path: &std::path::Path, bold: bool, tag: &str) -> Option<PdfFont> {
        let data = std::fs::read(path).ok()?;
        let face = ttf_parser::Face::parse(&data, 0).ok()?;
        let upem = face.units_per_em() as f32;
        let sc = |v: f32| (v * 1000.0 / upem).round() as i32;
        let mut widths = [0u16; 256];
        let mut gids: BTreeSet<u16> = BTreeSet::new();
        gids.insert(0);
        for code in 0..=255u8 {
            if let Some(ch) = win_ansi(code) {
                if let Some(g) = face.glyph_index(ch) {
                    gids.insert(g.0);
                    widths[code as usize] = sc(face.glyph_hor_advance(g).unwrap_or(0) as f32) as u16;
                }
            }
        }
        let bb = face.global_bounding_box();
        let name = face
            .names()
            .into_iter()
            .find(|n| n.name_id == ttf_parser::name_id::POST_SCRIPT_NAME)
            .and_then(|n| n.to_string())
            .unwrap_or_else(|| if bold { "Arial-BoldMT".into() } else { "ArialMT".into() });
        let file = subset(&data, &gids)?;
        Some(PdfFont {
            base: format!("{}+{}", tag, name.replace(' ', "")),
            file,
            widths,
            ascent: sc(face.ascender() as f32),
            descent: sc(face.descender() as f32),
            cap: sc(face.capital_height().unwrap_or(face.ascender()) as f32),
            bbox: [sc(bb.x_min as f32), sc(bb.y_min as f32), sc(bb.x_max as f32), sc(bb.y_max as f32)],
            bold,
        })
    }
    /// text width in mm
    pub fn width_mm(&self, text: &str, size: f32) -> f32 {
        let bytes = crate::render::latin1(text);
        let mut w = 0u32;
        let mut prev_backslash = false;
        for b in bytes {
            if b == b'\\' && !prev_backslash {
                prev_backslash = true;
                continue;
            }
            prev_backslash = false;
            w += self.widths[b as usize] as u32;
        }
        w as f32 / 1000.0 * size * 25.4 / 72.0
    }
}

fn be16(d: &[u8], o: usize) -> u16 {
    u16::from_be_bytes([d[o], d[o + 1]])
}
fn be32(d: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn checksum(d: &[u8]) -> u32 {
    let mut s = 0u32;
    for ch in d.chunks(4) {
        let mut b = [0u8; 4];
        b[..ch.len()].copy_from_slice(ch);
        s = s.wrapping_add(u32::from_be_bytes(b));
    }
    s
}

/// Keeps only the glyph outlines that are needed (others become empty); all metrics stay,
/// so the font remains a complete, valid TrueType file but is much smaller.
fn subset(data: &[u8], wanted: &BTreeSet<u16>) -> Option<Vec<u8>> {
    if data.len() < 12 {
        return None;
    }
    let n = be16(data, 4) as usize;
    let mut tables: BTreeMap<[u8; 4], &[u8]> = BTreeMap::new();
    for i in 0..n {
        let r = 12 + 16 * i;
        let tag = [data[r], data[r + 1], data[r + 2], data[r + 3]];
        let off = be32(data, r + 8) as usize;
        let len = be32(data, r + 12) as usize;
        tables.insert(tag, data.get(off..off + len)?);
    }
    let head = *tables.get(b"head")?;
    let loca = *tables.get(b"loca")?;
    let glyf = *tables.get(b"glyf")?;
    let maxp = *tables.get(b"maxp")?;
    let num = be16(maxp, 4) as usize;
    let long = be16(head, 50) != 0;
    let off = |g: usize| -> usize {
        if long {
            be32(loca, g * 4) as usize
        } else {
            be16(loca, g * 2) as usize * 2
        }
    };
    // composite glyph closure
    let mut keep: BTreeSet<u16> = BTreeSet::new();
    let mut stack: Vec<u16> = wanted.iter().copied().collect();
    while let Some(g) = stack.pop() {
        if (g as usize) >= num || !keep.insert(g) {
            continue;
        }
        let (a, b) = (off(g as usize), off(g as usize + 1));
        if b <= a + 10 || b > glyf.len() {
            continue;
        }
        let gd = &glyf[a..b];
        if (be16(gd, 0) as i16) < 0 {
            let mut p = 10;
            loop {
                if p + 4 > gd.len() {
                    break;
                }
                let flags = be16(gd, p);
                stack.push(be16(gd, p + 2));
                p += 4;
                p += if flags & 0x1 != 0 { 4 } else { 2 };
                if flags & 0x8 != 0 {
                    p += 2;
                } else if flags & 0x40 != 0 {
                    p += 4;
                } else if flags & 0x80 != 0 {
                    p += 8;
                }
                if flags & 0x20 == 0 {
                    break;
                }
            }
        }
    }
    let mut new_glyf = vec![];
    let mut new_loca = vec![];
    for g in 0..num {
        new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
        if keep.contains(&(g as u16)) {
            let (a, b) = (off(g), off(g + 1));
            if b > a && b <= glyf.len() {
                new_glyf.extend_from_slice(&glyf[a..b]);
                while new_glyf.len() % 4 != 0 {
                    new_glyf.push(0);
                }
            }
        }
    }
    new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
    let mut new_head = head.to_vec();
    new_head[8..12].copy_from_slice(&[0, 0, 0, 0]);
    new_head[50..52].copy_from_slice(&1u16.to_be_bytes());

    let keep_tags: [&[u8; 4]; 13] = [b"OS/2", b"cmap", b"cvt ", b"fpgm", b"glyf", b"head", b"hhea", b"hmtx", b"loca", b"maxp", b"name", b"post", b"prep"];
    let mut out_tables: Vec<([u8; 4], Vec<u8>)> = vec![];
    for t in keep_tags {
        let body = match t {
            b"glyf" => new_glyf.clone(),
            b"loca" => new_loca.clone(),
            b"head" => new_head.clone(),
            _ => match tables.get(t) {
                Some(d) => d.to_vec(),
                None => continue,
            },
        };
        out_tables.push((*t, body));
    }
    let nt = out_tables.len() as u16;
    let mut es = 0u16;
    while (1u16 << (es + 1)) <= nt {
        es += 1;
    }
    let sr = (1u16 << es) * 16;
    let mut out = vec![];
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    out.extend_from_slice(&nt.to_be_bytes());
    out.extend_from_slice(&sr.to_be_bytes());
    out.extend_from_slice(&es.to_be_bytes());
    out.extend_from_slice(&(nt * 16 - sr).to_be_bytes());
    let mut offset = 12 + 16 * out_tables.len();
    let mut head_pos = 0;
    for (tag, body) in &out_tables {
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum(body).to_be_bytes());
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        if tag == b"head" {
            head_pos = offset;
        }
        offset += (body.len() + 3) / 4 * 4;
    }
    for (_, body) in &out_tables {
        out.extend_from_slice(body);
        while out.len() % 4 != 0 {
            out.push(0);
        }
    }
    let adj = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
    out[head_pos + 8..head_pos + 12].copy_from_slice(&adj.to_be_bytes());
    Some(out)
}

// ================================================================================================
// sRGB ICC profile (ICC v2, matrix/TRC) for the PDF/A output intent

fn s15(v: f64) -> [u8; 4] {
    ((v * 65536.0).round() as i32).to_be_bytes()
}

pub fn srgb_icc() -> Vec<u8> {
    let xyz = |x: f64, y: f64, z: f64| {
        let mut t = b"XYZ \0\0\0\0".to_vec();
        t.extend_from_slice(&s15(x));
        t.extend_from_slice(&s15(y));
        t.extend_from_slice(&s15(z));
        t
    };
    let mut desc = b"desc\0\0\0\0".to_vec();
    let name = b"sRGB IEC61966-2.1\0";
    desc.extend_from_slice(&(name.len() as u32).to_be_bytes());
    desc.extend_from_slice(name);
    desc.extend_from_slice(&[0u8; 4 + 4 + 2 + 1 + 67]);
    let mut cprt = b"text\0\0\0\0".to_vec();
    cprt.extend_from_slice(b"No copyright, use freely\0");
    // sRGB tone curve approximated by gamma 2.2
    let mut curv = b"curv\0\0\0\0".to_vec();
    curv.extend_from_slice(&1u32.to_be_bytes());
    curv.extend_from_slice(&[0x02, 0x33, 0, 0]);
    let tags: Vec<(&[u8; 4], Vec<u8>)> = vec![
        (b"desc", desc),
        (b"cprt", cprt),
        (b"wtpt", xyz(0.9642, 1.0, 0.8249)),
        (b"rXYZ", xyz(0.4361, 0.2225, 0.0139)),
        (b"gXYZ", xyz(0.3851, 0.7169, 0.0971)),
        (b"bXYZ", xyz(0.1431, 0.0606, 0.7141)),
        (b"rTRC", curv.clone()),
        (b"gTRC", curv.clone()),
        (b"bTRC", curv),
    ];
    let mut table = vec![];
    let mut body = vec![];
    let start = 128 + 4 + 12 * tags.len();
    for (sig, d) in &tags {
        while body.len() % 4 != 0 {
            body.push(0);
        }
        table.extend_from_slice(*sig);
        table.extend_from_slice(&((start + body.len()) as u32).to_be_bytes());
        table.extend_from_slice(&(d.len() as u32).to_be_bytes());
        body.extend_from_slice(d);
    }
    while body.len() % 4 != 0 {
        body.push(0);
    }
    let size = start + body.len();
    let mut h = vec![0u8; 128];
    h[0..4].copy_from_slice(&(size as u32).to_be_bytes());
    h[8..12].copy_from_slice(&[0x02, 0x10, 0, 0]);
    h[12..16].copy_from_slice(b"mntr");
    h[16..20].copy_from_slice(b"RGB ");
    h[20..24].copy_from_slice(b"XYZ ");
    h[24..36].copy_from_slice(&[0x07, 0xE6, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0]);
    h[36..40].copy_from_slice(b"acsp");
    h[68..72].copy_from_slice(&s15(0.9642));
    h[72..76].copy_from_slice(&s15(1.0));
    h[76..80].copy_from_slice(&s15(0.8249));
    let mut out = h;
    out.extend_from_slice(&(tags.len() as u32).to_be_bytes());
    out.extend_from_slice(&table);
    out.extend_from_slice(&body);
    out
}

// ================================================================================================
// PDF/A-3b with embedded factur-x.xml

fn flate(d: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(d, 6)
}

fn pdf_text(s: &str) -> String {
    // PDF text string as UTF-16BE hex
    let mut h = String::from("<FEFF");
    for u in s.encode_utf16() {
        h += &format!("{:04X}", u);
    }
    h + ">"
}

fn fonts() -> Option<(PdfFont, PdfFont)> {
    // Windows, macOS ("Arial.ttf" in Supplemental) and Linux (Liberation = Arial-compatible)
    let pairs: [(&[&str], &[&str]); 3] = [
        (&["arial.ttf", "Arial.ttf"], &["arialbd.ttf", "Arial Bold.ttf"]),
        (&["LiberationSans-Regular.ttf"], &["LiberationSans-Bold.ttf"]),
        (&["segoeui.ttf"], &["segoeuib.ttf"]),
    ];
    for (r, b) in pairs {
        if let (Some(rp), Some(bp)) = (crate::find_font(r), crate::find_font(b)) {
            if let (Some(a), Some(bb)) = (PdfFont::load(&rp, false, "RWAAAA"), PdfFont::load(&bp, true, "RWAAAB")) {
                return Some((a, bb));
            }
        }
    }
    None
}

pub fn pdf_a3(pages: &[Vec<Op>], logo: Option<&LogoImage>, co_name: &str, xml: &str, title: &str, author: &str) -> Result<Vec<u8>, String> {
    let (f1, f2) = fonts().ok_or("Keine Schrift zum Einbetten gefunden (Arial).")?;
    let now = chrono::Local::now();
    let z = now.format("%z").to_string();
    let pdf_date = format!("D:{}{}'{}'", now.format("%Y%m%d%H%M%S"), &z[..3], &z[3..5]);
    let xmp_date = now.format("%Y-%m-%dT%H:%M:%S%:z").to_string();

    let mut objs: Vec<Vec<u8>> = vec![vec![], vec![]]; // 1 catalog, 2 pages
    let add = |objs: &mut Vec<Vec<u8>>, o: Vec<u8>| -> usize {
        objs.push(o);
        objs.len()
    };
    let stream = |dict: &str, data: &[u8]| -> Vec<u8> {
        let mut o = format!("<< {} /Length {} >>\nstream\n", dict, data.len()).into_bytes();
        o.extend_from_slice(data);
        o.extend_from_slice(b"\nendstream");
        o
    };

    // fonts
    let mut font_ids = vec![];
    for f in [&f1, &f2] {
        let ff = add(&mut objs, stream(&format!("/Filter /FlateDecode /Length1 {}", f.file.len()), &flate(&f.file)));
        let desc = format!(
            "<< /Type /FontDescriptor /FontName /{} /Flags 32 /FontBBox [{} {} {} {}] /ItalicAngle 0 /Ascent {} /Descent {} /CapHeight {} /StemV {} /FontFile2 {} 0 R >>",
            f.base, f.bbox[0], f.bbox[1], f.bbox[2], f.bbox[3], f.ascent, f.descent, f.cap, if f.bold { 140 } else { 80 }, ff
        );
        let fd = add(&mut objs, desc.into_bytes());
        let widths = f.widths.iter().map(|w| w.to_string()).collect::<Vec<_>>().join(" ");
        let font = format!("<< /Type /Font /Subtype /TrueType /BaseFont /{} /FirstChar 0 /LastChar 255 /Widths [{}] /Encoding /WinAnsiEncoding /FontDescriptor {} 0 R >>", f.base, widths, fd);
        font_ids.push(add(&mut objs, font.into_bytes()));
    }
    // logo
    let img = logo.map(|l| add(&mut objs, stream(&format!("/Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode", l.w, l.h), &flate(&l.rgb))));
    // pages
    let width = |t: &str, size: f32, bold: bool| if bold { f2.width_mm(t, size) } else { f1.width_mm(t, size) };
    let mut kids = vec![];
    for ops in pages {
        let c = crate::render::page_stream(ops, logo, co_name, &width);
        let cid = add(&mut objs, stream("/Filter /FlateDecode", &flate(&c)));
        let xo = img.map(|i| format!(" /XObject << /Im1 {} 0 R >>", i)).unwrap_or_default();
        let p = format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595.28 841.89] /Resources << /Font << /F1 {} 0 R /F2 {} 0 R >>{} >> /Contents {} 0 R >>", font_ids[0], font_ids[1], xo, cid);
        kids.push(add(&mut objs, p.into_bytes()));
    }
    objs[1] = format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.iter().map(|k| format!("{} 0 R", k)).collect::<Vec<_>>().join(" "), kids.len()).into_bytes();

    // output intent
    let icc = srgb_icc();
    let icc_id = add(&mut objs, stream("/N 3 /Filter /FlateDecode", &flate(&icc)));
    let oi = add(&mut objs, format!("<< /Type /OutputIntent /S /GTS_PDFA1 /OutputConditionIdentifier (sRGB IEC61966-2.1) /Info (sRGB IEC61966-2.1) /DestOutputProfile {} 0 R >>", icc_id).into_bytes());

    // embedded XML
    let xb = xml.as_bytes();
    let ef = add(&mut objs, stream(&format!("/Type /EmbeddedFile /Subtype /text#2Fxml /Filter /FlateDecode /Params << /Size {} /ModDate ({}) >>", xb.len(), pdf_date), &flate(xb)));
    let fs = add(&mut objs, format!("<< /Type /Filespec /F (factur-x.xml) /UF {} /Desc (Factur-X/ZUGFeRD Rechnungsdaten) /AFRelationship /Alternative /EF << /F {} 0 R /UF {} 0 R >> >>", pdf_text("factur-x.xml"), ef, ef).into_bytes());

    // XMP
    let xesc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let prop = |name: &str, d: &str| format!("<rdf:li rdf:parseType=\"Resource\"><pdfaProperty:name>{}</pdfaProperty:name><pdfaProperty:valueType>Text</pdfaProperty:valueType><pdfaProperty:category>external</pdfaProperty:category><pdfaProperty:description>{}</pdfaProperty:description></rdf:li>", name, d);
    let xmp = format!(
        "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n\
<rdf:Description rdf:about=\"\" xmlns:pdfaid=\"http://www.aiim.org/pdfa/ns/id/\"><pdfaid:part>3</pdfaid:part><pdfaid:conformance>B</pdfaid:conformance></rdf:Description>\n\
<rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:format>application/pdf</dc:format><dc:title><rdf:Alt><rdf:li xml:lang=\"x-default\">{}</rdf:li></rdf:Alt></dc:title><dc:creator><rdf:Seq><rdf:li>{}</rdf:li></rdf:Seq></dc:creator></rdf:Description>\n\
<rdf:Description rdf:about=\"\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\"><xmp:CreateDate>{d}</xmp:CreateDate><xmp:ModifyDate>{d}</xmp:ModifyDate><xmp:MetadataDate>{d}</xmp:MetadataDate><xmp:CreatorTool>Rechnungswerk</xmp:CreatorTool></rdf:Description>\n\
<rdf:Description rdf:about=\"\" xmlns:pdf=\"http://ns.adobe.com/pdf/1.3/\"><pdf:Producer>Rechnungswerk</pdf:Producer></rdf:Description>\n\
<rdf:Description rdf:about=\"\" xmlns:fx=\"urn:factur-x:pdfa:CrossIndustryDocument:invoice:1p0#\"><fx:DocumentType>INVOICE</fx:DocumentType><fx:DocumentFileName>factur-x.xml</fx:DocumentFileName><fx:Version>1.0</fx:Version><fx:ConformanceLevel>EN 16931</fx:ConformanceLevel></rdf:Description>\n\
<rdf:Description rdf:about=\"\" xmlns:pdfaExtension=\"http://www.aiim.org/pdfa/ns/extension/\" xmlns:pdfaSchema=\"http://www.aiim.org/pdfa/ns/schema#\" xmlns:pdfaProperty=\"http://www.aiim.org/pdfa/ns/property#\"><pdfaExtension:schemas><rdf:Bag><rdf:li rdf:parseType=\"Resource\"><pdfaSchema:schema>Factur-X PDFA Extension Schema</pdfaSchema:schema><pdfaSchema:namespaceURI>urn:factur-x:pdfa:CrossIndustryDocument:invoice:1p0#</pdfaSchema:namespaceURI><pdfaSchema:prefix>fx</pdfaSchema:prefix><pdfaSchema:property><rdf:Seq>{}{}{}{}</rdf:Seq></pdfaSchema:property></rdf:li></rdf:Bag></pdfaExtension:schemas></rdf:Description>\n\
</rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"w\"?>",
        xesc(title),
        xesc(author),
        prop("DocumentFileName", "The name of the embedded XML document"),
        prop("DocumentType", "The type of the hybrid document in capital letters, e.g. INVOICE or ORDER"),
        prop("Version", "The actual version of the standard applying to the embedded XML document"),
        prop("ConformanceLevel", "The conformance level of the embedded XML document"),
        d = xmp_date
    );
    let meta = add(&mut objs, stream("/Type /Metadata /Subtype /XML", xmp.as_bytes()));

    objs[0] = format!(
        "<< /Type /Catalog /Pages 2 0 R /Metadata {} 0 R /OutputIntents [{} 0 R] /Names << /EmbeddedFiles << /Names [{} {} 0 R] >> >> /AF [{} 0 R] /Lang (de-DE) /ViewerPreferences << /DisplayDocTitle true >> /PageMode /UseAttachments >>",
        meta,
        oi,
        pdf_text("factur-x.xml"),
        fs,
        fs
    )
    .into_bytes();

    let mut out = b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec();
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
    // file ID from content
    let mut h1: u64 = 0xcbf29ce484222325;
    let mut h2: u64 = 0x84222325cbf29ce4;
    for b in xb.iter().chain(pdf_date.as_bytes()).chain(title.as_bytes()) {
        h1 = (h1 ^ *b as u64).wrapping_mul(0x100000001b3);
        h2 = (h2 ^ *b as u64).wrapping_mul(0x1000193);
    }
    let id = format!("{:016X}{:016X}", h1, h2);
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R /ID [<{}> <{}>] >>\nstartxref\n{}\n%%EOF\n", objs.len() + 1, id, id, xref).as_bytes());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn periods() {
        let mut doc = crate::sample::sample_db().documents.into_iter().find(|d| d.typ == DocType::Rechnung).unwrap();
        doc.datum = d(2026, 11, 2);
        for (t, s, e) in [
            ("26.10.-29.10.2026", Some(d(2026, 10, 26)), d(2026, 10, 29)),
            ("01.10.2026 bis 31.10.2026", Some(d(2026, 10, 1)), d(2026, 10, 31)),
            ("Oktober 2026", Some(d(2026, 10, 1)), d(2026, 10, 31)),
            ("02/2026", Some(d(2026, 2, 1)), d(2026, 2, 28)),
            ("29.10.26", None, d(2026, 10, 29)),
            ("", None, d(2026, 11, 2)),
        ] {
            doc.leistungszeitraum = t.into();
            assert_eq!(service_period(&doc), (s, e), "{}", t);
        }
    }

    #[test]
    fn zugferd_sample() {
        let db = crate::sample::sample_db();
        let doc = db.documents.iter().find(|d| d.typ == DocType::Rechnung).unwrap();
        let (xml, t) = cii_xml(doc, &db.company, doc.kunde_id.and_then(|i| db.contact(i)));
        assert!((t.grand - round2(t.line_total + t.tax_total)).abs() < 0.001);
        assert!(xml.contains("urn:cen.eu:en16931:2017"));
        let pages = crate::render::layout(doc, &db.company, &crate::render::Opts { logo: true, summe: true, template: false });
        let pdf = pdf_a3(&pages, None, &db.company.firmenname, &xml, &doc.betreff, &db.company.firmenname).unwrap();
        let dir = std::env::temp_dir().join("rw_zugferd_test");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("rechnung.pdf"), &pdf).unwrap();
        std::fs::write(dir.join("factur-x.xml"), &xml).unwrap();
        std::fs::write(dir.join("srgb.icc"), srgb_icc()).unwrap();
        assert!(pdf.len() < 400_000, "pdf too large: {}", pdf.len());
        // the stripped fonts must still be valid and keep the outlines of used letters
        let (f1, f2) = fonts().unwrap();
        for f in [&f1, &f2] {
            let face = ttf_parser::Face::parse(&f.file, 0).expect("subset font parses");
            struct Cnt(usize);
            impl ttf_parser::OutlineBuilder for Cnt {
                fn move_to(&mut self, _: f32, _: f32) { self.0 += 1 }
                fn line_to(&mut self, _: f32, _: f32) { self.0 += 1 }
                fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) { self.0 += 1 }
                fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) { self.0 += 1 }
                fn close(&mut self) {}
            }
            for ch in ['A', 'ä', 'ß', '€', 'Ü', '9'] {
                let g = face.glyph_index(ch).unwrap();
                let mut c = Cnt(0);
                face.outline_glyph(g, &mut c);
                assert!(c.0 > 0, "glyph {} empty", ch);
            }
            assert!(f.file.len() < 200_000, "font {}", f.file.len());
        }
    }
}
