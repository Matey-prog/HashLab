use crate::{
    algorithms::Algorithm,
    hashing::{self, HashResult},
};
use std::{
    fs::File,
    io::Cursor,
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread,
};
pub enum Input {
    Text(String),
    File(PathBuf),
}
pub struct Worker {
    pub rx: Receiver<Result<Vec<HashResult>, String>>,
}
pub fn start(input: Input, algs: Vec<Algorithm>, shake_len: usize, buffer: usize) -> Worker {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut out = Vec::new();
        for a in algs {
            let result = match &input {
                Input::Text(s) => {
                    hashing::hash_reader(Cursor::new(s.as_bytes()), a, shake_len, buffer)
                }
                Input::File(p) => {
                    File::open(p).and_then(|f| hashing::hash_reader(f, a, shake_len, buffer))
                }
            };
            match result {
                Ok(r) => out.push(r),
                Err(e) => {
                    let _ = tx.send(Err(format!("{}: {e}", a.name())));
                    return;
                }
            }
        }
        let _ = tx.send(Ok(out));
    });
    Worker { rx }
}
