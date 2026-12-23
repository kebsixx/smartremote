use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Id, Painter, Pos2, Rect,
    Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};

use crate::i18n::tr;

// ---------- palette ----------

#[derive(Clone, Copy)]
pub struct Pal {
    pub bg: Color32,
    pub sidebar: Color32,
    pub panel: Color32,
    pub field: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub on_accent: Color32,
    pub accent_soft: Color32,
    pub green: Color32,
    pub amber: Color32,
    pub danger: Color32,
    pub gold: Color32,
    pub gold_bg: Color32,
    pub gold_line: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

// Five complete palettes. Each one is tuned so text, keys and accents keep their contrast.
static PALS: LazyLock<[Pal; 5]> = LazyLock::new(|| {
    [
        // Grafit: warm graphite, signal amber like a standby lamp
        Pal {
            bg: rgb(0x12110F),
            sidebar: rgb(0x161513),
            panel: rgb(0x1B1917),
            field: rgb(0x24221E),
            hover: rgb(0x2E2B26),
            line: rgb(0x322E28),
            line_strong: rgb(0x4C463D),
            text: rgb(0xF1ECE3),
            muted: rgb(0xB4ADA1),
            dim: rgb(0x928B7F),
            accent: rgb(0xE9A23B),
            accent_hover: rgb(0xF5B458),
            on_accent: rgb(0x1B1204),
            accent_soft: rgb(0x3A2A10),
            green: rgb(0x5DC48F),
            amber: rgb(0xE9A23B),
            danger: rgb(0xE87362),
            gold: rgb(0xECC27A),
            gold_bg: rgb(0x332813),
            gold_line: rgb(0x5E4A24),
        },
        // Samudra: deep ink blue with sky signal
        Pal {
            bg: rgb(0x0D1115),
            sidebar: rgb(0x10151A),
            panel: rgb(0x151B21),
            field: rgb(0x1D252E),
            hover: rgb(0x26313C),
            line: rgb(0x2A3642),
            line_strong: rgb(0x425364),
            text: rgb(0xECF2F7),
            muted: rgb(0xA9B8C6),
            dim: rgb(0x8798A8),
            accent: rgb(0x6FB7E3),
            accent_hover: rgb(0x8FC9EC),
            on_accent: rgb(0x08141E),
            accent_soft: rgb(0x1B2E3E),
            green: rgb(0x5BC79A),
            amber: rgb(0xE8B25C),
            danger: rgb(0xE87362),
            gold: rgb(0xE6C07E),
            gold_bg: rgb(0x2B2718),
            gold_line: rgb(0x514829),
        },
        // Kertas: warm paper for a dim room, burnt orange signal
        Pal {
            bg: rgb(0xF1ECE3),
            sidebar: rgb(0xE9E3D8),
            panel: rgb(0xFBF8F2),
            field: rgb(0xF1ECE2),
            hover: rgb(0xE5DED1),
            line: rgb(0xD8D0C2),
            line_strong: rgb(0xB9AE9B),
            text: rgb(0x211D17),
            muted: rgb(0x5A5247),
            dim: rgb(0x766D60),
            accent: rgb(0xB85A1C),
            accent_hover: rgb(0xCE6C2A),
            on_accent: rgb(0xFFF8EE),
            accent_soft: rgb(0xF4E0CE),
            green: rgb(0x237A56),
            amber: rgb(0x9A5D0C),
            danger: rgb(0xB23A2E),
            gold: rgb(0x7C5A12),
            gold_bg: rgb(0xF2E4C6),
            gold_line: rgb(0xD8BE86),
        },
        // Senja: dusk plum with rose signal
        Pal {
            bg: rgb(0x131017),
            sidebar: rgb(0x17131C),
            panel: rgb(0x1D1824),
            field: rgb(0x26202F),
            hover: rgb(0x322A3D),
            line: rgb(0x352D42),
            line_strong: rgb(0x54476A),
            text: rgb(0xF2ECF6),
            muted: rgb(0xB9AEC7),
            dim: rgb(0x958AA5),
            accent: rgb(0xE08AB0),
            accent_hover: rgb(0xEFA2C2),
            on_accent: rgb(0x24101C),
            accent_soft: rgb(0x3C2334),
            green: rgb(0x63C79B),
            amber: rgb(0xE5B05F),
            danger: rgb(0xEA7569),
            gold: rgb(0xEAC17F),
            gold_bg: rgb(0x33281C),
            gold_line: rgb(0x5C4830),
        },
        // Pastel: warm cream page with soft pastel accents, black pill for primary actions
        Pal {
            bg: rgb(0xF7F3EF),
            sidebar: rgb(0xF1ECE6),
            panel: rgb(0xFFFDFB),
            field: rgb(0xF3EEE8),
            hover: rgb(0xEAE3DA),
            line: rgb(0xE2DAD0),
            line_strong: rgb(0xC4B9AC),
            text: rgb(0x1D1B1A),
            muted: rgb(0x4E4740),
            dim: rgb(0x6E655C),
            accent: rgb(0xD8A61F),
            accent_hover: rgb(0xE4B437),
            on_accent: rgb(0x1D1B1A),
            accent_soft: rgb(0xFFE59A),
            green: rgb(0x2E7D62),
            amber: rgb(0xA8730C),
            danger: rgb(0xC2453A),
            gold: rgb(0x8A6A10),
            gold_bg: rgb(0xFFF1C4),
            gold_line: rgb(0xEBD68F),
        },
    ]
});

pub const THEME_INFO: [(&str, &str); 5] = [
    ("Grafit", "Abu hangat dengan aksen amber."),
    ("Samudra", "Biru tinta dengan aksen langit."),
    ("Kertas", "Kertas hangat untuk ruangan remang."),
    ("Senja", "Ungu senja dengan aksen mawar."),
    ("Pastel", "Krem lembut dengan aksen pastel."),
];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn set_theme(i: usize) {
    CURRENT.store(i.min(THEME_INFO.len() - 1), Ordering::Relaxed);
}
pub fn theme_index() -> usize {
    CURRENT.load(Ordering::Relaxed)
}
pub fn c() -> &'static Pal {
    &PALS[theme_index()]
}
/// Tema Pastel: bentuk lebih membulat daripada tema gelap.
pub fn is_pastel() -> bool {
    theme_index() == 4
}
pub fn pal_at(i: usize) -> Pal {
    PALS[i.min(THEME_INFO.len() - 1)]
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}
pub fn lighten(col: Color32, t: f32) -> Color32 {
    mix(col, Color32::WHITE, t)
}
pub fn darken(col: Color32, t: f32) -> Color32 {
    mix(col, Color32::BLACK, t)
}

