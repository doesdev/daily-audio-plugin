//! For tests that need the store as a plugin finds it: the library
//! itself, built. A test of one crate does not build another crate's
//! library by itself, so this asks cargo for it, once.

use crate::LIBRARY;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

// Where cargo puts what it builds for this profile: a test runs from
// its `deps` folder.
fn built() -> PathBuf {
    let exe = std::env::current_exe().expect("a test knows where it runs from");
    let deps = exe.parent().expect("a test runs from a folder");
    deps.parent().unwrap_or(deps).to_path_buf()
}

/// The store's library, built for the profile the test was, once for
/// every test in the process.
pub fn library() -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| {
            let dir = built();
            let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()));
            cargo.args(["build", "--quiet", "-p", "kit-store"]);
            if dir.file_name().is_some_and(|n| n == "release") {
                cargo.arg("--release");
            }
            let done = cargo.status().expect("cargo can be run");
            assert!(done.success(), "the store did not build");
            let path = dir.join(LIBRARY);
            assert!(path.exists(), "{} was not built", path.display());
            path
        })
        .clone()
}
