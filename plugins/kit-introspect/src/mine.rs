//! A sound of the person's own to test with. The page reads the file
//! and hands over a stretch of it in pieces; it is put through a copy
//! as every other test is, and what is read of the music is read of it.
//! It is never played, never kept and never sent anywhere.

use crate::live::{Live, WAVE};
use kit_probe::pictures::unpacked;
use kit_probe::{SILENCE_DB, Stereo, amp_db};
use serde_json::{Value, json};
use std::sync::Arc;

/// The longest stretch of one that is tried, in seconds, and in frames
/// where the rate is high.
pub const LONGEST: f64 = 10.0;
pub const MOST: usize = 900_000;
// What is let come after it, in seconds, for one that is late.
const AFTER: f64 = 0.5;

/// A stretch of a file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mine {
    pub name: String,
    pub rate: f64,
    /// Where in the file it begins and how long that is, in seconds.
    pub from: f64,
    pub of: f64,
    pub sound: Stereo,
}

/// One on its way from the page.
#[derive(Debug, Default)]
pub struct Coming {
    mine: Mine,
    left: usize,
}

impl Coming {
    /// What the page says of it before it sends any: `None` for what
    /// cannot be one.
    pub fn of(said: &Value) -> Option<Self> {
        let number = |key: &str| said[key].as_f64().filter(|x| x.is_finite() && *x >= 0.0);
        let rate = number("rate").filter(|rate| (8_000.0..=768_000.0).contains(rate))?;
        let frames = said["frames"].as_u64()? as usize;
        let most = ((LONGEST * rate) as usize + 1).min(MOST);
        if frames == 0 || frames > most {
            return None;
        }
        let name = said["name"].as_str().unwrap_or("A sound of yours");
        Some(Self {
            mine: Mine {
                name: name.chars().take(120).collect(),
                rate,
                from: number("from").unwrap_or(0.0),
                of: number("of").unwrap_or(0.0),
                sound: [Vec::with_capacity(frames), Vec::with_capacity(frames)],
            },
            left: frames,
        })
    }

    /// The next of it: left and right in turn, as base64. All of it,
    /// once this was the last.
    pub fn more(&mut self, text: &str) -> Option<Mine> {
        let bytes = unpacked(text)?;
        for frame in bytes.as_chunks::<8>().0.iter().take(self.left) {
            let [a, b, c, d, e, f, g, h] = *frame;
            for (to, x) in self.mine.sound.iter_mut().zip([[a, b, c, d], [e, f, g, h]]) {
                let x = f32::from_le_bytes(x);
                to.push(if x.is_finite() { x } else { 0.0 });
            }
        }
        self.left = self.left.saturating_sub(bytes.len() / 8);
        (self.left == 0).then(|| std::mem::take(&mut self.mine))
    }
}

impl Mine {
    /// It, and enough of nothing after it.
    pub fn given(&self) -> Stereo {
        let after = vec![0.0; (AFTER * self.rate) as usize];
        self.sound
            .each_ref()
            .map(|side| [&side[..], &after[..]].concat())
    }

    pub fn said(&self) -> Value {
        json!({
            "name": self.name,
            "from": self.from,
            "of": self.of,
            "long": self.sound[0].len() as f64 / self.rate.max(1.0),
        })
    }
}

/// What became of one.
pub struct Heard {
    pub mine: Arc<Mine>,
    frames: Vec<[f32; 4]>,
    pub live: Live,
}

impl Heard {
    /// `back` is what came out, `late` frames late.
    pub fn new(mine: Arc<Mine>, back: &Stereo, late: usize, halves: bool) -> Self {
        let [l, r] = &mine.sound;
        let out = |ch: usize, i: usize| back[ch].get(i + late).copied().unwrap_or(0.0);
        let frames: Vec<[f32; 4]> = (0..l.len())
            .map(|i| [l[i], r[i], out(0, i), out(1, i)])
            .collect();
        let live = read(&frames, mine.rate, halves);
        Self { mine, frames, live }
    }

