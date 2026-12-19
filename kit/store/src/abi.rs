//! The store behind a C front: what a plugin calls once it has loaded
//! this library. Plain numbers and bytes cross it and nothing else,
//! so a plugin built today and a store built next year still agree.
//!
//! The front has a number, `ABI`. A function here is never changed
//! or taken away once shipped; a new need is a new function, and the
//! number goes up only if an old one must change its meaning, which a
//! plugin then sees and stands back from.
//!
//! Every function that can fail returns a number under nought when it
//! does, and `dap_store_said` then gives the reason, as text, for the
//! thread that asked. Nothing here panics across the front.

use crate::{Error, Store};
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

/// The front's number.
pub const ABI: u32 = 1;

/// What a failed call returns.
pub const FAILED: i64 = -1;
/// What `dap_store_get` returns for a key that is not there.
pub const NOTHING: i64 = -2;

/// Bytes the caller owns for the length of the call: text as UTF-8
/// with no ending nought, or a value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bytes {
    pub at: *const u8,
    pub len: usize,
}

impl Bytes {
    fn read<'a>(self) -> &'a [u8] {
        match self.at.is_null() || self.len == 0 {
            true => &[],
            false => unsafe { std::slice::from_raw_parts(self.at, self.len) },
        }
    }

    fn text<'a>(self) -> Result<&'a str, Error> {
        std::str::from_utf8(self.read()).map_err(|_| Error::Refused("a name that is not text"))
    }
}

thread_local! {
    static SAID: RefCell<String> = const { RefCell::new(String::new()) };
}

// Runs `f`, turning a failure or a panic into FAILED and its reason.
fn tried(f: impl FnOnce() -> Result<i64, Error>) -> i64 {
    let done = catch_unwind(AssertUnwindSafe(f));
    let why = match done {
        Ok(Ok(n)) => return n,
        Ok(Err(e)) => e.to_string(),
        Err(_) => "the store stopped in the middle of that".to_string(),
    };
    SAID.with(|said| *said.borrow_mut() = why);
    FAILED
}

fn of<'a>(store: *const Store) -> Result<&'a Store, Error> {
    unsafe { store.as_ref() }.ok_or(Error::Refused("no store"))
}

// As much of `from` as fits in the caller's room, and its whole
// length, so a caller with too little room knows how much to bring.
fn hand(from: &[u8], into: *mut u8, room: usize) -> i64 {
    let n = from.len().min(room);
    if n > 0 && !into.is_null() {
        unsafe { std::ptr::copy_nonoverlapping(from.as_ptr(), into, n) };
    }
    from.len() as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn dap_store_abi() -> u32 {
    ABI
}

/// Opens the store in the file at `path`, or returns null.
///
/// # Safety
/// Every pointer must be null or good for the length given with it,
/// and `store` one `dap_store_open` returned that is not yet closed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dap_store_open(path: Bytes) -> *mut Store {
    let mut opened = std::ptr::null_mut();
    tried(|| {
        let store = Store::open(Path::new(path.text()?))?;
        opened = Box::into_raw(Box::new(store));
        Ok(0)
    });
    opened
}

/// Closes what `dap_store_open` returned. Null is nothing to close.
///
/// # Safety
/// Every pointer must be null or good for the length given with it,
/// and `store` one `dap_store_open` returned that is not yet closed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dap_store_close(store: *mut Store) {
    if !store.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(store) })));
    }
}

/// Keeps each of `count` values at its key in `scope`, all or none.
///
/// # Safety
/// Every pointer must be null or good for the length given with it,
/// and `store` one `dap_store_open` returned that is not yet closed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dap_store_put(
    store: *const Store,
    scope: Bytes,
    keys: *const Bytes,
    values: *const Bytes,
    count: usize,
    by: Bytes,
) -> i64 {
    tried(|| {
        if count > 0 && (keys.is_null() || values.is_null()) {
            return Err(Error::Refused("keys and values with no place"));
        }
        let pairs = (0..count)
            .map(|i| unsafe { Ok(((*keys.add(i)).text()?, (*values.add(i)).read())) })
            .collect::<Result<Vec<_>, Error>>()?;
        of(store)?.put_all(scope.text()?, &pairs, by.text()?)?;
        Ok(0)
    })
}

/// The length of the value at `key`, as much of it as fits written to
/// `into`; `NOTHING` if it is not there.
///
/// # Safety
/// Every pointer must be null or good for the length given with it,
/// and `store` one `dap_store_open` returned that is not yet closed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dap_store_get(
    store: *const Store,
    scope: Bytes,
    key: Bytes,
    into: *mut u8,
    room: usize,
) -> i64 {
    tried(|| {
        Ok(match of(store)?.get(scope.text()?, key.text()?)? {
            Some(value) => hand(&value, into, room),
            None => NOTHING,
        })
    })
}

/// One if `key` was there and is gone, nought if it was not there.
///
/// # Safety
/// Every pointer must be null or good for the length given with it,
/// and `store` one `dap_store_open` returned that is not yet closed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dap_store_remove(store: *const Store, scope: Bytes, key: Bytes) -> i64 {
    tried(|| Ok(of(store)?.remove(scope.text()?, key.text()?)? as i64))
}

/// The keys of `scope`, each ended by a nought, in order: the length
/// of them all, as much as fits written to `into`.
///
/// # Safety
/// Every pointer must be null or good for the length given with it,
/// and `store` one `dap_store_open` returned that is not yet closed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dap_store_keys(
    store: *const Store,
    scope: Bytes,
    into: *mut u8,
    room: usize,
) -> i64 {
    tried(|| {
        let keys = of(store)?.keys(scope.text()?)?;
        let all: Vec<u8> = keys
            .iter()
            .flat_map(|k| k.bytes().chain(std::iter::once(0)))
            .collect();
        Ok(hand(&all, into, room))
    })
}

/// A number that moves when another opener changes the store.
///
/// # Safety
/// Every pointer must be null or good for the length given with it,
/// and `store` one `dap_store_open` returned that is not yet closed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dap_store_changed(store: *const Store) -> i64 {
    tried(|| of(store)?.changed())
}

/// Why the last call on this thread failed: its length, as much as
/// fits written to `into`.
///
/// # Safety
/// Every pointer must be null or good for the length given with it,
/// and `store` one `dap_store_open` returned that is not yet closed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dap_store_said(into: *mut u8, room: usize) -> i64 {
    SAID.with(|said| hand(said.borrow().as_bytes(), into, room))
}
