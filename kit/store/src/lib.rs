//! What every plugin keeps in common (`docs/decisions/0010`): one
//! file on this machine, opened through one copy of the engine in each
//! process, holding what a person's plugins keep between projects and
//! what they tell each other while they run. Never a project's own
//! state: that is the host's to keep.
//!
//! In its first form it is one table of values under a scope and a
//! key. A scope is whose it is and what kind (`presets/brimful`,
//! `song`); a value is bytes, and who put it there goes with it.
//! Tables with columns of their own come with the first thing that
//! needs to be asked a question a key cannot answer.
//!
//! `Store` is the store. `abi` is the same behind a C front, which is
//! how a plugin reaches it: the plugin loads this library and does not
//! link it, so that every plugin in a process shares one engine.

pub mod abi;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The schema this build reads and writes. A file with a higher
/// number is a later build's, and is left alone.
pub const SCHEMA: u32 = 1;

// How long a write waits for another opener to finish its own.
const WAIT: Duration = Duration::from_secs(5);
// How long before an opening that was refused for now is tried again.
const AGAIN: Duration = Duration::from_millis(10);

#[derive(Debug)]
pub enum Error {
    /// The file was last written by a later build, at this schema.
    Newer(u32),
    /// Asked for something a store does not keep, and why.
    Refused(&'static str),
    /// The engine's own words.
    Engine(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Newer(v) => write!(
                f,
                "the store was written by a later version (schema {v}, this reads {SCHEMA})"
            ),
            Self::Refused(why) => f.write_str(why),
            Self::Engine(said) => f.write_str(said),
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Engine(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

// Each step takes the schema from its place in the list to the next.
// A step is never changed once a build with it has shipped: a new
// schema is a new step.
const STEPS: [&str; SCHEMA as usize] = ["CREATE TABLE kept (
        scope TEXT NOT NULL,
        key TEXT NOT NULL,
        value BLOB NOT NULL,
        by TEXT NOT NULL,
        at INTEGER NOT NULL,
        PRIMARY KEY (scope, key)
    ) WITHOUT ROWID;"];

// A name is some text with no nought in it: keys are handed across
// the front ended by one.
fn named(what: &str) -> Result<()> {
    match what.is_empty() || what.contains('\0') {
        true => Err(Error::Refused(
            "a scope and a key must each have a name, with no nought in it",
        )),
        false => Ok(()),
    }
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// One opener of the store. Any number may have the same file open,
/// in this process or another.
pub struct Store(Mutex<Connection>);

// Why an opening stopped, with the engine's own error kept whole so
// that being refused for now can be told from being refused.
enum Opening {
    Engine(rusqlite::Error),
    Newer(u32),
}

impl From<rusqlite::Error> for Opening {
    fn from(e: rusqlite::Error) -> Self {
        Self::Engine(e)
    }
}

// Whether the engine refused only because another opener was at work.
fn busy(e: &rusqlite::Error) -> bool {
    use rusqlite::ErrorCode::{DatabaseBusy, DatabaseLocked};
    matches!(e.sqlite_error_code(), Some(DatabaseBusy | DatabaseLocked))
}

impl Store {
    /// Opens the store at `path`, making it or bringing it up to this
    /// build's schema if need be.
    ///
    /// Several may open a file that is not there yet at the same
    /// moment: two editors in a host that opens a whole project at
    /// once do. The engine does not wait for another opener while it
    /// is being made to keep its log beside it, it refuses at once,
    /// so being refused for that is tried again here for as long as
    /// any other call would wait.
    pub fn open(path: &Path) -> Result<Self> {
        let began = Instant::now();
        loop {
            match Self::open_once(path) {
                Err(Opening::Engine(e)) if busy(&e) && began.elapsed() < WAIT => {
                    std::thread::sleep(AGAIN);
                }
                Err(Opening::Engine(e)) => return Err(e.into()),
                Err(Opening::Newer(found)) => return Err(Error::Newer(found)),
                Ok(store) => return Ok(store),
            }
        }
    }

    fn open_once(path: &Path) -> std::result::Result<Self, Opening> {
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(WAIT)?;
        let found: u32 = conn.query_row("PRAGMA user_version", (), |r| r.get(0))?;
        if found > SCHEMA {
            return Err(Opening::Newer(found));
        }
        // Readers and a writer at once, and a commit that survives the
        // process dying; one that survives the power going is not
        // worth a disk flush on every write of what can be made again.
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        if found < SCHEMA {
            // Whoever gets here first does it; the rest find it done.
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let at: u32 = tx.query_row("PRAGMA user_version", (), |r| r.get(0))?;
            // Found done, nothing is written: a write here would look
            // to every other opener like something had changed.
            if at < SCHEMA {
                for step in &STEPS[(at as usize).min(STEPS.len())..] {
                    tx.execute_batch(step)?;
                }
                tx.pragma_update(None, "user_version", SCHEMA)?;
                tx.commit()?;
            }
        }
        Ok(Self(Mutex::new(conn)))
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        // A panic while it was held leaves nothing half done: every
        // write is one statement or one transaction.
        self.0.lock().unwrap_or_else(|held| held.into_inner())
    }

    /// Keeps `value` at `key` in `scope`, in place of what was there,
    /// with the name of who put it.
    pub fn put(&self, scope: &str, key: &str, value: &[u8], by: &str) -> Result<()> {
        self.put_all(scope, &[(key, value)], by)
    }

    /// Keeps every one of `values` in `scope`, or none of them.
    pub fn put_all(&self, scope: &str, values: &[(&str, &[u8])], by: &str) -> Result<()> {
        named(scope)?;
        values.iter().try_for_each(|(key, _)| named(key))?;
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        for (key, value) in values {
            tx.execute(
                "INSERT INTO kept (scope, key, value, by, at) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (scope, key) DO UPDATE
                 SET value = excluded.value, by = excluded.by, at = excluded.at",
                params![scope, key, value, by, now()],
            )?;
        }
        Ok(tx.commit()?)
    }

    pub fn get(&self, scope: &str, key: &str) -> Result<Option<Vec<u8>>> {
        let found = self.conn().query_row(
            "SELECT value FROM kept WHERE scope = ?1 AND key = ?2",
            [scope, key],
            |r| r.get(0),
        );
        Ok(found.optional()?)
    }

    /// Who last put what is at `key`.
    pub fn by(&self, scope: &str, key: &str) -> Result<Option<String>> {
        let found = self.conn().query_row(
            "SELECT by FROM kept WHERE scope = ?1 AND key = ?2",
            [scope, key],
            |r| r.get(0),
        );
        Ok(found.optional()?)
    }

    /// Takes `key` out of `scope`; whether it was there.
    pub fn remove(&self, scope: &str, key: &str) -> Result<bool> {
        let gone = self.conn().execute(
            "DELETE FROM kept WHERE scope = ?1 AND key = ?2",
            [scope, key],
        )?;
        Ok(gone > 0)
    }

    /// The keys of `scope`, in order.
    pub fn keys(&self, scope: &str) -> Result<Vec<String>> {
        let conn = self.conn();
        let mut found = conn.prepare("SELECT key FROM kept WHERE scope = ?1 ORDER BY key")?;
        let keys = found.query_map([scope], |r| r.get(0))?;
        Ok(keys.collect::<rusqlite::Result<_>>()?)
    }

    /// A number that moves when another opener changes the file, and
    /// not when this one does: asked each tick, it says cheaply
    /// whether there is anything new to read.
    pub fn changed(&self) -> Result<i64> {
        Ok(self
            .conn()
            .query_row("PRAGMA data_version", (), |r| r.get(0))?)
    }
}
