use super::*;
use std::collections::BTreeSet;
use std::sync::{Mutex, OnceLock};

#[derive(Clone)]
pub(super) struct Source {
    path: PathBuf,
    page: Option<usize>,
    worker: Option<Arc<Mutex<Option<preview::Worker>>>>,
    info: Arc<OnceLock<Arc<core::ScanInfo>>>,
    // Only headerless pages need a second image read. Bind it to the
    // same aligned pixels even if the source is replaced in the meantime.
    fingerprint: Arc<OnceLock<Option<blake3::Hash>>>,
}
impl Source {
    pub(super) fn finish(&self) {
        if let Some(worker) = &self.worker
            && let Ok(mut slot) = worker.lock()
        {
            *slot = None;
        }
    }
}
impl PartialEq for Source {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path && self.page == other.page
    }
}
impl Eq for Source {}
impl core::PageSource for Source {
    fn cached(&self) -> Option<&core::ScanInfo> {
        self.info.get().map(AsRef::as_ref)
    }
    fn image(&self) -> core::Result<image::GrayImage> {
        if self.fingerprint.get() == Some(&None) {
            return Err(tr!("error.source").into());
        }
        let image = match (&self.worker, self.page) {
            (Some(slot), Some(n)) => {
                let mut active = slot.lock().map_err(|_| tr!("pdf.stopped"))?;
                if let Some(worker) = active.as_mut() {
                    let image = worker.page(n);
                    if worker.count == n || image.is_err() {
                        *active = None;
                    }
                    image
                } else {
                    preview::Worker::open(&self.path)?.page(n)
                }
            }
            (_, None) => self.path.image(),
            _ => Err(tr!("pdf.source").into()),
        }?;
        let hash = Some(blake3::hash(&image));
        if self.fingerprint.get_or_init(|| hash) != &hash {
            return Err(tr!("restore.changed").into());
        }
        Ok(image)
    }
    fn label(&self) -> String {
        self.page.map_or_else(
            || tr!("restore.scan").to_owned(),
            |n| tr!("restore.pdf_page", n),
        )
    }
}
impl Scan {
    fn queued(
        path: PathBuf,
        page: Option<usize>,
        worker: Option<Arc<Mutex<Option<preview::Worker>>>>,
    ) -> Self {
        Self {
            source: Source {
                path,
                page,
                worker,
                info: Default::default(),
                fingerprint: Default::default(),
            },
            result: None,
            hint: 0,
        }
    }
}
impl App {
    pub fn reset_recovery(&mut self) {
        self.session += 1;
        self.password = Default::default();
        self.recovered = None;
        self.attempted = false;
    }

    pub fn expand_pdf(&mut self, ctx: &Context, i: usize, worker: preview::Worker) {
        let count = worker.count;
        let slot = Arc::new(Mutex::new(Some(worker)));
        let path = self.scans[i].source.path.clone();
        if self.scans.len() + count - 1 > 1000 {
            self.scans[i].result = Some(Err(tr!("restore.limit").into()));
        } else {
            self.scans.splice(
                i..=i,
                (1..=count).map(|n| Scan::queued(path.clone(), Some(n), Some(slot.clone()))),
            );
        }
        self.next_scan(ctx);
    }

