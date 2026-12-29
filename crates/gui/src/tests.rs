use super::*;

#[test]
fn multilingual_sheet_forecast() {
    let ctx = Context::default();
    ctx.set_fonts(interface_fonts());
    let mut app = App::default();
    let frame = |app: &mut App, events: Vec<eframe::egui::Event>| {
        let input = RawInput {
            screen_rect: Some(rect(0., 0., 1050., 710.)),
            events,
            ..Default::default()
        };
        let out = ctx.run_ui(input, |ctx| {
            CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                app.nav(ui, 710.);
                app.create(ui, rect(230., 27., 788., 613.));
            });
        });
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                epaint::Shape::Text(t) => Some(t.galley.text()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("|")
    };
    let ru = frame(&mut app, vec![]);
    assert!(ru.contains("117,298 КБ") && ru.contains("Справка"), "{ru}");
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo/julia.png");
    app.choose(&ctx, path);
    wait_for_job(&mut app, &ctx);
    let data = app.draft.data.clone().expect("julia.png loaded");
    let ru = frame(&mut app, vec![]);
    assert!(ru.contains("Данные: 1    +    Резерв: 0"), "{ru}");
    app.draft.settings.density = 2;
    if language::NAMES.len() == 2 {
        let pos = pos2(143., 667.);
        for pressed in [true, false] {
            frame(
                &mut app,
                vec![
                    eframe::egui::Event::PointerMoved(pos),
                    eframe::egui::Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
    } else {
        // With more than two catalogs the sidebar uses a dropdown.
        language::select(language::find("en").unwrap()).unwrap();
    }
    let en = frame(&mut app, vec![]);
    assert!(
        en.contains("Help")
            && en.contains("Data: 2    +    Recovery: 1")
            && en.contains("81.395 KB"),
        "{en}"
    );
    app.draft.settings.ecc = 2;
    app.draft.settings.auto = false;
    app.draft.settings.extra = 2;
    let stronger = frame(&mut app, vec![]);
    assert!(
        stronger.contains("Data: 2    +    Recovery: 2") && !stronger.contains("81.395 KB"),
        "{stronger}"
    );
    for (index, name) in language::NAMES.iter().enumerate() {
        language::select(index).unwrap();
        let rendered = frame(&mut app, vec![]);
        assert!(rendered.contains(tr!("nav.help")), "{name}: {rendered}");
        assert!(
            rendered.contains(&tr!("create.sheet_counts", 2, 2)),
            "{name}: {rendered}"
        );
    }
    language::select(language::find("ru").unwrap()).unwrap();
    assert!(frame(&mut app, vec![]).contains("Справка"));
    let pdf = data.render(6, 32, None, None).unwrap();
    assert_eq!((pdf.pages, pdf.extra), (2, 1));
    let im = preview::raster(&pdf.bytes, 3).unwrap();
    assert!(im.pixels().iter().any(|v| v.r() < 128));
}

#[test]
fn restore_pdf() {
    let ctx = Context::default();
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
    for (pdf, original, n) in [
        ("simple.pdf", "пример.txt", 1),
        ("parity-test.pdf", "julia.png", 3),
        ("paperbak-test.pdf", "julia.png", 1),
    ] {
        let mut app = App::default();
        app.add_scans(&ctx, vec![demo.join(pdf)]);
        wait_for_job(&mut app, &ctx);
        assert_eq!(app.scans.len(), n);
        for s in &app.scans {
            let info = s.result.as_ref().unwrap().as_ref().unwrap();
            assert!(info.corrected.is_some(), "{pdf}");
        }
        restore_screen(&mut app, &ctx, vec![]);
        wait_for_job(&mut app, &ctx);
        let text = restore_screen(&mut app, &ctx, vec![]);
        assert!(
            text.contains(original)
                && text.contains(if n == 1 && original.ends_with(".txt") {
                    "64"
                } else {
                    "111175"
                }),
            "{text}"
        );
        let sources: Vec<_> = app.scans.iter().map(|s| s.source.clone()).collect();
        core::verify_with_pages(&sources, &demo.join(original), &[], || panic!()).unwrap();
    }
}

#[test]
#[ignore = "requires the local Epson scan"]
fn mixed_pdf_and_scan() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ctx = Context::default();
    let mut app = App::default();
    app.add_scans(
        &ctx,
        vec![root.join("demo/parity-test.pdf"), root.join("scans/p3.png")],
    );
    wait_for_job(&mut app, &ctx);
    let sources = [app.scans[0].source.clone(), app.scans[3].source.clone()];
    core::verify_with_pages(&sources, &root.join("demo/julia.png"), &[], || panic!()).unwrap();
}

#[test]
#[ignore = "requires local Epson scan julia-5dots.png"]
fn single_sheet_scan_file_preview() {
    check_scan_preview(&["julia-5dots.png"], "julia.png", "111175");
}

#[test]
#[ignore = "requires local Epson scans p1.png and p3.png"]
fn scan_file_preview() {
    check_scan_preview(&["p1.png", "p3.png"], "julia.png", "111175");
}

#[test]
#[ignore = "requires local Epson scan simple.png"]
fn simple_scan_file_preview() {
    check_scan_preview(&["simple.png"], "пример.txt", "64");
}

fn check_scan_preview(files: &[&str], name: &str, size: &str) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ctx = Context::default();
    let mut app = App::default();
    app.add_scans(
        &ctx,
        files.iter().map(|f| root.join("scans").join(f)).collect(),
    );
    wait_for_job(&mut app, &ctx);
    restore_screen(&mut app, &ctx, vec![]);
    wait_for_job(&mut app, &ctx);
    let screen = restore_screen(&mut app, &ctx, vec![]);
    assert!(screen.contains(name) && screen.contains(size), "{screen}");
    let sources: Vec<_> = app.scans.iter().map(|s| s.source.clone()).collect();
    core::verify_with_pages(&sources, &root.join("demo").join(name), &[], || panic!()).unwrap();
}

