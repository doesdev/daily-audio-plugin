//! Pictures of plugins that cannot say how they are set, kept as files
//! named by what is in them: the same picture twice is one file, and a
//! project that names one need not carry it.

use crate::chain::is_picture;
use std::path::{Path, PathBuf};

/// The folder they are kept in, under `kit::defaults::home`.
pub const FOLDER: &str = "Pictures";
/// The most one may be, in bytes.
pub const MOST: usize = 4 << 20;

/// Bytes as a page sends them, base64: `None` for what is not that.
pub fn unpacked(text: &str) -> Option<Vec<u8>> {
    let text = text.trim_end_matches('=');
    let mut out = Vec::with_capacity(text.len() / 4 * 3 + 2);
    let (mut bits, mut have) = (0u32, 0);
    for byte in text.bytes() {
        let six = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = bits << 6 | six as u32;
        have += 6;
        if have >= 8 {
            have -= 8;
            out.push((bits >> have) as u8);
        }
    }
    Some(out)
}

/// And bytes as a page can be shown them.
pub fn packed(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let bits = (0..3).fold(0u32, |bits, k| {
            bits << 8 | three.get(k).copied().unwrap_or(0) as u32
        });
        for k in 0..4 {
            out.push(match k <= three.len() {
                true => LETTERS[(bits >> (18 - 6 * k)) as usize & 63] as char,
                false => '=',
            });
        }
    }
    out
}

fn kind(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("jpg"),
        _ => None,
    }
}

/// Keeps a picture under `home`, and gives back its name: `None` for
/// what is no picture, is too big, or could not be written.
pub fn keep(home: &Path, bytes: &[u8]) -> Option<String> {
    let kind = kind(bytes).filter(|_| bytes.len() <= MOST)?;
    // Two runs of FNV from different places: enough to tell one
    // person's pictures apart.
    let hash = |from: u64| {
        bytes.iter().fold(from, |hash, byte| {
            (hash ^ *byte as u64).wrapping_mul(0x0100_0000_01B3)
        })
    };
    let (a, b) = (
        hash(0xCBF2_9CE4_8422_2325),
        hash(bytes.len() as u64 | 1 << 40),
    );
    let name = format!("{a:016x}{b:016x}.{kind}");
    let path = at(home, &name)?;
    if !path.exists() {
        std::fs::create_dir_all(path.parent()?).ok()?;
        std::fs::write(&path, bytes).ok()?;
    }
    Some(name)
}

/// The file the picture `name` is, if that is a name one may have.
pub fn at(home: &Path, name: &str) -> Option<PathBuf> {
    is_picture(name).then(|| home.join(FOLDER).join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_page_sends_is_what_it_had() {
        for bytes in [&b""[..], b"a", b"ab", b"abc", &[0, 255, 254, 1, 128]] {
            assert_eq!(unpacked(&packed(bytes)).as_deref(), Some(bytes));
        }
        assert_eq!(packed(b"any carnal pleas"), "YW55IGNhcm5hbCBwbGVhcw==");
        assert_eq!(unpacked("no!"), None);
    }

    #[test]
    fn a_picture_is_kept_once_and_nothing_else_is() {
        let home = std::env::temp_dir().join(format!("dap-pictures-{}", std::process::id()));
        let png = [&[0x89, b'P', b'N', b'G'][..], &[7; 40]].concat();
        let name = keep(&home, &png).expect("a picture");
        assert_eq!(keep(&home, &png), Some(name.clone()));
        assert_eq!(std::fs::read(at(&home, &name).unwrap()).unwrap(), png);
        assert_eq!(keep(&home, b"MZ not a picture"), None);
        assert_eq!(at(&home, "../secret.png"), None);
        std::fs::remove_dir_all(home).unwrap();
    }
}
