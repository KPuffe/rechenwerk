//! Program updates: look for a newer version among the releases of the GitHub repository the
//! program is published in, or take an update file that was downloaded by hand
//! (portable ZIP, program file, setup or macOS disk image). The data stay untouched; a backup is
//! made before anything is replaced.

use crate::App;
use egui::Context;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Repository the program is published in (used when no other address is set).
pub const DEFAULT_REPO: &str = "https://github.com/KPuffe/rechenwerk";

#[derive(Clone)]
pub struct Release {
    pub version: String,
    pub notes: String,
    /// (file name, download address)
    pub assets: Vec<(String, String)>,
}

pub enum Installed {
    /// the program file was exchanged – restart needed
    Replaced,
    /// the setup program was started
    Setup,
    /// the disk image was opened (macOS)
    Opened,
}

enum Msg {
    Checked(Result<Release, String>),
    Done(Result<Installed, String>),
}

#[derive(Default)]
pub struct UpdateState {
    pub open: bool,
    pub status: String,
    pub latest: Option<Release>,
    pub restart: bool,
    rx: Option<Receiver<Msg>>,
}

/// "owner/repo" from what the person typed (also accepts the full GitHub address).
pub fn repo_path(s: &str) -> Option<String> {
    let t = s.trim().trim_end_matches('/').trim_end_matches(".git");
    let t = t.strip_prefix("https://").or_else(|| t.strip_prefix("http://")).unwrap_or(t);
    let t = t.strip_prefix("www.").unwrap_or(t);
    let t = t.strip_prefix("github.com/").unwrap_or(t);
    let parts: Vec<&str> = t.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() >= 2 && parts[..2].iter().all(|p| p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))) {
        Some(format!("{}/{}", parts[0], parts[1]))
    } else {
        None
    }
}

fn parse_version(v: &str) -> Vec<u32> {
    v.trim().trim_start_matches(['v', 'V']).split(['.', '-']).map(|p| p.parse().unwrap_or(0)).collect()
}

/// true when `a` is newer than `b`
pub fn newer(a: &str, b: &str) -> bool {
    let (x, y) = (parse_version(a), parse_version(b));
    for i in 0..x.len().max(y.len()) {
        let (p, q) = (x.get(i).copied().unwrap_or(0), y.get(i).copied().unwrap_or(0));
        if p != q {
            return p > q;
        }
    }
    false
}

/// Downloads with the system's curl (part of Windows 10/11 and macOS).
fn curl(url: &str, out: Option<&Path>) -> Result<Vec<u8>, String> {
    let mut c = std::process::Command::new("curl");
    c.args(["-sSL", "--fail", "--connect-timeout", "15", "-A", "Rechnungswerk-Update", "-H", "Accept: application/vnd.github+json"]);
    if let Some(o) = out {
        c.arg("-o").arg(o);
    }
    c.arg(url);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // no console window
    }
    let r = c.output().map_err(|e| format!("Download nicht möglich ({})", e))?;
    if !r.status.success() {
        let e = String::from_utf8_lossy(&r.stderr).trim().to_string();
        return Err(if e.contains("404") { "Keine Veröffentlichung gefunden – bitte die Update-Adresse prüfen.".into() } else { format!("Keine Verbindung zum Update-Server. {}", e) });
    }
    Ok(r.stdout)
}

pub fn check(repo: &str) -> Result<Release, String> {
    let body = curl(&format!("https://api.github.com/repos/{}/releases/latest", repo), None)?;
    let v: serde_json::Value = serde_json::from_slice(&body).map_err(|_| "Unerwartete Antwort vom Update-Server.".to_string())?;
    let version = v["tag_name"].as_str().unwrap_or("").trim_start_matches(['v', 'V']).to_string();
    if version.is_empty() {
        return Err("Keine Veröffentlichung gefunden.".into());
    }
    let assets = v["assets"]
        .as_array()
        .map(|a| a.iter().filter_map(|x| Some((x["name"].as_str()?.to_string(), x["browser_download_url"].as_str()?.to_string()))).collect())
        .unwrap_or_default();
    Ok(Release { version, notes: v["body"].as_str().unwrap_or("").to_string(), assets })
}

