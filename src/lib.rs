pub mod algorithms;
pub mod export;
pub mod file_handler;
pub mod hashing;
pub mod verification;

use algorithms::Algorithm;
use std::{
    ffi::{c_char, CStr},
    io::Cursor,
    ptr, slice,
};

fn algorithm(id: u32) -> Option<Algorithm> {
    Algorithm::ALL.get(id as usize).copied()
}
unsafe fn write_result(
    result: Result<hashing::HashResult, String>,
    out: *mut c_char,
    cap: usize,
) -> i32 {
    if out.is_null() || cap == 0 {
        return -2;
    }
    let value = match result {
        Ok(v) => v.hash,
        Err(e) => format!("ERROR:{e}"),
    };
    let bytes = value.as_bytes();
    let n = bytes.len().min(cap - 1);
    ptr::copy_nonoverlapping(bytes.as_ptr(), out.cast::<u8>(), n);
    *out.add(n) = 0;
    if value.starts_with("ERROR:") {
        -1
    } else {
        n as i32
    }
}
#[no_mangle]
pub unsafe extern "C" fn hashlab_hash_bytes(
    input: *const u8,
    len: usize,
    alg: u32,
    shake_len: usize,
    buffer_size: usize,
    out: *mut c_char,
    cap: usize,
) -> i32 {
    if input.is_null() && len != 0 {
        return write_result(Err("Некоректний вхідний буфер".into()), out, cap);
    }
    let bytes = if len == 0 {
        &[]
    } else {
        slice::from_raw_parts(input, len)
    };
    let result = algorithm(alg)
        .ok_or_else(|| "Невідомий алгоритм".to_string())
        .and_then(|a| {
            hashing::hash_reader(Cursor::new(bytes), a, shake_len, buffer_size)
                .map_err(|e| e.to_string())
        });
    write_result(result, out, cap)
}
#[no_mangle]
pub unsafe extern "C" fn hashlab_hash_file(
    path: *const c_char,
    alg: u32,
    shake_len: usize,
    buffer_size: usize,
    out: *mut c_char,
    cap: usize,
) -> i32 {
    if path.is_null() {
        return write_result(Err("Не вказано шлях до файлу".into()), out, cap);
    }
    let path = match CStr::from_ptr(path).to_str() {
        Ok(v) => v,
        Err(e) => return write_result(Err(e.to_string()), out, cap),
    };
    let result = algorithm(alg)
        .ok_or_else(|| "Невідомий алгоритм".to_string())
        .and_then(|a| {
            std::fs::File::open(path)
                .and_then(|f| hashing::hash_reader(f, a, shake_len, buffer_size))
                .map_err(|e| e.to_string())
        });
    write_result(result, out, cap)
}
