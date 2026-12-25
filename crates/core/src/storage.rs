//! Local inputs and publication of private outputs. Never truncate an existing path.
use crate::Result;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::Path,
};
use tempfile::NamedTempFile;

pub fn regular(path: &Path) -> Result<File> {
    if !path.is_file() {
        return Err("expected a regular file".into());
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY);
    }
    let f = opts.open(path)?;
    if !f.metadata()?.is_file() {
        return Err("expected a regular file".into());
    }
    Ok(f)
}

pub fn private_dir(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.recursive(true).create(path)
}

fn stage(path: &Path, write: impl FnOnce(&mut File) -> Result<()>) -> Result<NamedTempFile> {
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = NamedTempFile::new_in(dir)?;
    write(tmp.as_file_mut())?;
    tmp.as_file().sync_all()?;
    Ok(tmp)
}
pub(crate) fn publish(path: &Path, write: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {
    stage(path, write)?
        .persist_noclobber(path)
        .map_err(|e| e.error)?;
    Ok(())
}
pub(crate) fn save(path: &Path, data: &[u8]) -> Result<()> {
    publish(path, |f| Ok(f.write_all(data)?))
}

// The data file is the commit marker. Even after a crash it can never appear
// before its map. Never delete an existing map belonging to another writer.
pub(crate) fn partial(path: &Path, data: &[u8], map: &Path, json: &[u8]) -> Result<()> {
    if path.symlink_metadata().is_ok() || map.symlink_metadata().is_ok() {
        return Err("partial output already exists".into());
    }
    let tmp = stage(path, |f| Ok(f.write_all(data)?))?;
    save(map, json)?;
    #[cfg(unix)]
    File::open(map.parent().unwrap_or(Path::new(".")))?.sync_all()?;
    tmp.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_write_is_invisible_and_retryable() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("output");
        assert!(
            publish(&path, |f| {
                f.write_all(b"partial")?;
                assert!(!path.exists());
                Err("interrupted".into())
            })
            .is_err()
        );
        assert_eq!(fs::read_dir(dir.path())?.count(), 0);
        save(&path, b"complete")?;
        assert!(save(&path, b"another").is_err());
        assert_eq!(fs::read(path)?, b"complete");
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn private_modes_and_no_link_overwrite() -> Result<()> {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let root = tempfile::tempdir()?;
        let dir = root.path().join("private");
        private_dir(&dir)?;
        let data = dir.join("x.partial");
        let map = dir.join("x.partial.json");
        let original = dir.join("existing");
        save(&original, b"safe")?;
        symlink(&original, &map)?;
        assert!(save(&map, b"x").is_err());
        assert!(partial(&data, b"x", &map, b"[]").is_err());
        assert!(!data.exists());
        assert_eq!(fs::read(&original)?, b"safe");
        fs::remove_file(&map)?;
        partial(&data, b"x", &map, b"[]")?;
        for (p, mode) in [
            (&dir, 0o700),
            (&data, 0o600),
            (&map, 0o600),
            (&original, 0o600),
        ] {
            assert_eq!(fs::metadata(p)?.permissions().mode() & 0o777, mode);
        }
        assert!(regular(&dir).is_err());
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn concurrent_saves_never_replace_winner() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("one");
    let winners = std::thread::scope(|s| {
        let tasks: Vec<_> = (1u8..=4)
            .map(|n| {
                let output = &path;
                s.spawn(move || save(output, &vec![n; 65536]).is_ok().then_some(n))
            })
            .collect();
        tasks
            .into_iter()
            .filter_map(|t| t.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(winners.len(), 1);
    assert_eq!(fs::read(path).unwrap(), vec![winners[0]; 65536]);
}
