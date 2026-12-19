//! Visual building blocks: gradients, glossy buttons, painted icons and the list table.
use egui::{
    epaint::Mesh, pos2, vec2, Align2, Color32, FontFamily, FontId, Pos2, Rect, Response, Rounding,
    Sense, Shape, Stroke, Ui,
};

pub const TEXT: Color32 = Color32::from_rgb(20, 24, 32);

static STYLE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Remembers the chosen colour scheme so every widget can use it.
pub fn set_style(s: u8) {
    STYLE.store(s, std::sync::atomic::Ordering::Relaxed);
}
pub fn cur() -> Palette {
    palette(STYLE.load(std::sync::atomic::Ordering::Relaxed))
}
pub fn sel_row() -> Color32 {
    cur().sel_row
}
pub fn alt_row() -> Color32 {
    cur().alt_row
}
pub fn navy() -> Color32 {
    cur().btn_border
}

#[derive(Clone, Copy, PartialEq)]
pub struct Palette {
    pub top: Color32,
    pub bottom: Color32,
    pub bar_top: Color32,
    pub bar_bottom: Color32,
    pub bar_line: Color32,
    pub bar_text: Color32,
    pub title: Color32,
    pub accent: Color32,
    pub btn_top: Color32,
    pub btn_bottom: Color32,
    pub btn_border: Color32,
    pub sel_fill: Color32,
    pub sel_border: Color32,
    pub sel_row: Color32,
    pub alt_row: Color32,
    pub header: Color32,
    pub card: Color32,
    pub card_border: Color32,
    pub rounding: f32,
    pub classic: bool,
}

pub const STYLE_NAMES: [&str; 3] = ["Modern Hell", "Klassisch Blau", "Modern Dunkel"];

pub fn palette(style: u8) -> Palette {
    let modern = Palette {
        top: Color32::from_rgb(246, 248, 251),
        bottom: Color32::from_rgb(234, 239, 246),
        bar_top: Color32::WHITE,
        bar_bottom: Color32::WHITE,
        bar_line: Color32::from_rgb(226, 231, 238),
        bar_text: TEXT,
        title: Color32::from_rgb(30, 41, 59),
        accent: Color32::from_rgb(37, 99, 235),
        btn_top: Color32::WHITE,
        btn_bottom: Color32::WHITE,
        btn_border: Color32::from_rgb(208, 214, 224),
        sel_fill: Color32::from_rgb(224, 236, 255),
        sel_border: Color32::from_rgb(37, 99, 235),
        sel_row: Color32::from_rgb(219, 234, 254),
        alt_row: Color32::from_rgb(248, 250, 252),
        header: Color32::from_rgb(243, 245, 248),
        card: Color32::WHITE,
        card_border: Color32::from_rgb(226, 231, 238),
        rounding: 6.0,
        classic: false,
    };
    match style {
        1 => Palette {
            top: Color32::from_rgb(203, 217, 250),
            bottom: Color32::from_rgb(62, 127, 192),
            bar_top: Color32::from_rgb(214, 226, 252),
            bar_bottom: Color32::from_rgb(118, 160, 220),
            bar_line: Color32::from_rgb(70, 100, 150),
            bar_text: TEXT,
            title: Color32::from_rgb(236, 242, 255),
            accent: Color32::from_rgb(40, 100, 190),
            btn_top: Color32::from_rgb(253, 253, 253),
            btn_bottom: Color32::from_rgb(226, 226, 230),
            btn_border: Color32::from_rgb(28, 44, 92),
            sel_fill: Color32::from_rgb(252, 230, 150),
            sel_border: Color32::from_rgb(232, 176, 40),
            sel_row: Color32::from_rgb(255, 244, 168),
            alt_row: Color32::from_rgb(241, 241, 241),
            header: Color32::from_rgb(240, 242, 246),
            card: Color32::from_rgb(214, 228, 248),
            card_border: Color32::from_rgb(130, 160, 200),
            rounding: 2.0,
            classic: true,
        },
        2 => Palette {
            bar_top: Color32::from_rgb(30, 41, 59),
            bar_bottom: Color32::from_rgb(30, 41, 59),
            bar_line: Color32::from_rgb(15, 23, 42),
            bar_text: Color32::from_rgb(241, 245, 249),
            accent: Color32::from_rgb(13, 148, 136),
            sel_fill: Color32::from_rgb(204, 251, 241),
            sel_border: Color32::from_rgb(13, 148, 136),
            sel_row: Color32::from_rgb(204, 251, 241),
            ..modern
        },
        _ => modern,
    }
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}
pub fn light(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("light".into()))
}
pub fn reg(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn vgrad(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(rect.left_top(), top);
    m.colored_vertex(rect.right_top(), top);
    m.colored_vertex(rect.left_bottom(), bottom);
    m.colored_vertex(rect.right_bottom(), bottom);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 2, 3);
    painter.add(Shape::mesh(m));
}

pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

/// Window background with the top tool bar. Returns the bar rect.
pub fn backdrop(ui: &Ui, pal: &Palette) -> Rect {
    let full = ui.max_rect();
    let p = ui.painter();
    vgrad(p, full, pal.top, pal.bottom);
    let bar = Rect::from_min_size(full.min, vec2(full.width(), 70.0));
    vgrad(p, bar, pal.bar_top, pal.bar_bottom);
    let sh = Rect::from_min_size(pos2(full.left(), bar.bottom()), vec2(full.width(), if pal.classic { 5.0 } else { 6.0 }));
    let a = if pal.classic { 120 } else { 22 };
    vgrad(p, sh, Color32::from_rgba_unmultiplied(20, 40, 90, a), Color32::from_rgba_unmultiplied(20, 40, 90, 0));
    p.line_segment([pos2(full.left(), bar.bottom()), pos2(full.right(), bar.bottom())], Stroke::new(1.0, pal.bar_line));
    bar
}

/// Footer links at the bottom right.
pub fn footer(ui: &mut Ui) -> Option<usize> {
    let full = ui.max_rect();
    // (number reported back, icon, text) – 0 = help, 2 = about
    let items = [(0usize, Icon::Help, "Hilfe"), (2usize, Icon::Globe, "Über dieses Programm")];
    let mut x = full.right() - 20.0;
    let y = full.bottom() - 15.0;
    let mut clicked = None;
    for (i, ic, t) in items.iter().rev() {
        let g = ui.painter().layout_no_wrap(t.to_string(), reg(12.0), TEXT);
        let w = g.size().x + 20.0;
        let r = Rect::from_min_size(pos2(x - w, y - 9.0), vec2(w, 18.0));
        let resp = ui.allocate_rect(r, Sense::click());
        let pal = cur();
        let col = if resp.hovered() { pal.accent } else if pal.classic { Color32::from_rgb(12, 24, 60) } else { Color32::from_rgb(71, 85, 105) };
        draw_icon(ui.painter(), Rect::from_min_size(pos2(r.left(), y - 7.0), vec2(14.0, 14.0)), *ic);
        ui.painter().text(pos2(r.left() + 19.0, y), Align2::LEFT_CENTER, *t, reg(12.0), col);
        if resp.clicked() {
            clicked = Some(*i);
        }
        x -= w + 26.0;
    }
    clicked
}

