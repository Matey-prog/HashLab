use crate::hashing::HashResult;
use serde::Serialize;
use std::{io, path::Path};
#[derive(Serialize)]
struct Row<'a> {
    algorithm: &'a str,
    hash: &'a str,
    length_bytes: usize,
    processing_time_ms: u128,
}
pub fn save(path: &Path, rows: &[HashResult], json: bool) -> io::Result<()> {
    let body = if json {
        serde_json::to_string_pretty(
            &rows
                .iter()
                .map(|r| Row {
                    algorithm: r.algorithm.name(),
                    hash: &r.hash,
                    length_bytes: r.bytes,
                    processing_time_ms: r.elapsed_ms,
                })
                .collect::<Vec<_>>(),
        )?
    } else {
        rows.iter()
            .map(|r| {
                format!(
                    "{}\n{}\nДовжина: {} байт\nЧас: {} мс\n",
                    r.algorithm.name(),
                    r.hash,
                    r.bytes,
                    r.elapsed_ms
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    std::fs::write(path, body)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::Algorithm;
    #[test]
    fn writes_json_and_txt() {
        let dir = std::env::temp_dir().join(format!("hashlab-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let rows = vec![HashResult {
            algorithm: Algorithm::Sha256,
            hash: "abcd".into(),
            bytes: 2,
            elapsed_ms: 1,
        }];
        let j = dir.join("out.json");
        save(&j, &rows, true).unwrap();
        assert!(std::fs::read_to_string(j).unwrap().contains("SHA-256"));
        let t = dir.join("out.txt");
        save(&t, &rows, false).unwrap();
        assert!(std::fs::read_to_string(t).unwrap().contains("abcd"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
