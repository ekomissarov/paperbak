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
        (
            "original differs",
            tr!(
                "Файл отличается от оригинала.",
                "The file differs from the original."
            ),
        ),
        (
            "missing data pages",
            tr!(
                "Не хватает исправных листов. Добавьте сканы или резерв.",
                "Add more readable data or recovery sheets."
            ),
        ),
        (
            "invalid file name",
            tr!("Недопустимое имя файла.", "Invalid file name."),
        ),
        (
            "Файл превышает лимит",
            tr!(
                "Файл слишком велик для этого режима.",
                "The file is too large for this mode."
            ),
        ),
        (
            "expected a full scan",
            tr!(
                "Нужен полный скан листа, до 200 Мп.",
                "Use a full-page scan up to 200 MP."
            ),
        ),
        (
            "payload hash mismatch",
            tr!("Не совпадает хеш архива.", "Archive hash mismatch."),
        ),
        (
            "conflicting headers",
            tr!("Заголовки листа не совпадают.", "Conflicting page headers."),
        ),
        (
            "No such file",
            tr!("Файл или папка не найдены.", "File or folder not found."),
        ),
        (
            "bad page",
            tr!("Ошибка чтения листа.", "Could not read the page."),
        ),
        (
            "--page conflicts",
            tr!(
                "Номер не совпадает с заголовком.",
                "Page number conflicts with the header."
            ),
        ),
        (
            "--page exceeds",
            tr!(
                "Номер листа больше числа листов в архиве.",
                "Page number exceeds archive length."
            ),
        ),
        (
            "Unsupported",
            tr!("Формат не поддерживается.", "Unsupported format."),
        ),
        (
            "incorrect password",
            tr!(
                "Неверный пароль или повреждённый архив.",
                "Wrong password or damaged archive."
            ),
        ),
        (
            "File exists",
            tr!(
                "Файл уже существует. Выберите другое имя или папку.",
                "File already exists. Choose a different name or folder."
            ),
        ),
        (
            "different archives",
            tr!(
                "Сканы из разных архивов. Оставьте один комплект.",
                "Scans belong to different archives. Keep only one set."
            ),
        ),
        (
            "no valid archive headers",
            tr!(
                "Заголовок не найден. Проверьте сканы.",
                "No valid headers. Check the scans."
            ),
        ),
        (
            "missing corner",
            tr!(
                "На скане не видны все четыре угла.",
                "The scan must include all four corners."
            ),
        ),
        (
            "headers unreadable",
            tr!(
                "Не удалось прочитать заголовок.",
                "Unable to read the header."
            ),
        ),
        (
            "incomplete recovery",
            tr!(
                "Восстановлена только часть файла. Проверьте .partial.json.",
                "Partial recovery only. See .partial.json."
            ),
        ),
        (
            "maximum is 255",
            tr!(
                "Архив превышает лимит в 255 листов.",
                "The archive exceeds the 255-sheet limit."
            ),
        ),
        (
            "Permission denied",
            tr!(
                "Нет доступа к файлу или папке.",
                "Access to the file or folder was denied."
            ),
        ),
        (
            "unknown calibration",
            tr!(
                "Не удалось распознать калибровочный лист.",
                "Unable to identify the calibration sheet."
            ),
        ),
        (
            "insufficient contrast",
            tr!(
                "Недостаточная контрастность скана.",
                "Scan contrast is too low."
            ),
        ),
    ] {
        if s.contains(k) {
            return v.into();
        }
    }
    s.to_string()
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
            self.message = Some((
                tr!(
                    "Файл больше 128 МиБ. Нажмите «Открыть» для распаковки (до 1 ГиБ).",
                    "Over 128 MiB. Click Open to unpack up to 1 GiB."
                )
                .into(),
                true,
            ));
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
                .map_err(|_| tr!("Ошибка обработки файла", "File processing failed").to_string())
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
            Err(mpsc::TryRecvError::Disconnected) => Err("Worker stopped".into()),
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
                self.message = Some((tr!("Анализ завершён", "Analysis complete").into(), false));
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
        let mut choice = usize::from(language::english());
        segments(
            ui,
            rect(11., h - 62., 176., 38.),
            &["Русский", "English"],
            &mut choice,
        );
        if (choice == 1) != language::english() {
            self.clear();
            if language::select(choice == 1).is_err() {
                self.error(tr!(
                    "Не удалось запомнить язык.",
                    "Could not save the language preference."
                ));
            }
            ui.ctx().request_repaint();
        }
        label(ui, 67., 45., "PaperBak", 22., INK);
        for (i, s) in [
            tr!("Сохранить", "Save"),
            tr!("Восстановить", "Restore"),
            tr!("Калибровка", "Calibration"),
            tr!("Справка", "Help"),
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
                    tr!("Отмена", "Cancel"),
                    false,
                    !task.cancel,
                )
            {
                task.cancel = true;
                task.title = tr!("Останавливаю очередь…", "Stopping queue…").into();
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
                    tr!("Открыть", "Open"),
                    false,
                    true,
                )
            {
                open(path);
            }
        } else {
            label(
                ui,
                r.left(),
                r.top() + 25.,
                tr!("Локальная обработка", "Processed locally"),
                13.,
                SUB,
            );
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
        self.title(
            ui,
            r,
            tr!("Калибровка", "Calibration"),
            tr!(
                "Проверьте, какой размер клетки подходит вашему принтеру и сканеру.",
                "Check which cell size works best with your printer and scanner."
            ),
        );
        let x = r.left();
        let y = r.top() + 87.;
        let w = r.width();
        for (i, (title, desc, cta)) in [
            (
                tr!("1. Напечатайте образец", "1. Print a sample"),
                tr!(
                    "Быстрый тест и три полных листа A4.",
                    "Quick test and three full A4 sheets."
                ),
                tr!("Создать комплект", "Create test sheets"),
            ),
            (
                tr!("2. Отсканируйте лист", "2. Scan the sheet"),
                tr!(
                    "PNG или TIFF, 600 или 1200 dpi, без обрезки.",
                    "PNG or TIFF, 600 or 1200 dpi, uncropped."
                ),
                tr!("Выбрать скан", "Choose a scan"),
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
                        .set_title(tr!(
                            "Папка для комплекта",
                            "Choose a destination for the test sheets"
                        ))
                        .pick_folder()
                    {
                        let path = unique(&dir, "PaperBak Calibration");
                        self.start(
                            ui.ctx(),
                            tr!(
                                "Готовлю калибровочные листы…",
                                "Preparing calibration sheets…"
                            ),
                            move || {
                                core::private_dir(&path)?;
                                core::generate(&path)?;
                                Ok(Event::Saved(
                                    tr!(
                                        "Готово. Печатайте при масштабе 100%.",
                                        "Ready. Print at 100% scale."
                                    )
                                    .into(),
                                    path.join("calibration.pdf"),
                                ))
                            },
                        );
                    }
                } else if let Some(file) = scan_dialog().pick_file() {
                    self.analyze(ui.ctx(), file)
                }
            }
        }
        let y = y + 206.;
        label(
            ui,
            x,
            y,
            tr!("Результаты сканирования", "Scan results"),
            19.,
            INK,
        );
        if self.report.is_empty() {
            label(
                ui,
                x,
                y + 42.,
                tr!(
                    "После анализа здесь появятся результаты для каждого размера клетки.",
                    "Results for each cell size will appear here after analysis."
                ),
                15.,
                SUB,
            );
        } else {
            for (i, name) in [
                tr!("Модуль", "Cell size"),
                tr!("Метки", "Markers"),
                tr!("Ошибки байтов", "Byte error rate"),
                tr!("Макс. в слове", "Max per word"),
                tr!("Коррекция", "Correction"),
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
                    "Medium"
                } else if row.max <= 32 {
                    "High"
                } else {
                    tr!("Вне предела", "Over limit")
                };
                for (j, t) in [
                    tf!("{} т.", "{} dots", row.module),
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
            label(
                ui,
                x,
                y + 258.,
                tr!(
                    "Предел на слово из 255 байт — 16 ошибок для Medium и 32 для High.",
                    "Limit per 255-byte word is 16 errors for Medium and 32 for High."
                ),
                14.,
                SUB,
            );
        }
    }
    fn analyze(&mut self, ctx: &Context, file: PathBuf) {
        if let Some(dir) = FileDialog::new()
            .set_title(tr!(
                "Папка для результатов анализа",
                "Choose a folder for the analysis results"
            ))
            .pick_folder()
        {
            let out = unique(&dir, "PaperBak Report");
            self.report.clear();
            self.start(
                ctx,
                tr!(
                    "Анализирую калибровочный скан…",
                    "Analyzing calibration scan…"
                ),
                move || {
                    core::private_dir(&out)?;
                    Ok(Event::Report(core::calibration(&file, &out)?, out))
                },
            );
        }
    }
    fn help(&self, ui: &Ui, r: Rect) {
        self.title(
            ui,
            r,
            tr!("Как пользоваться PaperBak", "Using PaperBak"),
            tr!(
                "Файл хранится на листах A4. Проверяйте сканы до удаления оригинала.",
                "Save a file on A4 paper. Verify the scans before deleting the original."
            ),
        );
        for (i,(title,a,b)) in [
 (tr!("Создание архива", "Creating an archive"),tr!("Компактный режим сжимает файл. При шифровании сохраните фразу отдельно от PDF.", "Compact mode compresses the file. Store the passphrase separately from the PDF."),tr!("В простом режиме имя и байты файла читаются с бумаги без пароля.", "In Simple mode anyone can read the file name and data directly from the sheet.")),
 (tr!("Печать", "Printing"),tr!("Выберите A4 и масштаб 100%. Отключите подгонку, экономию чернил и двустороннюю печать.", "Select A4 and print at 100%. Disable scaling, ink saving and double-sided printing."),tr!("Резервные листы заменяют потерянные. Для проверки печати используйте калибровку.", "Recovery sheets replace missing pages. Use Calibration to check print quality.")),
 (tr!("Сканирование", "Scanning"),tr!("Сохраните каждый лист целиком, включая угловые метки, в PNG или TIFF, 600 dpi.", "Scan each entire sheet, including all corner marks, as PNG or TIFF at 600 dpi."),tr!("Можно добавить исходный PDF PaperBak вместе со сканами того же архива.", "You can combine a PaperBak PDF with scans of the same archive.")),
 (tr!("Ручное чтение", "Manual decoding"),tr!("Чёрная клетка — 1. Сложите веса чёрных клеток слева направо: 128, 64, 32, 16, 8, 4, 2, 1.", "Black represents 1. Add the weights of black cells from left to right: 128, 64, 32, 16, 8, 4, 2, 1."),tr!("Пропустите XOR, блок Reed–Solomon и резерв. Остановитесь на длине файла в байтах.", "Skip XOR, Reed–Solomon and recovery sheets. Stop at the file size in bytes."))
 ].iter().enumerate(){
 let y=r.top()+100.+i as f32*122.;label(ui,r.left(),y,title,18.,ACC);
 label(ui,r.left(),y+31.,a,14.,INK);label(ui,r.left(),y+55.,b,14.,SUB);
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
    FileDialog::new().add_filter(tr!("Сканы", "Scans"), &["png", "tiff", "tif"])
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
                    0 => self.error(tr!("Выберите один файл.", "Select one file.")),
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
