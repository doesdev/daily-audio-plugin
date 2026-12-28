//! A file of plugins, opened.
//!
//! One that has been opened stays open for as long as the program
//! runs. A plugin may leave a thread behind, or a window's class, or
//! something to be run as another thread ends, and a library let go
//! from under any of them brings the host down. What it costs is a
//! file that cannot be replaced until the host is closed, which is so
//! in any host.
//!
//! It is told when it is done with all the same (`Library::leave`):
//! some have threads to stop, and take the whole process down as it
//! ends if they were never told to.

use crate::held::Kind;
use crate::{Format, Held, Refused, clap, vst3};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// What a plugin is, as its library lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct Listed {
    pub format: Format,
    /// What it goes by in a project: never changed by its maker.
    pub id: String,
    pub name: String,
    pub maker: String,
    pub version: String,
    /// What kind it is, in the format's own words.
    pub features: Vec<String>,
}

impl Listed {
    fn is(&self, word: &str) -> bool {
        self.features.iter().any(|has| has == word)
    }

    /// Whether it takes a sound in and gives one out.
    pub fn is_effect(&self) -> bool {
        match self.format {
            Format::Clap => self.is("audio-effect"),
            // Some say nothing of what they are, and are effects.
            Format::Vst3 => self.is("Fx") || !self.is("Instrument"),
        }
    }

    /// Whether it makes a sound from what is played to it. One that
    /// says it is both is an effect.
    pub fn is_instrument(&self) -> bool {
        let word = match self.format {
            Format::Clap => "instrument",
            Format::Vst3 => "Instrument",
        };
        self.is(word) && !self.is_effect()
    }

    /// Whether it is there for the notes it makes of those played to it.
    /// Only a CLAP can say so.
    pub fn is_note_effect(&self) -> bool {
        self.format == Format::Clap && self.is("note-effect")
    }

    pub(crate) fn kind(&self) -> Kind {
        match () {
            () if self.is_instrument() => Kind::Instrument,
            () if self.is_note_effect() => Kind::Notes,
            () => Kind::Other,
        }
    }
}

enum Inside {
    Clap(clap::Inside),
    Vst3(vst3::Inside),
}

impl Inside {
    // Told that it is done with, once.
    fn leave(&self) {
        match self {
            Self::Clap(inside) => inside.leave(),
            Self::Vst3(inside) => inside.leave(),
        }
    }
}

/// An open file of plugins.
pub struct Library {
    file: PathBuf,
    format: Format,
    inside: Inside,
    plugins: Vec<Listed>,
    alone: Option<unsafe extern "C" fn()>,
    // Held by each plugin made from it that lives.
    lives: Arc<()>,
    left: AtomicBool,
}

// The factory may be asked from any thread, by the format's rules.
unsafe impl Send for Library {}
unsafe impl Sync for Library {}

static OPEN: Mutex<Vec<&'static Library>> = Mutex::new(Vec::new());