/// The download that fits this computer.
fn pick_asset(r: &Release) -> Option<(String, String)> {
    let find = |f: &dyn Fn(&str) -> bool| r.assets.iter().find(|(n, _)| f(&n.to_lowercase())).cloned();
    if cfg!(target_os = "macos") {
        find(&|n| n.ends_with(".dmg"))
    } else if cfg!(windows) {
        find(&|n| n.ends_with(".zip") && n.contains("windows")).or_else(|| find(&|n| n.ends_with(".exe")))
    } else {
        None
    }
}

fn exe_name() -> String {
    if cfg!(windows) { "Rechnungswerk.exe".into() } else { "Rechnungswerk".into() }
}

/// Exchanges the running program file (Windows allows renaming a running program).
fn replace_exe(bytes: &[u8]) -> Result<Installed, String> {
    if cfg!(windows) && !bytes.starts_with(b"MZ") {
        return Err("Die Datei ist kein Windows-Programm.".into());
    }
    let cur = std::env::current_exe().map_err(|e| e.to_string())?;
    replace_at(&cur, bytes)
}

fn replace_at(cur: &Path, bytes: &[u8]) -> Result<Installed, String> {
    let cur = cur.to_path_buf();
    let old = cur.with_file_name(if cfg!(windows) { "Rechnungswerk.alt.exe" } else { "Rechnungswerk.alt" });
    if old.exists() {
        std::fs::remove_file(&old).map_err(|e| format!("Alte Sicherungskopie lässt sich nicht entfernen: {}", e))?;
    }
    std::fs::rename(&cur, &old).map_err(|e| format!("Programmdatei kann nicht ersetzt werden ({}). Bitte das Programm als Benutzer mit Schreibrechten starten.", e))?;
    if let Err(e) = std::fs::write(&cur, bytes) {
        let _ = std::fs::rename(&old, &cur);
        return Err(format!("Neue Programmdatei konnte nicht geschrieben werden: {}", e));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&cur, std::fs::Permissions::from_mode(0o755));
    }
    Ok(Installed::Replaced)
}

/// Installs from a downloaded file: portable ZIP, program file, setup or disk image.
pub fn install_file(p: &Path) -> Result<Installed, String> {
    let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if name.ends_with(".dmg") {
        crate::open_path(p);
        return Ok(Installed::Opened);
    }
    if name.ends_with(".zip") {
        let f = std::fs::File::open(p).map_err(|e| e.to_string())?;
        let mut z = zip::ZipArchive::new(f).map_err(|_| "Die ZIP-Datei ist beschädigt.".to_string())?;
        let want = exe_name().to_lowercase();
        for i in 0..z.len() {
            let mut e = z.by_index(i).map_err(|e| e.to_string())?;
            let n = e.name().replace('\\', "/").to_lowercase();
            if n == want || n.ends_with(&format!("/{}", want)) {
                let mut b = vec![];
                std::io::Read::read_to_end(&mut e, &mut b).map_err(|e| e.to_string())?;
                return replace_exe(&b);
            }
        }
        return Err("In der ZIP-Datei ist kein Rechnungswerk-Programm.".into());
    }
    if name.ends_with(".exe") && name.contains("setup") {
        std::process::Command::new(p).spawn().map_err(|e| format!("Setup lässt sich nicht starten: {}", e))?;
        return Ok(Installed::Setup);
    }
    if name.ends_with(".exe") || name == "rechnungswerk" {
        let b = std::fs::read(p).map_err(|e| e.to_string())?;
        return replace_exe(&b);
    }
    Err("Bitte die ZIP-Datei, die Programmdatei, das Setup oder (Mac) die DMG-Datei wählen.".into())
}