    pub fn add_scans(&mut self, ctx: &Context, paths: Vec<PathBuf>) {
        let paths: BTreeSet<_> = paths.into_iter().collect();
        let retained = self
            .scans
            .iter()
            .filter(|s| !paths.contains(&s.source.path))
            .count();
        if retained + paths.len() > 1000 {
            self.error(tr!("restore.limit_hint"));
            return;
        }
        self.reset_recovery();
        self.scans.retain(|s| !paths.contains(&s.source.path));
        for path in paths {
            self.scans.push(Scan::queued(path, None, None));
        }
        self.next_scan(ctx);
    }
    pub fn next_scan(&mut self, ctx: &Context) {
        if let Some(i) = self.scans.iter().position(|s| s.result.is_none()) {
            let source = self.scans[i].source.clone();
            self.start(
                ctx,
                tr!("restore.check_sheet", i + 1, self.scans.len()),
                move || {
                    if source.page.is_none()
                        && source
                            .path
                            .extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
                    {
                        return Ok(match preview::Worker::open(&source.path) {
                            Ok(n) => Event::Pages(i, n),
                            Err(e) => {
                                let _ = source.fingerprint.set(None);
                                Event::Scan(i, Err(e.to_string()))
                            }
                        });
                    }
                    let result = core::inspect_source(&source)
                        .map(Arc::new)
                        .map_err(|e| e.to_string());
                    if let Ok(info) = &result {
                        let _ = source.info.set(info.clone());
                    }
                    let _ = source.fingerprint.set(None);
                    Ok(Event::Scan(i, result))
                },
            );
            if let Some(t) = &mut self.task {
                t.scanning = true;
            }
        }
    }
    pub fn restore(&mut self, ui: &mut Ui, r: Rect) {
        self.title(ui, r, tr!("restore.title"), tr!("restore.subtitle"));
        let x = r.left();
        let y = r.top() + 82.;
        let w = r.width();
        if dropzone(
            ui,
            rect(x, y, w, 116.),
            tr!("restore.add"),
            if uses_wayland() {
                tr!("restore.select")
            } else {
                tr!("restore.drop")
            },
            self.hover,
        ) && let Some(paths) = FileDialog::new()
            .add_filter(tr!("restore.filter"), &["pdf", "png", "tif", "tiff"])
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
        let mut memory = 0;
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
            if info.iter().any(|s| !s.same_archive(a)) {
                danger = true;
                tr!("restore.mixed").into()
            } else {
                ready = true;
                encrypted = a.encrypted;
                memory = a.memory_kib();
                simple = a.simple;
                simple_file = a.simple_file.clone();
                let mode = if simple {
                    tr!("mode.simple")
                } else if encrypted {
                    tr!("restore.encrypted")
                } else {
                    tr!("restore.unencrypted")
                };
                danger = n < a.pages;
                tr!("restore.summary", mode, n, a.pages, a.extra)
            }
        } else if self.scans.is_empty() {
            tr!("restore.empty").into()
        } else {
            tr!("restore.waiting_header").into()
        };
        label(ui, x, y + 149., title, 15., if danger { WARN } else { SUB });
        if button(
            ui,
            rect(r.right() - 108., y + 133., 108., 32.),
            tr!("restore.clear"),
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
                            None => (SUB, tr!("restore.queued").into()),
                            Some(Err(msg)) => (WARN, short(&readable(msg), 36)),
                            Some(Ok(a)) => {
                                let label = if a.page > a.pages {
                                    tr!("sheet.recovery")
                                } else {
                                    tr!("sheet.data")
                                };
                                let status = a
                                    .corrected
                                    .map(|n| tr!("restore.corrected", n))
                                    .unwrap_or_else(|| tr!("restore.damaged").into());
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
                            label(ui, row.right() - 134., cy, tr!("restore.page"), 13., SUB);
                            ui.put(
                                rect(row.right() - 94., cy - 14., 48., 28.),
                                DragValue::new(&mut s.hint).range(0..=255),
                            )
                            .on_hover_text(tr!("restore.page_hint"));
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
        let rename = metadata.is_some_and(|(name, _)| !core::safe_output_name(name));
        let area = rect(x, r.bottom() - 111., w, 56.);
        if let Some((name, n)) = metadata {
            let display = core::visible_name(name);
            let name = display.as_str();
            fill(ui, area, 10, MINT);
            let size = if n >= 1000 {
                tr!("restore.size", n, bytes(n))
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
            label(
                ui,
                x + 14.,
                area.center().y,
                short(name, limit),
                16.,
                if rename { WARN } else { INK },
            );
            label(ui, area.right() - 258., area.center().y, size, 15., ACC);
            hit(ui, area).on_hover_text(name);
        }
        if ready && simple && !danger && cached.is_none() {
            ready = false;
            if self.task.is_none() && !self.attempted {
                self.attempted = true;
                let sources: Vec<_> = self.scans.iter().map(|s| s.source.clone()).collect();
                self.start(ui.ctx(), tr!("restore.checking"), move || {
                    Ok(Event::Recovered(Arc::new(core::recover(
                        &sources,
                        &[],
                        || Err(tr!("restore.unexpected_encryption").into()),
                    )?)))
                });
            }
        }
        if ready && !simple && cached.is_none() {
            let auto = !encrypted && !danger && !self.attempted;
            let mut load = auto;
            if encrypted {
                label(
                    ui,
                    x,
                    area.top() + 3.,
                    tr!("restore.memory", memory.div_ceil(1024)),
                    12.,
                    if memory > 1048576 { WARN } else { SUB },
                );
                ui.put(
                    rect(x, area.top() + 15., w - 172., 35.),
                    password_field(
                        &mut self.password,
                        self.session,
                        "restore",
                        tr!("restore.enter_password"),
                        w - 172.,
                    ),
                );
            } else {
                label(
                    ui,
                    x,
                    area.center().y,
                    if danger {
                        tr!("restore.need_sheets")
                    } else {
                        tr!("restore.check_details")
                    },
                    14.,
                    SUB,
                );
            }
            load |= button(
                ui,
                rect(area.right() - 160., area.top() + 9., 160., 38.),
                tr!("restore.unlock"),
                true,
                !encrypted || !self.password.is_empty(),
            );
            if load && self.task.is_none() {
                self.attempted = true;
                self.session += 1;
                let pass = std::mem::take(&mut self.password);
                let sources: Vec<_> = self.scans.iter().map(|s| s.source.clone()).collect();
                self.start(ui.ctx(), tr!("restore.checking"), move || {
                    let result = if auto {
                        core::preview_file(&sources)
                    } else {
                        core::recover(&sources, &[], || Ok(pass))
                    };
                    Ok(Event::Recovered(Arc::new(result?)))
                });
            }
            ready = false;
        }
        let verify = button(
            ui,
            rect(x, r.bottom() - 46., w * 0.42 - 6., 46.),
            tr!("restore.compare"),
            false,
            ready,
        );
        let restore = button(
            ui,
            rect(x + w * 0.42 + 6., r.bottom() - 46., w * 0.58 - 6., 46.),
            if rename {
                tr!("restore.rename")
            } else if simple && danger {
                tr!("restore.partial")
            } else {
                tr!("restore.to_folder")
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
        if restore {
            let (dir, new_name) = if rename {
                let Some(path) = FileDialog::new()
                    .set_title(tr!("restore.unsafe_name"))
                    .set_file_name("recovered.bin")
                    .save_file()
                else {
                    return;
                };
                let name = file_name(&path);
                if !core::safe_output_name(&name) {
                    self.error(tr!("restore.choose_name"));
                    return;
                }
                (
                    path.parent().unwrap_or(Path::new(".")).to_owned(),
                    Some(name),
                )
            } else {
                let Some(dir) = FileDialog::new()
                    .set_title(tr!("restore.destination"))
                    .pick_folder()
                else {
                    return;
                };
                (dir, None)
            };
            self.start(ui.ctx(), tr!("restore.restoring"), move || {
                let file = match cached {
                    Some(file) => {
                        file.save_as(&dir, new_name.as_deref().unwrap_or(file.filename()))?
                    }
                    None => core::restore_named(&paths, &dir, &hints, new_name.as_deref(), || {
                        Err(tr!("password.required").into())
                    })?,
                };
                Ok(Event::Saved(tr!("restore.saved", file_name(&file)), dir))
            });
        } else if verify
            && let Some(input) = FileDialog::new()
                .set_title(tr!("restore.select_original"))
                .pick_file()
        {
            self.start(ui.ctx(), tr!("restore.comparing"), move || {
                match cached {
                    Some(file) => file.compare(&input)?,
                    None => core::verify_with_pages(&paths, &input, &hints, || {
                        Err(tr!("password.required").into())
                    })?,
                }
                Ok(Event::Saved(
                    tr!("restore.match").into(),
                    input.parent().unwrap_or(Path::new(".")).to_owned(),
                ))
            });
        }
    }
}
