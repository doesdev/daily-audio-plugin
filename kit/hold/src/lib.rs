//! Holds plugins that are installed on this machine and runs them, as
//! a host does: ours and any other maker's, each from its own file, as
//! a CLAP or as a VST3. It knows nothing of the kit, since what it holds
//! may be nobody's we know. What a held plugin is and does is said once
//! here, and `clap` and `vst3` are two ways of doing it.
//!
//! A `Library` is a file of plugins, opened. A `Held` is one plugin
//! made from it, and belongs to the thread that made it: its settings,
//! what it saves, how late it is. `Held::start` gives a `Runs`, which
//! is the same plugin's other half and goes to the audio thread. That
//! a call is made from the wrong one is a thing the compiler says:
//!
//! ```compile_fail,E0277
//! fn to_another_thread(held: kit_hold::Held) {
//!     std::thread::spawn(move || held.latency());
//! }
//! ```

mod clap;
mod editor;
mod held;
mod installed;
mod library;
mod marks;
mod runs;
mod song;
mod vst3;

pub use editor::Editor;
pub use held::{Asked, Held, Output, Setting};
pub use installed::{Format, Installed, folders, installed};
pub use library::{Library, Listed, file_of};
pub use runs::{Moved, Note, Runs, What};
pub use song::Song;

/// Why a plugin is not held, in words for whoever asked for it.
#[derive(Debug, Clone, PartialEq)]
pub enum Refused {
    /// There is no such file.
    Missing,
    /// The file could not be opened as a library, and what the system
    /// said of it.
    NotALibrary(String),
    /// A library, with no plugin in it that can be read.
    NotAPlugin,
    /// The library has no plugin of that name.
    Unknown,
    /// It was opened or made, and said no.
    WouldNotStart,
    /// It would not be made ready to play at that rate.
    WouldNotRun,
    /// It is playing, and can only be started once.
    Running,
    /// It would not give what it saves, or has nothing to.
    WouldNotSave,
    /// It would not take what it was given as its own.
    NotItsState,
    /// It has no editor, or none for this system.
    NoEditor,
    /// Its editor is open, and there is only one.
    Showing,
    /// It has an editor and would not show it.
    WouldNotShow,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let words = match self {
            Self::Missing => "It is not on this computer",
            Self::NotALibrary(why) => return write!(f, "The file could not be opened: {why}"),
            Self::NotAPlugin => "The file has no plugin in it",
            Self::Unknown => "The file no longer has this plugin in it",
            Self::WouldNotStart => "The plugin would not start",
            Self::WouldNotRun => "The plugin would not play at this rate",
            Self::Running => "The plugin is already playing",
            Self::WouldNotSave => "The plugin would not say what its settings are",
            Self::NotItsState => "The plugin would not take the settings it was given",
            Self::NoEditor => "The plugin has no window of its own",
            Self::Showing => "The plugin's window is already open",
            Self::WouldNotShow => "The plugin would not open its window",
        };
        f.write_str(words)
    }
}

impl std::error::Error for Refused {}

// A plugin's words, from a buffer it filled or a string it keeps.
fn words(from: &[std::ffi::c_char]) -> String {
    let bytes: Vec<u8> = from
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| *c as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

unsafe fn text(from: *const std::ffi::c_char) -> String {
    match from.is_null() {
        true => String::new(),
        false => unsafe { std::ffi::CStr::from_ptr(from) }
            .to_string_lossy()
            .into_owned(),
    }
}
