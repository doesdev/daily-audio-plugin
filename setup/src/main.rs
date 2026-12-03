//! `dap-setup`: one file that installs, updates and removes every
//! Daily Audio Plugin for this user (`docs/setup.md`).
//!
//! Double-clicked it will open a window with a tick for each plugin;
//! that window is designed and not yet built. Until it is, this is
//! the part underneath, which the release's checks drive from a
//! terminal:
//!
//! ```text
//! dap-setup --carries                 when it was made and what is inside
//! dap-setup --plan [--only a,b]       what a run would do
//! dap-setup --install [--only a,b]    do it: ticked are --only's, or all
//! dap-setup --remove-all              take every plugin out
//!   --pack FILE     read plugins from FILE, not from inside
//!   --local DIR     use DIR in place of %LOCALAPPDATA%
//! ```

mod install;
mod pack;
mod plan;

use install::{Layout, Outcome};
use pack::Pack;
use plan::{Step, Will};
use std::path::PathBuf;
use std::process::ExitCode;

static CARRIED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/carry.bin"));

fn value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == flag)
        .and_then(|at| args.get(at + 1).cloned())
}

fn line(pack: &Pack, step: &Step) -> String {
    let plugin = pack.find(&step.id).expect("a step is for a carried plugin");
    let (name, version) = (&plugin.name, &plugin.version);
    match &step.will {
        Will::Install => format!("{name}: will install {version}"),
        Will::Update { from } if from.is_empty() => format!("{name}: will update to {version}"),
        Will::Update { from } => format!("{name}: will update {from} to {version}"),
        Will::Keep => format!("{name}: up to date at {version}"),
        Will::Newer { has } => {
            format!("{name}: {has} is installed, newer than this setup's {version}")
        }
        Will::Remove { had } if had.is_empty() => format!("{name}: will be removed"),
        Will::Remove { had } => format!("{name}: {had} will be removed"),
        Will::Nothing => format!("{name}: not installed"),
    }
}

fn run(args: &[String]) -> Result<Vec<String>, String> {
    let from_file = value(args, "--pack")
        .map(|file| std::fs::read(&file).map_err(|e| format!("{file}: {e}")))
        .transpose()?;
    let pack = Pack::read(from_file.as_deref().unwrap_or(CARRIED)).map_err(|broken| broken.0)?;
    let has = |flag: &str| args.iter().any(|arg| arg == flag);
    if has("--carries") {
        return Ok([format!("Made {}", pack.made)]
            .into_iter()
            .chain(
                pack.plugins
                    .iter()
                    .map(|plugin| format!("{} {} ({})", plugin.name, plugin.version, plugin.id)),
            )
            .collect());
    }
    let local = value(args, "--local")
        .or_else(|| std::env::var("LOCALAPPDATA").ok())
        .map(PathBuf::from)
        .ok_or("there is no %LOCALAPPDATA% to install into: name a folder with --local")?;
    let layout = Layout::user(&local);
    let only: Option<Vec<String>> =
        value(args, "--only").map(|ids| ids.split(',').map(str::to_string).collect());
    if let Some(unknown) = only.iter().flatten().find(|id| pack.find(id).is_none()) {
        return Err(format!("this setup carries no plugin called {unknown}"));
    }
    let now = install::installed(&layout, &pack.plugins);
    let ticked = |id: &str| match (&only, has("--remove-all")) {
        (_, true) => false,
        (Some(ids), _) => ids.iter().any(|one| one == id),
        // With nothing named, what is there stays and the rest goes
        // in: a run with no choices never removes anything.
        (None, _) => true,
    };
    // --only names what to install or update; it removes nothing else.
    let steps: Vec<Step> = plan::plan(&pack.plugins, &now, ticked)
        .into_iter()
        .map(|step| match (&step.will, has("--remove-all")) {
            (Will::Remove { .. }, false) => Step {
                id: step.id,
                will: Will::Keep,
            },
            _ => step,
        })
        .collect();
    if has("--plan") {
        // Each plugin's line, then what the button would say.
        return Ok(steps
            .iter()
            .map(|step| line(&pack, step))
            .chain([plan::says(&steps).unwrap_or_else(|| "Nothing to do".to_string())])
            .collect());
    }
    if !has("--install") && !has("--remove-all") {
        return Err(
            "the window is not built yet: use --carries, --plan, --install or --remove-all".into(),
        );
    }
    let outcomes = install::apply(&pack, &steps, &layout);
    let failed: Vec<&String> = outcomes
        .iter()
        .filter_map(|(_, outcome)| match outcome {
            Outcome::Failed(why) => Some(why),
            _ => None,
        })
        .collect();
    if !failed.is_empty() {
        return Err(failed
            .iter()
            .map(|why| why.as_str())
            .collect::<Vec<_>>()
            .join("\n"));
    }
    Ok(outcomes
        .iter()
        .filter_map(|(id, outcome)| {
            let plugin = pack.find(id)?;
            let said = match outcome {
                Outcome::Installed => format!("installed {}", plugin.version),
                Outcome::Updated => format!("updated to {}", plugin.version),
                Outcome::Removed => "removed".to_string(),
                Outcome::Left | Outcome::Failed(_) => return None,
            };
            Some(format!("{}: {said}", plugin.name))
        })
        .collect())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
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
