mod translations;

fn main() {
    translations::generate();
    let worker =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("paperbak-render");
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "linux" {
        println!("cargo:rerun-if-changed=src/preview_linux.c");
        if std::env::var("HOST") != std::env::var("TARGET") {
            println!(
                "cargo:warning=Build paperbak-render on the target Linux distribution before packaging"
            );
            return;
        }
        let libs = std::process::Command::new("pkg-config")
            .args(["--cflags", "--libs", "poppler-glib", "cairo"])
            .output()
            .expect("Install pkg-config and libpoppler-glib-dev");
        assert!(
            libs.status.success(),
            "{}",
            String::from_utf8_lossy(&libs.stderr)
        );
        let status = cc::Build::new()
            .get_compiler()
            .to_command()
            .args(["-std=c11", "-Wall", "-Wextra", "src/preview_linux.c"])
            .args(String::from_utf8(libs.stdout).unwrap().split_whitespace())
            .arg("-o")
            .arg(worker)
            .status()
            .unwrap();
        assert!(status.success(), "Poppler helper build failed");
        return;
    }
    let status = cc::Build::new()
        .get_compiler()
        .to_command()
        .args([
            "-DPAPERBAK_WORKER",
            "src/preview.c",
            "-framework",
            "CoreGraphics",
            "-framework",
            "CoreFoundation",
            "-o",
        ])
        .arg(worker)
        .status()
        .unwrap();
    assert!(status.success(), "PDF helper build failed");
    println!("cargo:rerun-if-changed=src/preview.c");
    cc::Build::new()
        .file("src/preview.c")
        .compile("paperbak_preview");
    println!("cargo:rustc-link-lib=framework=CoreGraphics");
    println!("cargo:rustc-link-lib=framework=CoreFoundation");
}
