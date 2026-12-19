# Rechnungswerk

**Rechnungen, Angebote, Kunden, Artikel und Finanzen – einfach verwaltet.**
Ein freies Programm für Handwerk, Selbstständige und kleine Betriebe. Läuft unter Windows und macOS, wahlweise installiert oder portabel vom USB-Stick.

![Startseite](docs/startseite.png)

## Funktionen

- **Dokumente:** Angebot, Auftrag, Lieferschein, Rechnung, Gutschrift und Bestellung – mit Live-Vorschau, Umwandlung (z. B. Angebot → Rechnung) und fortlaufender Nummernvergabe mit automatischer Jahreszahl
- **E-Rechnung nach ZUGFeRD 2 / Factur-X** (Profil EN 16931): PDF/A-3 mit eingebetteten Rechnungsdaten, zusätzlich als XML
- **Überweisungs-QR-Code** (GiroCode) auf der Rechnung, ein- und ausblendbar
- **Direkt drucken** auf jedem installierten Drucker, PDF-Export, **E-Mail-Versand** direkt aus dem Programm (SMTP) mit Rechnung und E-Rechnung im Anhang
- **Kunden, Lieferanten, Spediteure** und **Artikel** mit Lager, Bildern, Import/Export
- **Finanzen:** Offene Posten, Mahnungen, Wiederholungsrechnungen, Kassenbuch, Ausgaben mit Belegen, Umsatzstatistik, Provisionen, Bankkonto mit CSV-Import (z. B. Sparkasse)
- **FiBu-Export** für die Steuerberatung: Rechnungen, Positionen, Buchungssätze (SKR 03 / SKR 04), Debitoren, Kreditoren, Zahlungszuordnungen – als Excel-Datei und CSV, für Jahr, Quartal oder einzelne Monate
- **Datensicherung** und Wiederherstellung als ZIP
- **Programm-Updates** direkt aus dem Programm (über die GitHub-Releases)
- **Portabel:** komplett vom USB-Stick nutzbar, ohne Spuren auf dem PC

![Rechnung bearbeiten](docs/rechnung.png)

## Herunterladen und installieren

Die fertigen Dateien gibt es unter **[Releases](../../releases)**:

| Datei | Für |
|---|---|
| `Rechnungswerk-Setup-1.0.1.exe` | Windows: Auswahl „Auf diesem PC installieren“ oder „Portabel nutzen“ |
| `Rechnungswerk-1.0.1-Windows-portabel.zip` | Windows: direkt entpacken, z. B. auf einen USB-Stick |
| `Rechnungswerk-1.0.1.dmg` | macOS 11 oder neuer (Apple Silicon und Intel) |

Das Programm ist nicht digital signiert. Windows zeigt deshalb beim ersten Start eventuell „Der Computer wurde durch Windows geschützt“ an (dann „Weitere Informationen“ > „Trotzdem ausführen“). Auf dem Mac erscheint beim ersten Start „kann nicht geöffnet werden“ – dann unter *Systemeinstellungen › Datenschutz & Sicherheit* auf **„Trotzdem öffnen“** klicken (oder im Terminal `xattr -dr com.apple.quarantine /Applications/Rechnungswerk.app`).

![Einrichtung](docs/einrichtung.png)

## Selbst bauen

Voraussetzung: [Rust](https://rustup.rs) (stabile Version).

```bash
cargo run --release            # Programm starten
cargo test                     # Tests ausführen
```

- **Windows-Setup:** siehe `.github/workflows/release.yml` (erst das Programm, dann `installer/` bauen)
- **macOS:** `bash macos/build_mac.sh` auf einem Mac – siehe `macos/Anleitung - Mac-Version bauen.txt`

Eine neue Version wird automatisch gebaut und veröffentlicht, sobald ein Tag wie `v1.0.1` angelegt wird.

## Daten

Installiert liegen die Daten unter `%APPDATA%\Rechnungswerk` (Windows) bzw. `~/Library/Application Support/Rechnungswerk` (macOS), Dokumente unter *Dokumente/Rechnungswerk*. In der portablen Version liegt alles im Programmordner.

## Lizenz

Rechnungswerk ist freie Software unter der **GNU General Public License v3.0 oder später** – siehe [LICENSE](LICENSE). Sie dürfen das Programm nutzen, weitergeben und verändern; veränderte Versionen müssen ebenfalls unter der GPL als Open Source veröffentlicht werden.

Rechnungswerk ist ein eigenständiges Projekt. Alle Angaben ohne Gewähr – bitte steuerliche Fragen (z. B. Kontenzuordnung im FiBu-Export) mit Ihrer Steuerberatung abstimmen.
