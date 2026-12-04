//! The setup a person runs: no console behind it. With no arguments
//! it opens the window; with arguments it does as `dap-setup-cli`
//! does, silently, and says how it went by its exit code.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // No arguments is a double click; the others are the window too.
    #[cfg(windows)]
    {
        let windowed = ["--self-test", "--uninstall"];
        if args.is_empty() || windowed.contains(&args[0].as_str()) {
            return dap_setup::window::main(&args);
        }
    }
    match dap_setup::run(&args) {
        Ok(lines) => {
            lines.iter().for_each(|line| println!("{line}"));
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("dap-setup: {why}");
            ExitCode::FAILURE
        }
    }
}