// ---------- fonts & egui style ----------

// Body text is Segoe UI. Headings and readouts use Bahnschrift, a DIN-style face that gives
// the numbers and page titles the feel of a hardware remote.
pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("din".into()))
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut add = |name: &str, candidates: &[&str], family: FontFamily| {
        for path in candidates {
            if let Ok(bytes) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert(name.to_string(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
                fonts.families.entry(family.clone()).or_default().insert(0, name.to_string());
                break;
            }
        }
    };
    add("sr_regular", &["C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/arial.ttf"], FontFamily::Proportional);
    add("sr_bold", &["C:/Windows/Fonts/seguisb.ttf", "C:/Windows/Fonts/segoeuib.ttf", "C:/Windows/Fonts/arialbd.ttf"], FontFamily::Name("bold".into()));
    add("sr_din", &["C:/Windows/Fonts/bahnschrift.ttf", "C:/Windows/Fonts/seguisb.ttf", "C:/Windows/Fonts/arialbd.ttf"], FontFamily::Name("din".into()));
    let defaults = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for fam in [FontFamily::Name("bold".into()), FontFamily::Name("din".into())] {
        let list = fonts.families.entry(fam).or_default();
        for f in &defaults {
            if !list.contains(f) {
                list.push(f.clone());
            }
        }
    }
    ctx.set_fonts(fonts);
}

pub fn install_style(ctx: &egui::Context) {
    let p = c();
    let mut visuals = if matches!(theme_index(), 2 | 4) {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.panel;
    visuals.window_stroke = Stroke::new(1.0, p.line_strong);
    visuals.extreme_bg_color = p.field;
    visuals.faint_bg_color = p.field;
    visuals.override_text_color = Some(p.text);
    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0, p.on_accent);
    visuals.widgets.noninteractive.bg_fill = p.panel;
    visuals.widgets.noninteractive.weak_bg_fill = p.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);
    visuals.widgets.inactive.bg_fill = p.field;
    visuals.widgets.inactive.weak_bg_fill = p.field;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.line);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    visuals.widgets.hovered.bg_fill = p.hover;
    visuals.widgets.hovered.weak_bg_fill = p.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.line_strong);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);
    visuals.widgets.open.bg_fill = p.hover;
    visuals.widgets.open.weak_bg_fill = p.hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, p.line_strong);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.open.corner_radius = CornerRadius::same(6);
    ctx.set_visuals(visuals);
    let mut style = (*ctx.global_style()).clone();
    style.spacing.item_spacing = vec2(8.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(14);
    let mut scroll = egui::style::ScrollStyle::floating();
    scroll.bar_width = 8.0;
    scroll.floating_width = 4.0;
    scroll.foreground_color = false;
    scroll.dormant_handle_opacity = 0.0;
    scroll.active_handle_opacity = 0.4;
    scroll.interact_handle_opacity = 0.8;
    scroll.dormant_background_opacity = 0.0;
    scroll.active_background_opacity = 0.0;
    scroll.interact_background_opacity = 0.3;
    style.spacing.scroll = scroll;
    ctx.set_global_style(style);
}

// ---------- surfaces & buttons ----------

