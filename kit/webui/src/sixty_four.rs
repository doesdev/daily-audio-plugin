//! Bytes as words, for a file that is words: base64 as everyone has it
//! (RFC 4648), with its padding.

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn written(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let at = |k: usize| u32::from(three.get(k).copied().unwrap_or(0));
        let all = at(0) << 16 | at(1) << 8 | at(2);
        for k in 0..4 {
            let letter = LETTERS[(all >> (18 - 6 * k)) as usize & 63];
            out.push(if k > three.len() { '=' } else { letter as char });
        }
    }
    out
}

/// `None` for what is not that.
pub fn read(words: &str) -> Option<Vec<u8>> {
    let (fours, rest) = words.as_bytes().as_chunks::<4>();
    let mut out = Vec::with_capacity(fours.len() * 3);
    for (n, four) in fours.iter().enumerate() {
        let padding = four.iter().rev().take_while(|c| **c == b'=').count();
        if padding > 2 || (padding > 0 && n + 1 < fours.len()) {
            return None;
        }
        let mut all = 0u32;
        for letter in &four[..4 - padding] {
            let at = LETTERS.iter().position(|l| l == letter)?;
            all = all << 6 | at as u32;
        }
        all <<= 6 * padding;
        let bytes = all.to_be_bytes();
        out.extend_from_slice(&bytes[1..4 - padding]);
    }
    rest.is_empty().then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_are_written_as_everyone_writes_them_and_read_back() {
        let cases: [(&[u8], &str); 8] = [
            (b"", ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg=="),
            (b"fooba", "Zm9vYmE="),
            (b"foobar", "Zm9vYmFy"),
            (&[0xFB, 0xFF, 0x00], "+/8A"),
        ];
        for (bytes, words) in cases {
            assert_eq!(written(bytes), words);
            assert_eq!(read(words).as_deref(), Some(bytes), "{words}");
        }
        let every: Vec<u8> = (0..=255).cycle().take(1000).collect();
        assert_eq!(read(&written(&every)), Some(every));
    }

    #[test]
    fn what_is_not_that_is_refused_and_not_half_read() {
        for words in [
            "Zg", "Zg=", "Z===", "====", "Zg==Zg==", "Zm9*", "Zm 9", "é===", "=Zm9",
        ] {
            assert_eq!(read(words), None, "{words}");
        }
    }
}
