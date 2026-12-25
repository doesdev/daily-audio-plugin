//! For an example that writes a plugin's `docs/scenes.json`: what the
//! page is told of a sound, as the plugin itself reads it. The glass
//! draws the meters' last four seconds, so a scene that shows sound is
//! told them a block of a thirtieth of a second at a time.

use kit::level::fraction_to_db;
use kit::{Plugin, Runner};

// The page keeps a meter reading for each thirtieth of a second, and a
// hundred and twenty of them.
const MOMENTS: usize = 120;

/// The `tell` steps of a scene for the last four seconds of `sound`, on
/// both sides, at `settings`, each in its own terms. The levels coming
/// in and going out (the meters `input` and `level`) are told in words
/// too, as an editor is told them.
pub fn tells<P: Plugin>(rate: f32, sound: &[f32], settings: &[(usize, f64)]) -> String {
    let block = (rate / 30.0) as usize;
    let mut runner = Runner::<P>::new(rate, block);
    for &(index, plain) in settings {
        runner.params[index] = P::PARAMS[index].normalized(plain);
    }
    runner.settle();
    let blocks = sound.len() / block;
    let mut said = Vec::new();
    for (b, piece) in sound.chunks_exact(block).enumerate() {
        runner.render(&[piece.to_vec(), piece.to_vec()], block, block);
        if b + MOMENTS < blocks {
            continue;
        }
        let told = runner.meters();
        let levels: Vec<String> = told.iter().map(|v| format!("{v:.5}")).collect();
        let words: Vec<String> = P::METERS
            .iter()
            .zip(told)
            .map(|(meter, v)| match meter.key {
                "input" | "level" => format!("\"{:.0}\"", fraction_to_db(*v)),
                _ => "\"\"".into(),
            })
            .collect();
        said.push(format!(
            "[\"tell\",{{\"type\":\"meters\",\"levels\":[{}],\"levelTexts\":[{}]}}]",
            levels.join(","),
            words.join(",")
        ));
    }
    said.join(",")
}
