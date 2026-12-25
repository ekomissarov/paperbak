use super::Result;
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, aead::AeadInPlace};
use std::io::Read;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

pub const MAX_SIZE: usize = 1 << 30;
pub type Password = Zeroizing<String>;
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Protection {
    pub flags: u8,
    pub fields: [u8; 46],
}
impl Protection {
    pub fn new(encrypt: bool) -> Result<Self> {
        let mut cfg = Self {
            flags: 1,
            fields: [0; 46],
        };
        if encrypt {
            cfg.flags = 3;
            getrandom::fill(&mut cfg.fields[..40])?;
            cfg.fields[40..44].copy_from_slice(&1_048_576u32.to_be_bytes());
            cfg.fields[44] = 3;
            cfg.fields[45] = 4;
        }
        Ok(cfg)
    }
    pub fn parse(flags: u8, fields: [u8; 46]) -> Result<Self> {
        let cfg = Self { flags, fields };
        match flags {
            0 | 1 if fields == [0; 46] => {}
            3 => {
                cfg.params()?;
            }
            _ => return Err("invalid flags or encryption fields".into()),
        }
        Ok(cfg)
    }
    pub fn encrypted(&self) -> bool {
        self.flags & 2 != 0
    }
    pub fn label(&self) -> &'static str {
        if self.encrypted() {
            "ENCRYPTED"
        } else {
            "UNENCRYPTED"
        }
    }
    fn params(&self) -> Result<Params> {
        let m = u32::from_be_bytes(self.fields[40..44].try_into()?);
        let t = self.fields[44] as u32;
        let p = self.fields[45] as u32;
        if m > 4 * 1024 * 1024 || t > 10 || p > 16 {
            return Err("Argon2 parameters exceed limits".into());
        }
        Params::new(m, t, p, Some(32)).map_err(|_| "invalid Argon2 parameters".into())
    }
    fn cipher(&self, password: &str) -> Result<XChaCha20Poly1305> {
        if password.is_empty() {
            return Err("empty password".into());
        }
        let password = Zeroizing::new(password.nfc().collect::<String>());
        let mut key = Zeroizing::new([0u8; 32]);
        Argon2::new(Algorithm::Argon2id, Version::V0x13, self.params()?)
            .hash_password_into(password.as_bytes(), &self.fields[..16], &mut *key)
            .map_err(|_| "key derivation failed")?;
        Ok(XChaCha20Poly1305::new((&*key).into()))
    }
    fn aad(&self, id: &[u8; 16]) -> Vec<u8> {
        let mut a = b"PBAK\x01\x01".to_vec();
        a.push(self.flags);
        a.extend(id);
        a.extend(self.fields);
        a
    }
    pub fn seal(&self, id: &[u8; 16], password: &str, buf: &mut Vec<u8>) -> Result<()> {
        self.cipher(password)?
            .encrypt_in_place((&self.fields[16..40]).into(), &self.aad(id), buf)
            .map_err(|_| "encryption failed".into())
    }
    #[cfg(test)]
    fn open(
        &self,
        id: &[u8; 16],
        buf: Vec<u8>,
        prompt: impl FnOnce() -> Result<Password>,
    ) -> Result<Vec<u8>> {
        self.open_limited(id, buf, prompt, MAX_SIZE)
    }
    pub fn open_limited(
        &self,
        id: &[u8; 16],
        mut buf: Vec<u8>,
        prompt: impl FnOnce() -> Result<Password>,
        limit: usize,
    ) -> Result<Vec<u8>> {
        if self.encrypted() {
            let kib = u32::from_be_bytes(self.fields[40..44].try_into()?);
            eprintln!("Argon2id memory: {} MiB", kib.div_ceil(1024));
            let password = prompt()?;
            self.cipher(&password)?
                .decrypt_in_place((&self.fields[16..40]).into(), &self.aad(id), &mut buf)
                .map_err(|_| "incorrect password or authentication failed")?;
        }
        if self.flags == 0 {
            return Ok(buf);
        }
        decompress_limited(&Zeroizing::new(buf), limit)
    }
}