pub fn panel_shadow() -> egui::epaint::Shadow {
    let dark = theme_index() != 2;
    egui::epaint::Shadow {
        offset: [0, 8],
        blur: 22,
        spread: 0,
        color: if dark { Color32::from_black_alpha(46) } else { Color32::from_rgba_unmultiplied(40, 30, 18, 16) },
    }
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = c();
    egui::Frame::new()
        .fill(p.panel)
        .corner_radius(CornerRadius::same(if is_pastel() { 14 } else { 10 }))
        .stroke(Stroke::new(1.0, p.line))
        .shadow(panel_shadow())
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Slightly recessed surface used for rows and controls inside a card.
pub fn inset<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = c();
    egui::Frame::new()
        .fill(p.field)
        .corner_radius(CornerRadius::same(7))
        .stroke(Stroke::new(1.0, p.line))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn input_frame<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = c();
    egui::Frame::new()
        .fill(p.field)
        .corner_radius(CornerRadius::same(7))
        .stroke(Stroke::new(1.0, p.line))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width((width - 22.0).max(0.0));
            add(ui)
        })
        .inner
}

pub fn section_title(ui: &mut Ui, title: &str, sub: &str) {
    let p = c();
    let (title, sub) = (tr(title), tr(sub));
    ui.label(egui::RichText::new(title).font(bold(14.5)).color(p.text));
    if !sub.is_empty() {
        ui.label(egui::RichText::new(sub).font(font(11.5)).color(p.muted));
    }
}

/// Thin hairline used to separate groups without adding another box.
pub fn hairline(ui: &mut Ui) {
    let p = c();
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
    ui.painter().rect_filled(r, CornerRadius::ZERO, p.line);
}

pub fn plus_badge(ui: &mut Ui) {
    let p = c();
    let (rect, _) = ui.allocate_exact_size(vec2(38.0, 18.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(4), p.gold_bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0, p.gold_line),
        StrokeKind::Inside,
    );
    painter.text(rect.center(), Align2::CENTER_CENTER, tr("PLUS"), bold(9.0), p.gold);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Key,
    Soft,
    Accent,
    Ghost,
}

pub fn btn(ui: &mut Ui, size: Vec2, label: &str, icon: Option<&str>, kind: Kind) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    paint_btn(ui.painter(), rect, &resp, label, icon, kind, true);
    resp
}

pub fn btn_enabled(
    ui: &mut Ui,
    size: Vec2,
    label: &str,
    icon: Option<&str>,
    kind: Kind,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    paint_btn(ui.painter(), rect, &resp, label, icon, kind, enabled);
    resp
}

fn paint_btn(
    p: &Painter,
    rect: Rect,
    resp: &Response,
    label: &str,
    icon: Option<&str>,
    kind: Kind,
    enabled: bool,
) {
    let pal = c();
    let label = tr(label);
    let hov = enabled && resp.hovered();
    let down = enabled && resp.is_pointer_button_down_on();
    let (bg, fg, border) = match kind {
        Kind::Key => (pal.field, pal.text, Some(pal.line)),
        Kind::Soft => (Color32::TRANSPARENT, pal.muted, Some(pal.line)),
        Kind::Accent => (pal.accent, pal.on_accent, None),
        Kind::Ghost => (Color32::TRANSPARENT, pal.muted, None),
    };
    let bg = if !enabled {
        if kind == Kind::Accent || kind == Kind::Key {
            mix(pal.panel, pal.field, 0.45)
        } else {
            Color32::TRANSPARENT
        }
    } else if down {
        match kind {
            Kind::Accent => darken(bg, 0.12),
            _ => pal.hover,
        }
    } else if hov {
        match kind {
            Kind::Accent => pal.accent_hover,
            Kind::Key | Kind::Soft => mix(bg, pal.hover, 0.65),
            Kind::Ghost => pal.hover,
        }
    } else {
        bg
    };
    let fg = if !enabled {
        pal.dim
    } else if hov && (kind == Kind::Soft || kind == Kind::Ghost) {
        pal.text
    } else {
        fg
    };
    let cr = if is_pastel() { CornerRadius::same((rect.height() / 2.0) as u8) } else { CornerRadius::same(7) };
    if bg != Color32::TRANSPARENT {
        p.rect_filled(rect, cr, bg);
    }
    if kind == Kind::Accent && enabled && !down && !is_pastel() {
        // A soft top highlight makes the accent key read as a physical button.
        let hi = Rect::from_min_max(rect.min + vec2(1.0, 1.0), pos2(rect.right() - 1.0, rect.top() + 1.5));
        p.rect_filled(hi, CornerRadius::same(1), Color32::from_white_alpha(40));
    }
    if let Some(b) = border {
        if enabled {
            let bc = if hov { pal.line_strong } else { b };
            p.rect_stroke(rect, cr, Stroke::new(1.0, bc), StrokeKind::Inside);
        } else {
            p.rect_stroke(rect, cr, Stroke::new(1.0, mix(pal.line, pal.panel, 0.35)), StrokeKind::Inside);
        }
    }
    // Teks tombol tidak boleh meluber keluar tombolnya.
    let p = &p.with_clip_rect(rect.shrink(2.0));
    let fs = (rect.height() * 0.31).clamp(11.0, 13.5);
    match (icon, label.is_empty()) {
        (Some(ic), true) => draw_icon(p, ic, rect.center(), (rect.height() * 0.44).min(rect.width() * 0.5), fg),
        (Some(ic), false) => {
            let isz = (rect.height() * 0.42).min(17.0);
            let galley = p.layout_no_wrap(label.to_string(), bold(fs), fg);
            let total = isz + 7.0 + galley.size().x;
            let x0 = rect.center().x - total / 2.0;
            draw_icon(p, ic, pos2(x0 + isz / 2.0, rect.center().y), isz, fg);
            p.galley(pos2(x0 + isz + 7.0, rect.center().y - galley.size().y / 2.0), galley, fg);
        }
        (None, false) => {
            p.text(rect.center(), Align2::CENTER_CENTER, label, bold(fs), fg);
        }
        (None, true) => {}
    }
}

