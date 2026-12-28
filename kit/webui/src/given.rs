//! Files between a person's folders and the page.
//!
//! A page is given a file and never told where it is. Where it is is
//! the webview's to say, and only to this side of it: the page posts
//! the file itself (`tellFile` in `kit.js`), and what arrives here is
//! its path. The other way, a plugin's side names a file (`Ask::Give`)
//! and the page has it by a number, so that it can read that one and no
//! other.

use crate::drag::gone;
use serde_json::json;
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2File, ICoreWebView2WebMessageReceivedEventArgs,
    ICoreWebView2WebMessageReceivedEventArgs2,
};
use webview2_com::{WebMessageReceivedEventHandler, take_pwstr};
use windows_core::{HSTRING, Interface, PWSTR};
use wry::http::{Response, StatusCode, header};
use wry::{RequestAsyncResponder, WebView, WebViewExtWindows};

const AT: &str = "/given/";
/// The largest that is read, which is what the page would take
/// (`MOST_BYTES` in `sound-file.js`).
const MOST: u64 = 200_000_000;

#[derive(Default)]
struct Offered {
    count: u64,
    file: Option<PathBuf>,
    // Whatever is reading one now: it runs this library's code, so the
    // editor waits for it as it shuts.
    reading: Vec<JoinHandle<()>>,
}

/// The file the page may read now, by the number it was told.
#[derive(Clone, Default)]
pub(crate) struct Given(Arc<Mutex<Offered>>);

impl Given {
    fn held(&self) -> MutexGuard<'_, Offered> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Lets the page read `file` in place of any before, and gives what
    /// it is to be told. Why not is in words for a person.
    pub fn offer(&self, file: &Path) -> Result<String, String> {
        let about = std::fs::metadata(file).ok().filter(|about| about.is_file());
        let about = about.ok_or_else(|| gone(file))?;
        if about.len() > MOST {
            return Err(String::from("That file is too large"));
        }
        let mut now = self.held();
        now.count += 1;
        now.file = Some(file.to_path_buf());
        let name = file.file_name().unwrap_or(file.as_os_str());
        let name = name.to_string_lossy();
        let at = format!("{AT}{}", now.count);
        Ok(json!({ "type": "given", "at": at, "name": name }).to_string())
    }

    /// Answers `to` with the file if `path` is where it is, or gives
    /// `to` back. It is read on a thread of its own: a folder may be on
    /// another computer, and this one draws the host's windows.
    pub fn serve(
        &self,
        path: &str,
        to: RequestAsyncResponder,
    ) -> Result<(), RequestAsyncResponder> {
        let Some(number) = path.strip_prefix(AT) else {
            return Err(to);
        };
        let mut now = self.held();
        let file = now.file.clone().filter(|_| number == now.count.to_string());
        now.reading.retain(|one| !one.is_finished());
        now.reading.push(std::thread::spawn(move || {
            to.respond(read(file.as_deref()));
        }));
        Ok(())
    }

    /// Waits for whatever is still being read.
    pub fn end(&self) {
        let reading = std::mem::take(&mut self.held().reading);
        for one in reading {
            let _ = one.join();
        }
    }
}

fn read(file: Option<&Path>) -> Response<Cow<'static, [u8]>> {
    let bytes = file.and_then(|file| std::fs::read(file).ok());
    let status = match bytes {
        Some(_) => StatusCode::OK,
        None => StatusCode::NOT_FOUND,
    };
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Cow::Owned(bytes.unwrap_or_default()))
        .unwrap_or_default()
}

/// Has `heard` called with where each file is that the page posts. An
/// older webview says nothing of them, and then nor does this.
pub(crate) fn listen(view: &WebView, heard: impl Fn(&Path) + 'static) {
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        if let Some(file) = args.and_then(|args| came(&args)) {
            heard(&file);
        }
        Ok(())
    }));
    // It goes with the webview, so nothing is kept to take it off by.
    let mut token = 0;
    let _ = unsafe { view.webview().add_WebMessageReceived(&handler, &mut token) };
}

pub(crate) fn tools(view: &WebView, method: &str, about: &serde_json::Value) -> bool {
    let (method, about) = (HSTRING::from(method), HSTRING::from(about.to_string()));
    unsafe {
        view.webview()
            .CallDevToolsProtocolMethod(&method, &about, None)
            .is_ok()
    }
}

fn came(args: &ICoreWebView2WebMessageReceivedEventArgs) -> Option<PathBuf> {
    let args: ICoreWebView2WebMessageReceivedEventArgs2 = args.cast().ok()?;
    let path = unsafe {
        let all = args.AdditionalObjects().ok()?;
        let file: ICoreWebView2File = all.GetValueAtIndex(0).ok()?.cast().ok()?;
        let mut path = PWSTR::null();
        file.Path(&mut path).ok()?;
        take_pwstr(path)
    };
    // One the page made itself is nowhere.
    let path = PathBuf::from(path);
    path.is_absolute().then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_offered_by_a_number_and_one_that_is_not_there_is_said() {
        let given = Given::default();
        let here = std::env::current_exe().expect("this test");
        let name = here.file_name().unwrap().to_string_lossy().into_owned();
        let said = |n: u32| json!({ "type": "given", "at": format!("/given/{n}"), "name": name });
        for n in 1..3 {
            assert_eq!(given.offer(&here), Ok(said(n).to_string()));
        }
        let lost = here.with_file_name("not there.wav");
        let why = String::from("not there.wav is not there any more");
        assert_eq!(given.offer(&lost), Err(why));
        assert!(given.offer(here.parent().unwrap()).is_err(), "a folder");

        assert_eq!(read(Some(&here)).status(), StatusCode::OK);
        for file in [None, Some(&*lost)] {
            assert_eq!(read(file).status(), StatusCode::NOT_FOUND);
        }
    }
}
