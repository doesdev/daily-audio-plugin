// The setup carries the plugins inside itself. A release build names
// the pack with DAP_CARRY (`npm run setup -- build` does); any other
// build carries nothing, and says so when asked.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-env-changed=DAP_CARRY");
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("carry.bin");
    let carried = match env::var("DAP_CARRY") {
        Ok(path) if !path.is_empty() => {
            println!("cargo:rerun-if-changed={path}");
            fs::read(&path).unwrap_or_else(|e| panic!("DAP_CARRY names {path}: {e}"))
        }
        _ => Vec::new(),
    };
    fs::write(&out, carried).expect("OUT_DIR can be written");
}