#[test]
fn pdf_worker_rejects_invalid_indices_and_recovers_from_parity() {
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
    let mut worker = preview::Worker::open(&demo.join("parity-test.pdf")).unwrap();
    assert_eq!(worker.count, 3);
    for n in [0, 4, 257] {
        assert!(worker.page(n).is_err());
    }
    let dir = tempfile::tempdir().unwrap();
    let mut scans = Vec::new();
    for n in [3, 1] {
        let path = dir.path().join(format!("page{n}.png"));
        worker.page(n).unwrap().save(&path).unwrap();
        scans.push(path);
    }
    core::verify(&scans, &demo.join("julia.png"), || panic!()).unwrap();
}

fn restore_screen(app: &mut App, ctx: &Context, events: Vec<eframe::egui::Event>) -> String {
    let input = RawInput {
        screen_rect: Some(rect(0., 0., 1050., 710.)),
        events,
        ..Default::default()
    };
    let out = ctx.run_ui(input, |ctx| {
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            app.restore(ui, rect(230., 27., 788., 613.));
        });
    });
    out.shapes
        .iter()
        .filter_map(|s| match &s.shape {
            epaint::Shape::Text(t) => Some(t.galley.text()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("|")
}

fn wait_for_job(app: &mut App, ctx: &Context) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while app.task.is_some() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(5));
        app.poll(ctx);
    }
}

