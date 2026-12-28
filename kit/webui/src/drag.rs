//! A file dragged out of the editor into the host, and shown in
//! Explorer for whoever would sooner not drag: what a plugin's own
//! side asks of the window (`kit::Ask`). The data object is the
//! shell's own for the file, the one Explorer drags, so a host that
//! takes a file from Explorer takes it from here; the shell's drop
//! source shows the file's icon under the pointer. Hand-written COM
//! over `windows-link`: the only methods called are the data object's.

use crate::window::Hwnd;
use std::ffi::c_void;
use std::path::Path;

type Pidl = *mut c_void;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const IID_IDATA_OBJECT: Guid = Guid(0x0000_010e, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);

windows_link::link!("ole32.dll" "system" fn OleInitialize(reserved: *mut c_void) -> i32);
windows_link::link!("ole32.dll" "system" fn OleUninitialize());
windows_link::link!("shell32.dll" "system" fn SHParseDisplayName(
    name: *const u16, bind: *mut c_void, pidl: *mut Pidl, want: u32, got: *mut u32
) -> i32);
windows_link::link!("shell32.dll" "system" fn ILClone(pidl: Pidl) -> Pidl);
windows_link::link!("shell32.dll" "system" fn ILFindLastID(pidl: Pidl) -> Pidl);
windows_link::link!("shell32.dll" "system" fn ILRemoveLastID(pidl: Pidl) -> i32);
windows_link::link!("shell32.dll" "system" fn ILFree(pidl: Pidl));
windows_link::link!("shell32.dll" "system" fn SHCreateDataObject(
    folder: Pidl, count: u32, items: *const Pidl, inner: *mut c_void,
    iid: *const Guid, out: *mut *mut c_void
) -> i32);
windows_link::link!("shell32.dll" "system" fn SHDoDragDrop(
    hwnd: Hwnd, data: *mut c_void, source: *mut c_void, allowed: u32, effect: *mut u32
) -> i32);
windows_link::link!("shell32.dll" "system" fn SHOpenFolderAndSelectItems(
    folder: Pidl, count: u32, items: *const Pidl, flags: u32
) -> i32);

windows_link::link!("shell32.dll" "system" fn ShellExecuteW(
    hwnd: Hwnd, verb: *const u16, file: *const u16, args: *const u16,
    dir: *const u16, show: i32
) -> isize);

const SW_SHOWNORMAL: i32 = 1;
const DROPEFFECT_COPY: u32 = 1;
const DRAGDROP_S_DROP: i32 = 0x0004_0100;
const DRAGDROP_S_CANCEL: i32 = 0x0004_0101;

/// How a drag ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dropped {
    /// Something took the file.
    Taken,
    /// Let go where nothing takes files, or Esc.
    Cancelled,
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain([0])
        .collect()
}

pub(crate) fn gone(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    format!("{} is not there any more", name.to_string_lossy())
}

fn failed(what: &str, hr: i32) -> String {
    format!("{what} failed (0x{:08x})", hr as u32)
}

// Calls OleInitialize and its undo as a pair. The editor's thread is
// already initialised by the host or the app; this only counts it.
struct Ole(bool);

impl Ole {
    fn init() -> Self {
        Self(unsafe { OleInitialize(std::ptr::null_mut()) } >= 0)
    }
}

impl Drop for Ole {
    fn drop(&mut self) {
        if self.0 {
            unsafe { OleUninitialize() };
        }
    }
}

// A file as the shell's item list: the folder's, and the file's last
// part within it, which points into the whole.
struct Item {
    whole: Pidl,
    folder: Pidl,
}

impl Item {
    fn parse(path: &Path) -> Result<Self, String> {
        let name = wide(path);
        let mut whole = std::ptr::null_mut();
        let mut got = 0;
        let hr = unsafe {
            SHParseDisplayName(name.as_ptr(), std::ptr::null_mut(), &mut whole, 0, &mut got)
        };
        if hr < 0 || whole.is_null() {
            return Err(failed("Finding the file", hr));
        }

        let folder = unsafe { ILClone(whole) };
        if folder.is_null() {
            unsafe { ILFree(whole) };
            return Err(String::from("Out of memory"));
        }
        unsafe { ILRemoveLastID(folder) };
        Ok(Self { whole, folder })
    }