/// What a library called `name` is called as a file on this system.
pub fn file_of(name: &str) -> String {
    let name = name.replace('-', "_");
    format!(
        "{}{name}{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    )
}

// Opened so that a library its maker put beside it is found there, as
// a host opens it.
#[cfg(windows)]
unsafe fn load(file: &Path) -> Result<libloading::Library, libloading::Error> {
    use libloading::os::windows::{LOAD_WITH_ALTERED_SEARCH_PATH, Library};
    unsafe { Library::load_with_flags(file, LOAD_WITH_ALTERED_SEARCH_PATH) }.map(Into::into)
}

#[cfg(not(windows))]
unsafe fn load(file: &Path) -> Result<libloading::Library, libloading::Error> {
    unsafe { libloading::Library::new(file) }
}

impl Library {
    /// Opens a file, or gives the one that is open already. This runs
    /// what is in the file: only for one that was asked for by name.
    /// What it is opened as goes by its name too.
    pub fn open(file: &Path) -> Result<&'static Self, Refused> {
        Self::open_as(file, Format::of(file).unwrap_or(Format::Clap))
    }

    /// The same as one format or the other, whatever it is called: ours
    /// are both in one library.
    pub fn open_as(file: &Path, format: Format) -> Result<&'static Self, Refused> {
        let file = std::path::absolute(file).map_err(|_| Refused::Missing)?;
        // Held while it opens, so two that ask at once open it once.
        let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(found) = open.iter().find(|one| one.is(&file, format)) {
            return Ok(found);
        }
        if !file.exists() {
            return Err(Refused::Missing);
        }

        let why = |e: libloading::Error| Refused::NotALibrary(e.to_string());
        let inner = match format {
            Format::Clap => file.clone(),
            Format::Vst3 => vst3::inner(&file)?,
        };
        let library = unsafe { load(&inner) }.map_err(why)?;
        let is_one = match format {
            Format::Clap => clap::Inside::is_in(&library),
            Format::Vst3 => vst3::Inside::is_in(&library),
        };
        if !is_one {
            return Err(Refused::NotAPlugin);
        }
        let alone = unsafe { library.get::<unsafe extern "C" fn()>(b"dap_alone\0") }
            .ok()
            .map(|f| *f);
        // From here its own code runs, and it stays.
        let library: &'static libloading::Library = Box::leak(Box::new(library));
        let (inside, plugins) = match format {
            Format::Clap => {
                let inside = clap::Inside::open(library, &inner)?;
                let listed = inside.listed();
                (Inside::Clap(inside), listed)
            }
            Format::Vst3 => {
                let inside = vst3::Inside::open(library, &inner, alone.is_some())?;
                let listed = inside.listed();
                (Inside::Vst3(inside), listed)
            }
        };
        let Some(plugins) = plugins else {
            inside.leave();
            return Err(Refused::NotAPlugin);
        };
        let made: &'static Self = Box::leak(Box::new(Self {
            file,
            format,
            inside,
            plugins,
            alone,
            lives: Arc::default(),
            left: AtomicBool::new(false),
        }));
        open.push(made);
        Ok(made)
    }

    /// Tells every library that nothing is held from any more that it is
    /// done with, and how many were told. For as the program that holds
    /// them ends, or the plugin that does is let go of. One that is asked
    /// for again after is opened again.
    pub fn leave() -> usize {
        let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
        let before = open.len();
        open.retain(|one| {
            one.left.store(true, Ordering::SeqCst);
            let lives = Arc::strong_count(&one.lives) > 1;
            match lives {
                true => one.left.store(false, Ordering::SeqCst),
                false => one.inside.leave(),
            }
            lives
        });
        before - open.len()
    }

    fn is(&self, file: &Path, format: Format) -> bool {
        self.file == file && self.format == format
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    /// What is in it, in its own order.
    pub fn plugins(&self) -> &[Listed] {
        &self.plugins
    }

    /// Tells one of ours to keep to this process, so that nothing a
    /// test sends comes out of a host someone has open. Whether it
    /// could be told: another maker's cannot.
    pub fn alone(&self) -> bool {
        let Some(alone) = self.alone else {
            return false;
        };
        unsafe { alone() };
        true
    }

    /// A new one of the plugin that goes by `id`. It belongs to the
    /// thread that asks for it.
    pub fn make(&self, id: &str) -> Result<Held, Refused> {
        self.made(id, false)
    }

    /// The same as a copy of one there already is, which it stands in for
    /// or is tried in place of: one of ours then says nothing to the
    /// others and sends them no sound. Another maker's knows no
    /// difference.
    pub fn copy(&self, id: &str) -> Result<Held, Refused> {
        self.made(id, true)
    }

    fn made(&self, id: &str, copy: bool) -> Result<Held, Refused> {
        let listed = self.plugins.iter().find(|one| one.id == id);
        let kind = listed.ok_or(Refused::Unknown)?.kind();
        let lives = self.lives.clone();
        if self.left.load(Ordering::SeqCst) {
            return Err(Refused::WouldNotStart);
        }
        let mut held = match &self.inside {
            Inside::Clap(inside) => Held::new(inside.make(id, copy)?, kind),
            Inside::Vst3(inside) => Held::new(inside.make(id, copy)?, kind),
        };
        held.of_library(lives);
        Ok(held)
    }
}
