//! Sending documents by e-mail straight from the program (SMTP), with the invoice PDF
//! (ZUGFeRD) and the e-invoice XML attached.

use crate::models::*;
use crate::App;
use egui::{vec2, Color32, Context};
use std::sync::mpsc::{channel, Receiver};

// ------------------------------------------------------------------------------------------------
// password storage: obfuscated so it is not readable at a glance in the data file

const KEY: &[u8] = b"Rechnungswerk-Mail";

pub fn hide(p: &str) -> String {
    if p.is_empty() {
        return String::new();
    }
    let x: String = p.bytes().enumerate().map(|(i, b)| format!("{:02x}", b ^ KEY[i % KEY.len()])).collect();
    format!("x:{}", x)
}

pub fn reveal(s: &str) -> String {
    let Some(h) = s.strip_prefix("x:") else { return s.to_string() };
    let bytes: Vec<u8> = (0..h.len() / 2).filter_map(|i| u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).ok()).enumerate().map(|(i, b)| b ^ KEY[i % KEY.len()]).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// default signature built from the company data
pub fn default_signature(co: &Company) -> String {
    let mut l = vec![];
    if !co.owner().is_empty() {
        l.push(co.owner());
    }
    for v in [&co.firmenname, &co.adresse] {
        if !v.trim().is_empty() {
            l.push(v.trim().to_string());
        }
    }
    let ort = format!("{} {}", co.plz.trim(), co.ort.trim()).trim().to_string();
    if !ort.is_empty() {
        l.push(ort);
    }
    if !co.telefon.trim().is_empty() {
        l.push(format!("Tel. {}", co.telefon.trim()));
    }
    if !co.email.trim().is_empty() {
        l.push(co.email.trim().to_string());
    }
    if !co.homepage.trim().is_empty() {
        l.push(co.homepage.trim().to_string());
    }
    l.join("\n")
}

/// make sure there is at least the standard signature
pub fn ensure_signatures(co: &mut Company) {
    if co.signaturen.is_empty() {
        let text = default_signature(co);
        co.signaturen.push(Signature { name: "Standardsignatur".into(), text });
    }
    if !co.signaturen.iter().any(|s| s.name == co.signatur) {
        co.signatur = co.signaturen[0].name.clone();
    }
}

pub fn current_signature(co: &Company) -> String {
    co.signaturen.iter().find(|s| s.name == co.signatur).or(co.signaturen.first()).map(|s| s.text.clone()).unwrap_or_else(|| default_signature(co))
}

#[derive(Clone)]
pub struct Smtp {
    pub server: String,
    pub port: u16,
    pub ssl: bool,
    pub user: String,
    pub pass: String,
    pub name: String,
    pub addr: String,
    pub copy: bool,
}

