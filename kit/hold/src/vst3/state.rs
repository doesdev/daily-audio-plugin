//! What a held VST3 has a project keep: the two parts it saves, in the
//! layout the format gives a preset's file, so that what a chain keeps
//! is a preset any host can open.

use ::vst3::Steinberg::IBStream_::{IStreamSeekMode, IStreamSeekMode_ as From};
use ::vst3::Steinberg::*;
use ::vst3::{Class, ComWrapper};
use std::ffi::c_void;
use std::sync::Mutex;

const HEADER: usize = 48;
const ENTRY: usize = 20;

pub type Name = [u8; 4];
pub const COMPONENT: &Name = b"Comp";
pub const CONTROLLER: &Name = b"Cont";
/// Ours: settings that were moved in its editor before anything played,
/// which the half that saves has yet to be told. A host that opens this
/// as a preset passes over it.
pub const PENDING: &Name = b"dapE";

/// The parts of the plugin that goes by `class`, as one.
pub fn pack(class: &str, parts: &[(&Name, Vec<u8>)]) -> Vec<u8> {
    let mut all = Vec::with_capacity(HEADER + parts.iter().map(|p| p.1.len()).sum::<usize>());
    all.extend(b"VST3");
    all.extend(1i32.to_le_bytes());
    all.extend(class.as_bytes());
    let list = HEADER + parts.iter().map(|(_, part)| part.len()).sum::<usize>();
    all.extend((list as i64).to_le_bytes());
    parts.iter().for_each(|(_, part)| all.extend(part));
    all.extend(b"List");
    all.extend((parts.len() as i32).to_le_bytes());
    let mut at = HEADER;
    for (name, part) in parts {
        all.extend(*name);
        all.extend((at as i64).to_le_bytes());
        all.extend((part.len() as i64).to_le_bytes());
        at += part.len();
    }
    all
}

/// The parts again. `None` for what is not one of these, or is another
/// plugin's.
pub fn unpack<'a>(class: &str, kept: &'a [u8]) -> Option<Vec<(Name, &'a [u8])>> {
    let number = |at: usize| {
        let bytes = kept.get(at..at.checked_add(8)?)?;
        usize::try_from(i64::from_le_bytes(bytes.try_into().ok()?)).ok()
    };
    let theirs = kept.get(8..40)?;
    if !kept.starts_with(b"VST3") || !theirs.eq_ignore_ascii_case(class.as_bytes()) {
        return None;
    }
    let list = number(40)?;
    let head = kept.get(list..list.checked_add(8)?)?;
    if !head.starts_with(b"List") {
        return None;
    }
    let count = i32::from_le_bytes(head[4..].try_into().ok()?);
    (0..usize::try_from(count).ok()?)
        .map(|k| {
            let at = k.checked_mul(ENTRY)?.checked_add(list + 8)?;
            let name = kept.get(at..at.checked_add(4)?)?.try_into().ok()?;
            let (from, long) = (number(at + 4)?, number(at + 12)?);
            Some((name, kept.get(from..from.checked_add(long)?)?))
        })
        .collect()
}

/// Bytes, as a plugin reads and writes them.
#[derive(Default)]
pub struct Stream(Mutex<(Vec<u8>, usize)>);

impl Stream {
    pub fn of(bytes: &[u8]) -> ComWrapper<Self> {
        ComWrapper::new(Self(Mutex::new((bytes.to_vec(), 0))))
    }

    fn held(&self) -> std::sync::MutexGuard<'_, (Vec<u8>, usize)> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn written(&self) -> Vec<u8> {
        self.held().0.clone()
    }
}

impl Class for Stream {
    type Interfaces = (IBStream,);
}

impl IBStreamTrait for Stream {
    unsafe fn read(&self, into: *mut c_void, n: i32, read: *mut i32) -> tresult {
        let mut held = self.held();
        let (bytes, at) = &mut *held;
        let left = bytes.get(*at..).unwrap_or(&[]);
        let take = left.len().min(n.max(0) as usize);
        if take > 0 && !into.is_null() {
            unsafe { std::ptr::copy_nonoverlapping(left.as_ptr(), into.cast(), take) };
        }
        *at += take;
        if let Some(read) = unsafe { read.as_mut() } {
            *read = take as i32;
        }
        kResultOk
    }

    unsafe fn write(&self, from: *mut c_void, n: i32, written: *mut i32) -> tresult {
        let n = n.max(0) as usize;
        if from.is_null() && n > 0 {
            return kInvalidArgument;
        }
        let mut held = self.held();
        let (bytes, at) = &mut *held;
        if n > 0 {
            let from = unsafe { std::slice::from_raw_parts(from as *const u8, n) };
            let end = *at + n;
            if bytes.len() < end {
                bytes.resize(end, 0);
            }
            bytes[*at..end].copy_from_slice(from);
            *at = end;
        }
        if let Some(written) = unsafe { written.as_mut() } {
            *written = n as i32;
        }
        kResultOk
    }

    unsafe fn seek(&self, pos: i64, mode: i32, result: *mut i64) -> tresult {
        let mut held = self.held();
        let start = match mode as IStreamSeekMode {
            From::kIBSeekSet => 0,
            From::kIBSeekCur => held.1 as i64,
            From::kIBSeekEnd => held.0.len() as i64,
            _ => return kInvalidArgument,
        };
        // Not past the end: what is there is all there is to read, and
        // a hole would be written as if it meant something.
        held.1 = start.saturating_add(pos).clamp(0, held.0.len() as i64) as usize;
        if let Some(result) = unsafe { result.as_mut() } {
            *result = held.1 as i64;
        }
        kResultOk
    }

    unsafe fn tell(&self, pos: *mut i64) -> tresult {
        match unsafe { pos.as_mut() } {
            Some(pos) => {
                *pos = self.held().1 as i64;
                kResultOk
            }
            None => kInvalidArgument,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLASS: &str = "0123456789ABCDEF0123456789ABCDEF";

    #[test]
    fn what_is_packed_is_unpacked_and_only_by_the_plugin_it_is_of() {
        let parts = [
            (COMPONENT, vec![1, 2, 3]),
            (CONTROLLER, vec![]),
            (PENDING, vec![9]),
        ];
        let kept = pack(CLASS, &parts);
        let back = unpack(CLASS, &kept).unwrap();
        let wanted: Vec<_> = parts.iter().map(|(n, p)| (**n, p.as_slice())).collect();
        assert_eq!(back, wanted);
        assert_eq!(unpack("F123456789ABCDEF0123456789ABCDEF", &kept), None);
    }

    #[test]
    fn what_is_cut_short_or_was_never_one_is_refused_and_nothing_worse() {
        let kept = pack(CLASS, &[(COMPONENT, vec![7; 40]), (CONTROLLER, vec![8; 9])]);
        for long in 0..kept.len() {
            assert_eq!(unpack(CLASS, &kept[..long]), None, "{long} bytes");
        }
        // Each number in turn as large as it can be, and below nought.
        let list = kept.len() - 2 * ENTRY - 8;
        for at in [40, list + 4, list + 12, list + 20] {
            for with in [[0xFF; 8], [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F]] {
                let mut bad = kept.clone();
                bad[at..at + 8].copy_from_slice(&with);
                assert_eq!(unpack(CLASS, &bad), None, "at {at}");
            }
        }
    }
}
