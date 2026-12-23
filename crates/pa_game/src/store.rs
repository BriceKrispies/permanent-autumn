//! Files that must survive a crash: written beside the old one, checked when read, with the previous version kept.

use anyhow::{Context, Result, bail};
use disk::{exists, read as read_file, remove as remove_file, rename, write as write_file};
use std::path::{Path, PathBuf};

/// Folder for profile, settings and saves. `PA_DATA` overrides it.
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("PA_DATA").map(PathBuf::from).or_else(|| {
        let of = |k: &str| std::env::var_os(k).map(PathBuf::from);
        if cfg!(windows) {
            of("APPDATA")
        } else {
            of("XDG_DATA_HOME").or_else(|| of("HOME").map(|h| h.join(".local/share")))
        }
        .map(|p| p.join("PermanentAutumn"))
    });
    base.unwrap_or_else(|| "saves".into())
}

#[cfg(not(target_arch = "wasm32"))]
mod disk {
    pub use std::fs::{read, remove_file as remove, rename};
    use std::io::Result;
    use std::path::Path;

    pub fn write(path: &Path, body: &[u8]) -> Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(path, body)
    }

    pub fn exists(path: &Path) -> bool {
        path.exists()
    }
}

/// The browser's own store for this site. Each byte becomes one character.
#[cfg(target_arch = "wasm32")]
mod disk {
    use anyhow::{Context, Result, anyhow};
    use std::path::Path;

    fn shelf() -> Result<web_sys::Storage> {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .context("this browser keeps no data for the page")
    }

    fn key(p: &Path) -> String {
        format!("permanent-autumn/{}", p.display())
    }

    pub fn read(path: &Path) -> Result<Vec<u8>> {
        let s = shelf()?
            .get_item(&key(path))
            .ok()
            .flatten()
            .context("no such file")?;
        s.chars()
            .map(|c| u8::try_from(u32::from(c)).context("damaged"))
            .collect()
    }

    pub fn write(path: &Path, body: &[u8]) -> Result<()> {
        let s: String = body.iter().map(|b| char::from(*b)).collect();
        shelf()?
            .set_item(&key(path), &s)
            .map_err(|_| anyhow!("the browser's store is full or closed"))
    }

    pub fn rename(from: &Path, to: &Path) -> Result<()> {
        write(to, &read(from)?)?;
        remove(from)
    }

    pub fn remove(path: &Path) -> Result<()> {
        shelf()?
            .remove_item(&key(path))
            .map_err(|_| anyhow!("the browser's store is closed"))
    }

    pub fn exists(path: &Path) -> bool {
        read(path).is_ok()
    }
}

fn digest(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, c| {
        (h ^ u64::from(*c)).wrapping_mul(0x100_0000_01b3)
    })
}

fn beside(p: &Path, ext: &str) -> PathBuf {
    p.with_extension(format!(
        "{}.{ext}",
        p.extension().unwrap_or_default().to_string_lossy()
    ))
}

/// First line holds the checksum of the rest.
pub fn write(path: &Path, body: &[u8]) -> Result<()> {
    let mut out = format!("PA1 {:016x}\n", digest(body)).into_bytes();
    out.extend_from_slice(body);
    let tmp = beside(path, "new");
    write_file(&tmp, &out).with_context(|| tmp.display().to_string())?;
    // Only a file that can still be read becomes the backup.
    if read_one(path).is_ok() {
        rename(path, &beside(path, "bak"))?;
    }
    rename(&tmp, path)?;
    Ok(())
}

fn read_one(path: &Path) -> Result<Vec<u8>> {
    let all = read_file(path)?;
    let at = all.iter().position(|b| *b == b'\n').context("no header")?;
    let head = std::str::from_utf8(&all[..at])?;
    let body = &all[at + 1..];
    match head
        .strip_prefix("PA1 ")
        .and_then(|h| u64::from_str_radix(h, 16).ok())
    {
        Some(d) if d == digest(body) => Ok(body.to_vec()),
        _ => bail!("damaged"),
    }
}

/// Every readable version, newest first.
pub fn versions(path: &Path) -> Vec<Vec<u8>> {
    [path.to_path_buf(), beside(path, "new"), beside(path, "bak")]
        .iter()
        .filter_map(|p| match read_one(p) {
            Ok(b) => Some(b),
            Err(e) => {
                if exists(p) {
                    log::warn!("{}: {e}", p.display());
                }
                None
            }
        })
        .collect()
}

pub fn remove(path: &Path) {
    for p in [path.to_path_buf(), beside(path, "new"), beside(path, "bak")] {
        let _ = remove_file(&p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_file_falls_back_to_the_version_before() {
        let dir = std::env::temp_dir().join(format!("pa-store-{}", std::process::id()));
        let p = dir.join("a.json");
        write(&p, b"one").unwrap();
        write(&p, b"two").unwrap();
        assert_eq!(versions(&p), [b"two".to_vec(), b"one".to_vec()]);
        std::fs::write(&p, b"PA1 0000000000000000\ntwx").unwrap();
        assert_eq!(versions(&p), [b"one".to_vec()]);
        // Saving over the damage must not replace the good backup with it.
        write(&p, b"three").unwrap();
        assert_eq!(versions(&p), [b"three".to_vec(), b"one".to_vec()]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
