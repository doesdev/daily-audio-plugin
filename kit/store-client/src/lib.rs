//! A plugin's way to the store (`docs/decisions/0010`). The store is
//! a library of its own, `dap_store`, which every plugin loads and
//! none links, so that a process holds one copy of its engine however
//! many plugins are open in it. This finds that library, checks it
//! speaks the front this was built against, opens the store's file
//! through it, and gives the store's few verbs as Rust.
//!
//! A plugin must work without it. The library is put in place by the
//! setup; a plugin copied in by hand has none, and `Client::load` then
//! says so and the plugin goes on with whatever it does alone. Nothing
//! here is for the audio thread: every call may wait on the disk or on
//! another opener.

pub mod testing;

use libloading::Library;
use std::ffi::c_void;
use std::path::{Path, PathBuf};

/// The front this was built against (`dap_store::abi::ABI`).
pub const ABI: u32 = 1;

const FAILED: i64 = -1;
const NOTHING: i64 = -2;

#[repr(C)]
#[derive(Clone, Copy)]
struct Bytes {
    at: *const u8,
    len: usize,
}

fn bytes(of: &[u8]) -> Bytes {
    Bytes {
        at: of.as_ptr(),
        len: of.len(),
    }
}

type Open = unsafe extern "C" fn(Bytes) -> *mut c_void;
type Close = unsafe extern "C" fn(*mut c_void);
type Put =
    unsafe extern "C" fn(*const c_void, Bytes, *const Bytes, *const Bytes, usize, Bytes) -> i64;
type Get = unsafe extern "C" fn(*const c_void, Bytes, Bytes, *mut u8, usize) -> i64;
type Remove = unsafe extern "C" fn(*const c_void, Bytes, Bytes) -> i64;
type Keys = unsafe extern "C" fn(*const c_void, Bytes, *mut u8, usize) -> i64;
type Changed = unsafe extern "C" fn(*const c_void) -> i64;
type Said = unsafe extern "C" fn(*mut u8, usize) -> i64;

/// Why there is no store to use.
#[derive(Debug, PartialEq)]
pub enum Missing {
    /// The library is not there, or is not one: the loader's words.
    NoLibrary(String),
    /// It is there and speaks another front than this was built for.
    OtherFront { found: u32, wanted: u32 },
    /// It loaded and would not open the file: the store's words.
    WouldNotOpen(String),
}

impl std::fmt::Display for Missing {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::NoLibrary(said) => write!(f, "the store's library could not be loaded: {said}"),
            Self::OtherFront { found, wanted } => write!(
                f,
                "the store's library speaks front {found} and this plugin front {wanted}"
            ),
            Self::WouldNotOpen(said) => write!(f, "the store would not open: {said}"),
        }
    }
}

/// Whether a library speaking front `found` can be used by this build.
pub const fn agrees(found: u32) -> Result<(), Missing> {
    match found == ABI {
        true => Ok(()),
        false => Err(Missing::OtherFront { found, wanted: ABI }),
    }
}

/// The library's file name on this system.
pub const LIBRARY: &str = match () {
    _ if cfg!(windows) => "dap_store.dll",
    _ if cfg!(target_os = "macos") => "libdap_store.dylib",
    _ => "libdap_store.so",
};

/// The folder the setup puts the library in and the store keeps its
/// file in, under this machine's own application data at `local`:
/// never a roaming or a network one, since the engine wants a real
/// disk under it. The setup asks this too, so the two cannot differ.
pub fn home_in(local: &Path) -> PathBuf {
    local.join(kit::HOME).join("Store")
}

/// That folder for whoever is running this, if there is one.
pub fn home() -> Option<PathBuf> {
    let local = || std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"));
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .or_else(local)?;
    Some(home_in(&base))
}

/// An open store, through the one library.
pub struct Client {
    store: *mut c_void,
    close: Close,
    put: Put,
    get: Get,
    remove: Remove,
    keys: Keys,
    changed: Changed,
    said: Said,
    // Last, so it outlives every call made through it.
    _library: Library,
}

// The store behind the pointer takes its own lock for every call.
unsafe impl Send for Client {}
unsafe impl Sync for Client {}

impl Client {
    /// The store where the setup keeps it, if it is there.
    pub fn installed() -> Result<Self, Missing> {
        let home = home().ok_or_else(|| Missing::NoLibrary("no place to look".into()))?;
        Self::load(&home.join(LIBRARY), &home.join("store.db"))
    }