/// Small on/off switch. Returns the click response.
pub fn switch(ui: &mut Ui, on: &mut bool, id: Id) -> Response {
    let pal = c();
    let (rect, resp) = ui.allocate_exact_size(vec2(42.0, 24.0), Sense::click());
    let painter = ui.painter();
    let bg = if *on { pal.accent } else { pal.hover };
    painter.rect_filled(rect, CornerRadius::same(12), bg);
    if !*on {
        painter.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0, pal.line_strong), StrokeKind::Inside);
    }
    let cx = if *on { rect.right() - 12.0 } else { rect.left() + 12.0 };
    painter.circle_filled(pos2(cx, rect.center().y), 8.0, if *on { pal.on_accent } else { Color32::WHITE });
    let _ = id;
    if resp.clicked() {
        *on = !*on;
    }
    resp
}

/// Horizontal fader. Returns a new value while dragged or clicked.
pub fn slider(ui: &mut Ui, width: f32, value: f32, enabled: bool) -> Option<f32> {
    let pal = c();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 26.0), if enabled { Sense::click_and_drag() } else { Sense::hover() });
    let p = ui.painter();
    let track = Rect::from_min_max(pos2(rect.left(), rect.center().y - 2.0), pos2(rect.right(), rect.center().y + 2.0));
    let frac = (value / 100.0).clamp(0.0, 1.0);
    p.rect_filled(track, CornerRadius::same(2), pal.hover);
    if frac > 0.0 {
        let fill = Rect::from_min_max(track.min, pos2(track.left() + track.width() * frac, track.max.y));
        p.rect_filled(fill, CornerRadius::same(2), if enabled { pal.accent } else { pal.dim });
    }
    // Small tick marks give the fader a measured, hardware feel.
    for t in [0.25_f32, 0.5, 0.75] {
        let x = track.left() + track.width() * t;
        p.line_segment([pos2(x, track.bottom() + 4.0), pos2(x, track.bottom() + 7.0)], Stroke::new(1.0, pal.line_strong));
    }
    let kx = track.left() + track.width() * frac;
    let kc = pos2(kx, rect.center().y);
    p.circle_filled(kc, 10.0, pal.accent_soft);
    p.circle_filled(kc, 7.0, if enabled { pal.text } else { pal.dim });
    if enabled && (resp.dragged() || resp.clicked()) {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
            return Some((t * 100.0).round());
        }
    }
    None
}

// ---------- icons ----------

fn pt(c: Pos2, s: f32, x: f32, y: f32) -> Pos2 {
    c + vec2(x * s, y * s)
}
fn poly(p: &Painter, c: Pos2, s: f32, pts: &[(f32, f32)], color: Color32) {
    let v: Vec<Pos2> = pts.iter().map(|(x, y)| pt(c, s, *x, *y)).collect();
    p.add(Shape::convex_polygon(v, color, Stroke::NONE));
}
fn pline(p: &Painter, c: Pos2, s: f32, pts: &[(f32, f32)], w: f32, color: Color32) {
    let v: Vec<Pos2> = pts.iter().map(|(x, y)| pt(c, s, *x, *y)).collect();
    // Pastel: sudut ikon dibulatkan dengan titik di tiap sambungan.
    if is_pastel() {
        for q in &v {
            p.circle_filled(*q, w / 2.0, color);
        }
    }
    p.add(Shape::line(v, Stroke::new(w, color)));
}

/// Poligon cembung dengan sudut membulat.
fn rounded_poly(p: &Painter, pts: &[Pos2], r: f32, col: Color32) {
    let n = pts.len();
    let mut out: Vec<Pos2> = Vec::new();
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let cur = pts[i];
        let next = pts[(i + 1) % n];
        let v0 = prev - cur;
        let v1 = next - cur;
        let r = r.min(v0.length() / 2.0).min(v1.length() / 2.0);
        let a0 = v0.angle();
        let mut d = v1.angle() - a0;
        while d > std::f32::consts::PI {
            d -= std::f32::consts::TAU;
        }
        while d < -std::f32::consts::PI {
            d += std::f32::consts::TAU;
        }
        for k in 0..=6 {
            let a = a0 + d * k as f32 / 6.0;
            out.push(cur + vec2(a.cos(), a.sin()) * r);
        }
    }
    p.add(Shape::convex_polygon(out, col, Stroke::NONE));
}
pub fn arc(p: &Painter, c: Pos2, r: f32, a0: f32, a1: f32, w: f32, color: Color32) {
    let n = ((a1 - a0).abs() * 9.0).max(6.0) as usize;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    p.add(Shape::line(pts, Stroke::new(w, color)));
}
fn rrect(p: &Painter, c: Pos2, s: f32, w: f32, h: f32, stroke: f32, color: Color32) {
    let r = Rect::from_center_size(c, vec2(w * s, h * s));
    p.rect_stroke(r, CornerRadius::same(((s * 0.16) as u8).max(2)), Stroke::new(stroke, color), StrokeKind::Inside);
}

