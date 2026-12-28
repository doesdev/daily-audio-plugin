//! Prints what a page is told once one of the kit's sounds is in, as a
//! step for a plugin's `docs/scenes.json`, so that a picture shows the
//! real one: `cargo run -p kit-sound --example kit-sound-card -- glass`.

use kit_sound::{card, starter, starters};
use serde_json::json;

fn main() {
    let key = std::env::args().nth(1).unwrap_or_else(|| "glass".into());
    let Some(one) = starter(&key) else {
        eprintln!("the kit has no sound called {key}");
        std::process::exit(1);
    };
    let sound = json!({
        "now": card(one.key, &one.sound()),
        "busy": false,
        "starters": starters(),
    });
    println!(
        "{}",
        json!(["tell", { "type": "side", "data": { "sound": sound } }])
    );
}
