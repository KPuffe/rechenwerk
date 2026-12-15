//! Printing straight to a Windows printer: printer list (default first), print dialog and a
//! GDI renderer for the document pages (same Op list as preview and PDF).

use crate::render::{LogoImage, Op};
use crate::App;
use egui::{vec2, Color32, Context};
use std::sync::mpsc::{channel, Receiver};

pub struct PrintJob {
    pub title: String,
    pub pages: Vec<Vec<Op>>,
    pub logo: Option<LogoImage>,
    pub co_name: String,
}

pub struct PrintDlg {
    pub job: PrintJob,
    pub printers: Vec<String>,
    pub default: Option<String>,
    pub sel: usize,
    pub copies: u32,
    pub from: usize,
    pub to: usize,
}

/// installed printers and the Windows default printer
pub fn printers() -> (Vec<String>, Option<String>) {
    imp::printers()
}

impl App {
    /// Opens the print dialog for ready laid-out pages.
    pub fn open_print(&mut self, title: &str, pages: Vec<Vec<Op>>, with_logo: bool) {
        let (printers, default) = printers();
        let sel = default.as_ref().and_then(|d| printers.iter().position(|p| p == d)).unwrap_or(0);
        let logo = if with_logo { self.logo_img.as_ref().map(|l| LogoImage { w: l.w, h: l.h, rgb: l.rgb.clone() }) } else { None };
        let n = pages.len().max(1);
        self.print_dlg = Some(PrintDlg {
            job: PrintJob { title: title.to_string(), pages, logo, co_name: if with_logo { self.db.company.firmenname.clone() } else { String::new() } },
            printers,
            default,
            sel,
            copies: 1,
            from: 1,
            to: n,
        });
    }

    pub fn print_dialog(&mut self, ctx: &Context) {
        // finished jobs report back
        if let Some(rx) = &self.print_rx {
            if let Ok(msg) = rx.try_recv() {
                self.print_rx = None;
                self.toast(ctx, msg);
            }
        }
        let Some(dlg) = self.print_dlg.as_mut() else { return };
        let mut close = false;
        let mut go = false;
        let mut pdf = false;
        let n = dlg.job.pages.len().max(1);
        egui::Window::new("Drucken")
            .collapsible(false)
            .resizable(false)
            .fixed_size([440.0, 0.0])
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 10.0);
                ui.label(egui::RichText::new(&dlg.job.title).strong().size(15.0));
                ui.separator();
                if dlg.printers.is_empty() {
                    ui.colored_label(Color32::from_rgb(200, 60, 40), "Es wurde kein Drucker gefunden. Sie können das Dokument als PDF öffnen und von dort drucken.");
                } else {
                    egui::Grid::new("print_grid").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                        ui.label("Drucker");
                        let shown = |p: &String| if Some(p) == dlg.default.as_ref() { format!("{}  (Standard)", p) } else { p.clone() };
                        egui::ComboBox::from_id_salt("printer_sel").width(300.0).selected_text(shown(&dlg.printers[dlg.sel])).show_ui(ui, |ui| {
                            for (i, p) in dlg.printers.iter().enumerate() {
                                ui.selectable_value(&mut dlg.sel, i, shown(p));
                            }
                        });
                        ui.end_row();
                        ui.label("Exemplare");
                        ui.add(egui::DragValue::new(&mut dlg.copies).range(1..=99));
                        ui.end_row();
                        ui.label("Seiten");
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(&mut dlg.from).range(1..=n));
                            ui.label("bis");
                            ui.add(egui::DragValue::new(&mut dlg.to).range(1..=n));
                            ui.label(format!("von {}", n));
                        });
                        ui.end_row();
                    });
                    if dlg.from > dlg.to {
                        dlg.to = dlg.from;
                    }
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if !dlg.printers.is_empty() && ui.add_sized([120.0, 30.0], egui::Button::new(egui::RichText::new("🖶  Drucken").strong())).clicked() {
                        go = true;
                    }
                    if ui.add_sized([130.0, 30.0], egui::Button::new("Als PDF öffnen")).clicked() {
                        pdf = true;
                    }
                    if ui.add_sized([100.0, 30.0], egui::Button::new("Abbrechen")).clicked() {
                        close = true;
                    }
                });
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    close = true;
                }
                if !dlg.printers.is_empty() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    go = true;
                }
            });
        if go {
            let mut dlg = self.print_dlg.take().unwrap();
            let printer = dlg.printers[dlg.sel].clone();
            let pages: Vec<Vec<Op>> = dlg.job.pages.drain(..).skip(dlg.from - 1).take(dlg.to + 1 - dlg.from).collect();
            let job = PrintJob { pages, ..dlg.job };
            let copies = dlg.copies;
            let (tx, rx) = channel();
            self.print_rx = Some(rx);
            self.toast(ctx, format!("Wird gedruckt auf {} …", printer));
            let ctx2 = ctx.clone();
            std::thread::spawn(move || {
                let msg = match imp::print(&printer, &job, copies) {
                    Ok(()) => format!("„{}“ wurde an {} gesendet.", job.title, printer),
                    Err(e) => format!("Drucken fehlgeschlagen: {}", e),
                };
                let _ = tx.send(msg);
                ctx2.request_repaint();
            });
        } else if pdf {
            let dlg = self.print_dlg.take().unwrap();
            let bytes = crate::render::pdf(&dlg.job.pages, dlg.job.logo.as_ref(), &dlg.job.co_name);
            let name = format!("{}.pdf", dlg.job.title.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_"));
            let p = crate::output_dir().join(name);
            match std::fs::write(&p, bytes) {
                Ok(_) => crate::open_path(&p),
                Err(e) => self.toast(ctx, format!("PDF konnte nicht gespeichert werden: {}", e)),
            }
        } else if close {
            self.print_dlg = None;
        }
    }
}

