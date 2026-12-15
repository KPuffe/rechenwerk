//! Rechnungswerk 1.0.0 – Einrichtung
//! Installs the program for the current Windows user (Start menu, desktop shortcut,
//! uninstall entry) or sets it up as a portable copy (e.g. on a USB stick).
//! Run with "/uninstall" (as "Deinstallieren.exe" in the program folder) to remove it.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use egui::{pos2, vec2, Align2, Color32, FontId, Rect, RichText, Rounding, Stroke};
use std::path::{Path, PathBuf};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const APP: &str = "Rechnungswerk";
const PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.bin"));
const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Rechnungswerk";

const BLUE: Color32 = Color32::from_rgb(37, 99, 235);
const DARK: Color32 = Color32::from_rgb(30, 41, 59);
const GREY: Color32 = Color32::from_rgb(100, 116, 139);

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Install,
    Portable,
}

#[derive(PartialEq)]
enum Page {
    Choose,
    Options,
    Done(Result<String, String>),
    Uninstall,
    Removed(Result<String, String>),
}

struct Setup {
    page: Page,
    mode: Mode,
    install_dir: String,
    portable_dir: String,
    desktop: bool,
    start_menu: bool,
    launch: bool,
    take_data: bool,
    installed_exe: Option<PathBuf>,
    shot: Option<PathBuf>,
    frame: u32,
}

// ------------------------------------------------------------------------------------------------
// paths

fn env_path(k: &str) -> PathBuf {
    std::env::var(k).map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."))
}
fn default_install_dir() -> PathBuf {
    env_path("LOCALAPPDATA").join("Programs").join(APP)
}
fn pc_data_file() -> PathBuf {
    env_path("APPDATA").join(APP).join("daten.json")
}
fn removable_drives() -> Vec<String> {
    let mut v = vec![];
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
        let mask = GetLogicalDrives();
        for i in 0..26u32 {
            if mask & (1 << i) != 0 {
                let root: Vec<u16> = format!("{}:\\", (b'A' + i as u8) as char).encode_utf16().chain(std::iter::once(0)).collect();
                if GetDriveTypeW(root.as_ptr()) == 2 {
                    v.push(format!("{}:", (b'A' + i as u8) as char));
                }
            }
        }
    }
    v
}
fn default_portable_dir() -> PathBuf {
    match removable_drives().first() {
        Some(d) => PathBuf::from(format!("{}\\{}", d, APP)),
        None => env_path("USERPROFILE").join("Desktop").join(format!("{} portabel", APP)),
    }
}

// ------------------------------------------------------------------------------------------------
// helpers that call Windows tools (no console window)

fn hidden(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

fn ps_quote(p: &Path) -> String {
    format!("'{}'", p.display().to_string().replace('\'', "''"))
}

fn powershell(script: &str) -> Result<(), String> {
    let out = hidden(std::process::Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])).output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn shortcut_script(folder_expr: &str, target: &Path, dir: &Path) -> String {
    format!(
        "$f = {folder}; $s = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $f 'Rechnungswerk.lnk')); $s.TargetPath = {t}; $s.WorkingDirectory = {w}; $s.IconLocation = {t} + ',0'; $s.Description = 'Rechnungswerk – Rechnungen und Angebote'; $s.Save()",
        folder = folder_expr,
        t = ps_quote(target),
        w = ps_quote(dir)
    )
}

fn reg_set(name: &str, kind: &str, value: &str) -> Result<(), String> {
    let st = hidden(std::process::Command::new("reg").args(["add", UNINSTALL_KEY, "/v", name, "/t", kind, "/d", value, "/f"])).status().map_err(|e| e.to_string())?;
    if st.success() {
        Ok(())
    } else {
        Err(format!("Registrierung ({}) fehlgeschlagen", name))
    }
}

fn write_program(dir: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("Ordner {} kann nicht angelegt werden: {}", dir.display(), e))?;
    let exe = dir.join(format!("{}.exe", APP));
    let data = miniz_oxide::inflate::decompress_to_vec(PAYLOAD).map_err(|_| "Das Setup ist beschädigt.".to_string())?;
    std::fs::write(&exe, data).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            "Rechnungswerk läuft gerade oder der Ordner ist schreibgeschützt. Bitte das Programm schließen und erneut versuchen.".to_string()
        } else {
            format!("Programm konnte nicht kopiert werden: {}", e)
        }
    })?;
    Ok(exe)
}

