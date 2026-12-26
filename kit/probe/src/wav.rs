//! Sound in a file, to the bit: WAV, 32 bit float.

use std::io;
use std::path::Path;

/// `channels`, each as long as the first, as a file's bytes.
pub fn encode(rate: u32, channels: &[Vec<f32>]) -> Vec<u8> {
    let count = channels.len().max(1) as u32;
    let frames = channels.first().map_or(0, Vec::len);
    let long = frames as u32 * count * 4;
    let mut out = Vec::with_capacity(58 + long as usize);
    let word = |out: &mut Vec<u8>, x: u32| out.extend_from_slice(&x.to_le_bytes());
    let half = |out: &mut Vec<u8>, x: u32| out.extend_from_slice(&(x as u16).to_le_bytes());
    out.extend_from_slice(b"RIFF");
    word(&mut out, 50 + long);
    out.extend_from_slice(b"WAVEfmt ");
    word(&mut out, 18);
    // Three is float, which wants the length of nothing more after it
    // and how many frames there are.
    half(&mut out, 3);
    half(&mut out, count);
    word(&mut out, rate);
    word(&mut out, rate * count * 4);
    half(&mut out, count * 4);
    half(&mut out, 32);
    half(&mut out, 0);
    out.extend_from_slice(b"fact");
    word(&mut out, 4);
    word(&mut out, frames as u32);
    out.extend_from_slice(b"data");
    word(&mut out, long);
    for i in 0..frames {
        for ch in channels {
            let x = ch.get(i).copied().unwrap_or(0.0);
            out.extend_from_slice(&x.to_le_bytes());
        }
    }
    out
}

/// The rate and the channels in a file `encode` made: `None` for any
/// other.
pub fn decode(bytes: &[u8]) -> Option<(u32, Vec<Vec<f32>>)> {
    let word = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut at, mut format, mut out) = (12, None, None);
    while let (Some(name), Some(long)) = (bytes.get(at..at + 4), word(at + 4)) {
        let body = bytes.get(at + 8..(at + 8).checked_add(long as usize)?)?;
        match name {
            b"fmt " => {
                let half =
                    |k: usize| Some(u16::from_le_bytes(body.get(k..k + 2)?.try_into().ok()?));
                if half(0)? != 3 || half(14)? != 32 {
                    return None;
                }
                format = Some((half(2)? as usize, word(at + 12)?));
            }
            b"data" => out = Some(body),
            _ => {}
        }
        // Each part begins on an even byte.
        at += 8 + long as usize + (long as usize & 1);
    }
    let (count, rate) = format.filter(|(count, _)| *count > 0)?;
    let samples: Vec<f32> = out?
        .as_chunks()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    let channels = (0..count)
        .map(|ch| samples.iter().skip(ch).step_by(count).copied().collect())
        .collect();
    Some((rate, channels))
}

pub fn write(path: &Path, rate: u32, channels: &[Vec<f32>]) -> io::Result<()> {
    std::fs::write(path, encode(rate, channels))
}

pub fn read(path: &Path) -> io::Result<(u32, Vec<Vec<f32>>)> {
    decode(&std::fs::read(path)?)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "not a 32 bit float WAV"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read_back_to_the_bit() {
        let channels = vec![vec![0.1, -2.5, 1e-30], vec![f32::MIN_POSITIVE, 0.0, -0.0]];
        let bytes = encode(44_100, &channels);
        assert_eq!(bytes.len(), 58 + 24);
        assert_eq!(
            u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize,
            bytes.len() - 8
        );
        let (rate, back) = decode(&bytes).expect("its own");
        assert_eq!(rate, 44_100);
        let bits =
            |all: &[Vec<f32>]| -> Vec<u32> { all.iter().flatten().map(|x| x.to_bits()).collect() };
        assert_eq!(bits(&back), bits(&channels));
    }

    #[test]
    fn what_is_no_such_file_is_not_read() {
        let bytes = encode(48_000, &[vec![1.0; 9]]);
        for cut in [0, 3, 20, 57, bytes.len() - 1] {
            assert_eq!(decode(&bytes[..cut]), None, "{cut}");
        }
        let mut whole = bytes.clone();
        whole[20] = 1;
        assert_eq!(decode(&whole), None, "not float");
    }
}
