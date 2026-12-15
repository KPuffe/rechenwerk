# Rechnungswerk auf GitHub veröffentlichen – Schritt für Schritt

## 1. Einmalig einrichten

1. Kostenloses Konto auf **github.com** anlegen.
2. **GitHub Desktop** installieren (desktop.github.com) und mit dem Konto anmelden.

## 2. Repository anlegen

1. In GitHub Desktop: **File › Add local repository…** und den Ordner **`app`** auswählen.
2. Es erscheint „This directory does not appear to be a Git repository“ → **create a repository** anklicken.
   - Name: `rechnungswerk`
   - „Git ignore“ und „License“ auf **None** lassen (beides ist schon vorhanden)
   - **Create repository**
3. Links sollten nur Programmdateien stehen – **keine** Ordner `target`, `dist`, `portable` oder `shots`
   und **keine** `daten.json` (das verhindert die Datei `.gitignore`).
4. Unten links bei „Summary“ z. B. `Rechnungswerk 1.0.0` eintragen → **Commit to main**.
5. Oben **Publish repository** → Häkchen bei „Keep this code private“ **entfernen** → **Publish**.

## 3. Version 1.0.0 als Download veröffentlichen

1. Auf github.com das Repository öffnen → rechts **Releases › Create a new release**.
2. „Choose a tag“: `v1.0.0` eintippen → **Create new tag**.
3. Titel: `Rechnungswerk 1.0.0` → **Publish release**.
4. GitHub baut jetzt automatisch (Reiter **Actions**, ca. 15–20 Minuten):
   - `Rechnungswerk-Setup-1.0.0.exe` (Windows: installieren oder portabel)
   - `Rechnungswerk-1.0.0-Windows-portabel.zip`
   - `Rechnungswerk-1.0.0.dmg` (macOS)
   Die Dateien erscheinen danach von selbst beim Release.

## 4. Spätere Versionen

1. In `Cargo.toml` und `installer/Cargo.toml` die Versionsnummer erhöhen (z. B. `1.0.1`).
2. In GitHub Desktop committen und **Push origin**.
3. Neues Release mit Tag `v1.0.1` anlegen – der Rest geht automatisch.