pub type PrintRx = Option<Receiver<String>>;

// ------------------------------------------------------------------------------------------------

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::render::{Al, PAGE_H, PAGE_W};
    use windows_sys::Win32::Foundation::{RECT, SIZE};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::Graphics::Printing::*;
    use windows_sys::Win32::Storage::Xps::*;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    unsafe fn from_wide(p: *const u16) -> String {
        if p.is_null() {
            return String::new();
        }
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    }

    pub fn printers() -> (Vec<String>, Option<String>) {
        let mut list = vec![];
        unsafe {
            let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
            let (mut need, mut count) = (0u32, 0u32);
            EnumPrintersW(flags, std::ptr::null(), 4, std::ptr::null_mut(), 0, &mut need, &mut count);
            if need > 0 {
                let mut buf = vec![0u64; (need as usize + 7) / 8];
                if EnumPrintersW(flags, std::ptr::null(), 4, buf.as_mut_ptr() as *mut u8, need, &mut need, &mut count) != 0 {
                    let infos = std::slice::from_raw_parts(buf.as_ptr() as *const PRINTER_INFO_4W, count as usize);
                    for i in infos {
                        list.push(from_wide(i.pPrinterName));
                    }
                }
            }
        }
        let default = unsafe {
            let mut n = 0u32;
            GetDefaultPrinterW(std::ptr::null_mut(), &mut n);
            if n > 0 {
                let mut b = vec![0u16; n as usize];
                if GetDefaultPrinterW(b.as_mut_ptr(), &mut n) != 0 {
                    Some(from_wide(b.as_ptr()))
                } else {
                    None
                }
            } else {
                None
            }
        };
        if let Some(d) = &default {
            if let Some(i) = list.iter().position(|p| p == d) {
                let x = list.remove(i);
                list.insert(0, x);
            } else {
                list.insert(0, d.clone());
            }
        }
        (list, default)
    }

    fn rgb(c: [u8; 3]) -> u32 {
        c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16
    }

    pub fn print(printer: &str, job: &PrintJob, copies: u32) -> Result<(), String> {
        unsafe {
            let dc = CreateDCW(wide("WINSPOOL").as_ptr(), wide(printer).as_ptr(), std::ptr::null(), std::ptr::null());
            if dc.is_null() {
                return Err(format!("Drucker „{}“ ist nicht erreichbar.", printer));
            }
            let title = wide(&job.title);
            let di = DOCINFOW { cbSize: std::mem::size_of::<DOCINFOW>() as i32, lpszDocName: title.as_ptr(), lpszOutput: std::ptr::null(), lpszDatatype: std::ptr::null(), fwType: 0 };
            if StartDocW(dc, &di) <= 0 {
                DeleteDC(dc);
                return Err("Der Druckauftrag konnte nicht gestartet werden.".into());
            }
            let mut ok = true;
            'outer: for _ in 0..copies.max(1) {
                for ops in &job.pages {
                    if StartPage(dc) <= 0 {
                        ok = false;
                        break 'outer;
                    }
                    draw_page(dc, ops, job);
                    if EndPage(dc) <= 0 {
                        ok = false;
                        break 'outer;
                    }
                }
            }
            if ok {
                EndDoc(dc);
            } else {
                AbortDoc(dc);
            }
            DeleteDC(dc);
            if ok {
                Ok(())
            } else {
                Err("Der Drucker hat den Auftrag abgebrochen.".into())
            }
        }
    }

    unsafe fn draw_page(dc: HDC, ops: &[Op], job: &PrintJob) {
        let dpx = GetDeviceCaps(dc, LOGPIXELSX as i32) as f32;
        let dpy = GetDeviceCaps(dc, LOGPIXELSY as i32) as f32;
        let offx = GetDeviceCaps(dc, PHYSICALOFFSETX as i32) as f32;
        let offy = GetDeviceCaps(dc, PHYSICALOFFSETY as i32) as f32;
        // page is A4; printers with other paper still get the mm layout from the top left
        let _ = (PAGE_W, PAGE_H);
        let px = |x: f32| (x / 25.4 * dpx - offx).round() as i32;
        let py = |y: f32| (y / 25.4 * dpy - offy).round() as i32;
        SetBkMode(dc, TRANSPARENT as i32);
        let face = wide("Arial");
        for op in ops {
            match op {
                Op::Text { x, y, size, bold, al, text, rgb: c, underline } => {
                    let h = -(size / 72.0 * dpy).round() as i32;
                    let font = CreateFontW(h, 0, 0, 0, if *bold { 700 } else { 400 }, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_DEFAULT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32, ANTIALIASED_QUALITY as u32, 0, face.as_ptr());
                    let old = SelectObject(dc, font);
                    SetTextColor(dc, rgb(*c));
                    SetTextAlign(dc, TA_BASELINE | if *al == Al::R { TA_RIGHT } else { TA_LEFT });
                    let w: Vec<u16> = text.encode_utf16().collect();
                    TextOutW(dc, px(*x), py(*y), w.as_ptr(), w.len() as i32);
                    if *underline {
                        let mut sz = SIZE { cx: 0, cy: 0 };
                        GetTextExtentPoint32W(dc, w.as_ptr(), w.len() as i32, &mut sz);
                        let x0 = if *al == Al::R { px(*x) - sz.cx } else { px(*x) };
                        let pen = CreatePen(PS_SOLID, (0.3 / 25.4 * dpx).max(1.0) as i32, rgb(*c));
                        let op = SelectObject(dc, pen);
                        MoveToEx(dc, x0, py(y + 0.6), std::ptr::null_mut());
                        LineTo(dc, x0 + sz.cx, py(y + 0.6));
                        SelectObject(dc, op);
                        DeleteObject(pen);
                    }
                    SelectObject(dc, old);
                    DeleteObject(font);
                }
                Op::Line { x1, y1, x2, y2, w } => {
                    let pen = CreatePen(PS_SOLID, (w / 25.4 * dpx * 0.35).max(1.0) as i32, 0);
                    let old = SelectObject(dc, pen);
                    MoveToEx(dc, px(*x1), py(*y1), std::ptr::null_mut());
                    LineTo(dc, px(*x2), py(*y2));
                    SelectObject(dc, old);
                    DeleteObject(pen);
                }
                Op::Rect { x, y, w, h, rgb: c } => {
                    let br = CreateSolidBrush(rgb(*c));
                    let r = RECT { left: px(*x), top: py(*y), right: px(x + w), bottom: py(y + h) };
                    FillRect(dc, &r, br);
                    DeleteObject(br);
                }
                Op::Logo { x, y, w, h } => {
                    if let Some(l) = &job.logo {
                        let sc = (w / l.w as f32).min(h / l.h as f32);
                        let (iw, ih) = (l.w as f32 * sc, l.h as f32 * sc);
                        let mut bgra = Vec::with_capacity((l.w * l.h * 4) as usize);
                        for p in l.rgb.chunks(3) {
                            bgra.extend_from_slice(&[p[2], p[1], p[0], 0]);
                        }
                        let mut bi: BITMAPINFO = std::mem::zeroed();
                        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                        bi.bmiHeader.biWidth = l.w as i32;
                        bi.bmiHeader.biHeight = -(l.h as i32);
                        bi.bmiHeader.biPlanes = 1;
                        bi.bmiHeader.biBitCount = 32;
                        bi.bmiHeader.biCompression = BI_RGB;
                        SetStretchBltMode(dc, HALFTONE);
                        StretchDIBits(dc, px(*x), py(*y), px(x + iw) - px(*x), py(y + ih) - py(*y), 0, 0, l.w as i32, l.h as i32, bgra.as_ptr() as *const _, &bi, DIB_RGB_COLORS, SRCCOPY);
                    } else if !job.co_name.is_empty() {
                        let ini: String = job.co_name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect();
                        let font = CreateFontW(-(20.0 / 72.0 * dpy) as i32, 0, 0, 0, 700, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, ANTIALIASED_QUALITY as u32, 0, face.as_ptr());
                        let old = SelectObject(dc, font);
                        SetTextColor(dc, rgb([120, 84, 50]));
                        SetTextAlign(dc, TA_BASELINE | TA_LEFT);
                        let wv: Vec<u16> = ini.encode_utf16().collect();
                        TextOutW(dc, px(x + 3.0), py(y + h * 0.65), wv.as_ptr(), wv.len() as i32);
                        SelectObject(dc, old);
                        DeleteObject(font);
                    }
                }
            }
        }
    }
}