    fn last(&self) -> Pidl {
        unsafe { ILFindLastID(self.whole) }
    }
}

impl Drop for Item {
    fn drop(&mut self) {
        unsafe {
            ILFree(self.folder);
            ILFree(self.whole);
        }
    }
}

// The start of IDataObject's table: IUnknown, then its own methods in
// the order objidl.h gives them, as far as this file calls.
#[repr(C)]
struct DataVtbl {
    query_interface: usize,
    add_ref: usize,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_data: unsafe extern "system" fn(*mut c_void, *const FormatEtc, *mut StgMedium) -> i32,
    get_data_here: usize,
    query_get_data: unsafe extern "system" fn(*mut c_void, *const FormatEtc) -> i32,
}

#[repr(C)]
struct FormatEtc {
    format: u16,
    target: *mut c_void,
    aspect: u32,
    index: i32,
    tymed: u32,
}

#[repr(C)]
struct StgMedium {
    tymed: u32,
    handle: *mut c_void,
    release: *mut c_void,
}

/// The shell's data object for one file, released when dropped.
pub(crate) struct DataObject(*mut c_void);

impl DataObject {
    pub(crate) fn of(path: &Path) -> Result<Self, String> {
        let item = Item::parse(path)?;
        let last = item.last();
        let mut out = std::ptr::null_mut();
        let hr = unsafe {
            SHCreateDataObject(
                item.folder,
                1,
                &last,
                std::ptr::null_mut(),
                &IID_IDATA_OBJECT,
                &mut out,
            )
        };
        if hr < 0 || out.is_null() {
            return Err(failed("Making the drag", hr));
        }
        Ok(Self(out))
    }

    pub(crate) fn raw(&self) -> *mut c_void {
        self.0
    }

    fn vtbl(&self) -> &DataVtbl {
        unsafe { &**(self.0 as *const *const DataVtbl) }
    }
}

impl Drop for DataObject {
    fn drop(&mut self) {
        unsafe { (self.vtbl().release)(self.0) };
    }
}

/// Drags `path` from the window `hwnd` until it is let go. Call on the
/// window's own thread, with the left button still held: it runs the
/// drag's own message loop, so call it outside the webview's events.
pub fn drag(hwnd: Hwnd, path: &Path) -> Result<Dropped, String> {
    if !path.is_file() {
        return Err(gone(path));
    }

    let _ole = Ole::init();
    let data = DataObject::of(path)?;
    let mut effect = 0;
    let hr = unsafe {
        SHDoDragDrop(
            hwnd,
            data.0,
            std::ptr::null_mut(),
            DROPEFFECT_COPY,
            &mut effect,
        )
    };
    match hr {
        DRAGDROP_S_DROP if effect != 0 => Ok(Dropped::Taken),
        DRAGDROP_S_DROP | DRAGDROP_S_CANCEL => Ok(Dropped::Cancelled),
        _ => Err(failed("The drag", hr)),
    }
}

/// Opens the file's folder in Explorer with the file selected.
pub fn reveal(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err(gone(path));
    }

    let _ole = Ole::init();
    let item = Item::parse(path)?;
    let last = item.last();
    let hr = unsafe { SHOpenFolderAndSelectItems(item.folder, 1, &last, 0) };
    match hr {
        0.. => Ok(()),
        _ => Err(failed("Showing the file", hr)),
    }
}

