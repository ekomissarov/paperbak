use eframe::egui::*;
pub const INK: Color32 = Color32::from_rgb(27, 42, 53);
pub const SUB: Color32 = Color32::from_rgb(87, 106, 120);
pub const LINE: Color32 = Color32::from_rgb(215, 224, 228);
pub const ACC: Color32 = Color32::from_rgb(0, 111, 102);
pub const MINT: Color32 = Color32::from_rgb(221, 242, 237);
pub const PALE: Color32 = Color32::from_rgb(243, 247, 248);
pub const WHITE: Color32 = Color32::WHITE;
pub const WARN: Color32 = Color32::from_rgb(159, 76, 28);
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn label(ui: &Ui, x: f32, y: f32, s: impl ToString, size: f32, color: Color32) {
    ui.painter().text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        s.to_string(),
        FontId::proportional(size),
        color,
    );
}
pub fn center(ui: &Ui, r: Rect, s: impl ToString, size: f32, c: Color32) {
    let text = s.to_string();
    let width = ui
        .painter()
        .layout_no_wrap(text.clone(), FontId::proportional(size), c)
        .size()
        .x;
    let size = if width > r.width() - 8.0 && width > 0.0 {
        (size * (r.width() - 8.0) / width).max(10.0)
    } else {
        size
    };
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(size),
        c,
    );
}
pub fn fill(ui: &Ui, r: Rect, radius: u8, c: Color32) {
    ui.painter().rect_filled(r, radius, c);
}
pub fn border(ui: &Ui, r: Rect, radius: u8, c: Color32) {
    ui.painter()
        .rect_stroke(r, radius, (1., c), StrokeKind::Inside);
}
pub fn line(ui: &Ui, a: Pos2, b: Pos2, c: Color32, w: f32) {
    ui.painter().line_segment([a, b], (w, c));
}
pub fn hit(ui: &mut Ui, r: Rect) -> Response {
    let id = ui.make_persistent_id((r.left() as i32, r.top() as i32));
    ui.interact(r, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
pub fn button(ui: &mut Ui, r: Rect, s: &str, primary: bool, enabled: bool) -> bool {
    let resp = enabled.then(|| hit(ui, r));
    let hovered = resp.as_ref().is_some_and(|v| v.hovered() || v.has_focus());
    let bg = if !enabled {
        if primary {
            Color32::from_rgb(197, 211, 213)
        } else {
            PALE
        }
    } else if primary {
        if hovered {
            Color32::from_rgb(0, 88, 83)
        } else {
            ACC
        }
    } else if hovered {
        MINT
    } else {
        WHITE
    };
    fill(ui, r, 9, bg);
    if !primary {
        border(ui, r, 9, if hovered { ACC } else { LINE });
    }
    center(
        ui,
        r,
        s,
        14.,
        if primary {
            WHITE
        } else if !enabled {
            SUB
        } else {
            INK
        },
    );
    resp.is_some_and(|v| v.clicked())
}
pub fn segments(ui: &mut Ui, r: Rect, names: &[&str], selected: &mut usize) {
    fill(ui, r, 9, PALE);
    let w = (r.width() - 6.) / names.len() as f32;
    for (i, name) in names.iter().enumerate() {
        let b = rect(
            r.left() + 3. + w * i as f32,
            r.top() + 3.,
            w,
            r.height() - 6.,
        );
        let action = hit(ui, b);
        if action.clicked() {
            *selected = i;
        }
        if *selected == i {
            fill(ui, b, 7, WHITE);
            border(ui, b, 7, LINE);
        } else if action.hovered() {
            fill(ui, b, 7, MINT);
        }
        center(ui, b, name, 14., if *selected == i { ACC } else { SUB });
    }
}
pub fn toggle(ui: &mut Ui, x: f32, y: f32, value: &mut bool) {
    let r = rect(x, y - 11., 38., 22.);
    if hit(ui, r).clicked() {
        *value = !*value;
    }
    fill(
        ui,
        r,
        11,
        if *value { ACC } else { Color32::from_gray(175) },
    );
    ui.painter()
        .circle_filled(pos2(x + if *value { 27. } else { 11. }, y), 8., WHITE);
}
pub fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.into();
    }
    format!(
        "{}…{}",
        s.chars().take(n - 9).collect::<String>(),
        s.chars()
            .rev()
            .take(8)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<String>()
    )
}
pub fn kb(n: usize) -> String {
    let number = format!("{:.3}", n as f64 / 1000.);
    let number = number.trim_end_matches('0').trim_end_matches('.');
    tr!("unit.kb", number.replace('.', tr!("unit.decimal")))
}
pub fn bytes(n: usize) -> String {
    if n >= 1_000_000 {
        tr!("unit.mb", n as f64 / 1_000_000.)
    } else if n >= 1000 {
        kb(n)
    } else {
        tr!("unit.bytes", n)
    }
}
pub fn logo(ui: &Ui, x: f32, y: f32) {
    fill(ui, rect(x, y, 36., 36.), 10, ACC);
    for (j, row) in ["11111", "10001", "11111", "10010", "10101"]
        .iter()
        .enumerate()
    {
        for (i, b) in row.bytes().enumerate() {
            if b == b'1' {
                fill(
                    ui,
                    rect(x + 7. + i as f32 * 4.6, y + 7. + j as f32 * 4.6, 3.8, 3.8),
                    1,
                    WHITE,
                );
            }
        }
    }
}
pub fn icon(ui: &Ui, x: f32, y: f32, kind: usize, c: Color32) {
    let p = |a: f32, b: f32| pos2(x + a, y + b);
    let l = |i, j, k, m| line(ui, p(i, j), p(k, m), c, 1.7);
    if kind <= 1 {
        let (a, b, d) = if kind == 0 {
            (13., 2., 7.)
        } else {
            (2., 13., 8.)
        };
        l(10., a, 10., b);
        l(5., d, 10., b);
        l(10., b, 15., d);
        l(2., 12., 2., 18.);
        l(2., 18., 18., 18.);
        l(18., 18., 18., 12.);
    } else if kind == 2 {
        for (i, j) in [(1., 1.), (12., 1.), (1., 12.), (12., 12.)] {
            border(ui, rect(x + i, y + j, 7., 7.), 2, c);
        }
    } else {
        ui.painter().circle_stroke(p(10., 10.), 9., (1.4, c));
        center(ui, rect(x, y, 20., 20.), "?", 15., c);
    }
}
pub fn dropzone(ui: &mut Ui, r: Rect, main: &str, sub: &str, hover: bool) -> bool {
    let action = hit(ui, r);
    let on = hover || action.hovered();
    fill(
        ui,
        r,
        12,
        if on {
            MINT
        } else {
            Color32::from_rgb(244, 250, 248)
        },
    );
    border(
        ui,
        r,
        12,
        if on {
            ACC
        } else {
            Color32::from_rgb(168, 208, 199)
        },
    );
    let x = r.center().x;
    let y = r.center().y;
    ui.painter().circle_filled(pos2(x, y - 27.), 18., MINT);
    icon(ui, x - 10., y - 37., 0, ACC);
    center(ui, r.translate(vec2(0., 9.)), main, 16., ACC);
    center(ui, r.translate(vec2(0., 32.)), sub, 13., SUB);
    action.clicked()
}
pub fn backdrop(ui: &Ui, r: Rect) {
    fill(ui, r, 14, Color32::from_rgb(237, 243, 244));
    for i in 1..(r.width() / 18.) as i32 {
        for j in 1..(r.height() / 18.) as i32 {
            ui.painter().circle_filled(
                r.min + vec2(i as f32 * 18., j as f32 * 18.),
                0.85,
                Color32::from_rgb(206, 219, 221),
            );
        }
    }
}
pub fn sheet(ui: &Ui, r: Rect, texture: Option<&TextureHandle>, simple: bool) {
    let w = (r.width() - 60.).min((r.height() - 64.) / 1.414);
    let paper = Rect::from_center_size(r.center(), vec2(w, w * 1.414));
    for (dy, spread, alpha) in [(7., 9., 4), (5., 5., 6), (2., 2., 10)] {
        fill(
            ui,
            paper.translate(vec2(0., dy)).expand(spread),
            6,
            Color32::from_black_alpha(alpha),
        );
    }
    fill(ui, paper, 2, WHITE);
    border(ui, paper, 2, LINE);
    if let Some(tex) = texture {
        ui.painter()
            .image(tex.id(), paper.shrink(1.), rect(0., 0., 1., 1.), WHITE);
        return;
    }
    let x = paper.left();
    let y = paper.top();
    let c = Color32::from_rgb(117, 147, 149);
    let area = paper.shrink(w * 0.07);
    for (i, p) in [
        area.left_top(),
        area.right_top(),
        area.left_bottom(),
        area.right_bottom(),
    ]
    .iter()
    .enumerate()
    {
        let q = Rect::from_center_size(*p, Vec2::splat(w * 0.039));
        if i == 0 {
            fill(ui, q, 1, ACC)
        } else {
            border(ui, q, 1, c);
            fill(ui, q.shrink(w * 0.012), 1, c)
        }
    }
    for t in [0.065, 1.34] {
        for i in 0..44 {
            let h = if i % 5 == 0 { 0.018 } else { 0.011 };
            fill(
                ui,
                rect(
                    x + w * (0.2 + i as f32 * 0.014),
                    y + w * t,
                    w * 0.009,
                    w * h,
                ),
                0,
                c,
            );
        }
    }
    let cols = if simple { 45 } else { 68 };
    let size = w * 0.86 / cols as f32;
    let mut v = 4029u32;
    for j in 0..(cols * 137 / 100) {
        for i in 0..cols {
            v = v.wrapping_mul(1664525).wrapping_add(1013904223);
            if v >> 31 == 1 && (!simple || i % 9 != 8 && j % 2 == 0) {
                fill(
                    ui,
                    rect(
                        area.left() + size * i as f32,
                        y + w * 0.119 + size * j as f32,
                        size * 0.84,
                        size * 0.84,
                    ),
                    0,
                    c,
                );
            }
        }
    }
}

// TextEdit masks the display but its default undo stack contains plain strings.
// Give each session its own id and discard undo/redo after every widget pass.
pub fn password_field<'a>(
    password: &'a mut String,
    session: u64,
    role: &'static str,
    hint: &'a str,
    width: f32,
) -> impl Widget + 'a {
    move |ui: &mut Ui| {
        let id = ui.make_persistent_id((role, session));
        let mut out = TextEdit::singleline(password)
            .id(id)
            .password(true)
            .hint_text(hint)
            .desired_width(width)
            .show(ui);
        out.state.clear_undoer();
        out.state.store(ui.ctx(), id);
        out.response.response
    }
}
