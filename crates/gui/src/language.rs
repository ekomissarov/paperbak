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
    #[cfg(target_os = "linux")]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
        Some(base.join("paperbak/language"))
    }
    #[cfg(target_os = "macos")]
    Some(
        PathBuf::from(std::env::var_os("HOME")?)
            .join("Library/Application Support/PaperBak/language"),
    )
}
pub fn load() {
    use std::io::Read;
    let en = file()
        .and_then(|p| paperbak_core::regular(&p).ok())
        .and_then(|f| std::io::read_to_string(f.take(3)).ok())
        .as_deref()
        == Some("en");
    ENGLISH.store(en, Ordering::Relaxed);
}
pub fn select(en: bool) -> std::io::Result<()> {
    ENGLISH.store(en, Ordering::Relaxed);
    if let Some(p) = file() {
        use std::io::Write;
        let parent = p.parent().unwrap();
        paperbak_core::private_dir(parent)?;
        let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
        tmp.write_all(if en { b"en" } else { b"ru" })?;
        tmp.persist(p).map_err(|e| e.error)?;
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
