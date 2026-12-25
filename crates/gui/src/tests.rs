use super::*;

#[test]
fn bilingual_sheet_forecast() {
    let ctx = Context::default();
    let mut app = App::default();
    let frame = |app: &mut App, events: Vec<eframe::egui::Event>| {
        let input = RawInput {
            screen_rect: Some(rect(0., 0., 1050., 710.)),
            events,
            ..Default::default()
        };
        let out = ctx.run(input, |ctx| {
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
    let pdf = data.render(6, 32, None, None).unwrap();
    assert_eq!((pdf.pages, pdf.extra), (2, 1));
    let im = preview::raster(&pdf.bytes, 3).unwrap();
    assert!(im.pixels.iter().any(|v| v.r() < 128));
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
#[ignore = "requires local Epson scans"]
fn scan_file_preview() {
    let scans = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scans");
    for (files, name, size) in [
        (vec!["simple.png"], "пример.txt", "64"),
        (vec!["p1.png", "p3.png"], "julia.png", "111175"),
    ] {
        let ctx = Context::default();
        let mut app = App::default();
        app.add_scans(&ctx, files.into_iter().map(|f| scans.join(f)).collect());
        wait_for_job(&mut app, &ctx);
        restore_screen(&mut app, &ctx, vec![]);
        wait_for_job(&mut app, &ctx);
        let screen = restore_screen(&mut app, &ctx, vec![]);
        assert!(screen.contains(name) && screen.contains(size), "{screen}");
    }
}

fn restore_screen(app: &mut App, ctx: &Context, events: Vec<eframe::egui::Event>) -> String {
    let input = RawInput {
        screen_rect: Some(rect(0., 0., 1050., 710.)),
        events,
        ..Default::default()
    };
    let out = ctx.run(input, |ctx| {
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