#[test]
fn encrypted_file_preview() {
    use eframe::egui::Event as E;
    let ctx = Context::default();
    let mut app = App::default();
    let input = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo/julia.png");
    let password = || core::Password::new("preview test only".into());
    let pdf = core::Prepared::read(&input, false)
        .unwrap()
        .render(5, 32, None, Some(password()))
        .unwrap();
    let dir = std::env::temp_dir().join(format!("paperbak-preview-{}", pdf.id));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("encrypted.pdf");
    std::fs::write(&path, pdf.bytes).unwrap();
    app.add_scans(&ctx, vec![path.clone()]);
    wait_for_job(&mut app, &ctx);
    for pass in [core::Password::new("wrong".into()), password()] {
        app.password = pass;
        let before = restore_screen(&mut app, &ctx, vec![]);
        assert!(!before.contains("julia.png"));
        let pos = pos2(935., 557.);
        for pressed in [true, false] {
            restore_screen(
                &mut app,
                &ctx,
                vec![
                    E::PointerMoved(pos),
                    E::PointerButton {
                        pos,
                        pressed,
                        button: PointerButton::Primary,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        assert!(app.task.is_some());
        wait_for_job(&mut app, &ctx);
    }
    let after = restore_screen(&mut app, &ctx, vec![]);
    assert!(
        after.contains("julia.png") && after.contains("111175"),
        "{after}"
    );
    assert!(!dir.join("julia.png").exists());
    let file = app.recovered.as_ref().unwrap();
    let saved = file.save_to(&dir).unwrap();
    assert_eq!(
        std::fs::read(&saved).unwrap(),
        std::fs::read(&input).unwrap()
    );
    app.reset_recovery();
    assert!(app.recovered.is_none());
    std::fs::remove_file(saved).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn passwords_do_not_survive_undo_or_session_changes() {
    use eframe::egui::Event as E;
    let ctx = Context::default();
    let frame = |time: f64, session: u64, value: &mut String, events| {
        let _ = ctx.run_ui(
            RawInput {
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                ui.add(password_field(value, session, "restore", "", 250.))
                    .request_focus();
            },
        );
    };
    let mut value = String::new();
    frame(0., 1, &mut value, vec![]);
    frame(1., 1, &mut value, vec![E::Text("synthetic-".into())]);
    frame(2., 1, &mut value, vec![E::Paste("тест 42".into())]);
    frame(3., 1, &mut value, vec![]);
    assert_eq!(value, "synthetic-тест 42");
    value = String::new();
    for session in 1..=2 {
        let t = session as f64 * 5.;
        frame(t, session, &mut value, vec![]);
        for (i, modifiers) in [Modifiers::COMMAND, Modifiers::COMMAND | Modifiers::SHIFT]
            .into_iter()
            .enumerate()
        {
            frame(
                t + 1. + i as f64,
                session,
                &mut value,
                vec![E::Key {
                    key: Key::Z,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                }],
            );
            assert!(value.is_empty());
        }
    }
}
#[test]
fn stale_secrets_expire() {
    let ctx = Context::default();
    let mut app = App {
        password: core::Password::new("temporary".into()),
        secret: Some(Secret::default()),
        last_activity: Some(std::time::Instant::now() - std::time::Duration::from_secs(301)),
        ..Default::default()
    };
    app.expire(&ctx);
    assert!(app.password.is_empty() && app.secret.is_none());
}
#[test]
fn simple_preview_is_a_snapshot_and_readding_refreshes_it() {
    let ctx = Context::default();
    let mut app = App::default();
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("copy.pdf");
    std::fs::copy(demo.join("simple.pdf"), &path).unwrap();
    app.add_scans(&ctx, vec![path.clone()]);
    wait_for_job(&mut app, &ctx);
    std::fs::copy(demo.join("paperbak-test.pdf"), &path).unwrap();
    restore_screen(&mut app, &ctx, vec![]);
    wait_for_job(&mut app, &ctx);
    let file = app.recovered.as_ref().unwrap();
    assert_eq!(file.filename(), "пример.txt");
    file.compare(&demo.join("пример.txt")).unwrap();
    app.add_scans(&ctx, vec![path]);
    assert!(app.recovered.is_none());
    wait_for_job(&mut app, &ctx);
    restore_screen(&mut app, &ctx, vec![]);
    wait_for_job(&mut app, &ctx);
    assert_eq!(app.recovered.as_ref().unwrap().filename(), "julia.png");
}
#[test]
fn pdf_limits_and_queue_cancellation() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("invalid.pdf");
    std::fs::write(&p, b"not a document").unwrap();
    assert!(preview::Worker::open(&p).is_err());
    std::fs::File::create(&p)
        .unwrap()
        .set_len(128 * 1024 * 1024 + 1)
        .unwrap();
    assert!(preview::Worker::open(&p).is_err());
    let ctx = Context::default();
    let mut app = App::default();
    app.add_scans(
        &ctx,
        vec![PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo/parity-test.pdf")],
    );
    let task = app.task.as_mut().unwrap();
    assert!(task.scanning);
    task.cancel = true;
    wait_for_job(&mut app, &ctx);
    assert!(app.scans.is_empty());
}

#[test]
fn desktop_frame_displays_verified_details() {
    use eframe::App as _;
    let ctx = Context::default();
    let mut app = App {
        tab: 1,
        ..Default::default()
    };
    let mut frame = eframe::Frame::_new_kittest();
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
    app.add_scans(&ctx, vec![demo.join("simple.pdf")]);
    let mut text = String::new();
    for _ in 0..3 {
        wait_for_job(&mut app, &ctx);
        let output = ctx.run_ui(
            RawInput {
                screen_rect: Some(rect(0., 0., 1050., 710.)),
                ..Default::default()
            },
            |root| {
                app.logic(root.ctx(), &mut frame);
                app.ui(root, &mut frame);
            },
        );
        text = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                epaint::Shape::Text(t) => Some(t.galley.text()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("|");
    }
    assert!(text.contains("пример.txt") && text.contains("64"), "{text}");
}

#[test]
fn mixed_headers_rejected_before_restore() {
    let ctx = Context::default();
    let mut app = App::default();
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demo");
    app.add_scans(
        &ctx,
        vec![demo.join("simple.pdf"), demo.join("paperbak-test.pdf")],
    );
    wait_for_job(&mut app, &ctx);
    let screen = restore_screen(&mut app, &ctx, vec![]);
    assert!(
        screen.contains("Mixed archives") || screen.contains("Разные архивы"),
        "{screen}"
    );
    assert!(app.task.is_none() && app.recovered.is_none());
}

#[test]
fn interface_fonts_cover_all_translations() {
    let ctx = Context::default();
    ctx.set_fonts(interface_fonts());
    let _ = ctx.run_ui(Default::default(), |ui| {
        let missing: String = ui.fonts_mut(|fonts| {
            language::GLYPHS
                .chars()
                .filter(|&c| !c.is_whitespace() && !fonts.has_glyph(&FontId::proportional(15.), c))
                .collect()
        });
        assert!(missing.is_empty(), "Missing glyphs: {missing}");
    });
}
