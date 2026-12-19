//! Invented sample data so the program looks alive on first start.
use crate::models::*;
use chrono::Datelike;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn range(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

pub fn sample_db() -> Db {
    let mut db = Db {
        company: Company::default(),
        contacts: vec![],
        articles: vec![],
        documents: vec![],
        cash: vec![],
        expenses: vec![],
        textblocks: vec![
            TextBlock { titel: "Zahlbar sofort".into(), text: Company::default().std_zahlungsbedingungen },
            TextBlock { titel: "Zahlbar in 14 Tagen".into(), text: "Zahlbar innerhalb von 14 Tagen ohne Abzug.".into() },
            TextBlock { titel: "Skonto 2 %".into(), text: "Bei Zahlung innerhalb von 7 Tagen gewähren wir 2 % Skonto.".into() },
            TextBlock { titel: "Gruß".into(), text: "Wir bedanken uns für Ihren Auftrag und freuen uns auf die weitere Zusammenarbeit.".into() },
        ],
        mahngebuehr: [0.0, 5.0, 10.0],
        mahntexte: [
            "Sicher haben Sie übersehen, dass folgende Rechnung noch offen ist. Wir bitten um Begleichung.".into(),
            "Leider konnten wir bisher keinen Zahlungseingang feststellen. Bitte überweisen Sie den offenen Betrag umgehend.".into(),
            "Trotz zweier Mahnungen ist der Betrag noch offen. Ohne Zahlung binnen 7 Tagen geben wir den Vorgang ab.".into(),
        ],
        kasse_anfang: 500.0,
        style: 0,
        notizen: String::new(),
        next_id: 0,
        letzte_sicherung: String::new(),
        sicherung_erinnern: false,
        sicherung_tage: 7,
        bank: vec![],
        bank_cols: vec![],
        col_widths: Default::default(),
        update_repo: crate::update::DEFAULT_REPO.into(),
    };

    let people: [(&str, &str, &str, &str, &str, &str, &str, &str); 24] = [
        ("Gartenbau Grünblick", "", "", "Petra Lindner", "Birkenweg 4", "07743", "Jena", "info@gruenblick.example"),
        ("", "Jonas", "Hartwig", "", "Lindenallee 12", "04109", "Leipzig", ""),
        ("Teichwelt Sommer", "", "", "Herr Sommer", "Uferstraße 9", "04600", "Altenburg", "kontakt@teichwelt.example"),
        ("", "Klara", "Brendel", "", "Am Mühlbach 3", "08056", "Zwickau", ""),
        ("Fahrzeugpflege Kessler", "", "", "Tom u. Lisa Kessler", "Gewerbering 14", "08451", "Crimmitschau", ""),
        ("", "Andreas", "Voigt", "", "Wiesenweg 31", "04626", "Schmölln", "a.voigt@mail.example"),
        ("Nordlicht Verwaltung GmbH", "", "", "", "An der Allee 9", "06686", "Lützen", ""),
        ("", "Stefan", "Rauch", "", "Feldstraße 27", "08428", "Langenbernsdorf", ""),
        ("Montagebau Ehrlich", "", "", "Uwe Ehrlich", "Lohgasse 27", "04626", "Schmölln", "montage@ehrlich.example"),
        ("Industriemontage Falk", "", "", "Frank Falk", "Am Hang 3a", "08428", "Langenbernsdorf", ""),
        ("Servicetechnik Brandt", "", "", "", "Nikolaiweg 2", "08428", "Langenbernsdorf", ""),
        ("", "Paul", "Thamm", "", "Kantstraße 34", "08412", "Werdau", "p.thamm@web.example"),
        ("", "Uwe", "Kanitz", "", "Brückenstraße 1A", "08451", "Crimmitschau", ""),
        ("Baumschule Weidner", "", "", "L. Weidner", "Sommerstraße 61", "04626", "Schmölln", "mail@weidner.example"),
        ("Holzhandel Kern", "", "", "Mia Kern", "Hauptstraße 18", "08428", "Langenbernsdorf", ""),
        ("Elektro Gerlach GmbH", "", "", "Dipl.-Ing. H. Gerlach", "Glasweg 5", "08428", "Langenbernsdorf", "h.gerlach@elektro.example"),
        ("Kegelhalle Dornbusch", "", "", "", "Werdauer Straße 71", "08427", "Fraureuth", ""),
        ("", "Mario", "Lehmann", "", "Taubenweg 7", "08428", "Langenbernsdorf", ""),
        ("", "Marion", "Pfeil", "", "Lauenweg 5a", "08393", "Meerane", ""),
        ("", "Markus", "Wendt", "", "Heinestraße 8", "08412", "Werdau", "m.wendt@online.example"),
        ("", "Silke", "Krause", "", "Zur Fichte 2a", "08451", "Crimmitschau", ""),
        ("Schmiede Hammer GmbH & Co.KG", "", "", "K. Möller", "Schmelzhütte 15", "07545", "Gera", "buchhaltung@hammer.example"),
        ("Klinikum am Wald GmbH", "", "", "Einkauf", "Waldstraße 122", "07548", "Gera", "rechnung@klinikum.example"),
        ("", "Martin", "Süßmann", "", "Kapsgraben 26", "04626", "Schmölln", ""),
    ];
    for (i, p) in people.iter().enumerate() {
        let id = db.new_id();
        let mut c = Contact::new(ContactKind::Kunde, id, i as u32 + 1);
        c.firma = p.0.into();
        c.vorname = p.1.into();
        c.nachname = p.2.into();
        c.kontaktperson = p.3.into();
        c.strasse = p.4.into();
        c.plz = p.5.into();
        c.ort = p.6.into();
        c.email = p.7.into();
        if i == 15 {
            c.telefon = "+49 3761 12345-0".into();
        }
        db.contacts.push(c);
    }
    for (i, (f, ort)) in [("Holzgroßhandel Mitte", "Erfurt"), ("Werkzeug Express", "Chemnitz")].iter().enumerate() {
        let id = db.new_id();
        let mut c = Contact::new(ContactKind::Lieferant, id, i as u32 + 1);
        c.firma = f.to_string();
        c.ort = ort.to_string();
        db.contacts.push(c);
    }
    {
        let id = db.new_id();
        let mut c = Contact::new(ContactKind::Spediteur, id, 1);
        c.firma = "Schnellfracht Ost".into();
        c.ort = "Dresden".into();
        db.contacts.push(c);
    }

    let arts = [
        ("1001", "Montagearbeiten", "Arbeitsstunde Montage", "Std", 55.0),
        ("1002", "Fahrtkosten", "Pauschale je Anfahrt", "Psch", 35.0),
        ("2001", "Eichenbrett 30 mm", "Massivholz, gehobelt", "m", 18.5),
        ("2002", "Kiefernlatte 40x60", "Konstruktionsholz", "m", 4.2),
        ("2003", "Holzlasur farblos", "Dose 2,5 l", "Stück", 29.9),
        ("3001", "Gartenbank Eiche", "Handgefertigt, 160 cm", "Stück", 390.0),
        ("3002", "Hochbeet Lärche", "120 x 80 cm", "Stück", 245.0),
        ("4001", "Tagessatz Montage", "8 Stunden vor Ort", "Tag", 440.0),
    ];
    for a in arts.iter() {
        let id = db.new_id();
        db.articles.push(Article {
            id,
            nummer: a.0.into(),
            name: a.1.into(),
            beschreibung: a.2.into(),
            einheit: a.3.into(),
            preis: a.4,
            mwst: 19.0,
            einkauf: (a.4 * 0.55 * 100.0_f64).round() / 100.0,
            bestand: 20.0,
            gruppe: if a.0.starts_with('1') || a.0.starts_with('4') { "Dienstleistung".into() } else { "Ware".into() },
            ..Default::default()
        });
    }

    // Invoices through the year, newest last.
    let mut rng = Rng(42);
    let year = 2026;
    let custs: Vec<(u64, u32)> = db.contacts.iter().filter(|c| c.kind == ContactKind::Kunde).map(|c| (c.id, c.nummer)).collect();
    let mut date = d(year, 1, 5);
    let mut n = 300u32;
    while date < d(year, 11, 6) {
        n += 1;
        let pick = match rng.range(10) {
            0..=4 => custs.len() - 2,
            5..=7 => custs.len() - 3,
            _ => rng.range(custs.len() as u64) as usize,
        };
        let (cid, _) = custs[pick];
        let mut doc = db.new_document(DocType::Rechnung);
        doc.nummer = n;
        doc.jahr = year;
        doc.betreff = format!("Rechnung {}-{:04}", year, n);
        doc.datum = date;
        doc.faellig = date + chrono::Days::new(7);
        let c = db.contact(cid).unwrap().clone();
        doc.kunde_id = Some(cid);
        doc.kundennr = c.number_text();
        doc.adresse = c.address();
        let tax = if pick == custs.len() - 3 { 0.0 } else { 19.0 };
        let npos = 1 + rng.range(3) as usize;
        for _ in 0..npos {
            let a = &db.articles[rng.range(db.articles.len() as u64) as usize];
            let qty = if a.einheit == "Tag" { (1 + rng.range(5)) as f64 } else { (1 + rng.range(12)) as f64 };
            doc.positionen.push(Position {
                artikel_nr: a.nummer.clone(),
                text: a.name.clone(),
                beschreibung: a.beschreibung.clone(),
                menge: qty,
                einheit: a.einheit.clone(),
                preis: a.preis,
                mwst: tax,
                rabatt: 0.0,
                ..Default::default()
            });
        }
        if rng.range(3) == 0 {
            doc.projekt = "Projekt: Außenanlage".into();
        }
        if rng.range(2) == 0 {
            let e = date - chrono::Days::new(4);
            doc.leistungszeitraum = format!("{:02}.{:02}.-{}", e.day(), e.month(), fmt_date(date - chrono::Days::new(1)));
        }
        doc.bearbeiter = db.company.mitarbeiter[(rng.range(2)) as usize].name.clone();
        if date < d(year, 6, 1) && rng.range(10) < 8 {
            doc.status = DocStatus::Bezahlt;
            doc.zahlungen.push(Payment { datum: doc.faellig, betrag: doc.gross(), kommentar: "Überweisung".into() });
        }
        db.documents.push(doc);
        date = date + chrono::Days::new(3 + rng.range(6));
    }
    // A few other documents
    for (k, t) in [DocType::Angebot, DocType::Angebot, DocType::Auftrag, DocType::Lieferschein, DocType::Gutschrift, DocType::Bestellung].iter().enumerate() {
        let mut doc = db.new_document(*t);
        doc.nummer = k as u32 + 1;
        doc.jahr = year;
        doc.betreff = format!("{} {}-{:04}", t.name(), year, doc.nummer);
        doc.datum = d(year, 10, 1 + k as u32 * 4);
        doc.faellig = doc.datum + chrono::Days::new(14);
        let (cid, _) = custs[k * 3 % custs.len()];
        let c = db.contact(cid).unwrap().clone();
        doc.kunde_id = Some(cid);
        doc.kundennr = c.number_text();
        doc.adresse = c.address();
        let a = db.articles[k % db.articles.len()].clone();
        doc.positionen.push(Position { artikel_nr: a.nummer, text: a.name, beschreibung: a.beschreibung, menge: 2.0, einheit: a.einheit, preis: a.preis, mwst: 19.0, rabatt: 0.0, ..Default::default() });
        db.documents.push(doc);
    }
    db.documents.reverse();

    for (i, (t, ein, b, kto)) in [("Bareinnahme Kleinauftrag", true, 120.0, "8400"), ("Büromaterial", false, 23.8, "4930"), ("Tanken", false, 65.4, "4530"), ("Barverkauf Lasur", true, 35.58, "8400")].iter().enumerate() {
        let id = db.new_id();
        db.cash.push(CashEntry {
            id,
            datum: d(year, 12, 1 + i as u32 * 2),
            text: t.to_string(),
            einnahme: *ein,
            betrag: *b,
            mwst: 19.0,
            nummer: i as u32 + 1,
            bearbeiter: "Max Mustermann".into(),
            kasse: "Standardkasse".into(),
            konto: kto.to_string(),
            beleg: String::new(),
        });
    }
    for (i, (l, k, b)) in [("Holzgroßhandel Mitte", "Material", 1240.0), ("Werkzeug Express", "Werkzeug", 389.0), ("Telefonanbieter", "Telefon", 39.99), ("Versicherung", "Versicherung", 210.0)].iter().enumerate() {
        let id = db.new_id();
        db.expenses.push(Expense { id, datum: d(year, 10, 3 + i as u32 * 6), lieferant: l.to_string(), kategorie: k.to_string(), beschreibung: String::new(), brutto: *b, mwst: 19.0, bezahlt: i % 2 == 0, beleg: String::new(), konto: String::new() });
    }
    db
}