const LIESMICH: &str = "Rechnungswerk – portable Version\r\n================================\r\n\r\nStarten: Rechnungswerk.exe doppelt anklicken. Eine Installation ist nicht nötig.\r\n\r\nAlle Daten liegen im Ordner \"Daten\", alle Dokumente (PDF, E-Rechnungen, Listen,\r\nSicherungen) im Ordner \"Dokumente\" neben dem Programm. Auf dem PC wird nichts gespeichert.\r\nDer Laufwerksbuchstabe des Sticks darf sich ändern.\r\n\r\nWichtig: Die Datei portable.txt nicht löschen. Den Stick erst abziehen, wenn das Programm\r\nbeendet ist. Regelmäßig über \"Daten sichern\" eine Sicherung anlegen.\r\n";

impl Setup {
    fn run_install(&mut self) -> Result<String, String> {
        match self.mode {
            Mode::Install => {
                let dir = PathBuf::from(self.install_dir.trim());
                let exe = write_program(&dir)?;
                // uninstaller = this setup program
                let unins = dir.join("Deinstallieren.exe");
                if let Ok(me) = std::env::current_exe() {
                    if me != unins {
                        std::fs::copy(&me, &unins).map_err(|e| format!("Deinstallationsprogramm: {}", e))?;
                    }
                }
                let _ = std::fs::remove_file(dir.join("portable.txt"));
                let mut notes = vec![];
                if self.start_menu {
                    if let Err(e) = powershell(&shortcut_script("[Environment]::GetFolderPath('Programs')", &exe, &dir)) {
                        notes.push(format!("Startmenü-Eintrag: {}", e));
                    }
                }
                if self.desktop {
                    if let Err(e) = powershell(&shortcut_script("[Environment]::GetFolderPath('Desktop')", &exe, &dir)) {
                        notes.push(format!("Desktop-Verknüpfung: {}", e));
                    }
                }
                let size_kb = std::fs::metadata(&exe).map(|m| m.len() / 1024).unwrap_or(0) + std::fs::metadata(&unins).map(|m| m.len() / 1024).unwrap_or(0);
                let reg = [
                    ("DisplayName", "REG_SZ", format!("{} {}", APP, VERSION)),
                    ("DisplayVersion", "REG_SZ", VERSION.to_string()),
                    ("Publisher", "REG_SZ", APP.to_string()),
                    ("DisplayIcon", "REG_SZ", exe.display().to_string()),
                    ("InstallLocation", "REG_SZ", dir.display().to_string()),
                    ("UninstallString", "REG_SZ", format!("\"{}\" /uninstall", unins.display())),
                    ("NoModify", "REG_DWORD", "1".into()),
                    ("NoRepair", "REG_DWORD", "1".into()),
                    ("EstimatedSize", "REG_DWORD", size_kb.to_string()),
                ];
                for (n, k, v) in reg {
                    if let Err(e) = reg_set(n, k, &v) {
                        notes.push(e);
                        break;
                    }
                }
                self.installed_exe = Some(exe);
                let mut msg = format!("Rechnungswerk {} wurde installiert in\n{}", VERSION, dir.display());
                if !notes.is_empty() {
                    msg += &format!("\n\nHinweis: {}", notes.join("; "));
                }
                Ok(msg)
            }
            Mode::Portable => {
                let dir = PathBuf::from(self.portable_dir.trim());
                let exe = write_program(&dir)?;
                std::fs::write(dir.join("portable.txt"), "Diese Datei schaltet den portablen Modus ein. Alle Daten bleiben im Ordner \"Daten\" neben dem Programm.\r\n").map_err(|e| e.to_string())?;
                std::fs::write(dir.join("Liesmich.txt"), LIESMICH).map_err(|e| e.to_string())?;
                let mut msg = format!("Die portable Version wurde eingerichtet in\n{}", dir.display());
                let target = dir.join("Daten").join("daten.json");
                if self.take_data && pc_data_file().exists() {
                    if target.exists() {
                        msg += "\n\nIm Zielordner waren schon Daten vorhanden – sie wurden nicht überschrieben.";
                    } else {
                        std::fs::create_dir_all(dir.join("Daten")).map_err(|e| e.to_string())?;
                        std::fs::copy(pc_data_file(), &target).map_err(|e| format!("Daten konnten nicht übernommen werden: {}", e))?;
                        msg += "\n\nIhre Daten von diesem PC wurden mitgenommen.";
                    }
                }
                self.installed_exe = Some(exe);
                Ok(msg)
            }
        }
    }

