//! Tiny append-only run log. Release builds have no console, so when a window
//! fails to appear (or a hotkey never registers) the only way to find out why is
//! a file the user can send us: `%APPDATA%\app.jieyi.desktop\jieyi.log`.

use std::io::Write;
use std::path::PathBuf;

const MAX_BYTES: u64 = 512 * 1024;

fn path() -> Option<PathBuf> {
    let base = std::env::var("APPDATA").ok()?;
    let dir = PathBuf::from(base).join("app.jieyi.desktop");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join("jieyi.log"))
}

pub fn write(msg: &str) {
    let Some(p) = path() else { return };
    if let Ok(meta) = std::fs::metadata(&p) {
        if meta.len() > MAX_BYTES {
            let _ = std::fs::remove_file(&p);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
        let _ = writeln!(
            f,
            "{} {}",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
            msg
        );
    }
}

#[macro_export]
macro_rules! dlog {
    ($($arg:tt)*) => {
        $crate::log::write(&format!($($arg)*))
    };
}
