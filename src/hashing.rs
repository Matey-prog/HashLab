use crate::algorithms::Algorithm;
use digest::{Digest, ExtendableOutput, Update, XofReader};
use std::{
    hash::Hasher,
    io::{self, Read},
    time::Instant,
};
pub struct HashResult {
    pub algorithm: Algorithm,
    pub hash: String,
    pub bytes: usize,
    pub elapsed_ms: u128,
}
pub fn hash_reader<R: Read>(
    mut reader: R,
    alg: Algorithm,
    shake_len: usize,
    buffer_size: usize,
) -> io::Result<HashResult> {
    let start = Instant::now();
    let mut buf = vec![0; buffer_size.clamp(4096, 16 * 1024 * 1024)];
    macro_rules! crypt {
        ($t:ty) => {{
            let mut h = <$t>::new();
            loop {
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                Update::update(&mut h, &buf[..n]);
            }
            hex::encode(h.finalize())
        }};
    }
    macro_rules! shake {
        ($t:ty) => {{
            let mut h = <$t>::default();
            loop {
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                Update::update(&mut h, &buf[..n]);
            }
            let mut out = vec![0; shake_len.clamp(1, 4096)];
            let mut xof = h.finalize_xof();
            XofReader::read(&mut xof, &mut out);
            hex::encode(out)
        }};
    }
    let value = match alg {
        Algorithm::Md5 => crypt!(md5::Md5),
        Algorithm::Sha1 => crypt!(sha1::Sha1),
        Algorithm::Sha224 => crypt!(sha2::Sha224),
        Algorithm::Sha256 => crypt!(sha2::Sha256),
        Algorithm::Sha384 => crypt!(sha2::Sha384),
        Algorithm::Sha512 => crypt!(sha2::Sha512),
        Algorithm::Sha3_224 => crypt!(sha3::Sha3_224),
        Algorithm::Sha3_256 => crypt!(sha3::Sha3_256),
        Algorithm::Sha3_384 => crypt!(sha3::Sha3_384),
        Algorithm::Sha3_512 => crypt!(sha3::Sha3_512),
        Algorithm::Blake2b => crypt!(blake2::Blake2b512),
        Algorithm::Blake2s => crypt!(blake2::Blake2s256),
        Algorithm::Shake128 => shake!(sha3::Shake128),
        Algorithm::Shake256 => shake!(sha3::Shake256),
        Algorithm::Crc32 => {
            let mut h = crc32fast::Hasher::new();
            loop {
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            format!("{:08x}", h.finalize())
        }
        Algorithm::Adler32 => {
            let mut h = adler2::Adler32::new();
            loop {
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                h.write_slice(&buf[..n]);
            }
            format!("{:08x}", h.finish())
        }
    };
    Ok(HashResult {
        algorithm: alg,
        bytes: value.len() / 2,
        hash: value,
        elapsed_ms: start.elapsed().as_millis(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn hash(a: Algorithm, s: &[u8], n: usize) -> String {
        hash_reader(s, a, n, 1024).unwrap().hash
    }
    #[test]
    fn vectors_all_algorithms() {
        let expected=[(Algorithm::Md5,"900150983cd24fb0d6963f7d28e17f72"),(Algorithm::Sha1,"a9993e364706816aba3e25717850c26c9cd0d89d"),(Algorithm::Sha224,"23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7"),(Algorithm::Sha256,"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),(Algorithm::Sha384,"cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"),(Algorithm::Sha512,"ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"),(Algorithm::Sha3_224,"e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf"),(Algorithm::Sha3_256,"3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"),(Algorithm::Sha3_384,"ec01498288516fc926459f58e2c6ad8df9b473cb0fc08c2596da7cf0e49be4b298d88cea927ac7f539f1edf228376d25"),(Algorithm::Sha3_512,"b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0"),(Algorithm::Crc32,"352441c2"),(Algorithm::Adler32,"024d0127")];
        for (a, v) in expected {
            assert_eq!(hash(a, b"abc", 32), v, "{}", a.name());
        }
        assert_eq!(
            hash(Algorithm::Shake128, b"abc", 32),
            "5881092dd818bf5cf8a3ddb793fbcba74097d5c526a6d35f97b83351940f2cc8"
        );
        assert_eq!(
            hash(Algorithm::Shake256, b"abc", 32),
            "483366601360a8771c6863080cc4114d8db44530f8f1e1ee4f94ea37e78b5739"
        );
        for a in Algorithm::ALL {
            let n = if matches!(a, Algorithm::Shake128 | Algorithm::Shake256) {
                19
            } else {
                32
            };
            let v = hash(a, "привіт 🌍".as_bytes(), n);
            assert_eq!(
                v.len(),
                if matches!(a, Algorithm::Shake128 | Algorithm::Shake256) {
                    38
                } else {
                    a_len(a) * 2
                },
                "{} unicode",
                a.name()
            );
        }
    }
    fn a_len(a: Algorithm) -> usize {
        match a {
            Algorithm::Md5 => 16,
            Algorithm::Crc32 | Algorithm::Adler32 => 4,
            Algorithm::Sha1 => 20,
            Algorithm::Sha224 | Algorithm::Sha3_224 => 28,
            Algorithm::Sha256 | Algorithm::Sha3_256 | Algorithm::Blake2s => 32,
            Algorithm::Sha384 | Algorithm::Sha3_384 => 48,
            _ => 64,
        }
    }
    #[test]
    fn empty_inputs_and_chunked_large_input() {
        for a in Algorithm::ALL {
            assert!(!hash(a, b"", 32).is_empty());
        }
        let data = vec![0x5a; 8 * 1024 * 1024];
        let r = hash_reader(&data[..], Algorithm::Sha256, 32, 4096).unwrap();
        assert_eq!(r.hash, hash(Algorithm::Sha256, &data, 32));
    }
}
