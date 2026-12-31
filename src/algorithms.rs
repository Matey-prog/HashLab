use serde::Serialize;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum Algorithm {
    Md5,
    Sha1,
    Sha224,
    Sha256,
    Sha384,
    Sha512,
    Sha3_224,
    Sha3_256,
    Sha3_384,
    Sha3_512,
    Blake2b,
    Blake2s,
    Shake128,
    Shake256,
    Crc32,
    Adler32,
}
impl Algorithm {
    pub const ALL: [Self; 16] = [
        Self::Md5,
        Self::Sha1,
        Self::Sha224,
        Self::Sha256,
        Self::Sha384,
        Self::Sha512,
        Self::Sha3_224,
        Self::Sha3_256,
        Self::Sha3_384,
        Self::Sha3_512,
        Self::Blake2b,
        Self::Blake2s,
        Self::Shake128,
        Self::Shake256,
        Self::Crc32,
        Self::Adler32,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Md5 => "MD5",
            Self::Sha1 => "SHA-1",
            Self::Sha224 => "SHA-224",
            Self::Sha256 => "SHA-256",
            Self::Sha384 => "SHA-384",
            Self::Sha512 => "SHA-512",
            Self::Sha3_224 => "SHA3-224",
            Self::Sha3_256 => "SHA3-256",
            Self::Sha3_384 => "SHA3-384",
            Self::Sha3_512 => "SHA3-512",
            Self::Blake2b => "BLAKE2b-512",
            Self::Blake2s => "BLAKE2s-256",
            Self::Shake128 => "SHAKE-128",
            Self::Shake256 => "SHAKE-256",
            Self::Crc32 => "CRC32",
            Self::Adler32 => "Adler-32",
        }
    }
    pub fn group(self) -> &'static str {
        match self {
            Self::Md5 => "MD",
            Self::Sha1 => "SHA-1",
            Self::Sha224 | Self::Sha256 | Self::Sha384 | Self::Sha512 => "SHA-2",
            Self::Sha3_224 | Self::Sha3_256 | Self::Sha3_384 | Self::Sha3_512 => "SHA-3",
            Self::Blake2b | Self::Blake2s => "BLAKE2",
            Self::Shake128 | Self::Shake256 => "SHAKE",
            _ => "Контрольні суми",
        }
    }
}
