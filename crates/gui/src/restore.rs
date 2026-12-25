use super::*;
use std::collections::BTreeSet;
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Source {
    path: PathBuf,
    page: Option<usize>,
}
impl core::PageSource for Source {
    fn image(&self) -> core::Result<image::GrayImage> {
        match self.page {
            Some(n) => preview::page_image(&self.path, n),
            None => self.path.image(),
        }
    }
    fn label(&self) -> String {
        match self.page {
            Some(n) => format!("{} #{n}", self.path.display()),
            None => self.path.label(),
        }
    }
}
impl Scan {
    fn queued(path: PathBuf, page: Option<usize>) -> Self {
        Self {
            source: Source { path, page },
            result: None,
            hint: 0,
        }
    }
}
impl App {
    pub fn reset_recovery(&mut self) {
        self.password = Default::default();
        self.recovered = None;
        self.attempted = false;
    }

    pub fn expand_pdf(&mut self, ctx: &Context, i: usize, count: usize) {
        let path = self.scans[i].source.path.clone();
        if self.scans.len() + count - 1 > 1000 {
            self.scans[i].result = Some(Err(tr!("Больше 1000 листов", "Over 1,000 sheets").into()));
        } else {
            self.scans.splice(
                i..=i,
                (1..=count).map(|n| Scan::queued(path.clone(), Some(n))),
            );
        }
        self.next_scan(ctx);
    }

