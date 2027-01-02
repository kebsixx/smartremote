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
    // Material Symbols Rounded subset (44 glyph yang dipakai), embedded
    // supaya ikon selalu tersedia di semua platform. Lisensi: Apache 2.0,
    // lihat assets/material-symbols-rounded-LICENSE.txt.
    fonts.font_data.insert(
        "material_symbols".to_string(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/material-symbols-rounded.ttf"
        ))),
    );
    fonts
        .families
        .insert(FontFamily::Name("material".into()), vec!["material_symbols".to_string()]);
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
    let frame = egui::Frame::new()
        .fill(p.panel)
        .corner_radius(CornerRadius::same(if cfg!(target_os = "android") {
            16
        } else if is_pastel() {
            14
        } else {
            10
        }))
        .inner_margin(egui::Margin::symmetric(14, 12));
    // Android: kartu M3 filled polos (tanpa garis+shadow) supaya tidak terlihat seperti kotak bertumpuk.
    #[cfg(not(target_os = "android"))]
    let frame = frame.stroke(Stroke::new(1.0, p.line)).shadow(panel_shadow());
    frame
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
    // Android: margin vertikal besar supaya tinggi field ≈48dp, sejajar
    // dengan tombol btn() di baris yang sama dan jadi target sentuh.
    let my = if cfg!(target_os = "android") { 15 } else { 7 };
    egui::Frame::new()
        .fill(p.field)
        .corner_radius(CornerRadius::same(7))
        .stroke(Stroke::new(1.0, p.line))
        .inner_margin(egui::Margin::symmetric(10, my))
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
    /// M3 filled tonal: primary-container (`accent_soft`), untuk aksi sekunder & segmen terpilih.
    Tonal,
    Ghost,
}

