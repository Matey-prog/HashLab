use std::{
    fs, io,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
#[derive(Clone)]
pub struct FileInfo {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub modified: String,
}
pub fn inspect(path: &Path) -> io::Result<FileInfo> {
    let m = fs::metadata(path)?;
    let modified = m
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| {
            chrono::DateTime::<chrono::Utc>::from_timestamp(d.as_secs() as i64, 0)
                .map(|v| v.format("%Y-%m-%d %H:%M:%S UTC").to_string())
                .unwrap_or_default()
        })
        .unwrap_or_else(|| "Невідомо".into());
    Ok(FileInfo {
        path: path.to_path_buf(),
        name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        size: m.len(),
        modified,
    })
}
pub fn format_size(n: u64) -> String {
    if n < 1024 {
        return format!("{n} Б");
    };
    let units = ["КіБ", "МіБ", "ГіБ", "ТіБ"];
    let mut v = n as f64 / 1024.0;
    for u in units {
        if v < 1024.0 {
            return format!("{v:.2} {u}");
        }
        v /= 1024.0
    }
    format!("{v:.2} ПіБ")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_for_empty_and_large_files() {
        let dir = std::env::temp_dir().join(format!("hashlab-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let empty = dir.join("empty");
        std::fs::write(&empty, []).unwrap();
        assert_eq!(inspect(&empty).unwrap().size, 0);
        let large = dir.join("large");
        let f = std::fs::File::create(&large).unwrap();
        f.set_len(32 * 1024 * 1024).unwrap();
        assert_eq!(inspect(&large).unwrap().size, 32 * 1024 * 1024);
        let _ = std::fs::remove_dir_all(dir);
    }
}
