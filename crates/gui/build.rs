fn main() {
    let worker =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("paperbak-render");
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
