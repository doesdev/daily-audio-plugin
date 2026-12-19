//! `dap-setup`: one file that installs, updates and removes every
//! Daily Audio Plugin for this user (`docs/setup.md`).
//!
//! Double-clicked, `dap-setup.exe` opens a window with a tick for
//! each plugin. With arguments it is driven from a terminal, which is
//! how the release's checks use `dap-setup-cli`, the same thing with
//! a console:
//!
//! ```text
//! --carries                 when it was made and what is inside
//! --store                   the store's library it carries, and its version
//! --plan [--only a,b]       what a run would do, then the button's words
//! --install [--only a,b]    install or update those, or all
//! --remove-all              take every plugin out
//! --state [--ticked a,b]    what the window is told, as JSON
//! --system [--off]        make Common Files match this user's VST3s, or clear it
//!   --pack FILE     read plugins from FILE, not from inside
//!   --local DIR     use DIR in place of %LOCALAPPDATA%
//!   --common DIR    use DIR in place of %CommonProgramFiles%
//! ```

pub mod install;
pub mod pack;
pub mod plan;
pub mod session;
pub mod view;
#[cfg(windows)]
pub mod window;
#[cfg(windows)]
pub mod windows;

use install::{Layout, Outcome};
use pack::Pack;
use plan::{Step, Will};
use std::path::PathBuf;

/// The plugins this build carries; empty unless a release built it.
pub static CARRIED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/carry.bin"));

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

/// The setup driven by arguments: what it prints, or why it stopped.
pub fn run(args: &[String]) -> Result<Vec<String>, String> {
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
    // The library every plugin shares (docs/decisions/0010) is not a
    // plugin and is not listed with them: a release asks for it here.
    if has("--store") {
        return match &pack.store {
            Some(store) => Ok(vec![format!("{} {}", store.name, store.version)]),
            None => Err("this setup carries no store".into()),
        };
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
    // What the elevated copy of the setup runs, and nothing else:
    // Common Files made to match what this user has, or cleared.
    if has("--system") {
        let common = value(args, "--common")
            .or_else(|| std::env::var("CommonProgramFiles").ok())
            .map(PathBuf::from)
            .ok_or("there is no Common Files folder on this machine")?;
        install::mirror(&pack, &now, &Layout::system(&common), !has("--off"))?;
        return Ok(Vec::new());
    }
    // For the checks, on Windows: the two things only a real machine
    // can do, done without the window. `--settle` lists or unlists
    // the setup by whether any plugin is installed; `--raise` makes
    // the Common Files copy the way the window does, by starting the
    // setup again as an administrator.
    #[cfg(windows)]
    {
        if has("--settle") {
            windows::settle(&layout, &pack.made, !now.is_empty());
            return Ok(Vec::new());
        }
        if has("--raise") {
            windows::system(&local, !has("--off"))?;
            return Ok(Vec::new());
        }
    }
    if has("--state") {
        let ticked = match value(args, "--ticked") {
            Some(ids) => ids.split(',').map(str::to_string).collect(),
            None => view::ticked_at_first(&pack, &now),
        };
        let system = install::system_noted(&layout);
        return Ok(vec![
            view::state(&pack, &now, &ticked, system, &layout).to_string(),
        ]);
    }
    if has("--plan") {
        // Each plugin's line, then what the button would say.
        return Ok(steps
            .iter()
            .map(|step| line(&pack, step))
            .chain([plan::says(&steps).unwrap_or_else(|| "Nothing to do".to_string())])
            .collect());
    }
    if !has("--install") && !has("--remove-all") {
        return Err("use --carries, --store, --plan, --state, --install or --remove-all".into());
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