pub fn draw_icon(p: &Painter, name: &str, c: Pos2, s: f32, col: Color32) {
    let w = (s * 0.085).clamp(1.4, 2.5);
    match name {
        "power" => {
            arc(p, c, s * 0.34, -std::f32::consts::FRAC_PI_2 + 0.72, std::f32::consts::PI * 1.5 - 0.72, w, col);
            p.line_segment([pt(c, s, 0.0, -0.42), pt(c, s, 0.0, -0.06)], Stroke::new(w, col));
        }
        "plus" => {
            p.line_segment([pt(c, s, -0.32, 0.0), pt(c, s, 0.32, 0.0)], Stroke::new(w, col));
            p.line_segment([pt(c, s, 0.0, -0.32), pt(c, s, 0.0, 0.32)], Stroke::new(w, col));
        }
        "minus" => {
            p.line_segment([pt(c, s, -0.32, 0.0), pt(c, s, 0.32, 0.0)], Stroke::new(w, col));
        }
        "chev_up" => pline(p, c, s, &[(-0.3, 0.14), (0.0, -0.16), (0.3, 0.14)], w, col),
        "chev_down" => pline(p, c, s, &[(-0.3, -0.14), (0.0, 0.16), (0.3, -0.14)], w, col),
        "chev_left" => pline(p, c, s, &[(0.14, -0.3), (-0.16, 0.0), (0.14, 0.3)], w, col),
        "chev_right" => pline(p, c, s, &[(-0.14, -0.3), (0.16, 0.0), (-0.14, 0.3)], w, col),
        "up" => poly(p, c, s, &[(0.0, -0.34), (0.32, 0.22), (-0.32, 0.22)], col),
        "down" => poly(p, c, s, &[(0.0, 0.34), (0.32, -0.22), (-0.32, -0.22)], col),
        "left" => poly(p, c, s, &[(-0.34, 0.0), (0.22, -0.32), (0.22, 0.32)], col),
        "right" => poly(p, c, s, &[(0.34, 0.0), (-0.22, -0.32), (-0.22, 0.32)], col),
        "home" => {
            pline(p, c, s, &[(-0.36, -0.02), (0.0, -0.36), (0.36, -0.02)], w, col);
            pline(p, c, s, &[(-0.27, -0.06), (-0.27, 0.3), (0.27, 0.3), (0.27, -0.06)], w, col);
            pline(p, c, s, &[(-0.07, 0.3), (-0.07, 0.08), (0.07, 0.08), (0.07, 0.3)], w, col);
        }
        "back" => {
            pline(p, c, s, &[(0.16, -0.26), (-0.2, 0.0), (0.16, 0.26)], w, col);
            p.line_segment([pt(c, s, -0.2, 0.0), pt(c, s, 0.34, 0.0)], Stroke::new(w, col));
        }
        "exit" | "x" => {
            p.line_segment([pt(c, s, -0.26, -0.26), pt(c, s, 0.26, 0.26)], Stroke::new(w, col));
            p.line_segment([pt(c, s, 0.26, -0.26), pt(c, s, -0.26, 0.26)], Stroke::new(w, col));
        }
        "play" => poly(p, c, s, &[(0.32, 0.0), (-0.24, -0.3), (-0.24, 0.3)], col),
        "pause" => {
            for x in [-0.16, 0.16] {
                let r = Rect::from_center_size(pt(c, s, x, 0.0), vec2(s * 0.15, s * 0.62));
                p.rect_filled(r, CornerRadius::same(2), col);
            }
        }
        "stop" => {
            let r = Rect::from_center_size(c, vec2(s * 0.5, s * 0.5));
            p.rect_filled(r, CornerRadius::same(3), col);
        }
        "rew" => {
            for x in [-0.2, 0.08] {
                let tri = [(x - 0.2, 0.0), (x + 0.2, -0.28), (x + 0.2, 0.28)];
                poly(p, c, s, &tri, col);
            }
        }
        "ff" => {
            for x in [0.2, -0.08] {
                let tri = [(x + 0.2, 0.0), (x - 0.2, -0.28), (x - 0.2, 0.28)];
                poly(p, c, s, &tri, col);
            }
        }
        "info" => {
            p.circle_stroke(c, s * 0.34, Stroke::new(w, col));
            p.circle_filled(pt(c, s, 0.0, -0.17), w * 0.9, col);
            p.line_segment([pt(c, s, 0.0, -0.05), pt(c, s, 0.0, 0.18)], Stroke::new(w, col));
        }
        "list" => {
            for y in [-0.22, 0.0, 0.22] {
                p.line_segment([pt(c, s, -0.32, y), pt(c, s, -0.16, y)], Stroke::new(w, col));
                p.line_segment([pt(c, s, -0.06, y), pt(c, s, 0.32, y)], Stroke::new(w, col));
            }
        }
        "macro" => {
            poly(p, c, s, &[(-0.32, -0.3), (-0.08, -0.19), (-0.32, -0.08)], col);
            for y in [-0.19, 0.08, 0.3] {
                p.line_segment([pt(c, s, 0.02, y), pt(c, s, 0.32, y)], Stroke::new(w, col));
            }
        }
        "star" | "star_fill" => {
            let mut pts = Vec::new();
            for i in 0..10 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let r = if i % 2 == 0 { 0.4 } else { 0.17 };
                pts.push(pt(c, s, a.cos() * r, a.sin() * r));
            }
            if name == "star_fill" {
                p.add(Shape::convex_polygon(pts, col, Stroke::new(w * 0.8, col)));
            } else {
                p.add(Shape::closed_line(pts, Stroke::new(w, col)));
            }
        }
        "search" => {
            p.circle_stroke(pt(c, s, -0.08, -0.08), s * 0.24, Stroke::new(w, col));
            p.line_segment([pt(c, s, 0.1, 0.1), pt(c, s, 0.34, 0.34)], Stroke::new(w, col));
        }
        "refresh" => {
            arc(p, c, s * 0.32, -2.4, 2.2, w, col);
            poly(p, c, s, &[(0.12, -0.34), (0.36, -0.2), (0.1, -0.08)], col);
        }
        "trash" => {
            p.line_segment([pt(c, s, -0.34, -0.26), pt(c, s, 0.34, -0.26)], Stroke::new(w, col));
            pline(p, c, s, &[(-0.22, -0.26), (-0.18, 0.34), (0.18, 0.34), (0.22, -0.26)], w, col);
            pline(p, c, s, &[(-0.08, -0.26), (-0.06, -0.38), (0.06, -0.38), (0.08, -0.26)], w, col);
        }
        "check" => pline(p, c, s, &[(-0.34, 0.02), (-0.1, 0.28), (0.36, -0.26)], w + 0.4, col),
        "cursor" => poly(p, c, s, &[(-0.24, -0.34), (-0.24, 0.24), (-0.06, 0.1), (0.08, 0.36), (0.2, 0.3), (0.06, 0.05), (0.3, 0.02)], col),
        "keyboard" => {
            rrect(p, c, s, 0.8, 0.52, w, col);
            for x in [-0.24, -0.08, 0.08, 0.24] {
                p.circle_filled(pt(c, s, x, -0.08), w * 0.75, col);
            }
            p.line_segment([pt(c, s, -0.14, 0.12), pt(c, s, 0.14, 0.12)], Stroke::new(w, col));
        }
        "touchpad" => {
            rrect(p, c, s, 0.56, 0.8, w, col);
            p.line_segment([pt(c, s, -0.28, 0.14), pt(c, s, 0.28, 0.14)], Stroke::new(w * 0.8, col));
        }
        "apps" => {
            for (x, y) in [(-0.24, -0.24), (0.24, -0.24), (-0.24, 0.24), (0.24, 0.24)] {
                let r = Rect::from_center_size(pt(c, s, x, y), vec2(s * 0.24, s * 0.24));
                p.rect_filled(r, CornerRadius::same(2), col);
            }
        }
        "bolt" => poly(p, c, s, &[(0.1, -0.4), (-0.24, 0.06), (-0.02, 0.06), (-0.1, 0.4), (0.24, -0.08), (0.02, -0.08)], col),
        "tv" => {
            rrect(p, c, s, 0.84, 0.56, w, col);
            p.line_segment([pt(c, s, -0.14, 0.4), pt(c, s, 0.14, 0.4)], Stroke::new(w, col));
            p.line_segment([pt(c, s, 0.0, 0.26), pt(c, s, 0.0, 0.4)], Stroke::new(w, col));
        }
        "sliders" => {
            for (y, x) in [(-0.2, -0.12), (0.0, 0.14), (0.2, -0.04)] {
                p.line_segment([pt(c, s, -0.34, y), pt(c, s, 0.34, y)], Stroke::new(w, col));
                p.circle_filled(pt(c, s, x, y), w * 1.6, col);
            }
        }
        "volume" => {
            poly(p, c, s, &[(-0.36, -0.12), (-0.2, -0.12), (0.02, -0.3), (0.02, 0.3), (-0.2, 0.12), (-0.36, 0.12)], col);
            arc(p, c, s * 0.2, -0.7, 0.7, w, col);
            arc(p, c, s * 0.34, -0.7, 0.7, w, col);
        }
        "mute" => {
            poly(p, c, s, &[(-0.36, -0.12), (-0.2, -0.12), (0.02, -0.3), (0.02, 0.3), (-0.2, 0.12), (-0.36, 0.12)], col);
            p.line_segment([pt(c, s, 0.14, -0.14), pt(c, s, 0.38, 0.14)], Stroke::new(w, col));
            p.line_segment([pt(c, s, 0.38, -0.14), pt(c, s, 0.14, 0.14)], Stroke::new(w, col));
        }
        "remote" => {
            rrect(p, c, s, 0.44, 0.86, w, col);
            p.circle_filled(pt(c, s, 0.0, -0.2), w * 1.1, col);
            p.circle_filled(pt(c, s, 0.0, 0.06), w * 0.85, col);
            p.circle_filled(pt(c, s, 0.0, 0.26), w * 0.85, col);
        }
        "send" => poly(p, c, s, &[(0.38, 0.0), (-0.3, -0.3), (-0.12, 0.0), (-0.3, 0.3)], col),
        "enter" => {
            pline(p, c, s, &[(0.24, -0.26), (0.24, 0.06), (-0.22, 0.06)], w, col);
            pline(p, c, s, &[(-0.06, -0.1), (-0.24, 0.06), (-0.06, 0.22)], w, col);
        }
        "backspace" => {
            pline(p, c, s, &[(-0.4, 0.0), (-0.18, -0.26), (0.36, -0.26), (0.36, 0.26), (-0.18, 0.26), (-0.4, 0.0)], w, col);
            p.line_segment([pt(c, s, -0.02, -0.1), pt(c, s, 0.18, 0.1)], Stroke::new(w, col));
            p.line_segment([pt(c, s, 0.18, -0.1), pt(c, s, -0.02, 0.1)], Stroke::new(w, col));
        }
        "wifi" => {
            for (r, a) in [(0.36, 1.05), (0.24, 1.05)] {
                arc(p, c + vec2(0.0, s * 0.2), s * r, -std::f32::consts::FRAC_PI_2 - a, -std::f32::consts::FRAC_PI_2 + a, w, col);
            }
            p.circle_filled(pt(c, s, 0.0, 0.24), w * 1.2, col);
        }
        "link" => {
            p.circle_stroke(pt(c, s, -0.16, 0.0), s * 0.2, Stroke::new(w, col));
            p.circle_stroke(pt(c, s, 0.16, 0.0), s * 0.2, Stroke::new(w, col));
            p.line_segment([pt(c, s, -0.04, 0.0), pt(c, s, 0.04, 0.0)], Stroke::new(w, col));
        }
        "palette" => {
            p.circle_stroke(c, s * 0.34, Stroke::new(w, col));
            for (x, y) in [(-0.14, -0.1), (0.06, -0.18), (0.16, 0.02), (-0.04, 0.14)] {
                p.circle_filled(pt(c, s, x, y), w * 1.1, col);
            }
        }
        _ => {
            p.circle_stroke(c, s * 0.3, Stroke::new(w, col));
        }
    }
}