/// macOS / Linux: printers from CUPS ("lpstat"), printing a PDF with "lp"
#[cfg(not(windows))]
mod imp {
    use super::*;
    fn run(args: &[&str]) -> String {
        std::process::Command::new(args[0]).args(&args[1..]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
    }
    pub fn printers() -> (Vec<String>, Option<String>) {
        let mut list: Vec<String> = run(&["lpstat", "-a"]).lines().filter_map(|l| l.split_whitespace().next().map(String::from)).collect();
        let default = run(&["lpstat", "-d"]).lines().find_map(|l| l.split_once(':').map(|(_, n)| n.trim().to_string())).filter(|n| !n.is_empty() && list.contains(n));
        if let Some(d) = &default {
            list.retain(|p| p != d);
            list.insert(0, d.clone());
        }
        (list, default)
    }
    pub fn print(printer: &str, job: &PrintJob, copies: u32) -> Result<(), String> {
        let bytes = crate::render::pdf(&job.pages, job.logo.as_ref(), &job.co_name);
        let file = std::env::temp_dir().join(format!("rechnungswerk-druck-{}.pdf", std::process::id()));
        std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
        let out = std::process::Command::new("lp").args(["-d", printer, "-n", &copies.max(1).to_string(), "-t", &job.title]).arg(&file).output().map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }
}