/// Removes the copy of the previous program left by an update.
pub fn cleanup() {
    if let Ok(cur) = std::env::current_exe() {
        let old = cur.with_file_name(if cfg!(windows) { "Rechnungswerk.alt.exe" } else { "Rechnungswerk.alt" });
        if old.is_file() {
            let _ = std::fs::remove_file(old);
        }
    }
}

impl App {
    fn update_backup(&mut self) -> Result<(), String> {
        let p = crate::backup::default_folder().join(format!("vor-Update_{}.zip", chrono::Local::now().format("%Y_%m_%d_%H-%M-%S")));
        crate::backup::write_backup(&self.db, &p)
    }

    fn update_install(&mut self, ctx: &Context, src: Source) {
        if let Err(e) = self.update_backup() {
            self.upd.status = format!("Abgebrochen – die Datensicherung vor dem Update ist fehlgeschlagen: {}", e);
            return;
        }
        self.save();
        let (tx, rx) = channel();
        let c = ctx.clone();
        std::thread::spawn(move || {
            let res = match src {
                Source::File(p) => install_file(&p),
                Source::Url(name, url) => {
                    let dir = std::env::temp_dir().join("rechnungswerk_update");
                    let _ = std::fs::create_dir_all(&dir);
                    let target = dir.join(&name);
                    curl(&url, Some(&target)).and_then(|_| install_file(&target))
                }
            };
            let _ = tx.send(Msg::Done(res));
            c.request_repaint();
        });
        self.upd.rx = Some(rx);
        self.upd.status = "Update wird installiert …".into();
    }