/// Glossy white button with a navy border, the main control of the whole app.
pub fn button(ui: &mut Ui, rect: Rect, icon: Option<Icon>, label: &str, selected: bool) -> Response {
    let resp = ui.allocate_rect(rect, Sense::click());
    paint_button(ui, rect, &resp, icon, label, selected, 12.0);
    resp
}

pub fn button_sized(ui: &mut Ui, rect: Rect, icon: Option<Icon>, label: &str, font: f32) -> Response {
    let resp = ui.allocate_rect(rect, Sense::click());
    paint_button(ui, rect, &resp, icon, label, false, font);
    resp
}

fn paint_button(ui: &Ui, rect: Rect, resp: &Response, icon: Option<Icon>, label: &str, selected: bool, font: f32) {
    let p = ui.painter();
    let pal = cur();
    let r = Rounding::same(pal.rounding);
    if pal.classic {
        let (t, b) = if selected {
            (Color32::from_rgb(255, 250, 214), pal.sel_fill)
        } else if resp.is_pointer_button_down_on() {
            (Color32::from_rgb(200, 220, 246), Color32::from_rgb(222, 236, 252))
        } else if resp.hovered() {
            (Color32::from_rgb(250, 252, 255), Color32::from_rgb(214, 232, 252))
        } else {
            (pal.btn_top, pal.btn_bottom)
        };
        vgrad(p, rect.shrink(1.0), t, b);
    } else {
        // soft drop shadow + flat card
        p.rect_filled(rect.translate(vec2(0.0, 1.0)), r, Color32::from_rgba_unmultiplied(15, 23, 42, 14));
        let fill = if selected {
            pal.sel_fill
        } else if resp.is_pointer_button_down_on() {
            lerp(pal.sel_fill, pal.accent, 0.12)
        } else if resp.hovered() {
            lerp(Color32::WHITE, pal.sel_fill, 0.55)
        } else {
            pal.btn_top
        };
        p.rect_filled(rect, r, fill);
    }
    let border = if selected {
        pal.sel_border
    } else if resp.hovered() {
        pal.accent
    } else {
        pal.btn_border
    };
    p.rect_stroke(rect, r, Stroke::new(if selected && !pal.classic { 1.5 } else { 1.0 }, border));
    let lines: Vec<&str> = label.split('\n').collect();
    let mut tx = rect.center().x;
    let mut align = Align2::CENTER_CENTER;
    if let Some(ic) = icon {
        let s = if rect.height() <= 34.0 { (rect.height() - 12.0).min(20.0).max(12.0) } else { (rect.height() - 8.0).min(28.0).max(14.0) };
        if label.is_empty() {
            draw_icon(p, Rect::from_center_size(rect.center(), vec2(s, s)), ic);
            return;
        }
        let ir = Rect::from_min_size(pos2(rect.left() + 6.0, rect.center().y - s / 2.0), vec2(s, s));
        draw_icon(p, ir, ic);
        tx = ir.right() + 8.0;
        align = Align2::LEFT_CENTER;
    }
    let lh = font + 3.0;
    let y0 = rect.center().y - (lines.len() as f32 - 1.0) * lh / 2.0;
    let fid = if selected { bold(font) } else { reg(font) };
    for (i, l) in lines.iter().enumerate() {
        p.text(pos2(tx, y0 + i as f32 * lh), align, *l, fid.clone(), TEXT);
    }
}

/// Icon with a two-line caption, without a frame (top bar of the start page).
pub fn bar_item(ui: &mut Ui, pos: Pos2, icon: Icon, label: &str) -> Response {
    let lines: Vec<&str> = label.split('\n').collect();
    let w = lines
        .iter()
        .map(|l| ui.painter().layout_no_wrap(l.to_string(), reg(12.0), TEXT).size().x)
        .fold(0.0, f32::max)
        + 44.0;
    let rect = Rect::from_min_size(pos, vec2(w, 40.0));
    let resp = ui.allocate_rect(rect, Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        let pal = cur();
        if pal.classic {
            p.rect_filled(rect.expand(2.0), 3.0, Color32::from_rgba_unmultiplied(255, 255, 255, 90));
            p.rect_stroke(rect.expand(2.0), 3.0, Stroke::new(1.0, Color32::from_rgb(90, 130, 200)));
        } else {
            p.rect_filled(rect.expand(3.0), 6.0, Color32::from_rgba_unmultiplied(120, 140, 180, 40));
        }
    }
    draw_icon(p, Rect::from_min_size(pos2(rect.left() + 2.0, rect.top() + 5.0), vec2(30.0, 30.0)), icon);
    for (i, l) in lines.iter().enumerate() {
        p.text(pos2(rect.left() + 38.0, rect.top() + 12.0 + i as f32 * 16.0), Align2::LEFT_CENTER, *l, reg(12.0), cur().bar_text);
    }
    resp
}

/// Large pale section caption ("Dokumente", "Einstellungen" ...).
pub fn section_title(ui: &Ui, pos: Pos2, icon: Option<Icon>, text: &str, pal: &Palette, size: f32) {
    let p = ui.painter();
    let mut x = pos.x;
    if let Some(ic) = icon {
        let r = Rect::from_min_size(pos2(x, pos.y + size * 0.15), vec2(size * 0.9, size * 0.95));
        draw_icon_faded(p, r, ic);
        x += size;
    }
    if pal.classic {
        p.text(pos2(x + 1.0, pos.y + 1.5), Align2::LEFT_TOP, text, light(size), Color32::from_rgba_unmultiplied(40, 70, 130, 70));
        p.text(pos2(x, pos.y), Align2::LEFT_TOP, text, light(size), pal.title);
    } else {
        p.text(pos2(x, pos.y + size * 0.08), Align2::LEFT_TOP, text, reg(size * 0.86), pal.title);
    }
}

pub fn badge(ui: &Ui, center: Pos2, n: usize) {
    let p = ui.painter();
    p.circle_filled(center, 11.0, Color32::from_rgb(214, 18, 18));
    p.circle_stroke(center, 11.0, Stroke::new(1.5, Color32::WHITE));
    p.text(center, Align2::CENTER_CENTER, n.to_string(), bold(11.0), Color32::WHITE);
}