pub fn btn(ui: &mut Ui, size: Vec2, label: &str, icon: Option<&str>, kind: Kind) -> Response {
    // Target sentuh Android minimum 48dp; tombol ikon saja dibuat persegi.
    #[cfg(target_os = "android")]
    let size = if label.is_empty() {
        vec2(size.x.max(48.0), size.y.max(48.0))
    } else {
        vec2(size.x, size.y.max(48.0))
    };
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
    #[cfg(target_os = "android")]
    let size = if label.is_empty() {
        vec2(size.x.max(48.0), size.y.max(48.0))
    } else {
        vec2(size.x, size.y.max(48.0))
    };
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
    let icon_only = icon.is_some() && label.is_empty();
    let hov = enabled && resp.hovered();
    let down = enabled && resp.is_pointer_button_down_on();
    let (bg, fg, border) = match kind {
        Kind::Key => (pal.field, pal.text, Some(pal.line)),
        Kind::Soft => (Color32::TRANSPARENT, pal.muted, Some(pal.line)),
        Kind::Accent => (pal.accent, pal.on_accent, None),
        Kind::Tonal => (pal.accent_soft, pal.text, None),
        Kind::Ghost => (Color32::TRANSPARENT, pal.muted, None),
    };
    let bg = if !enabled {
        if kind == Kind::Accent || kind == Kind::Key || kind == Kind::Tonal {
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
            Kind::Tonal => mix(bg, pal.hover, 0.5),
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
    // Umpan balik tekan di layar sentuh: menyusut sesaat, tanpa animasi —
    // tombol remote ditekan terus-menerus, respons harus instan.
    let rect = if down && cfg!(target_os = "android") {
        Rect::from_center_size(rect.center(), rect.size() * 0.97)
    } else {
        rect
    };
    // M3: tombol filled/tonal dan tombol ikon berbentuk pill/lingkaran di Android.
    let cr = if cfg!(target_os = "android") && (icon_only || matches!(kind, Kind::Accent | Kind::Tonal)) {
        CornerRadius::same((rect.height() / 2.0) as u8)
    } else if is_pastel() {
        CornerRadius::same((rect.height() / 2.0) as u8)
    } else {
        CornerRadius::same(7)
    };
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
    // Tinggi area sentuh 48dp di Android; trek tetap di tengah.
    let h = if cfg!(target_os = "android") { 48.0 } else { 26.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, h), if enabled { Sense::click_and_drag() } else { Sense::hover() });
    let p = ui.painter();
    // Sisakan ruang sebesar jari-jari knob di kiri/kanan trek supaya
    // bulatan tidak menempel tombol minus/plus saat nilai 0 atau 100.
    let knob_r = 10.0;
    let track = Rect::from_min_max(
        pos2(rect.left() + knob_r, rect.center().y - 2.0),
        pos2(rect.right() - knob_r, rect.center().y + 2.0),
    );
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
    p.circle_filled(kc, knob_r, pal.accent_soft);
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

// Ikon dari Material Symbols Rounded (subset di
// assets/material-symbols-rounded.ttf), digambar sebagai glyph font
// family "material". Nama internal lama tetap dipakai pemanggil.
pub fn draw_icon(p: &Painter, name: &str, c: Pos2, s: f32, col: Color32) {
    let ch = match name {
        "apps" => '\u{E5C3}',
        "back" => '\u{E15E}',
        "backspace" => '\u{E14A}',
        "bolt" => '\u{EA0B}',
        "check" => '\u{E5CA}',
        "chev_down" => '\u{E5CF}',
        "chev_left" => '\u{E408}',
        "chev_right" => '\u{E409}',
        "chev_up" => '\u{E5CE}',
        "cursor" => '\u{F718}',
        "down" => '\u{E313}',
        "dpad" => '\u{E074}',
        "enter" => '\u{E31B}',
        "exit" => '\u{E14C}',
        "ff" => '\u{E01F}',
        "home" => '\u{E88A}',
        "info" => '\u{E88E}',
        "keyboard" => '\u{E312}',
        "left" => '\u{E314}',
        "link" => '\u{E157}',
        "list" => '\u{E896}',
        "macro" => '\u{E05F}',
        "minus" => '\u{E15B}',
        "mute" => '\u{E04F}',
        "palette" => '\u{E3B7}',
        "pause" => '\u{E034}',
        "play" => '\u{E037}',
        "plus" => '\u{E145}',
        "power" => '\u{E8AC}',
        "refresh" => '\u{E5D5}',
        "remote" => '\u{E83E}',
        "ir" => '\u{E51E}',
        "rew" => '\u{E020}',
        "right" => '\u{E315}',
        "search" => '\u{E8B6}',
        "send" => '\u{E163}',
        "sliders" => '\u{E429}',
        "star" => '\u{E838}',
        "star_fill" => '\u{E838}',
        "stop" => '\u{E047}',
        "touchpad" => '\u{F4C7}',
        "trash" => '\u{E872}',
        "tv" => '\u{E333}',
        "up" => '\u{E316}',
        "volume" => '\u{E050}',
        "wifi" => '\u{E63E}',
        "x" => '\u{E14C}',
        _ => return,
    };
    let galley = p.layout_no_wrap(ch.to_string(), FontId::new(s * 1.15, FontFamily::Name("material".into())), col);
    p.galley(c - galley.size() / 2.0, galley, col);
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

/// Directional pad with four rounded keys around a round OK button.
/// Returns a button name when clicked.
pub fn dpad(ui: &mut Ui, rect: Rect, id: &str, enabled: bool) -> Option<&'static str> {
    let pal = c();
    let resp = ui.interact(rect, Id::new(("dpad", id)), Sense::click());
    let c = rect.center();
    let r = rect.width() / 2.0;
    let p = ui.painter().clone();

    let o = r * 0.64;
    let k = r * 0.30;
    let ok_r = r * 0.30;
    let keys: [(&'static str, Vec2); 4] = [
        ("Up", vec2(0.0, -o)),
        ("Down", vec2(0.0, o)),
        ("Left", vec2(-o, 0.0)),
        ("Right", vec2(o, 0.0)),
    ];
    let zone_at = |pos: Pos2| -> Option<&'static str> {
        if Rect::from_center_size(c, vec2(ok_r * 2.0, ok_r * 2.0)).contains(pos) {
            return Some("Ok");
        }
        for (name, off) in keys {
            if Rect::from_center_size(c + off, vec2(k * 2.0, k * 2.0)).contains(pos) {
                return Some(name);
            }
        }
        None
    };
    let hover_zone = if enabled {
        resp.hover_pos().filter(|_| resp.hovered()).and_then(zone_at)
    } else {
        None
    };

    let cr = CornerRadius::same((k * 0.45) as u8);
    let a = k * 0.24;
    let b = k * 0.25;
    let w = k * 0.18;
    for (name, off) in keys {
        let kr = Rect::from_center_size(c + off, vec2(k * 2.0, k * 2.0)).intersect(rect);
        let active = hover_zone == Some(name);
        let col = if !enabled {
            mix(pal.dim, pal.field, 0.35)
        } else if active {
            pal.accent
        } else {
            pal.muted
        };
        let bg = if !enabled {
            mix(pal.panel, pal.field, 0.45)
        } else if active {
            mix(pal.field, pal.accent, 0.18)
        } else {
            pal.field
        };
        let border = if active { pal.accent } else { pal.line };
        p.rect_filled(kr.translate(vec2(0.0, 2.0)), cr, mix(pal.panel, Color32::BLACK, 0.25));
        p.rect_filled(kr, cr, bg);
        p.rect_stroke(kr, cr, Stroke::new(1.0, border), StrokeKind::Inside);

        let pts: [(f32, f32); 3] = match name {
            "Up" => [(-a, b), (0.0, -b), (a, b)],
            "Down" => [(-a, -b), (0.0, b), (a, -b)],
            "Left" => [(b, a), (-b, 0.0), (b, -a)],
            _ => [(-b, -a), (b, 0.0), (-b, a)],
        };
        let mut v: Vec<Pos2> = Vec::with_capacity(3);
        for (x, y) in pts {
            v.push(kr.center() + vec2(x, y));
        }
        p.add(Shape::line(v.clone(), Stroke::new(w, col)));
        for q in &v {
            p.circle_filled(*q, w / 2.0, col);
        }
    }

    let ok_hover = hover_zone == Some("Ok");
    let ok_down = ok_hover && resp.is_pointer_button_down_on();
    let ok_rect = Rect::from_center_size(c, vec2(ok_r * 2.0, ok_r * 2.0));
    let ok_cr = CornerRadius::same((ok_r * 0.72) as u8);
    if enabled {
        p.rect_filled(ok_rect.translate(vec2(0.0, 2.0)), ok_cr, mix(pal.panel, Color32::BLACK, 0.25));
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
    p.rect_filled(ok_rect, ok_cr, ok_bg);
    p.rect_stroke(ok_rect, ok_cr, Stroke::new(1.0, if enabled { lighten(ok_bg, 0.16) } else { pal.line }), StrokeKind::Inside);
    p.text(
        c,
        Align2::CENTER_CENTER,
        tr("OK"),
        bold(r * 0.17),
        if enabled { pal.on_accent } else { pal.dim },
    );

    if enabled && resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            return zone_at(pos);
        }
    }
    None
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
