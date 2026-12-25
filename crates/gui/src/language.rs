// The app has one language, shared with its background jobs.
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};
static ENGLISH: AtomicBool = AtomicBool::new(false);
pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}
fn file() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    Some(
        PathBuf::from(std::env::var_os("HOME")?)
            .join("Library/Application Support/PaperBak/language"),
    )
}
pub fn load() {
    let en = file()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .as_deref()
        == Some("en");
    ENGLISH.store(en, Ordering::Relaxed);
}
pub fn select(en: bool) -> std::io::Result<()> {
    ENGLISH.store(en, Ordering::Relaxed);
    if let Some(p) = file() {
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(p, if en { "en" } else { "ru" })?;
    }
    Ok(())
}
macro_rules! tr {
    ($ru:literal,$en:literal) => {
        if $crate::language::english() {
            $en
        } else {
            $ru
        }
    };
}
macro_rules! tf{
 ($ru:literal,$en:literal $(,$arg:expr)* $(,)?)=>{if $crate::language::english(){format!($en,$($arg),*)}else{format!($ru,$($arg),*)}};
}