pub fn status_dot(p: &egui::Painter, c: Pos2, col: Color32) {
    p.circle_filled(c, 7.0, lerp(col, Color32::BLACK, 0.25));
    p.circle_filled(c, 6.0, col);
    p.circle_filled(c + vec2(-2.0, -2.0), 2.5, lerp(col, Color32::WHITE, 0.6));
}

// ---------------------------------------------------------------------------------------------
// Icons, painted with simple shapes in the style of glossy office icons.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Plus,
    DocNew,
    Doc,
    Search,
    Folder,
    Copy,
    Status,
    Coins,
    Cancel,
    Trash,
    Export,
    Import,
    Back,
    Help,
    Exit,
    Book,
    Gear,
    Backup,
    Lock,
    Person,
    PersonNew,
    ListSearch,
    BoxIcon,
    BoxNew,
    Truck,
    Supplier,
    BinderRed,
    BinderYellow,
    Clock,
    Pie,
    Cashier,
    Pencil,
    Printer,
    Pdf,
    Excel,
    Mail,
    Save,
    Check,
    Building,
    Network,
    Palette,
    People,
    TextLines,
    ListDown,
    Notes,
    Globe,
    Percent,
    Fibu,
    Coin,
    Bank,
}

fn draw_icon_faded(p: &egui::Painter, r: Rect, ic: Icon) {
    let pp = p.clone().with_clip_rect(p.clip_rect());
    let mut q = pp;
    q.set_opacity(if cur().classic { 0.55 } else { 0.9 });
    draw_icon(&q, r, ic);
}