    fn run_uninstall(&mut self) -> Result<String, String> {
        let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).ok_or("Programmordner unbekannt")?;
        let exe = dir.join(format!("{}.exe", APP));
        if exe.exists() {
            std::fs::remove_file(&exe).map_err(|_| "Rechnungswerk läuft noch – bitte das Programm schließen und erneut versuchen.".to_string())?;
        }
        let _ = powershell("foreach ($f in @([Environment]::GetFolderPath('Programs'), [Environment]::GetFolderPath('Desktop'))) { $p = Join-Path $f 'Rechnungswerk.lnk'; if (Test-Path $p) { Remove-Item $p -Force } }");
        let _ = hidden(std::process::Command::new("reg").args(["delete", UNINSTALL_KEY, "/f"])).status();
        // the uninstaller removes itself and the (then empty) folder after it has closed
        let me = dir.join("Deinstallieren.exe");
        let script = format!("ping 127.0.0.1 -n 3 > nul & del /f /q \"{}\" & rmdir \"{}\"", me.display(), dir.display());
        let _ = hidden(std::process::Command::new("cmd").args(["/C", &script])).spawn();
        Ok(format!("Rechnungswerk wurde entfernt.\n\nIhre Daten wurden nicht gelöscht:\n{}\n{}", pc_data_file().parent().unwrap().display(), env_path("USERPROFILE").join("Documents").join(APP).display()))
    }
}

// ------------------------------------------------------------------------------------------------
// UI

fn card(ui: &mut egui::Ui, r: Rect, selected: bool, title: &str, lines: &[&str], icon: &str) -> bool {
    let resp = ui.allocate_rect(r, egui::Sense::click());
    let (fill, border) = if selected {
        (Color32::from_rgb(239, 246, 255), BLUE)
    } else if resp.hovered() {
        (Color32::from_rgb(248, 250, 252), Color32::from_rgb(148, 163, 184))
    } else {
        (Color32::WHITE, Color32::from_rgb(203, 213, 225))
    };
    let p = ui.painter();
    p.rect(r, Rounding::same(10.0), fill, Stroke::new(if selected { 2.0 } else { 1.0 }, border));
    p.text(r.min + vec2(22.0, 34.0), Align2::LEFT_CENTER, icon, FontId::proportional(30.0), BLUE);
    p.text(r.min + vec2(66.0, 26.0), Align2::LEFT_CENTER, title, FontId::proportional(17.0), DARK);
    for (i, l) in lines.iter().enumerate() {
        p.text(r.min + vec2(66.0, 52.0 + i as f32 * 19.0), Align2::LEFT_CENTER, *l, FontId::proportional(13.0), GREY);
    }
    let c = r.right_top() + vec2(-24.0, 26.0);
    p.circle_stroke(c, 8.0, Stroke::new(1.5, if selected { BLUE } else { Color32::from_rgb(148, 163, 184) }));
    if selected {
        p.circle_filled(c, 4.5, BLUE);
    }
    resp.clicked()
}

fn folder_row(ui: &mut egui::Ui, y: f32, label: &str, value: &mut String) {
    let w = ui.max_rect().width();
    ui.painter().text(pos2(32.0, y + 11.0), Align2::LEFT_CENTER, label, FontId::proportional(13.5), DARK);
    ui.put(Rect::from_min_size(pos2(32.0, y + 26.0), vec2(w - 170.0, 26.0)), egui::TextEdit::singleline(value).margin(vec2(6.0, 4.0)));
    if ui.put(Rect::from_min_size(pos2(w - 128.0, y + 26.0), vec2(96.0, 26.0)), egui::Button::new("Durchsuchen …")).clicked() {
        if let Some(d) = rfd::FileDialog::new().set_directory(value.trim()).pick_folder() {
            let d = if d.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case(APP)).unwrap_or(false) { d } else { d.join(APP) };
            *value = d.display().to_string();
        }
    }
}