    pub fn update_window(&mut self, ctx: &Context) {
        if !self.upd.open {
            return;
        }
        if self.db.update_repo.trim().is_empty() {
            self.db.update_repo = DEFAULT_REPO.into();
        }
        if let Some(rx) = &self.upd.rx {
            if let Ok(m) = rx.try_recv() {
                self.upd.rx = None;
                match m {
                    Msg::Checked(Ok(r)) => {
                        self.upd.status = if newer(&r.version, VERSION) {
                            format!("Neue Version {} ist verfügbar.", r.version)
                        } else {
                            format!("Sie haben die neueste Version ({}).", VERSION)
                        };
                        self.upd.latest = Some(r);
                    }
                    Msg::Checked(Err(e)) => self.upd.status = e,
                    Msg::Done(Ok(Installed::Replaced)) => {
                        self.upd.status = "Update installiert. Bitte das Programm neu starten.".into();
                        self.upd.restart = true;
                    }
                    Msg::Done(Ok(Installed::Setup)) => {
                        self.upd.status = "Das Setup wurde gestartet – das Programm wird jetzt beendet.".into();
                        self.save();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    Msg::Done(Ok(Installed::Opened)) => {
                        self.upd.status = "Die Installationsdatei ist geöffnet: Programm beenden und Rechnungswerk in den Ordner „Programme“ ziehen.".into();
                    }
                    Msg::Done(Err(e)) => self.upd.status = e,
                }
            }
        }
        let busy = self.upd.rx.is_some();
        let mut open = true;
        let mut action: Option<Source> = None;
        let mut check_now = false;
        let mut restart = false;
        egui::Window::new("Programm-Updates").open(&mut open).collapsible(false).resizable(false).default_width(520.0).default_pos([640.0, 160.0]).show(ctx, |ui| {
            ui.label(egui::RichText::new(format!("{} {}", crate::APP_NAME, VERSION)).size(18.0).strong());
            ui.label(if crate::portable() { "Portable Version" } else { "Installierte Version" });
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Online nach Updates suchen").strong());
            ui.horizontal(|ui| {
                ui.label("Update-Adresse (GitHub):");
                ui.add(egui::TextEdit::singleline(&mut self.db.update_repo).hint_text("z. B. meinname/rechnungswerk").desired_width(240.0));
            });
            ui.horizontal(|ui| {
                let ok = repo_path(&self.db.update_repo).is_some();
                if ui.add_enabled(ok && !busy, egui::Button::new("Nach Updates suchen")).clicked() {
                    check_now = true;
                }
                if !ok {
                    ui.label(egui::RichText::new("Adresse des Repositorys eintragen, in dem das Programm veröffentlicht wird.").weak());
                }
            });
            if let Some(r) = self.upd.latest.clone() {
                if newer(&r.version, VERSION) {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(format!("Version {} – Neuerungen:", r.version)).strong());
                    egui::ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
                        ui.label(if r.notes.trim().is_empty() { "(keine Beschreibung)" } else { r.notes.trim() });
                    });
                    match pick_asset(&r) {
                        Some((name, url)) => {
                            if ui.add_enabled(!busy && !self.upd.restart, egui::Button::new(format!("Herunterladen und installieren ({})", name))).clicked() {
                                action = Some(Source::Url(name, url));
                            }
                        }
                        None => {
                            ui.label("Für dieses System gibt es in der Veröffentlichung keine passende Datei.");
                        }
                    }
                }
            }
            ui.separator();
            ui.label(egui::RichText::new("Update aus einer Datei").strong());
            ui.label("Bereits heruntergeladene Update-Datei wählen (portable ZIP, Rechnungswerk.exe, Setup oder Mac-DMG).");
            if ui.add_enabled(!busy && !self.upd.restart, egui::Button::new("Update-Datei wählen …")).clicked() {
                if let Some(p) = rfd::FileDialog::new().set_title("Update-Datei wählen").add_filter("Update", &["zip", "exe", "dmg", "ZIP", "EXE", "DMG"]).pick_file() {
                    action = Some(Source::File(p));
                }
            }
            ui.separator();
            ui.label(egui::RichText::new("Vor jedem Update wird automatisch eine Datensicherung angelegt. Ihre Daten bleiben erhalten.").weak());
            if busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(&self.upd.status);
                });
            } else if !self.upd.status.is_empty() {
                ui.label(egui::RichText::new(&self.upd.status).strong());
            }
            if self.upd.restart && ui.button("Jetzt neu starten").clicked() {
                restart = true;
            }
        });
        self.upd.open = open;
        if check_now {
            if let Some(repo) = repo_path(&self.db.update_repo) {
                self.save();
                let (tx, rx) = channel();
                let c = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(Msg::Checked(check(&repo)));
                    c.request_repaint();
                });
                self.upd.rx = Some(rx);
                self.upd.latest = None;
                self.upd.status = "Suche nach Updates …".into();
            }
        }
        if let Some(src) = action {
            self.update_install(ctx, src);
        }
        if restart {
            self.save();
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).spawn();
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

enum Source {
    File(PathBuf),
    Url(String, String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_and_addresses() {
        assert!(newer("1.1.0", "1.0.0"));
        assert!(newer("v2.0", "1.9.9"));
        assert!(!newer("1.0.0", "1.0.0"));
        assert!(!newer("0.9.12", "1.0.0"));
        assert_eq!(repo_path("https://github.com/abc/rechnungswerk.git").as_deref(), Some("abc/rechnungswerk"));
        assert_eq!(repo_path("abc/rechnungswerk").as_deref(), Some("abc/rechnungswerk"));
        assert_eq!(repo_path("rechnungswerk"), None);
        // exchanging a program file keeps the old one as .alt and writes the new one
        let d = std::env::temp_dir().join("rw_update_test");
        let _ = std::fs::create_dir_all(&d);
        let exe = d.join(exe_name());
        std::fs::write(&exe, b"MZ alt").unwrap();
        assert!(matches!(replace_at(&exe, b"MZ neu"), Ok(Installed::Replaced)));
        assert_eq!(std::fs::read(&exe).unwrap(), b"MZ neu");
        assert!(d.join(if cfg!(windows) { "Rechnungswerk.alt.exe" } else { "Rechnungswerk.alt" }).exists());
        assert!(matches!(replace_at(&exe, b"MZ neuer"), Ok(Installed::Replaced)));
    }
}
