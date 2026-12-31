use subtle::ConstantTimeEq;
pub fn compare(expected: &str, actual: &str) -> bool {
    let a = expected.trim().to_ascii_lowercase();
    let b = actual.trim().to_ascii_lowercase();
    if a.len() != b.len() {
        return false;
    }
    bool::from(a.as_bytes().ct_eq(b.as_bytes()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_insensitive_and_mismatch() {
        assert!(compare(" AAbb01 ", "aabb01"));
        assert!(!compare("aabb", "aabC"));
        assert!(!compare("aa", "aaa"));
    }
}