    pub fn add_scans(&mut self, ctx: &Context, paths: Vec<PathBuf>) {
        if self.scans.len() + paths.len() > 1000 {
            self.error(tr!(
                "За один раз можно добавить до 1000 сканов.",
                "You can add up to 1,000 scans at once."
            ));
            return;
        }
        self.reset_recovery();
        for path in paths {
            if !self.scans.iter().any(|s| s.source.path == path) {
                self.scans.push(Scan::queued(path, None));
            }
        }
        self.next_scan(ctx);
    }
    pub fn next_scan(&mut self, ctx: &Context) {
        if let Some(i) = self.scans.iter().position(|s| s.result.is_none()) {
            let source = self.scans[i].source.clone();
            self.start(
                ctx,
                tf!(
                    "Проверяю лист {} из {}…",
                    "Checking sheet {} of {}…",
                    i + 1,
                    self.scans.len()
                ),
                move || {
                    if source.page.is_none()
                        && source
                            .path
                            .extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
                    {
                        return Ok(match preview::count(&source.path) {
                            Ok(n) => Event::Pages(i, n),
                            Err(e) => Event::Scan(i, Err(e.to_string())),
                        });
                    }
                    Ok(Event::Scan(
                        i,
                        core::inspect_source(&source).map_err(|e| e.to_string()),
                    ))
                },
            );
        }
    }
    pub fn restore(&mut self, ui: &mut Ui, r: Rect) {
        self.title(
            ui,
            r,
            tr!("Восстановить файл", "Restore a file"),
            tr!(
                "Добавьте PDF PaperBak или сканы одного архива. Повторяющиеся листы учитываются один раз.",
                "Add a PaperBak PDF or scans of one archive. Duplicate pages only count once."
            ),
        );
        let x = r.left();
        let y = r.top() + 82.;
        let w = r.width();
        if dropzone(
            ui,
            rect(x, y, w, 116.),
            tr!("Добавить PDF или сканы", "Add PDF or scans"),
            tr!(
                "Перетащите сюда файлы PDF, PNG или TIFF",
                "Drop PDF, PNG or TIFF files here"
            ),
            self.hover,
        ) && let Some(paths) = FileDialog::new()
            .add_filter(
                tr!("PDF и сканы", "PDF and scans"),
                &["pdf", "png", "tif", "tiff"],
            )
            .pick_files()
        {
            self.add_scans(ui.ctx(), paths);
        }
        let info: Vec<_> = self
            .scans
            .iter()
            .filter_map(|s| s.result.as_ref()?.as_ref().ok())
            .collect();
        let mut simple_file = None;
        let mut ready = false;
        let mut encrypted = false;
        let mut simple = false;
        let mut danger = false;
        let title = if let Some(a) = info.first() {
            let n = info
                .iter()
                .filter(|s| s.corrected.is_some())
                .map(|s| s.page)
                .collect::<BTreeSet<_>>()
                .len();
            if info.iter().any(|s| s.id != a.id) {
                danger = true;
                tr!(
                    "Разные архивы. Удалите лишние листы.",
                    "Mixed archives. Remove unrelated sheets."
                )
                .into()
            } else {
                ready = true;
                encrypted = a.encrypted;
                simple = a.simple;
                simple_file = a.simple_file.clone();
                let mode = if simple {
                    tr!("Простой", "Simple")
                } else if encrypted {
                    tr!("С паролем", "Encrypted")
                } else {
                    tr!("Без пароля", "Unencrypted")
                };
                danger = n < a.pages;
                tf!(
                    "{mode}    ·    Исправных листов: {n}    ·    Нужно: {}    ·    Резерв в архиве: {}",
                    "{mode}    ·    Valid sheets: {n}    ·    Required: {}    ·    Recovery: {}",
                    a.pages,
                    a.extra
                )
            }
        } else if self.scans.is_empty() {
            tr!("Файлы не добавлены", "No files added").into()
        } else {
            tr!(
                "Ожидается читаемый заголовок",
                "Waiting for a readable header"
            )
            .into()
        };
        label(ui, x, y + 149., title, 15., if danger { WARN } else { SUB });
        if button(
            ui,
            rect(r.right() - 108., y + 133., 108., 32.),
            tr!("Очистить", "Clear"),
            false,
            !self.scans.is_empty(),
        ) {
            self.scans.clear();
            self.reset_recovery();
            self.clear();
            return;
        }
        let list = Rect::from_min_max(pos2(x, y + 181.), pos2(r.right(), r.bottom() - 124.));
        border(ui, list, 10, LINE);
        let mut remove = None;
        ui.scope_builder(UiBuilder::new().max_rect(list.shrink(9.)), |ui| {
            ScrollArea::vertical()
                .id_salt("scans")
                .max_height(list.height() - 18.)
                .show(ui, |ui| {
                    for (i, s) in self.scans.iter_mut().enumerate() {
                        let (row, _) = ui.allocate_exact_size(
                            vec2(ui.available_width() - 10., 46.),
                            Sense::hover(),
                        );
                        let cy = row.center().y;
                        let (c, details) = match &s.result {
                            None => (SUB, tr!("В очереди", "Queued").into()),
                            Some(Err(msg)) => (WARN, short(&readable(msg), 36)),
                            Some(Ok(a)) => {
                                let label = if a.page > a.pages {
                                    tr!("Резерв", "Recovery")
                                } else {
                                    tr!("Данные", "Data")
                                };
                                let status = a
                                    .corrected
                                    .map(|n| tf!("Исправлено байтов: {n}", "Bytes corrected: {n}"))
                                    .unwrap_or_else(|| tr!("Повреждён", "Damaged").into());
                                (
                                    if a.corrected.is_some() { ACC } else { WARN },
                                    format!(
                                        "{label}   {}/{}    ·    {status}",
                                        a.page,
                                        a.pages + a.extra
                                    ),
                                )
                            }
                        };
                        ui.painter()
                            .circle_filled(pos2(row.left() + 12., cy), 4., c);
                        label(
                            ui,
                            row.left() + 28.,
                            cy,
                            match s.source.page {
                                Some(n) => {
                                    format!("{} · {n}", short(&file_name(&s.source.path), 25))
                                }
                                None => short(&file_name(&s.source.path), 32),
                            },
                            14.,
                            INK,
                        );
                        label(ui, row.left() + 300., cy, details, 13., c);
                        if simple && matches!(s.result, Some(Err(_))) {
                            label(ui, row.right() - 134., cy, tr!("Лист", "Page"), 13., SUB);
                            ui.put(
                                rect(row.right() - 94., cy - 14., 48., 28.),
                                DragValue::new(&mut s.hint).range(0..=255),
                            )
                            .on_hover_text(tr!(
                                "Номер с бумаги. 0 — автоматически.",
                                "Printed page number. Use 0 for automatic detection."
                            ));
                        }
                        if ui
                            .put(
                                rect(row.right() - 32., cy - 15., 30., 30.),
                                Button::new("×").frame(false),
                            )
                            .clicked()
                        {
                            remove = Some(i);
                        }
                        line(ui, row.left_bottom(), row.right_bottom(), LINE, 1.);
                    }
                });
        });
        if let Some(i) = remove {
            self.scans.remove(i);
            self.clear();
            self.reset_recovery();
            return;
        }
        let cached = self.recovered.clone();
        let metadata = cached
            .as_ref()
            .map(|f| (f.filename(), f.size()))
            .or_else(|| simple_file.as_ref().map(|(name, n)| (name.as_str(), *n)));
        let area = rect(x, r.bottom() - 111., w, 56.);
        if let Some((name, n)) = metadata {
            fill(ui, area, 10, MINT);
            let size = if n >= 1000 {
                tf!("{}  ({n} байт)", "{}  ({n} bytes)", bytes(n))
            } else {
                bytes(n)
            };
            let mut limit = 52;
            while limit > 10
                && ui
                    .painter()
                    .layout_no_wrap(short(name, limit), FontId::proportional(16.), INK)
                    .size()
                    .x
                    > w - 300.
            {
                limit -= 1;
            }
            label(ui, x + 14., area.center().y, short(name, limit), 16., INK);
            label(ui, area.right() - 258., area.center().y, size, 15., ACC);
            hit(ui, area).on_hover_text(name);
        }
        if ready && !simple && cached.is_none() {
            let mut load = !encrypted && !danger && !self.attempted;
            if encrypted {
                ui.put(
                    rect(x, area.top() + 9., w - 172., 38.),
                    TextEdit::singleline(&mut *self.password)
                        .password(true)
                        .hint_text(tr!(
                            "Введите пароль, чтобы увидеть имя и размер файла",
                            "Enter password to see the file name and size"
                        )),
                );
            } else {
                label(
                    ui,
                    x,
                    area.center().y,
                    if danger {
                        tr!(
                            "Добавьте недостающие листы или попробуйте собрать файл.",
                            "Add missing sheets or try recovering the file."
                        )
                    } else {
                        tr!(
                            "Проверка имени и размера файла",
                            "Checking file name and size"
                        )
                    },
                    14.,
                    SUB,
                );
            }
            load |= button(
                ui,
                rect(area.right() - 160., area.top() + 9., 160., 38.),
                tr!("Открыть", "Unlock / Open"),
                true,
                !encrypted || !self.password.is_empty(),
            );
            if load && self.task.is_none() {
                self.attempted = true;
                let pass = std::mem::take(&mut self.password);
                let sources: Vec<_> = self.scans.iter().map(|s| s.source.clone()).collect();
                self.start(
                    ui.ctx(),
                    tr!("Проверяю файл…", "Checking file…"),
                    move || {
                        Ok(Event::Recovered(Arc::new(core::recover(
                            &sources,
                            &[],
                            || Ok(pass),
                        )?)))
                    },
                );
            }
            ready = false;
        }
        let verify = button(
            ui,
            rect(x, r.bottom() - 46., w * 0.42 - 6., 46.),
            tr!("Сравнить с оригиналом…", "Compare with original…"),
            false,
            ready,
        );
        let restore = button(
            ui,
            rect(x + w * 0.42 + 6., r.bottom() - 46., w * 0.58 - 6., 46.),
            if simple && danger {
                tr!(
                    "Восстановить в папку (возможен .partial)…",
                    "Restore to folder (may be partial)…"
                )
            } else {
                tr!("Восстановить в папку…", "Restore to folder…")
            },
            true,
            ready,
        );
        if !verify && !restore {
            return;
        }
        let paths: Vec<_> = self.scans.iter().map(|s| s.source.clone()).collect();
        let hints: Vec<_> = self
            .scans
            .iter()
            .filter(|s| s.hint > 0)
            .map(|s| (s.hint, s.source.clone()))
            .collect();
        if restore
            && let Some(dir) = FileDialog::new()
                .set_title(tr!("Куда сохранить файл?", "Restore file to"))
                .pick_folder()
        {
            self.start(
                ui.ctx(),
                tr!("Восстанавливаю файл…", "Restoring file…"),
                move || {
                    let file = match cached {
                        Some(file) => file.save_to(&dir)?,
                        None => core::restore_file(&paths, &dir, &hints, || {
                            Err("password required".into())
                        })?,
                    };
                    Ok(Event::Saved(
                        tf!("Файл восстановлен: {}", "Restored {}", file_name(&file)),
                        dir,
                    ))
                },
            );
        } else if verify
            && let Some(input) = FileDialog::new()
                .set_title(tr!("Выберите оригинал", "Select original"))
                .pick_file()
        {
            self.start(
                ui.ctx(),
                tr!("Сравниваю с оригиналом…", "Comparing with original…"),
                move || {
                    match cached {
                        Some(file) => file.compare(&input)?,
                        None => core::verify_with_pages(&paths, &input, &hints, || {
                            Err("password required".into())
                        })?,
                    }
                    Ok(Event::Saved(
                        tr!(
                            "Все байты совпадают с оригиналом",
                            "Byte-for-byte match with original"
                        )
                        .into(),
                        input.parent().unwrap_or(Path::new(".")).to_owned(),
                    ))
                },
            );
        }
    }
}
