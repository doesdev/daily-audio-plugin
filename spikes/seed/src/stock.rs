//! An instrument as it ships, played.

use crate::tap::Note;
use kit::{Event, Plugin, Runner, Transport};

pub fn played<P: Plugin>(set: &[(usize, f64)], notes: &[Note], long_s: f64) -> [Vec<f32>; 2] {
    const BLOCK: usize = 256;
    let rate = crate::sounds::RATE;
    let mut runner = Runner::<P>::new(rate as f32, BLOCK);
    for &(i, plain) in set {
        runner.params[i] = P::PARAMS[i].normalized(plain);
    }
    let at = |s: f64| (s * rate) as usize;
    let mut out = [Vec::new(), Vec::new()];
    let transport = Transport {
        tempo: Some(100.0),
        ..Transport::default()
    };
    for start in (0..at(long_s)).step_by(BLOCK) {
        let mut due: Vec<(usize, [u8; 3])> = Vec::new();
        for &(from, held, key, velocity) in notes {
            due.push((at(from), [0x90, key, velocity]));
            due.push((at(from + held), [0x80, key, 0]));
        }
        due.retain(|(at, _)| (start..start + BLOCK).contains(at));
        due.sort_by_key(|(at, _)| *at);
        for (at, data) in due {
            runner.push(Event {
                offset: (at - start) as u32,
                data,
            });
        }
        runner.run(
            BLOCK,
            transport,
            |_, _, _| {},
            |ch, _, from| out[ch].extend_from_slice(from),
            |_| {},
        );
    }
    out
}

/// Its name and its tone, for `line` to set beside the others. Each is
/// a program of its own, since two plugins cannot be linked in one.
pub fn says<P: Plugin>(name: &str) {
    let notes = [(0.0, 4.4, 57, 100), (1.2, 3.2, 64, 85), (2.4, 2.0, 72, 95)];
    let x = played::<P>(&[], &notes, 5.2);
    let x: Vec<f64> = x[0]
        .iter()
        .zip(&x[1])
        .map(|(l, r)| (*l + *r) as f64 * 0.5)
        .collect();
    let tone = crate::heard::tone(&x, crate::sounds::RATE).map(|t| format!("{t:.3}"));
    println!("{name} {}", tone.join(" "));
}