pub fn draw_logo(p: &Painter, c: Pos2, tile: Color32, glyph: Color32) {
    let r = Rect::from_center_size(c, vec2(34.0, 34.0));
    p.rect_filled(r, CornerRadius::same(9), tile);
    let outline = Rect::from_center_size(c + vec2(0.0, -1.5), vec2(19.0, 13.0));
    p.rect_stroke(outline, CornerRadius::same(3), Stroke::new(1.7, glyph), StrokeKind::Inside);
    p.line_segment([c + vec2(-4.5, 6.5), c + vec2(4.5, 6.5)], Stroke::new(1.7, glyph));
    p.circle_filled(c + vec2(0.0, -1.5), 2.0, glyph);
}

// ---------- widgets ----------

pub fn paint_chip(p: &Painter, rect: Rect, resp: &Response, label: &str, color: Color32, enabled: bool) {
    let pal = c();
    let hov = enabled && resp.hovered();
    let cr = CornerRadius::same(6);
    p.rect_filled(rect, cr, if hov { pal.hover } else { pal.field });
    p.rect_stroke(
        rect,
        cr,
        Stroke::new(1.0, if hov { pal.line_strong } else { pal.line }),
        StrokeKind::Inside,
    );
    p.circle_filled(pos2(rect.left() + 15.0, rect.center().y), 4.5, color);
    p.text(
        pos2(rect.left() + 27.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        bold(12.0),
        if enabled { pal.text } else { pal.dim },
    );
}

/// Circular directional pad. Returns a button name when clicked.
pub fn dpad(ui: &mut Ui, rect: Rect, id: &str, enabled: bool) -> Option<&'static str> {
    let pal = c();
    let resp = ui.interact(rect, Id::new(("dpad", id)), Sense::click());
    let c = rect.center();
    let r = rect.width() / 2.0;
    let p = ui.painter().clone();

    // Outer housing with a soft drop shadow and a machined groove.
    p.circle_filled(c + vec2(0.0, 4.0), r, mix(pal.field, Color32::BLACK, 0.4));
    p.circle_filled(c, r - 1.0, mix(pal.field, pal.panel, 0.35));
    p.circle_stroke(c, r - 1.5, Stroke::new(1.5, pal.line_strong));
    p.circle_stroke(c, r * 0.80, Stroke::new(1.0, mix(pal.line, pal.field, 0.35)));

    let hover_zone = if enabled {
        resp.hover_pos().filter(|_| resp.hovered()).and_then(|pos| {
            let v = pos - c;
            let d = v.length();
            if d < r * 0.37 {
                Some("Ok")
            } else if d <= r {
                Some(zone_name(v))
            } else {
                None
            }
        })
    } else {
        None
    };

    if let Some(z) = hover_zone {
        if z != "Ok" {
            let ang = match z {
                "Up" => -std::f32::consts::FRAC_PI_2,
                "Right" => 0.0,
                "Down" => std::f32::consts::FRAC_PI_2,
                _ => std::f32::consts::PI,
            };
            let a0 = ang - 0.44;
            let a1 = ang + 0.44;
            let mut pts = Vec::new();
            for i in 0..=9 {
                let a = a0 + (a1 - a0) * i as f32 / 9.0;
                pts.push(c + vec2(a.cos(), a.sin()) * (r - 5.0));
            }
            for i in (0..=9).rev() {
                let a = a0 + (a1 - a0) * i as f32 / 9.0;
                pts.push(c + vec2(a.cos(), a.sin()) * (r * 0.42));
            }
            p.add(Shape::convex_polygon(pts, mix(pal.hover, pal.accent, 0.16), Stroke::NONE));
        }
    }

    let q = r * 0.18;
    let arrow = |name: &str, off: Vec2, tri: [(f32, f32); 3]| {
        let active = hover_zone == Some(name);
        let col = if !enabled {
            mix(pal.dim, pal.field, 0.35)
        } else if active {
            pal.accent
        } else {
            pal.muted
        };
        let cc = c + off;
        let v: Vec<Pos2> = tri.iter().map(|(x, y)| cc + vec2(*x, *y)).collect();
        // Pastel: panah bersudut bulat, bukan segitiga tajam.
        if is_pastel() {
            rounded_poly(&p, &v, q * 0.3, col);
        } else {
            p.add(Shape::convex_polygon(v, col, Stroke::NONE));
        }
    };
    let o = r * 0.65;
    arrow("Up", vec2(0.0, -o), [(0.0, -q * 0.85), (q, q * 0.65), (-q, q * 0.65)]);
    arrow("Down", vec2(0.0, o), [(0.0, q * 0.85), (q, -q * 0.65), (-q, -q * 0.65)]);
    arrow("Left", vec2(-o, 0.0), [(-q * 0.85, 0.0), (q * 0.65, -q), (q * 0.65, q)]);
    arrow("Right", vec2(o, 0.0), [(q * 0.85, 0.0), (-q * 0.65, -q), (-q * 0.65, q)]);

    let ok_r = r * 0.33;
    let ok_hover = hover_zone == Some("Ok");
    let ok_down = ok_hover && resp.is_pointer_button_down_on();
    if enabled {
        p.circle_filled(c + vec2(0.0, 2.0), ok_r + 2.0, mix(pal.field, Color32::BLACK, 0.35));
        p.circle_stroke(c, ok_r + 3.0, Stroke::new(1.0, pal.line_strong));
    }
    let ok_bg = if !enabled {
        pal.hover
    } else if ok_down {
        darken(pal.accent, 0.12)
    } else if ok_hover {
        pal.accent_hover
    } else {
        pal.accent
    };
    p.circle_filled(c, ok_r, ok_bg);
    p.circle_stroke(c, ok_r, Stroke::new(1.0, if enabled { lighten(ok_bg, 0.16) } else { pal.line }));
    p.text(
        c,
        Align2::CENTER_CENTER,
        tr("OK"),
        bold(r * 0.17),
        if enabled { pal.on_accent } else { pal.dim },
    );

    if enabled && resp.clicked() {
        let pos = resp.interact_pointer_pos().unwrap_or(c);
        let v = pos - c;
        let d = v.length();
        if d <= r * 0.37 {
            return Some("Ok");
        } else if d <= r {
            return Some(zone_name(v));
        }
    }
    None
}

fn zone_name(v: Vec2) -> &'static str {
    let ang = v.y.atan2(v.x);
    if ang > -std::f32::consts::FRAC_PI_4 && ang <= std::f32::consts::FRAC_PI_4 {
        "Right"
    } else if ang > std::f32::consts::FRAC_PI_4 && ang <= 3.0 * std::f32::consts::FRAC_PI_4 {
        "Down"
    } else if ang > -3.0 * std::f32::consts::FRAC_PI_4 && ang <= -std::f32::consts::FRAC_PI_4 {
        "Up"
    } else {
        "Left"
    }
}

/// Colour for an app's monogram tile, derived from its id so it stays stable.
pub fn app_color(id: &str) -> Color32 {
    let pal = c();
    let palette = [
        rgb(0xC46F52),
        rgb(0xCB9240),
        rgb(0x719B51),
        rgb(0x46959A),
        rgb(0x5484BC),
        rgb(0x8470B8),
        rgb(0xB86891),
        rgb(0xB35A5A),
    ];
    let mut h: u32 = 2166136261;
    for b in id.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    mix(palette[(h as usize) % palette.len()], pal.panel, 0.08)
}
