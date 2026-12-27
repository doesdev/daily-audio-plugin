//! Messages: what the halves of a plugin say to each other, which the
//! format has the host make for them, and what a host says of a track.

use super::{fits, wide_at};
use ::vst3::Steinberg::Vst::IAttributeList_::AttrID;
use ::vst3::Steinberg::Vst::*;
use ::vst3::Steinberg::*;
use ::vst3::{Class, ComPtr, ComWrapper};
use std::cell::UnsafeCell;
use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_void};
use std::sync::Mutex;

pub enum One {
    Int(i64),
    Float(f64),
    Words(Vec<TChar>),
    // Lent out as it is, until it is put again.
    Bytes(Box<[u8]>),
}

/// A list of what goes by a name.
#[derive(Default)]
pub struct Attributes(Mutex<BTreeMap<CString, One>>);

impl Attributes {
    pub fn of(all: impl IntoIterator<Item = (AttrID, One)>) -> ComPtr<IAttributeList> {
        let named = |(id, one)| (unsafe { CStr::from_ptr(id) }.to_owned(), one);
        let all = all.into_iter().map(named).collect();
        let list = ComWrapper::new(Self(Mutex::new(all)));
        list.to_com_ptr().expect("it is one")
    }

    fn put(&self, id: AttrID, one: One) -> tresult {
        if id.is_null() {
            return kInvalidArgument;
        }
        let id = unsafe { CStr::from_ptr(id) }.to_owned();
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        all.insert(id, one);
        kResultOk
    }

    fn get(&self, id: AttrID, give: impl FnOnce(&One) -> Option<()>) -> tresult {
        if id.is_null() {
            return kInvalidArgument;
        }
        let all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        match all.get(unsafe { CStr::from_ptr(id) }).and_then(give) {
            Some(()) => kResultOk,
            None => kResultFalse,
        }
    }
}

impl Class for Attributes {
    type Interfaces = (IAttributeList,);
}

impl IAttributeListTrait for Attributes {
    unsafe fn setInt(&self, id: AttrID, value: int64) -> tresult {
        self.put(id, One::Int(value))
    }

    unsafe fn getInt(&self, id: AttrID, value: *mut int64) -> tresult {
        self.get(id, |one| match one {
            One::Int(is) => {
                *unsafe { value.as_mut() }? = *is;
                Some(())
            }
            _ => None,
        })
    }

    unsafe fn setFloat(&self, id: AttrID, value: f64) -> tresult {
        self.put(id, One::Float(value))
    }

    unsafe fn getFloat(&self, id: AttrID, value: *mut f64) -> tresult {
        self.get(id, |one| match one {
            One::Float(is) => {
                *unsafe { value.as_mut() }? = *is;
                Some(())
            }
            _ => None,
        })
    }

    unsafe fn setString(&self, id: AttrID, words: *const TChar) -> tresult {
        self.put(id, One::Words(unsafe { wide_at(words) }))
    }

    unsafe fn getString(&self, id: AttrID, into: *mut TChar, bytes: uint32) -> tresult {
        let room = bytes as usize / size_of::<TChar>();
        self.get(id, |one| match one {
            One::Words(words) if !into.is_null() && room > 0 => {
                let long = fits(words, room);
                unsafe {
                    std::ptr::copy_nonoverlapping(words.as_ptr(), into, long);
                    *into.add(long) = 0;
                }
                Some(())
            }
            _ => None,
        })
    }

    unsafe fn setBinary(&self, id: AttrID, from: *const c_void, bytes: uint32) -> tresult {
        let bytes = match from.is_null() {
            true => &[],
            false => unsafe { std::slice::from_raw_parts(from as *const u8, bytes as usize) },
        };
        self.put(id, One::Bytes(bytes.into()))
    }

    unsafe fn getBinary(
        &self,
        id: AttrID,
        into: *mut *const c_void,
        bytes: *mut uint32,
    ) -> tresult {
        self.get(id, |one| match one {
            One::Bytes(is) => {
                *unsafe { into.as_mut() }? = is.as_ptr().cast();
                *unsafe { bytes.as_mut() }? = is.len() as u32;
                Some(())
            }
            _ => None,
        })
    }
}

/// One message.
pub struct Message {
    // The plugin reads it where it is, and may name it anew before it
    // is sent: one thread at a time has a message.
    id: UnsafeCell<CString>,
    list: ComPtr<IAttributeList>,
}

impl Message {
    pub fn of(id: &CStr) -> ComPtr<IMessage> {
        let one = ComWrapper::new(Self {
            id: UnsafeCell::new(id.to_owned()),
            list: Attributes::of([]),
        });
        one.to_com_ptr().expect("it is one")
    }
}

impl Class for Message {
    type Interfaces = (IMessage,);
}

impl IMessageTrait for Message {
    unsafe fn getMessageID(&self) -> FIDString {
        unsafe { &*self.id.get() }.as_ptr()
    }

    unsafe fn setMessageID(&self, id: FIDString) {
        if !id.is_null() {
            unsafe { *self.id.get() = CStr::from_ptr(id).to_owned() };
        }
    }

    unsafe fn getAttributes(&self) -> *mut IAttributeList {
        self.list.as_ptr()
    }
}
