use super::*;
impl App {
    pub fn choose(&mut self, ctx: &Context, path: PathBuf) {
        self.draft.data = None;
        self.draft.pdf = None;
        self.draft.texture = None;
        self.draft.path = Some(path.clone());
        let simple = self.draft.settings.simple();
        self.start(
            ctx,
            if simple {
                tr!("Читаю файл…", "Reading file…")
            } else {
                tr!(
                    "Сжимаю файл и рассчитываю листы…",
                    "Compressing and counting sheets…"
                )
            },
            move || {
                if !path.is_file() {
                    return Err(tr!("Выберите обычный файл", "Choose a regular file").into());
                }
                Ok(Event::Input(Arc::new(core::Prepared::read(&path, simple)?)))
            },
        );
    }
    fn prepare_pdf(&mut self, ctx: &Context, password: Option<core::Password>) {
        let s = self.draft.settings;
        let Some(data) = self.draft.data.clone() else {
            return;
        };
        self.start(
            ctx,
            if password.is_some() {
                tr!(
                    "Шифрую файл и формирую PDF…",
                    "Encrypting and preparing PDF…"
                )
            } else {
                tr!("Формирую PDF…", "Preparing PDF…")
            },
            move || {
                let pdf = data.render(s.module(), s.parity(), s.extra(), password)?;
                let image = preview::raster(&pdf.bytes, 1)?;
                Ok(Event::Pdf(Arc::new(pdf), image))
            },
        );
    }
    fn turn(&mut self, ctx: &Context, page: usize) {
        let Some(pdf) = self.draft.pdf.clone() else {
            return;
        };
        self.start(
            ctx,
            tr!("Открываю страницу…", "Opening page…"),
            move || Ok(Event::Page(page, preview::raster(&pdf.bytes, page)?)),
        )
    }
    fn export(&mut self, ctx: &Context) {
        let Some(pdf) = self.draft.pdf.clone() else {
            return;
        };
        let default = format!("PaperBak-{}.pdf", &pdf.id[..8]);
        if let Some(mut path) = FileDialog::new()
            .set_file_name(default)
            .add_filter("PDF", &["pdf"])
            .save_file()
        {
            if path.extension().is_none() {
                path.set_extension("pdf");
            }
            self.start(
                ctx,
                tr!("Сохраняю PDF…", "Saving PDF…"),
                move || {
                    pdf.write(&path)?;
                    Ok(Event::Saved(
                        tf!("Сохранён {}", "Saved {}", file_name(&path)),
                        path,
                    ))
                },
            );
        }
    }
    pub fn create(&mut self, ui: &mut Ui, r: Rect) {
        self.title(
            ui,
            r,
            tr!("Сохранить на бумаге", "Save to paper"),
            tr!(
                "Подготовьте файл к печати на листах A4.",
                "Prepare a file for printing on A4 sheets."
            ),
        );
        let x = r.left();
        let y = r.top() + 82.;
        let w = (r.width() * 0.55).min(600.);
        if self.draft.path.is_some() {
            let card = rect(x, y, w, 112.);
            fill(ui, card, 12, PALE);
            border(ui, card, 12, LINE);
            let path = self.draft.path.as_ref().unwrap();
            let name = file_name(path);
            icon(ui, x + 18., y + 23., 0, ACC);
            let status = self.draft.data.as_ref().map_or_else(
                || {
                    if self.task.is_some() {
                        tr!("Рассчитываю число листов…", "Counting sheets…")
                    } else {
                        tr!("Файл не подготовлен", "File not prepared")
                    }
                    .into()
                },
                |p| {
                    if p.filename() != name {
                        tf!("На листе: {}", "Printed name: {}", short(p.filename(), 32))
                    } else {
                        tf!(
                            "{}   /   В архиве {}",
                            "{}   /   Archived size {}",
                            bytes(p.original_len),
                            bytes(p.size(self.draft.settings.encrypted()))
                        )
                    }
                },
            );
            label(ui, x + 52., y + 29., short(&name, 34), 16., INK);
            label(ui, x + 52., y + 54., status, 13., SUB);
            if button(ui, rect(x + w - 49., y + 14., 34., 30.), "×", false, true) {
                self.draft = Draft {
                    settings: self.draft.settings,
                    ..Default::default()
                };
                self.clear();
            }
            if button(
                ui,
                rect(x + 51., y + 72., 138., 28.),
                tr!("Заменить файл", "Replace file"),
                false,
                true,
            ) && let Some(path) = FileDialog::new().pick_file()
            {
                self.choose(ui.ctx(), path);
            }
        } else if dropzone(
            ui,
            rect(x, y, w, 112.),
            tr!("Выбрать файл", "Choose a file"),
            if uses_wayland() {
                tr!("Один файл на архив", "One file per archive")
            } else {
                tr!("или перетащите его сюда", "or drop it here")
            },
            self.hover,
        ) && let Some(path) = FileDialog::new().pick_file()
        {
            self.choose(ui.ctx(), path);
        }
        let old = self.draft.settings;
        let s = &mut self.draft.settings;
        label(
            ui,
            x,
            y + 143.,
            tr!("Режим записи", "Archive mode"),
            15.,
            INK,
        );
        segments(
            ui,
            rect(x, y + 161., w, 41.),
            &[tr!("Компактный", "Compact"), tr!("Простой", "Simple")],
            &mut s.mode,
        );
        if old.mode != s.mode {
            s.density = if s.simple() { 0 } else { 1 };
        }
        label(
            ui,
            x,
            y + 220.,
            if s.simple() {
                tr!(
                    "Ручное чтение. Имя и содержимое файла открыты.",
                    "Manual reading. The name and contents are public."
                )
            } else {
                tr!(
                    "Сжатие zstd и исправление ошибок Reed–Solomon.",
                    "zstd compression and Reed–Solomon error correction."
                )
            },
            13.,
            if s.simple() { WARN } else { SUB },
        );
        let right = x + 155.;
        let controls = w - 155.;
        label(ui, x, y + 263., tr!("Размер клетки", "Cell size"), 15., INK);
        let names = if s.simple() {
            [
                tr!("1,0 мм", "1.0 mm"),
                tr!("0,7 мм", "0.7 mm"),
                tr!("0,5 мм", "0.5 mm"),
            ]
        } else {
            [
                tr!("4 т.", "4 dots"),
                tr!("5 т.", "5 dots"),
                tr!("6 т.", "6 dots"),
            ]
        };
        segments(
            ui,
            rect(right, y + 243., controls, 39.),
            &names,
            &mut s.density,
        );
        label(ui, x, y + 316., tr!("Коррекция", "Correction"), 15., INK);
        if s.simple() {
            label(
                ui,
                right + 7.,
                y + 316.,
                tr!(
                    "Средняя  ·  16 байт на слово",
                    "Medium  ·  16 bytes per word"
                ),
                14.,
                SUB,
            )
        } else {
            segments(
                ui,
                rect(right, y + 297., controls, 39.),
                &[
                    tr!("Низкая", "Low"),
                    tr!("Средняя", "Medium"),
                    tr!("Высокая", "High"),
                ],
                &mut s.ecc,
            );
        }
        label(
            ui,
            x,
            y + 370.,
            tr!("Резервные листы", "Recovery sheets"),
            15.,
            INK,
        );
        if button(
            ui,
            rect(right, y + 353., 72., 34.),
            tr!("Авто", "Auto"),
            s.auto,
            true,
        ) {
            s.auto = !s.auto;
        }
        let count = if s.auto {
            self.draft
                .data
                .as_ref()
                .and_then(|d| d.estimate(s.module(), s.parity(), None, s.encrypted()).ok())
                .map(|(_, n)| n as u8)
        } else {
            Some(s.extra)
        };
        if button(
            ui,
            rect(x + w - 119., y + 353., 35., 34.),
            "−",
            false,
            count.unwrap_or(1) > 0,
        ) {
            s.extra = count.unwrap_or(1).saturating_sub(1);
            s.auto = false;
        }
        center(
            ui,
            rect(x + w - 84., y + 353., 49., 34.),
            count.map_or_else(|| "—".into(), |v| v.to_string()),
            15.,
            INK,
        );
        if button(
            ui,
            rect(x + w - 35., y + 353., 35., 34.),
            "+",
            false,
            count.unwrap_or(0) < 254,
        ) {
            s.extra = count.unwrap_or(0) + 1;
            s.auto = false;
        }
        line(ui, pos2(x, y + 405.), pos2(x + w, y + 405.), LINE, 1.);
        label(ui, x, y + 430., tr!("Шифрование", "Encryption"), 15., INK);
        if s.simple() {
            label(
                ui,
                right,
                y + 430.,
                tr!("Недоступно в простом режиме", "Unavailable in Simple mode"),
                14.,
                SUB,
            )
        } else {
            toggle(ui, x + w - 38., y + 430., &mut s.encrypt);
        }
        let encrypted = s.encrypted();
        label(
            ui,
            x,
            y + 456.,
            if encrypted {
                tr!(
                    "Пароль задаётся при подготовке PDF.",
                    "Set your password when preparing the PDF."
                )
            } else {
                tr!(
                    "Любой, у кого есть листы, сможет прочитать файл.",
                    "Anyone with the sheets can read this file."
                )
            },
            13.,
            if encrypted { SUB } else { WARN },
        );
        if old != *s {
            let mode = old.mode != s.mode;
            self.draft.pdf = None;
            self.draft.texture = None;
            self.clear();
            if mode && let Some(path) = self.draft.path.clone() {
                self.choose(ui.ctx(), path);
            }
        }
        let s = self.draft.settings;
        let estimate = self
            .draft
            .data
            .as_ref()
            .map(|d| d.estimate(s.module(), s.parity(), s.extra(), s.encrypted()));
        let active = matches!(estimate, Some(Ok(_)));
        let prepared = self.draft.pdf.is_some();
        let action = if prepared {
            tr!("Сохранить PDF…", "Save PDF…")
        } else {
            tr!("Подготовить PDF", "Prepare PDF")
        };
        if button(ui, rect(x, r.bottom() - 46., w, 46.), action, true, active) {
            if prepared {
                self.export(ui.ctx())
            } else if encrypted {
                match core::phrase(5) {
                    Ok(p) => {
                        self.session += 1;
                        self.secret = Some(Secret {
                            first: p,
                            words: 5,
                            ..Default::default()
                        })
                    }
                    Err(e) => self.error(e),
                }
            } else {
                self.prepare_pdf(ui.ctx(), None)
            }
        }
        let left = x + w + 28.;
        let width = r.right() - left;
        let capacity =
            core::sheet_capacity(s.simple(), s.module(), s.parity()).expect("validated settings");
        let summary = rect(left, y, width, 104.);
        fill(ui, summary, 12, MINT);
        let mid = left + width * 0.55;
        label(
            ui,
            left + 16.,
            y + 19.,
            tr!("На лист данных", "Per data sheet"),
            13.,
            SUB,
        );
        label(
            ui,
            mid,
            y + 19.,
            tr!("Всего листов", "Total sheets"),
            13.,
            SUB,
        );
        label(ui, left + 16., y + 47., kb(capacity), 22., ACC);
        let (total, note, color) = match estimate {
            Some(Ok((d, p))) => (
                (d + p).to_string(),
                tf!(
                    "Данные: {d}    +    Резерв: {p}",
                    "Data: {d}    +    Recovery: {p}"
                ),
                INK,
            ),
            Some(Err(_)) => (
                "–".into(),
                tr!("Превышен лимит в 255 листов", "Exceeds the 255-sheet limit").into(),
                WARN,
            ),
            None if self.task.is_some() => (
                "…".into(),
                tr!("Рассчитываю число листов…", "Counting sheets…").into(),
                SUB,
            ),
            None => (
                "—".into(),
                tr!(
                    "Выберите файл для расчёта листов",
                    "Choose a file to calculate the sheet count"
                )
                .into(),
                SUB,
            ),
        };
        label(ui, mid, y + 47., total, 22., ACC);
        label(ui, left + 16., y + 81., note, 13., color);
        hit(ui,summary).on_hover_cursor(CursorIcon::Help).on_hover_text(
            if s.simple(){tr!("Ёмкость указана для исходных байтов. 1 КБ = 1000 байт.","Capacity is for raw file bytes. 1 KB = 1,000 bytes.")}
            else{tr!("Ёмкость после сжатия. Крупные клетки и усиленная коррекция уменьшают её. Резерв добавляется отдельно. 1 КБ = 1000 байт.","Capacity after compression. Larger cells and stronger correction reduce capacity. Recovery sheets are counted separately. 1 KB = 1,000 bytes.")});
        let y = y + 118.;
        let pane = rect(left, y, width, r.bottom() - y);
        backdrop(ui, pane);
        label(
            ui,
            pane.left() + 20.,
            y + 25.,
            tr!("Предпросмотр", "Preview"),
            16.,
            INK,
        );
        label(ui, pane.right() - 50., y + 25., "A4", 14., SUB);
        let space = pane.shrink2(vec2(5., 58.)).translate(vec2(0., -4.));
        sheet(ui, space, self.draft.texture.as_ref(), s.simple());
        if let Some(pdf) = &self.draft.pdf {
            let total = pdf.pages + pdf.extra;
            let current = self.draft.page;
            let kind = if current > pdf.pages {
                tr!("Резерв", "Recovery")
            } else {
                tr!("Данные", "Data")
            };
            if hit(ui, space)
                .on_hover_text(tr!("Увеличить страницу", "Enlarge page"))
                .clicked()
            {
                self.draft.zoom = true;
            }
            let cy = pane.bottom() - 39.;
            center(
                ui,
                rect(pane.left(), cy - 18., pane.width(), 36.),
                tf!(
                    "{kind}   ·   {current} из {total}",
                    "{kind}   ·   {current} of {total}"
                ),
                14.,
                INK,
            );
            if button(
                ui,
                rect(pane.left() + 18., cy - 16., 36., 32.),
                "‹",
                false,
                current > 1,
            ) {
                self.turn(ui.ctx(), current - 1)
            }
            if button(
                ui,
                rect(pane.right() - 54., cy - 16., 36., 32.),
                "›",
                false,
                current < total,
            ) {
                self.turn(ui.ctx(), current + 1)
            }
        } else {
            let (caption, c) = (tr!("Образец разметки", "Sample layout"), SUB);
            center(
                ui,
                rect(pane.left(), pane.bottom() - 55., pane.width(), 31.),
                caption,
                14.,
                c,
            );
        }
    }
    pub fn enlarge(&mut self, ctx: &Context) {
        let mut close = false;
        let response = Modal::new(Id::unique("zoom")).show(ctx, |ui| {
            if let Some(tex) = &self.draft.texture {
                let size = ctx.content_rect().size() - vec2(100., 140.);
                ui.add(Image::new(tex).fit_to_exact_size(vec2(
                    (size.y / 1.414).min(size.x),
                    size.y.min(size.x * 1.414),
                )));
            }
            close = ui.button(tr!("Закрыть", "Close")).clicked();
        });
        if close || response.should_close() {
            self.draft.zoom = false;
        }
    }
    pub fn password_modal(&mut self, ctx: &Context) {
        let mut close = false;
        let mut confirmed = false;
        let secret = self.secret.as_mut().unwrap();
        let response = Modal::new(Id::unique("password")).show(ctx, |ui| {
            ui.set_width(434.);
            ui.heading(tr!("Пароль архива", "Archive password"));
            ui.small(tr!(
                "Argon2id использует 1 ГиБ памяти.",
                "Argon2id uses 1 GiB of memory."
            ));
            ui.horizontal(|ui| {
                for (i, title) in [
                    tr!("Случайная фраза", "Random passphrase"),
                    tr!("Свой пароль", "Custom password"),
                ]
                .iter()
                .enumerate()
                {
                    if ui.selectable_label(secret.own == i, *title).clicked() && secret.own != i {
                        secret.own = i;
                        self.session += 1;
                        secret.confirm = Default::default();
                        secret.err.clear();
                        secret.first = if i == 0 {
                            core::phrase(secret.words).unwrap_or_default()
                        } else {
                            Default::default()
                        };
                    }
                }
            });
            if secret.own == 0 {
                ui.label(tr!(
                    "Запишите фразу отдельно от листов. Восстановить забытый пароль нельзя.",
                    "Keep this phrase separate from the sheets. Lost passwords cannot be recovered."
                ));
                ui.horizontal(|ui| {
                    ui.label(tr!("Слов", "Words"));
                    let changed = ui
                        .add(DragValue::new(&mut secret.words).range(5..=32))
                        .changed();
                    if ui.button(tr!("Другая фраза", "New phrase")).clicked() || changed
                    {
                        self.session += 1;
                        secret.first = core::phrase(secret.words).unwrap_or_default();
                        secret.confirm = Default::default();
                    }
                });
                Frame::new()
                    .fill(MINT)
                    .inner_margin(12)
                    .corner_radius(8)
                    .show(ui, |ui| {
                        ui.label(RichText::new(secret.first.as_str()).size(18.).color(ACC));
                    });
            } else {
                ui.add(password_field(
                    &mut secret.first,
                    self.session,
                    "first",
                    tr!("Введите пароль", "Enter password"),
                    410.,
                ));
                if secret.first.chars().count() < 12
                    || secret.first.chars().all(|v| secret.first.starts_with(v))
                {
                    ui.colored_label(
                        WARN,
                        tr!(
                            "Используйте длинный уникальный пароль.",
                            "Use a long, unique password."
                        ),
                    );
                }
            }
            ui.add(password_field(
                &mut secret.confirm,
                self.session,
                "confirm",
                tr!("Повторите пароль", "Repeat password"),
                410.,
            ));
            if !secret.err.is_empty() {
                ui.colored_label(WARN, &secret.err);
            }
            ui.horizontal(|ui| {
                close = ui.button(tr!("Отмена", "Cancel")).clicked();
                if ui.button(tr!("Подготовить PDF", "Prepare PDF")).clicked() {
                    if !secret.first.is_empty() && secret.first == secret.confirm {
                        confirmed = true;
                    } else {
                        secret.err = tr!(
                            "Проверьте пароль и повторный ввод",
                            "Check that both passwords match"
                        )
                        .into();
                    }
                }
            });
        });
        if confirmed {
            let s = self.secret.take().unwrap();
            self.prepare_pdf(ctx, Some(s.first));
        } else if close || response.should_close() {
            self.secret = None;
        }
    }
}