/// Opens the folder `dir` in Explorer, made first if it is not there.
pub fn show_folder(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let _ole = Ole::init();
    let (verb, dir) = (wide(Path::new("open")), wide(dir));
    let null = std::ptr::null();
    let done = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            dir.as_ptr(),
            null,
            null,
            SW_SHOWNORMAL,
        )
    };
    // Anything over 32 is a success, as it has been since the start.
    match done {
        33.. => Ok(()),
        _ => Err(format!("The folder could not be opened ({done})")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    windows_link::link!("shell32.dll" "system" fn DragQueryFileW(
        drop: *mut c_void, index: u32, buf: *mut u16, len: u32
    ) -> u32);
    windows_link::link!("user32.dll" "system" fn RegisterClipboardFormatW(name: *const u16) -> u32);
    windows_link::link!("ole32.dll" "system" fn ReleaseStgMedium(medium: *mut StgMedium));
    windows_link::link!("kernel32.dll" "system" fn GetLongPathNameW(
        short: *const u16, long: *mut u16, len: u32
    ) -> u32);

    const CF_HDROP: u16 = 15;
    const DVASPECT_CONTENT: u32 = 1;
    const TYMED_HGLOBAL: u32 = 1;

    fn format(format: u16) -> FormatEtc {
        FormatEtc {
            format,
            target: std::ptr::null_mut(),
            aspect: DVASPECT_CONTENT,
            index: -1,
            tymed: TYMED_HGLOBAL,
        }
    }

    fn registered(name: &str) -> u16 {
        let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
        unsafe { RegisterClipboardFormatW(name.as_ptr()) as u16 }
    }

    // The files a CF_HDROP lists, as a drop target reads them.
    fn dropped_files(data: &DataObject) -> Vec<PathBuf> {
        let mut medium = StgMedium {
            tymed: 0,
            handle: std::ptr::null_mut(),
            release: std::ptr::null_mut(),
        };
        let hr = unsafe { (data.vtbl().get_data)(data.0, &format(CF_HDROP), &mut medium) };
        assert!(hr >= 0, "CF_HDROP: 0x{:08x}", hr as u32);

        let count = unsafe { DragQueryFileW(medium.handle, u32::MAX, std::ptr::null_mut(), 0) };
        let files = (0..count)
            .map(|i| {
                let len = unsafe { DragQueryFileW(medium.handle, i, std::ptr::null_mut(), 0) };
                let mut buf = vec![0u16; len as usize + 1];
                unsafe { DragQueryFileW(medium.handle, i, buf.as_mut_ptr(), len + 1) };
                PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]))
            })
            .collect();
        unsafe { ReleaseStgMedium(&mut medium) };
        files
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kit-drag-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let file = dir.join(name);
        std::fs::write(&file, b"MThd").expect("file");
        in_full(&file)
    }

    // The path spelled in full, as the shell hands it on. A temp folder
    // can come under a short name (RUNNER~1), which the shell never gives.
    fn in_full(path: &Path) -> PathBuf {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};

        let short: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let room = unsafe { GetLongPathNameW(short.as_ptr(), std::ptr::null_mut(), 0) };
        let mut buf = vec![0u16; room as usize];
        let len = unsafe { GetLongPathNameW(short.as_ptr(), buf.as_mut_ptr(), room) };
        assert!(len > 0 && len < room, "no full path for {path:?}");
        PathBuf::from(std::ffi::OsString::from_wide(&buf[..len as usize]))
    }

    #[test]
    fn the_drag_carries_the_file_as_explorer_does() {
        let _ole = Ole::init();
        let file = scratch("take 1 for lead.mid");
        let data = DataObject::of(&file).expect("a data object");

        assert_eq!(dropped_files(&data), vec![file.clone()]);
        let offered = |cf: u16| unsafe { (data.vtbl().query_get_data)(data.0, &format(cf)) };
        let cases = [
            ("the file list DAWs read", CF_HDROP),
            ("the shell's item list", registered("Shell IDList Array")),
            ("the file's name", registered("FileNameW")),
        ];
        for (name, cf) in cases {
            assert_eq!(offered(cf), 0, "{name}");
        }

        drop(data);
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn a_file_that_is_gone_says_so() {
        let gone = std::env::temp_dir()
            .join("kit-drag-none")
            .join("take 9 for pad.mid");
        let cases = [
            ("drag", drag(std::ptr::null_mut(), &gone)),
            ("reveal", reveal(&gone).map(|_| Dropped::Taken)),
        ];

        for (name, got) in cases {
            assert!(
                got.is_err_and(|why| why == "take 9 for pad.mid is not there any more"),
                "{name}"
            );
        }
    }
}
