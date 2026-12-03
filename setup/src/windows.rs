//! What only Windows can do for the setup: ask for an administrator,
//! and keep the setup's own place in Installed apps and the Start
//! menu. Done by Windows' own tools, started without a window, so
//! there is little here to get wrong: `reg.exe` for the registry and
//! PowerShell for the shortcut and for starting the setup elevated.

use crate::install::Layout;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Start a tool with no console window flashing up behind the setup.
const NO_WINDOW: u32 = 0x0800_0000;
/// Where the setup is listed for this user in Installed apps.
const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\DailyAudioPlugin";
const NAME: &str = "Daily Audio Plugin";
const EXE: &str = "dap-setup.exe";
/// What Start-Process gives back when the administrator prompt is
/// refused: Windows' own number for "cancelled by the user".
const CANCELLED: i32 = 1223;

fn quiet(program: &str) -> Command {
    let mut command = Command::new(program);
    command.creation_flags(NO_WINDOW);
    command
}

fn powershell(script: &str) -> Option<i32> {
    quiet("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
        ])
        .arg(script)
        .status()
        .ok()
        .and_then(|status| status.code())
}

// A string as PowerShell reads it literally.
fn lit(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

fn shortcut() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|roaming| {
        PathBuf::from(roaming)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join(format!("{NAME}.lnk"))
    })
}

/// Starts this setup again as an administrator to make Common Files
/// match what the user whose `%LOCALAPPDATA%` is `local` has (`on`),
/// or to clear it, and waits. Why not, if not.
pub fn system(local: &Path, on: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let off = if on { "" } else { " --off" };
    let args = format!("--system --local \"{}\"{off}", local.display());
    let script = format!(
        "try {{ $p = Start-Process -FilePath {} -ArgumentList {} -Verb RunAs -Wait -PassThru; \
         exit $p.ExitCode }} catch {{ exit {CANCELLED} }}",
        lit(&exe.to_string_lossy()),
        lit(&args),
    );
    match powershell(&script) {
        Some(0) => Ok(()),
        Some(CANCELLED) => Err("Windows was not given an administrator.".into()),
        _ => Err("A host may have one of the plugins open: close it and run Setup again.".into()),
    }
}

/// After a run. With plugins left: the setup keeps a copy of itself
/// beside its record, and is listed in Installed apps and the Start
/// menu, which is how a plugin is changed or removed later. With
/// none left: all of that goes.
// What removes the setup's own folder outlives the setup on purpose.
#[allow(clippy::zombie_processes)]
pub fn settle(layout: &Layout, made: &str, any_left: bool) {
    let kept = layout.home.join(EXE);
    let running = std::env::current_exe().ok();
    let from_home = running
        .as_ref()
        .is_some_and(|exe| exe.parent() == Some(layout.home.as_path()));
    if any_left {
        if let (false, Some(exe)) = (from_home, &running) {
            let _ = std::fs::create_dir_all(&layout.home);
            let _ = std::fs::copy(exe, &kept);
        }
        let kept_text = kept.to_string_lossy();
        let add = |name: &str, kind: &str, data: &str| {
            let _ = quiet("reg.exe")
                .args(["add", KEY, "/v", name, "/t", kind, "/d", data, "/f"])
                .status();
        };
        add("DisplayName", "REG_SZ", NAME);
        add("DisplayVersion", "REG_SZ", made);
        add("Publisher", "REG_SZ", NAME);
        add("InstallLocation", "REG_SZ", &layout.home.to_string_lossy());
        add("DisplayIcon", "REG_SZ", &kept_text);
        add("ModifyPath", "REG_SZ", &format!("\"{kept_text}\""));
        add(
            "UninstallString",
            "REG_SZ",
            &format!("\"{kept_text}\" --uninstall"),
        );
        add("NoRepair", "REG_DWORD", "1");
        if let Some(link) = shortcut() {
            powershell(&format!(
                "$s = (New-Object -ComObject WScript.Shell).CreateShortcut({}); \
                 $s.TargetPath = {}; $s.Description = {}; $s.Save()",
                lit(&link.to_string_lossy()),
                lit(&kept_text),
                lit("Install, update or remove Daily Audio Plugin's plugins"),
            ));
        }
        return;
    }
    let _ = quiet("reg.exe").args(["delete", KEY, "/f"]).status();
    if let Some(link) = shortcut() {
        let _ = std::fs::remove_file(link);
    }
    match from_home {
        // A program cannot delete itself while it runs: something
        // that waits for it to end does, and nothing is left behind.
        true => {
            let _ = quiet("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-Command"])
                .arg(format!(
                    "Wait-Process -Id {} -ErrorAction SilentlyContinue; \
                     Remove-Item -LiteralPath {} -Recurse -Force",
                    std::process::id(),
                    lit(&layout.home.to_string_lossy()),
                ))
                .spawn();
        }
        false => {
            let _ = std::fs::remove_dir_all(&layout.home);
        }
    }
}

/// Opens a folder in Explorer, which is left to itself.
#[allow(clippy::zombie_processes)]
pub fn open_folder(folder: &Path) {
    let _ = Command::new("explorer.exe").arg(folder).spawn();
}
