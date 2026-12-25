fn main() {
    println!("cargo:rerun-if-changed=src/preview.c");
    cc::Build::new()
        .file("src/preview.c")
        .compile("paperbak_preview");
    println!("cargo:rustc-link-lib=framework=CoreGraphics");
    println!("cargo:rustc-link-lib=framework=CoreFoundation");
}
