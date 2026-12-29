#[macro_use]
mod language;
mod create;
mod design;
mod preview;
mod restore;

use design::*;
use eframe::egui::*;
use paperbak_core as core;
use rfd::FileDialog;
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, mpsc},
};

type JobResult = core::Result<Event>;
enum Event {
    Input(Arc<core::Prepared>),
    Pdf(Arc<core::Document>, ColorImage),
    Page(usize, ColorImage),
    Pages(usize, preview::Worker),
    Recovered(Arc<core::Recovered>),
    Scan(usize, std::result::Result<Arc<core::ScanInfo>, String>),
    Saved(String, PathBuf),
    Report(Vec<core::Measurement>, PathBuf),
}
struct Task {
    scanning: bool,
    cancel: bool,
    title: String,
    rx: mpsc::Receiver<std::result::Result<Event, String>>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Settings {
    mode: usize,
    density: usize,
    ecc: usize,
    auto: bool,
    extra: u8,
    encrypt: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: 0,
            density: 1,
            ecc: 1,
            auto: true,
            extra: 1,
            encrypt: true,
        }
    }
}
impl Settings {
    fn simple(self) -> bool {
        self.mode == 1
    }
    fn module(self) -> usize {
        if self.simple() {
            7 - self.density
        } else {
            4 + self.density
        }
    }
    fn parity(self) -> usize {
        if self.simple() {
            32
        } else {
            [16, 32, 64][self.ecc]
        }
    }
    fn extra(self) -> Option<u8> {
        (!self.auto).then_some(self.extra)
    }
    fn encrypted(self) -> bool {
        self.encrypt && !self.simple()
    }
}
#[derive(Default)]
struct Draft {
    path: Option<PathBuf>,
    data: Option<Arc<core::Prepared>>,
    settings: Settings,
    pdf: Option<Arc<core::Document>>,
    page: usize,
    texture: Option<TextureHandle>,
    zoom: bool,
}
#[derive(Default)]
struct Secret {
    own: usize,
    words: u8,
    first: core::Password,
    confirm: core::Password,
    err: String,
}
struct Scan {
    source: restore::Source,
    result: Option<std::result::Result<Arc<core::ScanInfo>, String>>,
    hint: usize,
}
#[derive(Default)]
struct App {
    tab: usize,
    draft: Draft,
    scans: Vec<Scan>,
    recovered: Option<Arc<core::Recovered>>,
    attempted: bool,
    secret: Option<Secret>,
    password: core::Password,
    session: u64,
    last_activity: Option<std::time::Instant>,
    task: Option<Task>,
    message: Option<(String, bool)>,
    last_path: Option<PathBuf>,
    report: Vec<core::Measurement>,
    hover: bool,
}
fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
// winit 0.30 only delivers file drops on X11 and macOS.
fn uses_wayland() -> bool {
    cfg!(target_os = "linux")
        && ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"]
            .iter()
            .any(|key| std::env::var_os(key).is_some_and(|v| !v.is_empty()))
}
fn open(path: &Path) {
    #[cfg(target_os = "macos")]
    let opener = "/usr/bin/open";
    #[cfg(target_os = "linux")]
    let opener = "/usr/bin/xdg-open";
    if let Ok(absolute) = std::path::absolute(path) {
        let _ = Command::new(opener).arg(absolute).spawn();
    }
}
fn readable(s: &str) -> String {
    for (k, v) in [
        ("original differs", tr!("error.original_differs")),
        ("missing data pages", tr!("error.missing_sheets")),
        ("invalid file name", tr!("error.invalid_name")),
        ("Файл превышает лимит", tr!("error.file_too_large")),
        ("expected a full scan", tr!("error.scan_dimensions")),
        ("payload hash mismatch", tr!("error.archive_hash")),
        ("conflicting headers", tr!("error.conflicting_headers")),
        ("No such file", tr!("error.not_found")),
        ("bad page", tr!("error.page_read")),
        ("--page conflicts", tr!("error.page_conflict")),
        ("--page exceeds", tr!("error.page_range")),
        ("Unsupported", tr!("error.unsupported")),
        ("incorrect password", tr!("error.password")),
        ("File exists", tr!("error.exists")),
        ("different archives", tr!("error.mixed_archives")),
        ("no valid archive headers", tr!("error.no_headers")),
        ("missing corner", tr!("error.corners")),
        ("headers unreadable", tr!("error.header")),
        ("incomplete recovery", tr!("error.partial")),
        ("maximum is 255", tr!("error.sheet_limit")),
        ("Permission denied", tr!("error.permission")),
        ("unknown calibration", tr!("error.calibration")),
        ("insufficient contrast", tr!("error.contrast")),
    ] {
        if s.contains(k) {
            return v.into();
        }
    }
    s.to_string()
}
fn interface_fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let name = "Noto Sans SC";
    fonts.font_data.insert(
        name.into(),
        FontData::from_static(include_bytes!("../fonts/NotoSansSC-GB2312.ttf")).into(),
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.get_mut(&family).unwrap().push(name.into());
    }
    fonts
}