pub fn draw_icon(p: &egui::Painter, r: Rect, ic: Icon) {
    let s = r.width().min(r.height());
    let r = Rect::from_center_size(r.center(), vec2(s, s));
    let u = s / 24.0;
    let at = |x: f32, y: f32| pos2(r.left() + x * u, r.top() + y * u);
    let rr = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(at(x, y), vec2(w * u, h * u));
    let st = |w: f32, c: Color32| Stroke::new(w * u, c);
    let green = Color32::from_rgb(52, 168, 52);
    let dgreen = Color32::from_rgb(24, 110, 30);
    let red = Color32::from_rgb(210, 40, 36);
    let blue = Color32::from_rgb(40, 110, 200);
    let dark = Color32::from_rgb(60, 60, 70);
    let paper = |p: &egui::Painter| {
        p.rect_filled(rr(4.0, 2.0, 14.0, 19.0), 1.0, Color32::WHITE);
        p.rect_stroke(rr(4.0, 2.0, 14.0, 19.0), 1.0, st(1.0, Color32::from_rgb(120, 130, 150)));
        for i in 0..4 {
            let y = 7.0 + i as f32 * 3.0;
            p.line_segment([at(7.0, y), at(15.0, y)], st(0.8, Color32::from_rgb(170, 180, 200)));
        }
    };
    let plus = |p: &egui::Painter, cx: f32, cy: f32, sz: f32| {
        p.rect_filled(Rect::from_center_size(at(cx, cy), vec2(sz * u, sz * 0.36 * u)), 1.0, green);
        p.rect_filled(Rect::from_center_size(at(cx, cy), vec2(sz * 0.36 * u, sz * u)), 1.0, green);
    };
    let person = |p: &egui::Painter, cx: f32, col: Color32| {
        p.circle_filled(at(cx, 7.0), 4.5 * u, Color32::from_rgb(240, 200, 160));
        p.rect_filled(Rect::from_min_max(at(cx - 4.5, 2.0), at(cx + 4.5, 5.5)), 2.0 * u, Color32::from_rgb(90, 60, 40));
        p.rect_filled(Rect::from_min_max(at(cx - 7.0, 13.0), at(cx + 7.0, 23.0)), 4.0 * u, col);
        p.line_segment([at(cx, 13.0), at(cx, 19.0)], st(1.2, Color32::WHITE));
    };
    let binder = |p: &egui::Painter, c: Color32| {
        p.rect_filled(rr(6.0, 1.0, 12.0, 22.0), 1.5 * u, c);
        p.rect_filled(rr(6.0, 1.0, 3.0, 22.0), 1.0 * u, lerp(c, Color32::BLACK, 0.3));
        p.rect_filled(rr(11.0, 4.0, 5.0, 6.0), 0.5 * u, Color32::WHITE);
        p.circle_stroke(at(13.5, 16.0), 2.0 * u, st(1.0, Color32::WHITE));
    };
    match ic {
        Icon::Plus => plus(p, 12.0, 12.0, 20.0),
        Icon::DocNew => {
            paper(p);
            plus(p, 16.0, 17.0, 10.0)
        }
        Icon::Doc | Icon::Notes => paper(p),
        Icon::Search => {
            p.circle_stroke(at(14.0, 9.0), 6.0 * u, st(2.0, dark));
            p.circle_filled(at(14.0, 9.0), 5.0 * u, Color32::from_rgba_unmultiplied(170, 210, 255, 140));
            p.line_segment([at(9.5, 13.5), at(3.0, 21.0)], st(3.0, dark));
        }
        Icon::Folder => {
            p.rect_filled(rr(2.0, 5.0, 8.0, 4.0), 1.0, Color32::from_rgb(214, 170, 60));
            p.rect_filled(rr(2.0, 7.0, 20.0, 14.0), 1.5 * u, Color32::from_rgb(244, 204, 96));
            p.rect_stroke(rr(2.0, 7.0, 20.0, 14.0), 1.5 * u, st(0.8, Color32::from_rgb(180, 130, 30)));
        }
        Icon::Copy => {
            p.rect_filled(rr(3.0, 2.0, 12.0, 15.0), 1.0, Color32::from_rgb(235, 235, 240));
            p.rect_stroke(rr(3.0, 2.0, 12.0, 15.0), 1.0, st(0.8, dark));
            p.rect_filled(rr(9.0, 7.0, 12.0, 15.0), 1.0, Color32::WHITE);
            p.rect_stroke(rr(9.0, 7.0, 12.0, 15.0), 1.0, st(0.8, dark));
            p.circle_filled(at(9.0, 6.0), 3.5 * u, Color32::from_rgb(250, 200, 40));
        }
        Icon::Status => status_dot(p, r.center(), Color32::from_rgb(40, 190, 40)),
        Icon::Coins | Icon::Coin => {
            for (i, x) in [6.0, 12.0, 18.0].iter().enumerate() {
                let h = 10.0 + i as f32 * 3.0;
                p.rect_filled(Rect::from_min_max(at(x - 4.0, 22.0 - h), at(x + 4.0, 22.0)), 1.0, Color32::from_rgb(196, 200, 210));
                for k in 0..(h as i32 / 3) {
                    let y = 22.0 - k as f32 * 3.0;
                    p.line_segment([at(x - 4.0, y), at(x + 4.0, y)], st(0.6, Color32::from_rgb(120, 125, 140)));
                }
            }
            if ic == Icon::Coins {
                p.circle_filled(at(17.0, 5.0), 4.0 * u, Color32::from_rgb(230, 190, 60));
            }
        }
        Icon::Cancel => {
            p.circle_filled(r.center(), 10.0 * u, Color32::WHITE);
            p.circle_stroke(r.center(), 9.0 * u, st(2.5, red));
            p.line_segment([at(5.6, 18.4), at(18.4, 5.6)], st(2.5, red));
        }
        Icon::Trash => {
            p.rect_filled(rr(5.0, 6.0, 14.0, 16.0), 2.0 * u, Color32::from_rgb(120, 124, 132));
            for x in [8.5, 12.0, 15.5] {
                p.line_segment([at(x, 8.0), at(x, 20.0)], st(1.0, Color32::from_rgb(70, 72, 80)));
            }
            p.rect_filled(rr(3.0, 3.0, 18.0, 3.0), 1.0, Color32::from_rgb(90, 94, 100));
        }
        Icon::Export => {
            p.rect_filled(rr(3.0, 12.0, 18.0, 10.0), 1.0, Color32::from_rgb(160, 170, 190));
            p.add(Shape::convex_polygon(
                vec![at(12.0, 1.0), at(19.0, 8.0), at(15.0, 8.0), at(15.0, 15.0), at(9.0, 15.0), at(9.0, 8.0), at(5.0, 8.0)],
                Color32::from_rgb(230, 70, 40),
                Stroke::NONE,
            ));
        }
        Icon::Import => {
            p.rect_filled(rr(3.0, 12.0, 18.0, 10.0), 1.0, Color32::from_rgb(160, 170, 190));
            p.add(Shape::convex_polygon(
                vec![at(9.0, 1.0), at(15.0, 1.0), at(15.0, 9.0), at(19.0, 9.0), at(12.0, 16.0), at(5.0, 9.0), at(9.0, 9.0)],
                green,
                Stroke::NONE,
            ));
        }
        Icon::Back => {
            p.add(Shape::convex_polygon(
                vec![at(1.0, 12.0), at(11.0, 3.0), at(11.0, 8.0), at(23.0, 8.0), at(23.0, 16.0), at(11.0, 16.0), at(11.0, 21.0)],
                Color32::from_rgb(70, 140, 225),
                st(1.0, Color32::from_rgb(30, 80, 160)),
            ));
        }
        Icon::Help => {
            p.circle_filled(r.center(), 11.0 * u, Color32::from_rgb(60, 170, 60));
            p.circle_stroke(r.center(), 11.0 * u, st(1.2, Color32::WHITE));
            p.text(r.center(), Align2::CENTER_CENTER, "?", bold(16.0 * u), Color32::WHITE);
        }
        Icon::Exit => {
            p.rect_filled(rr(5.0, 1.0, 12.0, 22.0), 1.0, Color32::from_rgb(70, 70, 80));
            p.rect_filled(rr(7.0, 3.0, 8.0, 18.0), 1.0, Color32::from_rgb(130, 130, 140));
            p.add(Shape::convex_polygon(vec![at(13.0, 14.0), at(23.0, 14.0), at(18.0, 21.0)], green, Stroke::NONE));
            p.rect_filled(rr(16.0, 7.0, 4.0, 8.0), 0.0, green);
        }
        Icon::Book => {
            p.rect_filled(rr(3.0, 2.0, 18.0, 20.0), 1.5 * u, Color32::from_rgb(40, 140, 60));
            p.rect_filled(rr(3.0, 2.0, 4.0, 20.0), 1.0, dgreen);
            p.rect_filled(rr(9.0, 6.0, 9.0, 3.0), 0.0, Color32::from_rgb(200, 240, 200));
        }
        Icon::Gear => {
            let c = r.center();
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                p.line_segment([c + d * 6.0 * u, c + d * 11.0 * u], st(4.0, Color32::from_rgb(120, 140, 170)));
            }
            p.circle_filled(c, 8.0 * u, Color32::from_rgb(150, 170, 200));
            p.circle_filled(c, 3.5 * u, Color32::from_rgb(230, 236, 246));
        }
        Icon::Backup => {
            p.add(Shape::convex_polygon(
                vec![at(12.0, 1.0), at(23.0, 12.0), at(12.0, 23.0), at(1.0, 12.0)],
                Color32::WHITE,
                st(1.0, Color32::from_rgb(180, 180, 190)),
            ));
            p.circle_filled(r.center(), 6.0 * u, red);
            p.line_segment([at(9.5, 9.5), at(14.5, 14.5)], st(1.8, Color32::WHITE));
            p.line_segment([at(14.5, 9.5), at(9.5, 14.5)], st(1.8, Color32::WHITE));
        }
        Icon::Lock => {
            p.circle_stroke(at(9.0, 8.0), 5.0 * u, st(2.0, Color32::from_rgb(150, 150, 160)));
            p.rect_filled(rr(3.0, 10.0, 18.0, 13.0), 2.0 * u, Color32::from_rgb(240, 200, 70));
            p.rect_stroke(rr(3.0, 10.0, 18.0, 13.0), 2.0 * u, st(0.8, Color32::from_rgb(170, 130, 20)));
        }
        Icon::Person => person(p, 12.0, Color32::from_rgb(50, 90, 170)),
        Icon::PersonNew => {
            person(p, 11.0, Color32::from_rgb(50, 90, 170));
            plus(p, 18.0, 18.0, 10.0)
        }
        Icon::Supplier => person(p, 12.0, Color32::from_rgb(190, 150, 70)),
        Icon::People => {
            person(p, 8.0, Color32::from_rgb(40, 60, 120));
            person(p, 16.0, Color32::from_rgb(110, 120, 140));
        }
        Icon::Cashier => {
            person(p, 12.0, Color32::from_rgb(40, 40, 50));
            p.rect_filled(rr(6.0, 5.0, 12.0, 3.0), 1.0, Color32::from_rgb(30, 30, 40));
        }
        Icon::ListSearch => {
            p.rect_filled(rr(1.0, 3.0, 20.0, 18.0), 1.0, Color32::WHITE);
            p.rect_stroke(rr(1.0, 3.0, 20.0, 18.0), 1.0, st(1.0, dark));
            for i in 0..4 {
                p.line_segment([at(3.0, 7.0 + i as f32 * 3.5), at(17.0, 7.0 + i as f32 * 3.5)], st(0.8, Color32::from_rgb(150, 160, 180)));
            }
            p.circle_stroke(at(15.0, 15.0), 4.0 * u, st(1.5, dark));
            p.line_segment([at(18.0, 18.0), at(22.0, 22.0)], st(2.0, dark));
        }
        Icon::BoxIcon | Icon::BoxNew => {
            p.add(Shape::convex_polygon(vec![at(2.0, 7.0), at(12.0, 2.0), at(22.0, 7.0), at(12.0, 12.0)], Color32::from_rgb(250, 220, 130), Stroke::NONE));
            p.add(Shape::convex_polygon(vec![at(2.0, 7.0), at(12.0, 12.0), at(12.0, 23.0), at(2.0, 18.0)], Color32::from_rgb(230, 186, 80), Stroke::NONE));
            p.add(Shape::convex_polygon(vec![at(12.0, 12.0), at(22.0, 7.0), at(22.0, 18.0), at(12.0, 23.0)], Color32::from_rgb(206, 160, 60), Stroke::NONE));
            if ic == Icon::BoxNew {
                plus(p, 18.0, 18.0, 10.0)
            }
        }
        Icon::Truck => {
            p.rect_filled(rr(1.0, 6.0, 14.0, 11.0), 1.0, Color32::from_rgb(70, 110, 180));
            p.rect_filled(rr(15.0, 9.0, 8.0, 8.0), 1.5 * u, Color32::from_rgb(50, 80, 140));
            p.rect_filled(rr(17.0, 10.5, 4.0, 3.0), 0.0, Color32::from_rgb(190, 220, 250));
            p.circle_filled(at(6.0, 19.0), 2.5 * u, dark);
            p.circle_filled(at(18.0, 19.0), 2.5 * u, dark);
        }
        Icon::BinderRed => binder(p, Color32::from_rgb(196, 40, 40)),
        Icon::BinderYellow => binder(p, Color32::from_rgb(222, 184, 60)),
        Icon::Clock => {
            p.rect_filled(rr(1.0, 6.0, 15.0, 16.0), 1.0, Color32::WHITE);
            p.rect_stroke(rr(1.0, 6.0, 15.0, 16.0), 1.0, st(0.8, dark));
            p.rect_filled(rr(1.0, 6.0, 15.0, 4.0), 0.0, red);
            p.text(at(8.5, 16.0), Align2::CENTER_CENTER, "12", bold(7.0 * u), red);
            p.circle_filled(at(16.0, 7.0), 6.5 * u, Color32::WHITE);
            p.circle_stroke(at(16.0, 7.0), 6.5 * u, st(1.0, dark));
            p.line_segment([at(16.0, 7.0), at(16.0, 3.0)], st(1.0, dark));
            p.line_segment([at(16.0, 7.0), at(19.0, 8.0)], st(1.0, dark));
        }
        Icon::Pie => {
            p.circle_filled(r.center(), 10.0 * u, Color32::from_rgb(50, 150, 220));
            p.add(Shape::convex_polygon(vec![r.center(), at(22.0, 12.0), at(20.5, 17.0), at(17.0, 20.5), at(12.0, 22.0)], Color32::from_rgb(120, 200, 60), Stroke::NONE));
            p.add(Shape::convex_polygon(vec![r.center(), at(12.0, 22.0), at(7.0, 20.5), at(3.5, 17.0)], Color32::from_rgb(250, 200, 40), Stroke::NONE));
        }
        Icon::Pencil => {
            p.line_segment([at(4.0, 20.0), at(19.0, 5.0)], st(5.0, Color32::from_rgb(240, 190, 50)));
            p.line_segment([at(17.0, 7.0), at(20.5, 3.5)], st(5.0, Color32::from_rgb(230, 120, 120)));
            p.add(Shape::convex_polygon(vec![at(2.0, 22.0), at(3.0, 17.0), at(7.0, 21.0)], Color32::from_rgb(60, 50, 40), Stroke::NONE));
        }
        Icon::Printer => {
            p.rect_filled(rr(6.0, 2.0, 12.0, 8.0), 0.0, Color32::WHITE);
            p.rect_stroke(rr(6.0, 2.0, 12.0, 8.0), 0.0, st(0.8, dark));
            p.rect_filled(rr(2.0, 9.0, 20.0, 9.0), 2.0 * u, Color32::from_rgb(90, 94, 104));
            p.rect_filled(rr(6.0, 15.0, 12.0, 7.0), 0.0, Color32::WHITE);
            p.rect_stroke(rr(6.0, 15.0, 12.0, 7.0), 0.0, st(0.8, dark));
            p.circle_filled(at(19.0, 11.5), 1.0 * u, green);
        }
        Icon::Pdf => {
            paper(p);
            p.rect_filled(rr(2.0, 4.0, 12.0, 6.0), 1.0, red);
            p.text(at(8.0, 7.0), Align2::CENTER_CENTER, "PDF", bold(5.0 * u), Color32::WHITE);
            p.line_segment([at(8.0, 20.0), at(16.0, 12.0)], st(1.5, red));
        }
        Icon::Excel => {
            p.rect_filled(rr(8.0, 2.0, 14.0, 20.0), 1.0, Color32::WHITE);
            p.rect_stroke(rr(8.0, 2.0, 14.0, 20.0), 1.0, st(0.8, dgreen));
            for i in 0..4 {
                p.line_segment([at(13.0, 6.0 + i as f32 * 4.0), at(20.0, 6.0 + i as f32 * 4.0)], st(0.8, dgreen));
            }
            p.rect_filled(rr(2.0, 5.0, 12.0, 14.0), 1.0, dgreen);
            p.text(at(8.0, 12.0), Align2::CENTER_CENTER, "X", bold(9.0 * u), Color32::WHITE);
        }
        Icon::Mail => {
            p.rect_filled(rr(2.0, 5.0, 20.0, 14.0), 1.0, Color32::from_rgb(236, 240, 248));
            p.rect_stroke(rr(2.0, 5.0, 20.0, 14.0), 1.0, st(1.0, dark));
            p.line_segment([at(2.0, 5.0), at(12.0, 13.0)], st(1.0, dark));
            p.line_segment([at(22.0, 5.0), at(12.0, 13.0)], st(1.0, dark));
        }
        Icon::Save => {
            p.rect_filled(rr(2.0, 2.0, 20.0, 20.0), 2.0 * u, Color32::from_rgb(60, 70, 90));
            p.rect_filled(rr(6.0, 2.0, 12.0, 7.0), 0.0, Color32::from_rgb(220, 224, 232));
            p.rect_filled(rr(5.0, 13.0, 14.0, 9.0), 0.0, Color32::WHITE);
        }
        Icon::Check => {
            p.circle_filled(r.center(), 11.0 * u, green);
            p.line_segment([at(6.0, 12.0), at(10.5, 17.0)], st(3.0, Color32::WHITE));
            p.line_segment([at(10.5, 17.0), at(18.0, 7.0)], st(3.0, Color32::WHITE));
        }
        Icon::Bank => {
            let stone = Color32::from_rgb(150, 160, 178);
            let dstone = Color32::from_rgb(95, 105, 125);
            p.add(egui::Shape::convex_polygon(vec![at(12.0, 2.0), at(22.5, 8.0), at(1.5, 8.0)], dstone, Stroke::NONE));
            p.rect_filled(rr(2.5, 8.0, 19.0, 2.0), 0.0, stone);
            for x in [4.5, 9.0, 13.5, 18.0] {
                p.rect_filled(rr(x, 10.5, 2.0, 8.0), 0.0, stone);
            }
            p.rect_filled(rr(2.0, 19.0, 20.0, 1.6), 0.0, stone);
            p.rect_filled(rr(1.0, 20.8, 22.0, 1.6), 0.0, dstone);
            p.circle_filled(at(12.0, 5.8), 1.4 * u, Color32::from_rgb(240, 196, 60));
        }
        Icon::Building => {
            p.rect_filled(rr(4.0, 2.0, 10.0, 20.0), 0.0, Color32::from_rgb(110, 150, 200));
            p.rect_filled(rr(12.0, 10.0, 10.0, 12.0), 0.0, Color32::from_rgb(150, 185, 225));
            for y in 0..5 {
                for x in 0..2 {
                    p.rect_filled(rr(6.0 + x as f32 * 4.0, 4.0 + y as f32 * 3.6, 2.0, 2.0), 0.0, Color32::from_rgb(220, 236, 250));
                }
            }
        }
        Icon::Network => {
            p.rect_filled(rr(2.0, 2.0, 8.0, 12.0), 1.0, Color32::from_rgb(80, 90, 110));
            p.rect_filled(rr(10.0, 10.0, 13.0, 9.0), 1.0, Color32::from_rgb(40, 60, 110));
            p.rect_filled(rr(11.0, 11.0, 11.0, 7.0), 0.0, Color32::from_rgb(90, 170, 240));
            p.line_segment([at(6.0, 14.0), at(6.0, 20.0)], st(1.0, dark));
            p.line_segment([at(6.0, 20.0), at(12.0, 20.0)], st(1.0, dark));
        }
        Icon::Palette => {
            let cols = [red, Color32::from_rgb(250, 160, 30), Color32::from_rgb(250, 230, 40), green, blue, Color32::from_rgb(150, 60, 200)];
            let c = r.center();
            for (k, col) in cols.iter().enumerate() {
                let a0 = k as f32 * std::f32::consts::TAU / 6.0;
                let a1 = (k + 1) as f32 * std::f32::consts::TAU / 6.0;
                let mut pts = vec![c];
                for j in 0..=6 {
                    let a = a0 + (a1 - a0) * j as f32 / 6.0;
                    pts.push(c + vec2(a.cos(), a.sin()) * 11.0 * u);
                }
                p.add(Shape::convex_polygon(pts, *col, Stroke::NONE));
            }
            p.circle_filled(c, 4.0 * u, Color32::from_rgba_unmultiplied(255, 255, 255, 160));
        }
        Icon::TextLines => {
            for (i, w) in [16.0, 10.0, 18.0, 12.0, 17.0, 9.0].iter().enumerate() {
                p.rect_filled(rr(3.0, 3.0 + i as f32 * 3.4, *w, 1.8), 0.0, Color32::from_rgb(30, 60, 120));
            }
        }
        Icon::ListDown => {
            p.rect_stroke(rr(3.0, 2.0, 18.0, 18.0), 0.0, st(1.2, Color32::from_rgb(30, 80, 160)));
            p.add(Shape::convex_polygon(vec![at(9.0, 10.0), at(15.0, 10.0), at(15.0, 15.0), at(19.0, 15.0), at(12.0, 22.0), at(5.0, 15.0), at(9.0, 15.0)], red, Stroke::NONE));
        }
        Icon::Globe => {
            p.circle_filled(r.center(), 10.0 * u, Color32::from_rgb(60, 140, 220));
            p.circle_stroke(r.center(), 10.0 * u, st(1.0, Color32::WHITE));
            p.line_segment([at(2.0, 12.0), at(22.0, 12.0)], st(1.0, Color32::WHITE));
        }
        Icon::Percent => {
            p.text(r.center(), Align2::CENTER_CENTER, "%", bold(20.0 * u), dark);
        }
        Icon::Fibu => {
            for i in 0..3 {
                p.rect_filled(rr(3.0 + i as f32 * 6.0, 2.0, 6.0, 20.0), 1.0, lerp(Color32::from_rgb(40, 90, 170), Color32::from_rgb(120, 170, 230), i as f32 / 3.0));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The data list used for documents, customers, articles etc.

pub struct Col {
    pub title: &'static str,
    pub w: f32,
    pub right: bool,
}

pub const fn col(title: &'static str, w: f32) -> Col {
    Col { title, w, right: false }
}
pub const fn rcol(title: &'static str, w: f32) -> Col {
    Col { title, w, right: true }
}

#[derive(Default)]
pub struct TableOut {
    pub clicked: Option<usize>,
    pub double: Option<usize>,
    pub header: Option<usize>,
}

/// Column widths the person has set, for all lists (kept in the egui memory, saved by the app).
pub type ColWidths = std::collections::BTreeMap<String, Vec<f32>>;
pub fn colw_key() -> egui::Id {
    egui::Id::new("rw_col_widths")
}
/// Set when a width changed and should be written to the data file.
pub fn colw_save_key() -> egui::Id {
    egui::Id::new("rw_col_widths_save")
}

/// Draws a white list area with column headers. Column titled "Status" shows a coloured dot.
/// The dividers in the header can be dragged to change a column's width (double click fits the
/// column to its text); the list scrolls sideways when the columns are wider than the area.
pub fn table(
    ui: &mut Ui,
    area: Rect,
    id: &str,
    cols: &[Col],
    nrows: usize,
    selected: Option<usize>,
    cell: &dyn Fn(usize, usize) -> String,
    status: &dyn Fn(usize) -> Color32,
) -> TableOut {
    let mut out = TableOut::default();
    let p = ui.painter().clone();
    let pal = cur();
    let tr = if pal.classic { 0.0 } else { 6.0 };
    p.rect_filled(area, tr, Color32::WHITE);
    p.rect_stroke(area, tr, Stroke::new(1.0, pal.card_border));
    let header_h = 28.0;
    let row_h = 27.0;
    let hdr = Rect::from_min_size(area.min + vec2(1.0, 1.0), vec2(area.width() - 2.0, header_h));
    if pal.classic {
        vgrad(&p, hdr, Color32::from_rgb(252, 252, 252), Color32::from_rgb(236, 238, 242));
    } else {
        p.rect_filled(hdr, Rounding { nw: 5.0, ne: 5.0, sw: 0.0, se: 0.0 }, pal.header);
        p.line_segment([hdr.left_bottom(), hdr.right_bottom()], Stroke::new(1.0, pal.card_border));
    }
    // widths: the person's own, else the standard ones
    let stored: Vec<f32> = ui.data(|d| d.get_temp::<ColWidths>(colw_key()).and_then(|m| m.get(id).cloned())).unwrap_or_default();
    let mut widths: Vec<f32> = cols.iter().enumerate().map(|(i, c)| stored.get(i).copied().filter(|w| *w >= 20.0).unwrap_or(c.w)).collect();
    let off_id = egui::Id::new(("table_xoff", id));
    let xoff: f32 = ui.data(|d| d.get_temp(off_id)).unwrap_or(0.0);
    let text_w = |ui: &Ui, s: &str| ui.fonts(|f| f.layout_no_wrap(s.to_string(), reg(12.0), TEXT).size().x);
    let fit = |ui: &Ui, ci: usize| -> f32 {
        let mut m = text_w(ui, cols[ci].title) + 18.0;
        if cols[ci].title == "Status" {
            return m.max(46.0);
        }
        for r in 0..nrows.min(5000) {
            m = m.max(text_w(ui, &cell(r, ci)) + 16.0);
        }
        m.clamp(40.0, 900.0)
    };
    let mut changed = false;
    let mut save = false;
    let hp = p.with_clip_rect(hdr);
    let mut x = hdr.left() + 4.0 - xoff;
    for ci in 0..cols.len() {
        let c = &cols[ci];
        let r = Rect::from_min_size(pos2(x, hdr.top()), vec2(widths[ci], header_h));
        let vis = r.intersect(hdr);
        if vis.width() > 1.0 {
            let resp = ui.allocate_rect(vis, Sense::click());
            if resp.clicked() {
                out.header = Some(ci);
            }
            if resp.hovered() {
                hp.rect_filled(vis, 0.0, lerp(pal.header, pal.sel_fill, 0.6));
            }
        }
        let pc = hp.with_clip_rect(vis);
        if c.right {
            pc.text(pos2(r.right() - 6.0, r.center().y), Align2::RIGHT_CENTER, c.title, if pal.classic { reg(12.0) } else { bold(12.0) }, TEXT);
        } else {
            pc.text(pos2(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, c.title, if pal.classic { reg(12.0) } else { bold(12.0) }, TEXT);
        }
        // divider at the right edge of the column
        let dx = r.right();
        if dx > hdr.left() + 4.0 && dx < hdr.right() - 2.0 {
            let dr = Rect::from_center_size(pos2(dx, hdr.center().y), vec2(9.0, header_h));
            let resp = ui
                .interact(dr, ui.id().with(("col_div", id, ci)), Sense::click_and_drag())
                .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
                .on_hover_text("Ziehen ändert die Spaltenbreite · Doppelklick passt sie an den Text an");
            let active = resp.hovered() || resp.dragged();
            hp.line_segment(
                [pos2(dx, hdr.top() + 6.0), pos2(dx, hdr.bottom() - 6.0)],
                Stroke::new(if active { 2.0 } else { 1.0 }, if active { pal.accent } else { lerp(pal.header, pal.card_border, 0.9) }),
            );
            if resp.dragged() {
                widths[ci] = (widths[ci] + resp.drag_delta().x).max(24.0);
                changed = true;
            }
            if resp.drag_stopped() {
                save = true;
            }
            if resp.double_clicked() {
                widths[ci] = fit(ui, ci);
                changed = true;
                save = true;
            }
        }
        x += widths[ci];
    }
    if changed {
        ui.data_mut(|d| {
            let m = d.get_temp_mut_or_default::<ColWidths>(colw_key());
            m.insert(id.to_string(), widths.clone());
        });
    }
    if save {
        ui.data_mut(|d| d.insert_temp(colw_save_key(), true));
    }
    let total: f32 = widths.iter().sum::<f32>() + 8.0;
    let body = Rect::from_min_max(pos2(area.left() + 1.0, hdr.bottom()), area.max - vec2(1.0, 1.0));
    #[allow(deprecated)]
    let mut child = ui.child_ui(body, egui::Layout::top_down(egui::Align::Min), None);
    child.spacing_mut().item_spacing.y = 0.0;
    let row_w = (body.width() - 14.0).max(total);
    let so = egui::ScrollArea::both()
        .id_salt(id)
        .auto_shrink([false, false])
        .show_rows(&mut child, row_h, nrows, |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if nrows == 0 {
                ui.allocate_exact_size(vec2(row_w, 1.0), Sense::hover());
            }
            for i in range {
                let (r, resp) = ui.allocate_exact_size(vec2(row_w, row_h), Sense::click());
                let pr = ui.painter().clone();
                let bg = if Some(i) == selected {
                    pal.sel_row
                } else if resp.hovered() {
                    lerp(Color32::WHITE, pal.sel_fill, 0.5)
                } else if i % 2 == 1 {
                    pal.alt_row
                } else {
                    Color32::WHITE
                };
                pr.rect_filled(r, 0.0, bg);
                pr.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(1.0, if pal.classic { Color32::from_rgb(222, 222, 222) } else { Color32::from_rgb(238, 241, 245) }));
                let mut x = r.left() + 4.0;
                let mut hidden: Option<String> = None;
                let hover_x = resp.hover_pos().map(|p| p.x);
                for (ci, c) in cols.iter().enumerate() {
                    let cr = Rect::from_min_size(pos2(x, r.top()), vec2(widths[ci], row_h));
                    if c.title == "Status" {
                        status_dot(&pr, pos2(cr.left() + 16.0, cr.center().y), status(i));
                    } else {
                        let t = cell(i, ci);
                        let pc = pr.with_clip_rect(cr.shrink2(vec2(1.0, 0.0)).intersect(r).intersect(pr.clip_rect()));
                        let g = pc.layout_no_wrap(t.clone(), reg(12.0), TEXT);
                        let tw = g.size().x;
                        let pos = if c.right { pos2(cr.right() - 6.0 - tw, cr.center().y - g.size().y / 2.0) } else { pos2(cr.left() + 4.0, cr.center().y - g.size().y / 2.0) };
                        pc.galley(pos, g, TEXT);
                        if tw + 8.0 > cr.width() && hover_x.map(|h| h >= cr.left() && h < cr.right()).unwrap_or(false) {
                            hidden = Some(t);
                        }
                    }
                    x += widths[ci];
                }
                let resp = match hidden {
                    Some(h) => resp.on_hover_text(h),
                    None => resp,
                };
                if resp.clicked() {
                    out.clicked = Some(i);
                }
                if resp.double_clicked() {
                    out.double = Some(i);
                }
            }
        });
    let new_off = so.state.offset.x;
    if (new_off - xoff).abs() > 0.1 {
        ui.data_mut(|d| d.insert_temp(off_id, new_off));
        ui.ctx().request_repaint();
    }
    out
}

/// A plain text field placed at an exact rectangle.
pub fn field(ui: &mut Ui, rect: Rect, text: &mut String, hint: &str) -> Response {
    ui.put(
        rect,
        egui::TextEdit::singleline(text).hint_text(hint).margin(vec2(4.0, 2.0)).vertical_align(egui::Align::Center),
    )
}

pub fn label_at(ui: &Ui, pos: Pos2, text: &str) {
    ui.painter().text(pos, Align2::LEFT_CENTER, text, reg(12.5), TEXT);
}

pub fn money(v: f64) -> String {
    let neg = v < 0.0;
    let cents = (v.abs() * 100.0).round() as i64;
    let euros = cents / 100;
    let c = cents % 100;
    let s = euros.to_string();
    let mut grouped = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    format!("{}{},{:02}", if neg { "-" } else { "" }, grouped, c)
}

pub fn parse_num(s: &str) -> Option<f64> {
    let t = s.trim().replace('€', "").replace(' ', "");
    if t.is_empty() {
        return Some(0.0);
    }
    let t = if t.contains(',') { t.replace('.', "").replace(',', ".") } else { t };
    t.parse().ok()
}

/// Large gear watermark in the bottom-left of settings pages.
pub fn gear_watermark(ui: &Ui, center: Pos2, radius: f32) {
    let p = ui.painter();
    let (c1, c2) = if cur().classic { (Color32::from_rgb(150, 180, 220), Color32::from_rgb(105, 140, 190)) } else { (Color32::from_rgb(222, 229, 239), Color32::from_rgb(203, 213, 226)) };
    for k in 0..9 {
        let a = k as f32 * std::f32::consts::TAU / 9.0;
        let d = vec2(a.cos(), a.sin());
        let n = vec2(-d.y, d.x);
        let r0 = radius * 0.7;
        let r1 = radius;
        let w = radius * 0.16;
        p.add(Shape::convex_polygon(
            vec![center + d * r0 - n * w * 1.3, center + d * r1 - n * w, center + d * r1 + n * w, center + d * r0 + n * w * 1.3],
            c2,
            Stroke::NONE,
        ));
    }
    p.circle_filled(center, radius * 0.78, c2);
    p.circle_filled(center, radius * 0.7, c1);
    p.circle_filled(center, radius * 0.36, c2);
    p.circle_filled(center, radius * 0.24, if cur().classic { Color32::from_rgb(214, 226, 244) } else { Color32::from_rgb(240, 244, 249) });
}

/// Button text whose first letter is underlined (marks the keyboard shortcut).
fn underlined_first(text: &str) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let mut chars = text.chars();
    let first: String = chars.next().map(|c| c.to_string()).unwrap_or_default();
    let rest: String = chars.collect();
    let font = FontId::proportional(14.0);
    job.append(&first, 0.0, egui::TextFormat { font_id: font.clone(), color: TEXT, underline: Stroke::new(1.0, TEXT), ..Default::default() });
    job.append(&rest, 0.0, egui::TextFormat { font_id: font, color: TEXT, ..Default::default() });
    job
}

/// "Änderungen speichern?" question with the buttons Speichern / Verwerfen / Abbrechen.
/// The underlined first letters work as shortcuts (S, V, A – also with Alt), Esc cancels.
/// Returns 1 = save, 2 = discard, 3 = cancel, 0 = no answer yet.
pub fn save_prompt(ctx: &egui::Context, text: &str) -> u8 {
    let mut result = 0u8;
    // plain letters only when no text field has the keyboard, Alt+letter always
    let typing = ctx.wants_keyboard_input();
    ctx.input_mut(|i| {
        for (key, r) in [(egui::Key::S, 1u8), (egui::Key::V, 2), (egui::Key::A, 3)] {
            if i.consume_key(egui::Modifiers::ALT, key) || (!typing && i.consume_key(egui::Modifiers::NONE, key)) {
                result = r;
            }
        }
        if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
            result = 3;
        }
    });
    egui::Window::new("Änderungen speichern?").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        ui.label(text);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (t, r) in [("Speichern", 1u8), ("Verwerfen", 2), ("Abbrechen", 3)] {
                if ui.add(egui::Button::new(underlined_first(t)).min_size(vec2(96.0, 30.0))).on_hover_text(format!("Taste {}", &t[..1])).clicked() {
                    result = r;
                }
            }
        });
    });
    result
}

/// "Bitte bestätigen" question with Ja / Nein. J and N (also with Alt) answer it, Enter = Ja,
/// Esc = Nein. Returns 1 = yes, 2 = no, 0 = no answer yet.
pub fn yes_no_prompt(ctx: &egui::Context, text: &str) -> u8 {
    let mut result = 0u8;
    let typing = ctx.wants_keyboard_input();
    ctx.input_mut(|i| {
        for (key, r) in [(egui::Key::J, 1u8), (egui::Key::N, 2)] {
            if i.consume_key(egui::Modifiers::ALT, key) || (!typing && i.consume_key(egui::Modifiers::NONE, key)) {
                result = r;
            }
        }
        if !typing && i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
            result = 1;
        }
        if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
            result = 2;
        }
    });
    egui::Window::new("Bitte bestätigen").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        ui.label(text);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (t, r) in [("Ja", 1u8), ("Nein", 2)] {
                if ui.add(egui::Button::new(underlined_first(t)).min_size(vec2(80.0, 30.0))).on_hover_text(format!("Taste {}", &t[..1])).clicked() {
                    result = r;
                }
            }
        });
    });
    result
}