impl Smtp {
    pub fn from(co: &Company) -> Smtp {
        let addr = if co.mail_adresse.trim().is_empty() { co.email.trim().to_string() } else { co.mail_adresse.trim().to_string() };
        let name = if co.mail_name.trim().is_empty() { co.firmenname.trim().to_string() } else { co.mail_name.trim().to_string() };
        Smtp { server: co.smtp_server.trim().to_string(), port: co.smtp_port, ssl: co.smtp_ssl, user: co.smtp_user.trim().to_string(), pass: reveal(&co.smtp_pass), name, addr, copy: co.mail_kopie }
    }
    pub fn ready(&self) -> bool {
        !self.server.is_empty() && self.addr.contains('@')
    }
    fn transport(&self) -> Result<lettre::SmtpTransport, String> {
        use lettre::transport::smtp::authentication::Credentials;
        use lettre::transport::smtp::client::{Tls, TlsParameters};
        let tls = TlsParameters::new(self.server.clone()).map_err(|e| e.to_string())?;
        let mut b = lettre::SmtpTransport::builder_dangerous(&self.server).port(self.port).timeout(Some(std::time::Duration::from_secs(30)));
        b = if self.ssl && self.port == 465 {
            b.tls(Tls::Wrapper(tls))
        } else if self.ssl {
            b.tls(Tls::Required(tls))
        } else {
            b.tls(Tls::Opportunistic(tls))
        };
        if !self.user.is_empty() {
            b = b.credentials(Credentials::new(self.user.clone(), self.pass.clone()));
        }
        Ok(b.build())
    }
    pub fn test(&self) -> Result<(), String> {
        let t = self.transport()?;
        match t.test_connection() {
            Ok(true) => Ok(()),
            Ok(false) => Err("Der Server antwortet nicht.".into()),
            Err(e) => Err(nice_error(&e.to_string())),
        }
    }
    pub fn send(&self, to: &str, cc: &str, subject: &str, body: &str, files: Vec<(String, Vec<u8>, &'static str)>) -> Result<(), String> {
        use lettre::Transport;
        let msg = self.message(to, cc, subject, body, files)?;
        self.transport()?.send(&msg).map(|_| ()).map_err(|e| nice_error(&e.to_string()))
    }
    pub fn message(&self, to: &str, cc: &str, subject: &str, body: &str, files: Vec<(String, Vec<u8>, &'static str)>) -> Result<lettre::Message, String> {
        use lettre::message::{header::ContentType, Attachment, Mailbox, MultiPart, SinglePart};
        let addr = |s: &str| -> Result<Mailbox, String> { s.trim().parse::<lettre::Address>().map(|a| Mailbox::new(None, a)).map_err(|_| format!("Ungültige E-Mail-Adresse: {}", s.trim())) };
        let from = Mailbox::new(if self.name.is_empty() { None } else { Some(self.name.clone()) }, self.addr.parse().map_err(|_| format!("Ungültige Absender-Adresse: {}", self.addr))?);
        let mut b = lettre::Message::builder().from(from.clone()).subject(subject);
        let list = |s: &str| s.split([',', ';']).map(|x| x.trim()).filter(|x| !x.is_empty()).map(String::from).collect::<Vec<_>>();
        let tos = list(to);
        if tos.is_empty() {
            return Err("Bitte eine Empfänger-Adresse eingeben.".into());
        }
        for t in tos {
            b = b.to(addr(&t)?);
        }
        for c in list(cc) {
            b = b.cc(addr(&c)?);
        }
        if self.copy {
            b = b.bcc(from.clone());
        }
        let mut mp = MultiPart::mixed().singlepart(SinglePart::plain(body.to_string()));
        for (name, data, ct) in files {
            mp = mp.singlepart(Attachment::new(name).body(data, ContentType::parse(ct).map_err(|e| e.to_string())?));
        }
        b.multipart(mp).map_err(|e| e.to_string())
    }
}

fn nice_error(e: &str) -> String {
    let l = e.to_lowercase();
    if l.contains("authentication") || l.contains("535") || l.contains("credentials") {
        "Anmeldung fehlgeschlagen – bitte Benutzername und Kennwort prüfen.".into()
    } else if l.contains("dns") || l.contains("resolve") || l.contains("no such host") || l.contains("lookup") {
        "SMTP-Server nicht gefunden – bitte den Servernamen prüfen.".into()
    } else if l.contains("timed out") || l.contains("timeout") || l.contains("refused") {
        "Keine Verbindung zum Server – bitte Port und SSL prüfen.".into()
    } else if l.contains("tls") || l.contains("certificate") || l.contains("handshake") {
        format!("Verschlüsselung fehlgeschlagen – bitte Port/SSL prüfen ({})", e)
    } else {
        format!("Fehler beim Senden: {}", e)
    }
}

// ------------------------------------------------------------------------------------------------
// send dialog

pub struct MailDlg {
    pub doc: Document,
    pub to: String,
    pub cc: String,
    pub subject: String,
    pub body: String,
    pub att_pdf: bool,
    pub att_xml: bool,
}

pub type MailRx = Option<Receiver<Result<String, String>>>;

impl App {
    /// opens the e-mail window for a document (invoice: PDF + e-invoice XML attached)
    pub fn open_mail(&mut self, doc: &Document) {
        ensure_signatures(&mut self.db.company);
        let co = &self.db.company;
        let to = if !doc.kunde_email.trim().is_empty() { doc.kunde_email.trim().to_string() } else { doc.kunde_id.and_then(|id| self.db.contact(id)).map(|c| c.email.trim().to_string()).unwrap_or_default() };
        let fill = |s: &str| s.replace("{Dokument}", doc.typ.name()).replace("{Nummer}", &doc.number_text()).replace("{Betreff}", &doc.betreff);
        let sig = current_signature(co);
        let body = if sig.trim().is_empty() { fill(&co.mail_text) } else { format!("{}\n\n--\n{}", fill(&co.mail_text), sig) };
        let einv = matches!(doc.typ, DocType::Rechnung | DocType::Gutschrift);
        self.mail_dlg = Some(MailDlg { doc: doc.clone(), to, cc: String::new(), subject: fill(&co.mail_betreff), body, att_pdf: true, att_xml: einv });
    }

    pub fn mail_dialog(&mut self, ctx: &Context) {
        if let Some(rx) = &self.mail_rx {
            if let Ok(r) = rx.try_recv() {
                self.mail_rx = None;
                self.mail_busy = false;
                match r {
                    Ok(m) => self.toast(ctx, m),
                    Err(e) => self.toast(ctx, e),
                }
            }
        }
        let Some(dlg) = self.mail_dlg.as_mut() else { return };
        let smtp = Smtp::from(&self.db.company);
        let use_smtp = self.db.company.mail_eigen && smtp.ready();
        let einv = matches!(dlg.doc.typ, DocType::Rechnung | DocType::Gutschrift);
        let mut send = false;
        let mut program = false;
        let mut close = false;
        let busy = self.mail_busy;
        egui::Window::new("E-Mail senden")
            .collapsible(false)
            .resizable(false)
            .fixed_size([560.0, 0.0])
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                egui::Grid::new("mail_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    ui.label("Von");
                    ui.label(if smtp.addr.is_empty() { "– (Einstellungen › Meine Firma › eMail)".to_string() } else { format!("{} <{}>", smtp.name, smtp.addr) });
                    ui.end_row();
                    ui.label("An");
                    ui.add(egui::TextEdit::singleline(&mut dlg.to).desired_width(440.0).hint_text("E-Mail des Kunden"));
                    ui.end_row();
                    ui.label("Kopie (CC)");
                    ui.add(egui::TextEdit::singleline(&mut dlg.cc).desired_width(440.0));
                    ui.end_row();
                    ui.label("Betreff");
                    ui.add(egui::TextEdit::singleline(&mut dlg.subject).desired_width(440.0));
                    ui.end_row();
                    ui.label("Nachricht");
                    ui.add(egui::TextEdit::multiline(&mut dlg.body).desired_width(440.0).desired_rows(9));
                    ui.end_row();
                    ui.label("Anhänge");
                    ui.vertical(|ui| {
                        ui.checkbox(&mut dlg.att_pdf, format!("{}.pdf{}", dlg.doc.betreff, if einv { "  (mit E-Rechnung nach ZUGFeRD)" } else { "" }));
                        if einv {
                            ui.checkbox(&mut dlg.att_xml, format!("{} (E-Rechnung).xml", dlg.doc.betreff));
                        }
                    });
                    ui.end_row();
                });
                if !use_smtp {
                    ui.colored_label(Color32::from_rgb(170, 90, 20), "Direktversand ist nicht eingerichtet: Einstellungen › Meine Firma › eMail (SMTP-Zugang eintragen und Haken setzen).");
                }
                ui.separator();
                ui.horizontal(|ui| {
                    let label = if busy { "Wird gesendet …" } else { "✉  Senden" };
                    if ui.add_enabled(use_smtp && !busy, egui::Button::new(egui::RichText::new(label).strong()).min_size(vec2(130.0, 30.0))).clicked() {
                        send = true;
                    }
                    if ui.add_enabled(!busy, egui::Button::new("Mit E-Mail-Programm öffnen").min_size(vec2(190.0, 30.0))).on_hover_text("Öffnet Ihr E-Mail-Programm; die Dateien bitte aus dem geöffneten Ordner anhängen").clicked() {
                        program = true;
                    }
                    if ui.add(egui::Button::new("Abbrechen").min_size(vec2(100.0, 30.0))).clicked() {
                        close = true;
                    }
                });
            });
        if close {
            self.mail_dlg = None;
            return;
        }
        if !(send || program) {
            return;
        }
        let dlg = self.mail_dlg.take().unwrap();
        // attachments
        let mut files: Vec<(String, Vec<u8>, &'static str)> = vec![];
        let base = dlg.doc.betreff.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
        let mut pdf_path = None;
        if dlg.att_pdf || program {
            if let Some(p) = self.export_pdf(ctx, &dlg.doc, false) {
                if let Ok(b) = std::fs::read(&p) {
                    files.push((format!("{}.pdf", base), b, "application/pdf"));
                }
                pdf_path = Some(p);
            }
        }
        if dlg.att_xml && einv {
            let buyer = dlg.doc.kunde_id.and_then(|id| self.db.contact(id)).cloned();
            let (xml, _) = crate::zugferd::cii_xml(&dlg.doc, &self.db.company, buyer.as_ref());
            let _ = std::fs::write(self.doc_dir(dlg.doc.typ).join(format!("{} (E-Rechnung).xml", base)), &xml);
            files.push((format!("{} (E-Rechnung).xml", base), xml.into_bytes(), "application/xml"));
        }
        if program {
            let enc = |s: &str| s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{:02X}", b) }).collect::<String>();
            let url = format!("mailto:{}?subject={}&body={}", dlg.to.trim(), enc(&dlg.subject), enc(&dlg.body));
            crate::open_url(&url);
            if let Some(dir) = pdf_path.as_ref().and_then(|p| p.parent()) {
                crate::open_path(dir);
            }
            self.toast(ctx, "E-Mail vorbereitet – bitte die Dateien aus dem geöffneten Ordner anhängen");
            return;
        }
        let (tx, rx) = channel();
        self.mail_rx = Some(rx);
        self.mail_busy = true;
        self.toast(ctx, format!("E-Mail an {} wird gesendet …", dlg.to.trim()));
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let r = smtp.send(&dlg.to, &dlg.cc, &dlg.subject, &dlg.body, files).map(|_| format!("E-Mail mit „{}“ an {} gesendet.", dlg.doc.betreff, dlg.to.trim()));
            let _ = tx.send(r);
            ctx2.request_repaint();
        });
    }

    /// "Verbindung testen" in the settings
    pub fn test_mail_connection(&mut self, ctx: &Context) {
        let smtp = Smtp::from(&self.db.company);
        if smtp.server.is_empty() {
            self.toast(ctx, "Bitte zuerst den SMTP-Server eintragen.");
            return;
        }
        let (tx, rx) = channel();
        self.mail_rx = Some(rx);
        self.mail_busy = true;
        self.toast(ctx, format!("Verbindung zu {}:{} wird geprüft …", smtp.server, smtp.port));
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let r = smtp.test().map(|_| format!("Verbindung zu {} erfolgreich{}.", smtp.server, if smtp.user.is_empty() { "" } else { " (Anmeldung angenommen)" }));
            let _ = tx.send(r);
            ctx2.request_repaint();
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn password_round_trip() {
        for p in ["", "geheim", "Pässwort!§$ 123"] {
            assert_eq!(super::reveal(&super::hide(p)), p);
        }
        assert_ne!(super::hide("geheim"), "geheim");
    }

    #[test]
    fn message_with_attachments() {
        let s = super::Smtp { server: "smtp.example.org".into(), port: 587, ssl: true, user: "u".into(), pass: "p".into(), name: "Muster Werkstatt".into(), addr: "info@muster-werkstatt.de".into(), copy: true };
        let m = s
            .message("kunde@example.org; buchhaltung@example.org", "", "Rechnung 2026-0354", "Hallo\n\nGrüße", vec![("Rechnung 2026-0354.pdf".into(), b"%PDF-1.7".to_vec(), "application/pdf"), ("Rechnung 2026-0354 (E-Rechnung).xml".into(), b"<x/>".to_vec(), "application/xml")])
            .unwrap();
        let t = String::from_utf8_lossy(&m.formatted()).to_string();
        assert!(t.contains("multipart/mixed"));
        assert_eq!(t.matches("Content-Disposition: attachment").count(), 2);
        assert!(t.contains("kunde@example.org") && t.contains("buchhaltung@example.org"));
        assert!(s.message("keine-adresse", "", "x", "y", vec![]).is_err());
    }
}