fn main() -> eframe::Result {
    language::load();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("PaperBak")
            .with_inner_size([1140., 770.])
            .with_min_inner_size([1050., 710.])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "PaperBak",
        options,
        Box::new(|cc| {
            let ctx = &cc.egui_ctx;
            ctx.set_fonts(interface_fonts());
            ctx.set_visuals(Visuals::light());
            ctx.global_style_mut(|s| {
                s.visuals.window_fill = WHITE;
                s.visuals.window_corner_radius = 16.into();
                s.visuals.selection.bg_fill = MINT;
                s.visuals.override_text_color = Some(INK);
                s.spacing.item_spacing = vec2(8., 10.);
                s.spacing.interact_size.y = 32.;
                s.text_styles
                    .insert(TextStyle::Body, FontId::proportional(15.));
                s.text_styles
                    .insert(TextStyle::Button, FontId::proportional(15.));
            });
            let mut args = std::env::args_os().skip(1);
            let mut app = App::default();
            if args.next().as_deref() == Some(std::ffi::OsStr::new("--input"))
                && let Some(path) = args.next()
            {
                app.choose(ctx, path.into());
            }
            Ok(Box::new(app))
        }),
    )
}
impl App {
    fn expire(&mut self, ctx: &Context) {
        use std::time::{Duration, Instant};
        let timeout = Duration::from_secs(300);
        let unlocked = self.recovered.is_some()
            && self.scans.iter().any(|s| {
                s.result
                    .as_ref()
                    .and_then(|r| r.as_ref().ok())
                    .is_some_and(|info| info.encrypted)
            });
        if !unlocked && self.password.is_empty() && self.secret.is_none() {
            self.last_activity = None;
            return;
        }
        let last = self.last_activity.get_or_insert_with(Instant::now);
        if last.elapsed() >= timeout {
            self.reset_recovery();
            self.secret = None;
            self.last_activity = None;
            self.clear();
            return;
        }

        ctx.request_repaint_after(timeout.saturating_sub(last.elapsed()));
    }
    fn clear(&mut self) {
        self.message = None;
        self.last_path = None;
    }
    fn error(&mut self, s: impl ToString) {
        if s.to_string().contains("large file: confirm unpacking") {
            self.message = Some((tr!("error.unpack_limit").into(), true));
            return;
        }
        self.message = Some((readable(&s.to_string()), true));
        self.last_path = None;
    }
    fn start(
        &mut self,
        ctx: &Context,
        title: impl ToString,
        job: impl FnOnce() -> JobResult + Send + 'static,
    ) {
        if self.task.is_some() {
            return;
        }
        self.clear();
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        self.task = Some(Task {
            scanning: false,
            cancel: false,
            title: title.to_string(),
            rx,
        });
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job))
                .map_err(|_| tr!("error.processing").to_string())
                .and_then(|r| r.map_err(|e| e.to_string()));
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    fn poll(&mut self, ctx: &Context) {
        let Some(t) = &self.task else { return };
        let scanning = t.scanning;
        let res = match t.rx.try_recv() {
            Ok(value) => value,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err(tr!("error.worker").into()),
        };
        if t.cancel {
            self.task = None;
            self.scans.retain(|s| s.result.is_some());
            for scan in &self.scans {
                scan.source.finish();
            }
            self.reset_recovery();
            self.clear();
            return;
        }
        self.task = None;
        match res {
            Err(s) if scanning => {
                if let Some(scan) = self.scans.iter_mut().find(|scan| scan.result.is_none()) {
                    scan.source.finish();
                    scan.result = Some(Err(s));
                }
                self.next_scan(ctx);
            }
            Err(s) => self.error(s),
            Ok(Event::Input(data)) => self.draft.data = Some(data),
            Ok(Event::Pdf(pdf, img)) => {
                self.draft.pdf = Some(pdf);
                self.preview(ctx, 1, img);
            }
            Ok(Event::Page(i, img)) => self.preview(ctx, i, img),
            Ok(Event::Recovered(file)) => {
                self.recovered = Some(file);
                self.last_activity = None;
            }
            Ok(Event::Pages(i, count)) => self.expand_pdf(ctx, i, count),
            Ok(Event::Scan(i, scan)) => {
                self.scans[i].result = Some(scan);
                self.next_scan(ctx);
            }
            Ok(Event::Saved(msg, path)) => {
                self.message = Some((msg, false));
                self.last_path = Some(path);
            }
            Ok(Event::Report(rows, path)) => {
                self.report = rows;
                self.message = Some((tr!("calibration.complete").into(), false));
                self.last_path = Some(path);
            }
        }
    }
    fn preview(&mut self, ctx: &Context, page: usize, img: ColorImage) {
        self.draft.page = page;
        self.draft.texture = Some(ctx.load_texture("sheet", img, TextureOptions::LINEAR));
    }
    fn title(&self, ui: &Ui, r: Rect, main: &str, sub: &str) {
        label(ui, r.left(), r.top() + 16., main, 27., INK);
        label(ui, r.left(), r.top() + 49., sub, 14., SUB);
    }
    fn nav(&mut self, ui: &mut Ui, h: f32) {
        fill(ui, rect(0., 0., 198., h), 0, PALE);
        line(ui, pos2(197., 0.), pos2(197., h), LINE, 1.);
        logo(ui, 21., 27.);
        let mut choice = language::current();
        let selector = rect(11., h - 62., 176., 38.);
        if language::NAMES.len() <= 2 {
            segments(ui, selector, language::NAMES, &mut choice);
        } else {
            ui.scope_builder(UiBuilder::new().max_rect(selector), |ui| {
                ComboBox::from_id_salt("language")
                    .width(selector.width())
                    .show_index(ui, &mut choice, language::NAMES.len(), |i| {
                        language::NAMES[i]
                    });
            });
        }
        if choice != language::current() {
            self.clear();
            if language::select(choice).is_err() {
                self.error(tr!("error.language_save"));
            }
            ui.ctx().request_repaint();
        }
        label(ui, 67., 45., "PaperBak", 22., INK);
        for (i, s) in [
            tr!("nav.save"),
            tr!("nav.restore"),
            tr!("nav.calibration"),
            tr!("nav.help"),
        ]
        .iter()
        .enumerate()
        {
            let y = if i == 3 {
                h - 114.
            } else {
                102. + i as f32 * 50.
            };
            let r = rect(12., y, 174., 42.);
            let action = hit(ui, r);
            if action.clicked() && self.tab != i {
                self.tab = i;
                self.clear();
                self.reset_recovery();
            }
            let c = if self.tab == i { ACC } else { SUB };
            if i == self.tab || action.hovered() {
                fill(ui, r, 9, if i == self.tab { MINT } else { WHITE });
            }
            icon(ui, 26., y + 11., i, c);
            label(ui, 58., y + 21., s, 15., c);
        }
    }
    fn footer(&mut self, ui: &mut Ui, r: Rect) {
        line(ui, r.left_top(), r.right_top(), LINE, 1.);
        if let Some(task) = &mut self.task {
            if task.scanning
                && button(
                    ui,
                    rect(r.right() - 130., r.top() + 8., 130., 34.),
                    tr!("common.cancel"),
                    false,
                    !task.cancel,
                )
            {
                task.cancel = true;
                task.title = tr!("task.stopping").into();
            }
            ui.put(
                rect(r.left(), r.top() + 14., 22., 22.),
                Spinner::new().color(ACC),
            );
            label(ui, r.left() + 32., r.top() + 25., &task.title, 14., ACC);
        } else if let Some((s, err)) = &self.message {
            label(
                ui,
                r.left(),
                r.top() + 25.,
                short(s, 86),
                14.,
                if *err { WARN } else { ACC },
            );
            if let Some(path) = &self.last_path
                && button(
                    ui,
                    rect(r.right() - 124., r.top() + 9., 124., 32.),
                    tr!("common.open"),
                    false,
                    true,
                )
            {
                open(path);
            }
        } else {
            label(ui, r.left(), r.top() + 25., tr!("nav.local"), 13., SUB);
            label(
                ui,
                r.right() - 118.,
                r.top() + 25.,
                concat!("PaperBak  ", env!("CARGO_PKG_VERSION")),
                13.,
                SUB,
            );
        }
    }
    fn calibration(&mut self, ui: &mut Ui, r: Rect) {
        self.title(ui, r, tr!("nav.calibration"), tr!("calibration.subtitle"));
        let x = r.left();
        let y = r.top() + 87.;
        let w = r.width();
        for (i, (title, desc, cta)) in [
            (
                tr!("calibration.print_step"),
                tr!("calibration.sample_description"),
                tr!("calibration.generate"),
            ),
            (
                tr!("calibration.scan_step"),
                tr!("calibration.scan_requirements"),
                tr!("calibration.choose_scan"),
            ),
        ]
        .iter()
        .enumerate()
        {
            let off = x + i as f32 * (w / 2. + 9.);
            let card = rect(off, y, w / 2. - 9., 168.);
            fill(ui, card, 12, PALE);
            label(ui, off + 22., y + 32., title, 19., INK);
            label(ui, off + 22., y + 65., desc, 14., SUB);
            if button(ui, rect(off + 22., y + 102., 185., 42.), cta, i == 1, true) {
                if i == 0 {
                    if let Some(dir) = FileDialog::new()
                        .set_title(tr!("calibration.destination"))
                        .pick_folder()
                    {
                        let path = unique(&dir, "PaperBak Calibration");
                        self.start(ui.ctx(), tr!("calibration.creating"), move || {
                            core::private_dir(&path)?;
                            core::generate(&path)?;
                            Ok(Event::Saved(
                                tr!("calibration.ready").into(),
                                path.join("calibration.pdf"),
                            ))
                        });
                    }
                } else if let Some(file) = scan_dialog().pick_file() {
                    self.analyze(ui.ctx(), file)
                }
            }
        }
        let y = y + 206.;
        label(ui, x, y, tr!("calibration.results"), 19., INK);
        if self.report.is_empty() {
            label(ui, x, y + 42., tr!("calibration.empty"), 15., SUB);
        } else {
            for (i, name) in [
                tr!("calibration.cell_size"),
                tr!("calibration.markers"),
                tr!("calibration.byte_errors"),
                tr!("calibration.max_errors"),
                tr!("calibration.correction"),
            ]
            .iter()
            .enumerate()
            {
                label(ui, x + i as f32 * w / 5., y + 43., name, 13., SUB);
            }
            for (i, row) in self.report.iter().enumerate() {
                let ty = y + 80. + i as f32 * 42.;
                line(ui, pos2(x, ty - 20.), pos2(r.right(), ty - 20.), LINE, 1.);
                let mode = if row.max <= 16 {
                    tr!("ecc.medium")
                } else if row.max <= 32 {
                    tr!("ecc.high")
                } else {
                    tr!("calibration.over_limit")
                };
                for (j, t) in [
                    tr!("calibration.dots", row.module),
                    format!("{}/{}", row.found, row.marks),
                    format!("{:.3} %", row.rate * 100.),
                    row.max.to_string(),
                    mode.into(),
                ]
                .iter()
                .enumerate()
                {
                    label(
                        ui,
                        x + j as f32 * w / 5.,
                        ty,
                        t,
                        15.,
                        if j == 4 {
                            if row.max > 32 { WARN } else { ACC }
                        } else {
                            INK
                        },
                    );
                }
            }
            label(ui, x, y + 258., tr!("calibration.limits"), 14., SUB);
        }
    }
    fn analyze(&mut self, ctx: &Context, file: PathBuf) {
        if let Some(dir) = FileDialog::new()
            .set_title(tr!("calibration.report_folder"))
            .pick_folder()
        {
            let out = unique(&dir, "PaperBak Report");
            self.report.clear();
            self.start(ctx, tr!("calibration.analyzing"), move || {
                core::private_dir(&out)?;
                Ok(Event::Report(core::calibration(&file, &out)?, out))
            });
        }
    }
    fn help(&self, ui: &Ui, r: Rect) {
        self.title(ui, r, tr!("help.title"), tr!("help.intro"));
        for (i, (title, a, b)) in [
            (tr!("help.create"), tr!("help.compact"), tr!("help.simple")),
            (
                tr!("help.print"),
                tr!("help.print_settings"),
                tr!("help.recovery"),
            ),
            (
                tr!("help.scan"),
                tr!("help.scan_settings"),
                tr!("help.combine"),
            ),
            (
                tr!("help.manual"),
                tr!("help.bit_weights"),
                tr!("help.manual_stop"),
            ),
        ]
        .iter()
        .enumerate()
        {
            let y = r.top() + 100. + i as f32 * 122.;
            label(ui, r.left(), y, title, 18., ACC);
            label(ui, r.left(), y + 31., a, 14., INK);
            label(ui, r.left(), y + 55., b, 14., SUB);
        }
    }
}
fn unique(dir: &Path, name: &str) -> PathBuf {
    let mut path = dir.join(name);
    let mut i = 1;
    while path.exists() {
        i += 1;
        path = dir.join(format!("{name} {i}"));
    }
    path
}
fn scan_dialog() -> FileDialog {
    FileDialog::new().add_filter(tr!("common.scans"), &["png", "tiff", "tif"])
}
impl eframe::App for App {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        self.expire(ctx);
    }
    fn ui(&mut self, root: &mut Ui, _: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        self.poll(ctx);
        if self.last_activity.is_some()
            && ctx.input(|i| {
                i.events.iter().any(|e| {
                    matches!(
                        e,
                        eframe::egui::Event::PointerButton { .. }
                            | eframe::egui::Event::Key { .. }
                            | eframe::egui::Event::Text(_)
                            | eframe::egui::Event::Paste(_)
                            | eframe::egui::Event::PointerMoved(_)
                    )
                })
            })
        {
            self.last_activity = Some(std::time::Instant::now());
        }
        self.hover = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if self.task.is_none() && self.secret.is_none() && !self.draft.zoom {
            let files: Vec<_> = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .map(|f| f.path().to_owned())
                    .collect()
            });
            if !files.is_empty() {
                match self.tab {
                    0 if files.len() == 1 => self.choose(ctx, files[0].clone()),
                    0 => self.error(tr!("error.select_one")),
                    1 => self.add_scans(ctx, files),
                    2 => self.analyze(ctx, files[0].clone()),
                    _ => {}
                }
            }
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(WHITE))
            .show(root, |ui| {
                let w = ui.max_rect().width();
                let h = ui.max_rect().height();
                ui.add_enabled_ui(self.task.is_none(), |ui| {
                    self.nav(ui, h);
                    let body = rect(230., 27., w - 262., h - 97.);
                    match self.tab {
                        0 => self.create(ui, body),
                        1 => self.restore(ui, body),
                        2 => self.calibration(ui, body),
                        _ => self.help(ui, body),
                    }
                });
                self.footer(ui, rect(230., h - 53., w - 262., 53.));
            });
        if self.secret.is_some() {
            self.password_modal(ctx);
        }
        if self.draft.zoom {
            self.enlarge(ctx);
        }
    }
}

#[cfg(test)]
mod tests;