// Read metadata first so that even a malformed stream is limited by
// the declared file size, independently of the zstd frame size.
#[cfg(test)]
fn decompress(buf: &[u8]) -> Result<Vec<u8>> {
    decompress_limited(buf, MAX_SIZE)
}
fn decompress_limited(buf: &[u8], limit: usize) -> Result<Vec<u8>> {
    let mut z = zstd::stream::read::Decoder::with_buffer(buf)?.single_frame();
    z.window_log_max(27)?;
    let mut prefix = [0; 2];
    z.read_exact(&mut prefix)?;
    let n = u16::from_be_bytes(prefix) as usize;
    if !(1..=255).contains(&n) {
        return Err("invalid compressed name length".into());
    }
    let mut out = vec![0; 2 + n + 8];
    out[..2].copy_from_slice(&prefix);
    z.read_exact(&mut out[2..])?;
    let size = u64::from_be_bytes(out[n + 2..].try_into()?);
    if size > MAX_SIZE as u64 {
        return Err("file exceeds 1 GiB".into());
    }
    if size > limit as u64 {
        return Err("large file: confirm unpacking".into());
    }
    out.try_reserve_exact(size as usize + 33)?;
    let count = z.by_ref().take(size + 33).read_to_end(&mut out)?;
    if count as u64 != size + 32 || !z.finish().is_empty() {
        return Err("invalid zstd length or trailing bytes".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn small_params() -> Protection {
        let mut cfg = Protection::new(true).unwrap();
        cfg.fields[40..44].copy_from_slice(&64u32.to_be_bytes());
        cfg
    }
    fn compressed() -> Vec<u8> {
        let mut data = vec![0, 1, b'a'];
        data.extend(4096u64.to_be_bytes());
        data.extend([0; 32 + 4096]);
        let compressed = zstd::stream::encode_all(data.as_slice(), 19).unwrap();
        assert!(compressed.len() < data.len());
        compressed
    }
    #[test]
    fn background_unpack_limit() {
        assert!(decompress_limited(&compressed(), 4095).is_err());
        assert!(decompress_limited(&compressed(), 4096).is_ok());
    }
    #[test]
    fn authenticated_roundtrip() {
        let cfg = small_params();
        let id = [17; 16];
        let compressed = compressed();
        let mut ciphertext = compressed.clone();
        cfg.seal(&id, "caf\u{e9}", &mut ciphertext).unwrap();
        assert_eq!(ciphertext.len(), compressed.len() + 16);
        let prompt = || Ok(Password::new("cafe\u{301}".into()));
        assert_eq!(
            cfg.open(&id, ciphertext.clone(), prompt).unwrap(),
            decompress(&compressed).unwrap()
        );
        assert!(
            cfg.open(&id, ciphertext.clone(), || Ok(Password::new(
                "wrong".into()
            )))
            .is_err()
        );
        assert!(cfg.open(&[0; 16], ciphertext.clone(), prompt).is_err());
        *ciphertext.last_mut().unwrap() ^= 1;
        assert!(cfg.open(&id, ciphertext, prompt).is_err());
    }
    #[test]
    fn reject_invalid_metadata() {
        let mut cfg = small_params();
        assert!(Protection::parse(1, cfg.fields).is_err());
        assert!(Protection::parse(2, cfg.fields).is_err());
        for pos in [40, 44, 45] {
            let prev = cfg.fields[pos];
            cfg.fields[pos] = 255;
            assert!(Protection::parse(3, cfg.fields).is_err());
            cfg.fields[pos] = prev;
        }
        let mut buf = compressed();
        buf.push(0);
        assert!(decompress(&buf).is_err());
        for size in [0, 2, MAX_SIZE as u64 + 1] {
            let mut invalid = vec![0, 1, b'a'];
            invalid.extend(size.to_be_bytes());
            invalid.extend([0; 33]);
            assert!(decompress(&zstd::stream::encode_all(invalid.as_slice(), 1).unwrap()).is_err());
        }
    }
}