impl eframe::App for Setup {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().frame(egui::Frame::none().fill(Color32::from_rgb(241, 245, 249))).show(ctx, |ui| {
            let full = ui.max_rect();
            // header
            let head = Rect::from_min_size(full.min, vec2(full.width(), 78.0));
            ui.painter().rect_filled(head, 0.0, Color32::WHITE);
            ui.painter().line_segment([head.left_bottom(), head.right_bottom()], Stroke::new(1.0, Color32::from_rgb(226, 232, 240)));
            if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(egui::Id::new("logo"))) {
                ui.painter().image(t.id(), Rect::from_min_size(pos2(24.0, 15.0), vec2(48.0, 48.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            let uninstall = matches!(self.page, Page::Uninstall | Page::Removed(_));
            ui.painter().text(pos2(88.0, 30.0), Align2::LEFT_CENTER, format!("{} {}", APP, VERSION), FontId::proportional(22.0), DARK);
            ui.painter().text(pos2(88.0, 55.0), Align2::LEFT_CENTER, if uninstall { "Deinstallation" } else { "Einrichtung – Rechnungen, Angebote, Kunden und Finanzen" }, FontId::proportional(13.0), GREY);

            let w = full.width();
            let bottom = full.bottom();
            let btn = |ui: &mut egui::Ui, x: f32, wdt: f32, text: &str, primary: bool| -> bool {
                let r = Rect::from_min_size(pos2(x, bottom - 52.0), vec2(wdt, 34.0));
                let b = if primary { egui::Button::new(RichText::new(text).color(Color32::WHITE).strong()).fill(BLUE) } else { egui::Button::new(text) };
                ui.put(r, b).clicked()
            };
            match &self.page {
                Page::Choose => {
                    ui.painter().text(pos2(32.0, 108.0), Align2::LEFT_CENTER, "Wie möchten Sie Rechnungswerk nutzen?", FontId::proportional(16.0), DARK);
                    let r1 = Rect::from_min_size(pos2(32.0, 130.0), vec2(w - 64.0, 112.0));
                    let r2 = Rect::from_min_size(pos2(32.0, 256.0), vec2(w - 64.0, 112.0));
                    if card(ui, r1, self.mode == Mode::Install, "Auf diesem PC installieren", &["Programm für Ihr Windows-Benutzerkonto einrichten – ohne Administratorrechte.", "Mit Startmenü- und Desktop-Verknüpfung, entfernbar über Windows-Einstellungen."], "🖥") {
                        self.mode = Mode::Install;
                    }
                    if card(ui, r2, self.mode == Mode::Portable, "Portabel nutzen (z. B. USB-Stick)", &["Alles bleibt in einem Ordner: Programm, Daten und Dokumente.", "Läuft auf jedem Windows-PC ohne Installation, nichts wird auf dem PC gespeichert."], "💾") {
                        self.mode = Mode::Portable;
                    }
                    if btn(ui, w - 260.0, 110.0, "Abbrechen", false) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if btn(ui, w - 142.0, 110.0, "Weiter  ›", true) {
                        self.page = Page::Options;
                    }
                }
                Page::Options => {
                    let mut y = 96.0;
                    match self.mode {
                        Mode::Install => {
                            ui.painter().text(pos2(32.0, y + 10.0), Align2::LEFT_CENTER, "Installation auf diesem PC", FontId::proportional(16.0), DARK);
                            y += 30.0;
                            folder_row(ui, y, "Programmordner", &mut self.install_dir);
                            y += 70.0;
                            let mut cu = ui.child_ui(Rect::from_min_size(pos2(32.0, y), vec2(w - 64.0, 90.0)), egui::Layout::top_down(egui::Align::Min), None);
                            cu.checkbox(&mut self.start_menu, "Eintrag im Startmenü");
                            cu.checkbox(&mut self.desktop, "Verknüpfung auf dem Desktop");
                            cu.checkbox(&mut self.launch, "Rechnungswerk danach starten");
                            y += 92.0;
                            ui.painter().text(pos2(32.0, y), Align2::LEFT_CENTER, format!("Ihre Daten werden gespeichert in: {}", pc_data_file().parent().unwrap().display()), FontId::proportional(12.0), GREY);
                            ui.painter().text(pos2(32.0, y + 18.0), Align2::LEFT_CENTER, "Vorhandene Daten bleiben bei einer Neuinstallation oder einem Update erhalten.", FontId::proportional(12.0), GREY);
                        }
                        Mode::Portable => {
                            ui.painter().text(pos2(32.0, y + 10.0), Align2::LEFT_CENTER, "Portable Version einrichten", FontId::proportional(16.0), DARK);
                            y += 30.0;
                            folder_row(ui, y, "Zielordner (z. B. auf dem USB-Stick)", &mut self.portable_dir);
                            y += 60.0;
                            let drives = removable_drives();
                            if drives.is_empty() {
                                ui.painter().text(pos2(32.0, y + 10.0), Align2::LEFT_CENTER, "Kein USB-Stick erkannt – Sie können jeden Ordner wählen und ihn später kopieren.", FontId::proportional(12.0), GREY);
                            } else {
                                ui.painter().text(pos2(32.0, y + 10.0), Align2::LEFT_CENTER, "Erkannte Wechseldatenträger:", FontId::proportional(12.5), GREY);
                                let mut x = 210.0;
                                for d in drives {
                                    if ui.put(Rect::from_min_size(pos2(x, y), vec2(54.0, 22.0)), egui::Button::new(&d)).clicked() {
                                        self.portable_dir = format!("{}\\{}", d, APP);
                                    }
                                    x += 60.0;
                                }
                            }
                            y += 34.0;
                            let mut cu = ui.child_ui(Rect::from_min_size(pos2(32.0, y), vec2(w - 64.0, 70.0)), egui::Layout::top_down(egui::Align::Min), None);
                            if pc_data_file().exists() {
                                cu.checkbox(&mut self.take_data, "Meine vorhandenen Daten von diesem PC mitnehmen");
                            }
                            cu.checkbox(&mut self.launch, "Rechnungswerk danach starten");
                        }
                    }
                    if btn(ui, 32.0, 100.0, "‹  Zurück", false) {
                        self.page = Page::Choose;
                    }
                    if btn(ui, w - 260.0, 110.0, "Abbrechen", false) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    let label = if self.mode == Mode::Install { "Installieren" } else { "Einrichten" };
                    let empty = if self.mode == Mode::Install { self.install_dir.trim().is_empty() } else { self.portable_dir.trim().is_empty() };
                    if btn(ui, w - 142.0, 110.0, label, true) && !empty {
                        let r = self.run_install();
                        self.page = Page::Done(r);
                    }
                }
                Page::Done(r) => {
                    let (title, text, ok) = match r {
                        Ok(m) => ("Fertig!", m.clone(), true),
                        Err(e) => ("Das hat nicht geklappt", e.clone(), false),
                    };
                    ui.painter().text(pos2(32.0, 118.0), Align2::LEFT_CENTER, if ok { "✔" } else { "✖" }, FontId::proportional(30.0), if ok { Color32::from_rgb(22, 163, 74) } else { Color32::from_rgb(220, 38, 38) });
                    ui.painter().text(pos2(72.0, 118.0), Align2::LEFT_CENTER, title, FontId::proportional(20.0), DARK);
                    let mut cu = ui.child_ui(Rect::from_min_size(pos2(32.0, 150.0), vec2(w - 64.0, 200.0)), egui::Layout::top_down(egui::Align::Min), None);
                    cu.label(RichText::new(text).size(13.5).color(DARK));
                    if !ok && btn(ui, 32.0, 100.0, "‹  Zurück", false) {
                        self.page = Page::Options;
                    }
                    if btn(ui, w - 142.0, 110.0, "Schließen", true) {
                        if ok && self.launch {
                            if let Some(exe) = &self.installed_exe {
                                let _ = std::process::Command::new(exe).current_dir(exe.parent().unwrap()).spawn();
                            }
                        }
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                Page::Uninstall => {
                    ui.painter().text(pos2(32.0, 118.0), Align2::LEFT_CENTER, "Rechnungswerk von diesem PC entfernen?", FontId::proportional(17.0), DARK);
                    let mut cu = ui.child_ui(Rect::from_min_size(pos2(32.0, 148.0), vec2(w - 64.0, 200.0)), egui::Layout::top_down(egui::Align::Min), None);
                    cu.label(RichText::new("Programm, Startmenü-Eintrag und Desktop-Verknüpfung werden entfernt.").size(13.5));
                    cu.add_space(6.0);
                    cu.label(RichText::new("Ihre Daten (Rechnungen, Kunden, Artikel) und gespeicherten Dokumente bleiben erhalten – bei einer späteren Neuinstallation sind sie wieder da.").size(13.5).color(GREY));
                    if btn(ui, w - 260.0, 110.0, "Abbrechen", false) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if btn(ui, w - 142.0, 110.0, "Entfernen", true) {
                        let r = self.run_uninstall();
                        self.page = Page::Removed(r);
                    }
                }
                Page::Removed(r) => {
                    let (ok, text) = match r {
                        Ok(m) => (true, m.clone()),
                        Err(e) => (false, e.clone()),
                    };
                    ui.painter().text(pos2(32.0, 118.0), Align2::LEFT_CENTER, if ok { "Rechnungswerk wurde entfernt" } else { "Das hat nicht geklappt" }, FontId::proportional(18.0), DARK);
                    let mut cu = ui.child_ui(Rect::from_min_size(pos2(32.0, 148.0), vec2(w - 64.0, 200.0)), egui::Layout::top_down(egui::Align::Min), None);
                    cu.label(RichText::new(text).size(13.5));
                    if btn(ui, w - 142.0, 110.0, "Schließen", true) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
        });

        if let Some(path) = self.shot.clone() {
            self.frame += 1;
            ctx.request_repaint();
            if self.frame == 60 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            }
            if let Some(img) = ctx.input(|i| i.raw.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None })) {
                let [w, h] = img.size;
                let buf: Vec<u8> = img.pixels.iter().flat_map(|p| [p.r(), p.g(), p.b(), 255]).collect();
                let _ = image::save_buffer(&path, &buf, w as u32, h as u32, image::ColorType::Rgba8);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if self.frame > 400 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let dir = env_path("WINDIR").join("Fonts");
    if let Ok(b) = std::fs::read(dir.join("segoeui.ttf")) {
        fonts.font_data.insert("segoe".into(), egui::FontData::from_owned(b));
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "segoe".into());
    }
    if let Ok(b) = std::fs::read(dir.join("seguiemj.ttf")) {
        fonts.font_data.insert("emoji".into(), egui::FontData::from_owned(b));
        fonts.families.entry(egui::FontFamily::Proportional).or_default().push("emoji".into());
    }
    ctx.set_fonts(fonts);
}

/// Unattended portable setup for tests: Rechnungswerk-Setup.exe /portable <folder>
fn silent(args: &[String]) -> Option<i32> {
    let i = args.iter().position(|a| a == "/portable")?;
    let dir = args.get(i + 1)?;
    let mut s = new_setup(None);
    s.mode = Mode::Portable;
    s.portable_dir = dir.clone();
    s.take_data = false;
    Some(match s.run_install() {
        Ok(_) => 0,
        Err(e) => {
            eprintln!("{e}");
            1
        }
    })
}

fn new_setup(shot: Option<PathBuf>) -> Setup {
    Setup {
        page: Page::Choose,
        mode: Mode::Install,
        install_dir: default_install_dir().display().to_string(),
        portable_dir: default_portable_dir().display().to_string(),
        desktop: true,
        start_menu: true,
        launch: true,
        take_data: true,
        installed_exe: None,
        shot,
        frame: 0,
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = silent(&args) {
        std::process::exit(code);
    }
    let shot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    let mut s = new_setup(shot.clone());
    if args.iter().any(|a| a.eq_ignore_ascii_case("/uninstall")) {
        s.page = Page::Uninstall;
    }
    if let Ok(p) = std::env::var("RW_SETUP_PAGE") {
        match p.as_str() {
            "install" => s.page = Page::Options,
            "portable" => {
                s.mode = Mode::Portable;
                s.page = Page::Options;
            }
            "done" => s.page = Page::Done(Ok(format!("Rechnungswerk {} wurde installiert in\n{}", VERSION, default_install_dir().display()))),
            "uninstall" => s.page = Page::Uninstall,
            _ => {}
        }
    }
    let mut vp = egui::ViewportBuilder::default().with_title(format!("{} {} – Einrichtung", APP, VERSION)).with_inner_size([660.0, 470.0]).with_resizable(false);
    if shot.is_some() {
        vp = vp.with_active(false).with_window_level(egui::WindowLevel::AlwaysOnBottom);
    }
    let icon = image::load_from_memory(include_bytes!("../../assets/rechnungswerk.png")).ok().map(|i| i.to_rgba8());
    if let Some(img) = &icon {
        vp = vp.with_icon(egui::IconData { rgba: img.clone().into_raw(), width: img.width(), height: img.height() });
    }
    let options = eframe::NativeOptions { viewport: vp, centered: true, ..Default::default() };
    eframe::run_native(
        "Rechnungswerk-Setup",
        options,
        Box::new(move |cc| {
            setup_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            if let Some(img) = icon {
                let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
                let tex = cc.egui_ctx.load_texture("logo", ci, egui::TextureOptions::LINEAR);
                cc.egui_ctx.data_mut(|d| d.insert_temp(egui::Id::new("logo"), tex));
            }
            Ok(Box::new(s))
        }),
    )
}