    /// Reads it by its two halves from now on, or as left and right.
    pub fn halves(&mut self, halves: bool) {
        if self.live.by_halves() != halves {
            self.live = read(&self.frames, self.mine.rate, halves);
        }
    }
}

fn read(frames: &[[f32; 4]], rate: f64, halves: bool) -> Live {
    let mut live = Live::whole(rate, frames.len() as f64 / rate.max(1.0), halves);
    live.feed(frames);
    // The wave where it is loudest, and not where it happens to end.
    let loud = |piece: &[[f32; 4]]| -> f64 {
        piece
            .iter()
            .map(|f| (f[0] as f64).powi(2) + (f[1] as f64).powi(2))
            .sum()
    };
    let most = frames
        .chunks(WAVE)
        .map(loud)
        .enumerate()
        .max_by(|(_, a), (_, b)| a.total_cmp(b));
    if let Some((piece, much)) = most
        && amp_db(much.sqrt()) > SILENCE_DB
    {
        live.wave_from = Some(piece * WAVE);
    }
    live
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit_probe::pictures::packed;

    fn words(sound: &Stereo) -> String {
        let bytes: Vec<u8> = sound[0]
            .iter()
            .zip(&sound[1])
            .flat_map(|(l, r)| [l.to_le_bytes(), r.to_le_bytes()].concat())
            .collect();
        packed(&bytes)
    }

    #[test]
    fn a_file_comes_over_in_pieces_to_the_bit() {
        let sound: Stereo =
            [0.1f32, -0.7].map(|x| (0..1000).map(|i| x * (i as f32).sin()).collect());
        let said = json!({ "name": "take 3.wav", "rate": 48_000, "frames": 1000, "from": 2.5 });
        let mut coming = Coming::of(&said).expect("one of its own");
        let cut = |from: usize, to: usize| sound.each_ref().map(|side| side[from..to].to_vec());
        assert_eq!(coming.more(&words(&cut(0, 600))), None);
        let mine = coming.more(&words(&cut(600, 1000))).expect("all of it");
        assert_eq!(mine.sound, sound);
        assert_eq!((mine.name.as_str(), mine.from), ("take 3.wav", 2.5));
    }

    #[test]
    fn what_is_no_sound_or_too_much_of_one_is_not_taken() {
        for said in [
            json!({ "rate": 48_000, "frames": 0 }),
            json!({ "rate": 48_000, "frames": 480_002 }),
            json!({ "rate": 0, "frames": 100 }),
            json!({ "rate": 192_000, "frames": MOST + 1 }),
            json!({ "frames": 100 }),
            json!("take 3.wav"),
        ] {
            assert!(Coming::of(&said).is_none(), "{said}");
        }
        let said = json!({ "rate": 48_000, "frames": 1 });
        let mut coming = Coming::of(&said).unwrap();
        assert_eq!(coming.more("no such letters!"), None);
        // No more of it than was said, and no number that is none.
        let mine = coming.more(&words(&[vec![f32::NAN, 1.0], vec![0.5, 1.0]]));
        assert_eq!(mine.unwrap().sound, [vec![0.0], vec![0.5]]);
    }

    #[test]
    fn one_is_read_where_it_is_late_and_from_its_loudest() {
        let rate = 48_000.0;
        let quiet = |i: usize| {
            if (30_000..60_000).contains(&i) {
                0.5
            } else {
                0.01
            }
        };
        let side: Vec<f32> = (0..96_000)
            .map(|i| (i as f32 * 0.05).sin() * quiet(i))
            .collect();
        let mine = Arc::new(Mine {
            rate,
            sound: [side.clone(), side],
            ..Mine::default()
        });
        let back = mine
            .given()
            .map(|side| [vec![0.0; 700], side.iter().map(|x| x * 0.5).collect()].concat());
        let heard = Heard::new(mine, &back, 700, false);
        let [before, after] = heard.live.wave();
        assert!(before.iter().any(|x| x.abs() > 0.45), "the loud of it");
        assert!(
            before
                .iter()
                .zip(&after)
                .all(|(b, a)| (b * 0.5 - a).abs() < 1e-6)
        );
        assert_eq!(heard.live.levels.len(), 200, "from end to end");
    }
}