    /// Loads the library at `library` and opens the store in `file`.
    pub fn load(library: &Path, file: &Path) -> Result<Self, Missing> {
        let lost = |e: libloading::Error| Missing::NoLibrary(e.to_string());
        unsafe {
            let lib = Library::new(library).map_err(lost)?;
            let abi = *lib
                .get::<unsafe extern "C" fn() -> u32>(b"dap_store_abi\0")
                .map_err(lost)?;
            agrees(abi())?;
            let open = *lib.get::<Open>(b"dap_store_open\0").map_err(lost)?;
            let said = *lib.get::<Said>(b"dap_store_said\0").map_err(lost)?;
            let mut client = Self {
                store: std::ptr::null_mut(),
                close: *lib.get(b"dap_store_close\0").map_err(lost)?,
                put: *lib.get(b"dap_store_put\0").map_err(lost)?,
                get: *lib.get(b"dap_store_get\0").map_err(lost)?,
                remove: *lib.get(b"dap_store_remove\0").map_err(lost)?,
                keys: *lib.get(b"dap_store_keys\0").map_err(lost)?,
                changed: *lib.get(b"dap_store_changed\0").map_err(lost)?,
                said,
                _library: lib,
            };
            let path = file.to_string_lossy();
            client.store = open(bytes(path.as_bytes()));
            match client.store.is_null() {
                true => Err(Missing::WouldNotOpen(client.why())),
                false => Ok(client),
            }
        }
    }

    // Why the last call on this thread failed.
    fn why(&self) -> String {
        let mut text = vec![0u8; 512];
        let n = unsafe { (self.said)(text.as_mut_ptr(), text.len()) }.max(0) as usize;
        String::from_utf8_lossy(&text[..n.min(text.len())]).into_owned()
    }

    fn done(&self, answer: i64) -> Result<i64, String> {
        match answer == FAILED {
            true => Err(self.why()),
            false => Ok(answer),
        }
    }

    // What a call writes into the caller's room, however long: asked
    // again with room enough when the first room was too small.
    fn filled(&self, ask: impl Fn(*mut u8, usize) -> i64) -> Result<Option<Vec<u8>>, String> {
        let mut room = vec![0u8; 4096];
        loop {
            let len = match self.done(ask(room.as_mut_ptr(), room.len()))? {
                NOTHING => return Ok(None),
                len => len as usize,
            };
            if len <= room.len() {
                room.truncate(len);
                return Ok(Some(room));
            }
            // It may have grown again by the time it is asked for.
            room = vec![0u8; len + len / 4];
        }
    }

    /// Keeps `value` at `key` in `scope`, in place of what was there,
    /// with the name of who put it.
    pub fn put(&self, scope: &str, key: &str, value: &[u8], by: &str) -> Result<(), String> {
        self.put_all(scope, &[(key, value)], by)
    }

    /// Keeps every one of `values` in `scope`, or none of them.
    pub fn put_all(&self, scope: &str, values: &[(&str, &[u8])], by: &str) -> Result<(), String> {
        let keys: Vec<Bytes> = values.iter().map(|(k, _)| bytes(k.as_bytes())).collect();
        let vals: Vec<Bytes> = values.iter().map(|(_, v)| bytes(v)).collect();
        let answer = unsafe {
            (self.put)(
                self.store,
                bytes(scope.as_bytes()),
                keys.as_ptr(),
                vals.as_ptr(),
                values.len(),
                bytes(by.as_bytes()),
            )
        };
        self.done(answer).map(|_| ())
    }

    pub fn get(&self, scope: &str, key: &str) -> Result<Option<Vec<u8>>, String> {
        let (scope, key) = (bytes(scope.as_bytes()), bytes(key.as_bytes()));
        self.filled(|into, room| unsafe { (self.get)(self.store, scope, key, into, room) })
    }

    /// Takes `key` out of `scope`; whether it was there.
    pub fn remove(&self, scope: &str, key: &str) -> Result<bool, String> {
        let answer =
            unsafe { (self.remove)(self.store, bytes(scope.as_bytes()), bytes(key.as_bytes())) };
        self.done(answer).map(|n| n > 0)
    }

    /// The keys of `scope`, in order.
    pub fn keys(&self, scope: &str) -> Result<Vec<String>, String> {
        let scope = bytes(scope.as_bytes());
        let all =
            self.filled(|into, room| unsafe { (self.keys)(self.store, scope, into, room) })?;
        Ok(all
            .unwrap_or_default()
            .split(|b| *b == 0)
            .filter(|key| !key.is_empty())
            .map(|key| String::from_utf8_lossy(key).into_owned())
            .collect())
    }

    /// A number that moves when another opener changes the store, and
    /// not when this one does: asked each tick of an editor, it says
    /// cheaply whether there is anything new to read.
    pub fn changed(&self) -> Result<i64, String> {
        self.done(unsafe { (self.changed)(self.store) })
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        unsafe { (self.close)(self.store) };
    }
}
