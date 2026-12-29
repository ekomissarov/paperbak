// The app has one language, shared with its background jobs.
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};
include!(concat!(env!("OUT_DIR"), "/translations.rs"));

static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn current() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

pub(super) fn find(tag: &str) -> Option<usize> {
    let tag = tag.trim().split(['.', '@']).next()?.replace('_', "-");
    let mut candidate = tag.as_str();
    loop {
        if let Some(i) = CODES.iter().position(|s| s.eq_ignore_ascii_case(candidate)) {
            return Some(i);
        }
        if let Some((base, _)) = candidate.rsplit_once('-') {
            candidate = base;
        } else {
            // Use the available regional variant when no generic catalog exists.
            let regional = match candidate.to_ascii_lowercase().as_str() {
                "pt" => "pt-br",
                "zh" => "zh-cn",
                _ => return None,
            };
            return CODES.iter().position(|code| *code == regional);
        }
    }
}

#[cfg(target_os = "macos")]
fn system_language() -> Option<usize> {
    objc2_foundation::NSLocale::preferredLanguages()
        .iter()
        .find_map(|s| find(&s.to_string()))
}

#[cfg(target_os = "linux")]
fn system_language() -> Option<usize> {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|s| !s.is_empty());
    if matches!(locale.as_deref(), Some("C" | "POSIX")) {
        return None;
    }
    std::env::var("LANGUAGE")
        .ok()
        .and_then(|s| s.split(':').find_map(find))
        .or_else(|| locale.as_deref().and_then(find))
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

fn preference(path: Option<&Path>, system: impl FnOnce() -> Option<usize>) -> usize {
    use std::io::Read;
    path.and_then(|p| paperbak_core::regular(p).ok())
        .and_then(|f| std::io::read_to_string(f.take(34)).ok())
        .filter(|code| code.len() <= 33)
        .and_then(|code| find(&code))
        .or_else(system)
        .unwrap_or_else(|| find("en").unwrap())
}

pub fn load() {
    CURRENT.store(
        preference(file().as_deref(), system_language),
        Ordering::Relaxed,
    );
}

fn persist(p: &Path, index: usize) -> std::io::Result<()> {
    use std::io::Write;
    let parent = p.parent().unwrap();
    paperbak_core::private_dir(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(CODES[index].as_bytes())?;
    tmp.persist(p).map_err(|e| e.error)?;
    Ok(())
}

pub fn select(index: usize) -> std::io::Result<()> {
    CURRENT.store(index, Ordering::Relaxed);
    if let Some(path) = file() {
        persist(&path, index)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translations_are_complete() {
        assert!(MISSING.is_empty(), "Missing translations: {MISSING:?}");
        assert!(find("ru").is_some());
    }

    #[test]
    fn match_system_and_fallback() {
        assert_eq!(find("ru_RU.UTF-8"), find("ru"));
        assert_eq!(find("EN-GB"), find("en"));
        assert_eq!(CODES[find("pt_BR.UTF-8").unwrap()], "pt-br");
        assert_eq!(find("pt"), find("pt-BR"));
        assert_eq!(CODES[find("zh-Hans-CN").unwrap()], "zh-cn");
        assert_eq!(find("unknown"), None);
        assert_eq!(CODES[preference(None, || find("ru-RU"))], "ru");
        assert_eq!(CODES[preference(None, || None)], "en");
    }

    #[test]
    fn saved_choice_overrides_system() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("language");
        for &code in CODES {
            persist(&path, find(code).unwrap()).unwrap();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), code);
            assert_eq!(CODES[preference(Some(&path), || panic!())], code);
        }
        std::fs::write(&path, "invalid").unwrap();
        assert_eq!(CODES[preference(Some(&path), || find("ru"))], "ru");
    }
}
