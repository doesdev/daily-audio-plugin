//! The page in a webview, in a child window of a given parent. A 30 Hz
//! tick on the parent's UI thread sends the page settings and meters
//! when they change; the page's actions go to whoever opened it.

use crate::bridge::{self, Action};
use crate::carried::{self, Shelves};
use crate::choices::{self, Choice, Choices};
use crate::drag;
use crate::feed::{Feed, Hear, ScopeLink, SongFeed, before, said, steps};
use crate::given::{self, Given};
use crate::hosted::{self, HostMenu, Wish};
use crate::presets::{self, Deleted};
use crate::songs::Shelf;
use crate::themes;
use crate::window::{self, Hwnd};
use kit::{Ask, Parts, Spec};
use serde_json::Value;
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::num::NonZeroIsize;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::http::{Response, StatusCode, header};
use wry::raw_window_handle::{
    HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

/// Settings, then meters, as normalized values; the owner keeps them
/// current and the panel shows them.
pub type Values = Rc<[Cell<f64>]>;
/// Where the page's actions go. `Ready` and `Blur` are the panel's own
/// business.
pub type OnAction = Rc<dyn Fn(Action)>;
/// Called before each tick reads the values, to bring them up to date.
pub type Pull = Box<dyn Fn()>;

// The page, served from the binary over its own scheme so its ES
// modules can import one another.
const SCHEME: &str = "kit";
const START: &str = "kit://localhost/index.html";
const TICK_MS: u32 = 33;
// A window being dragged by its corner has many sizes: the one kept is
// the one it has had for this many ticks.
const SETTLED: u32 = 15;

// What the IPC handler and the tick share.
struct Link {
    spec: Spec,
    // The window the host gave us, which gets the keyboard back, and
    // ours inside it, which a drag starts from.
    parent: Hwnd,
    hwnd: Cell<Hwnd>,
    values: Values,
    on_action: OnAction,
    pull: Pull,
    view: RefCell<Option<WebView>>,
    want_hello: Cell<bool>,
    // Whether the page has still to be told what the one before left.
    owes_steps: Cell<bool>,
    sent: RefCell<Vec<f64>>,
    // What else there is to tell the page each tick: the sound itself.
    feed: RefCell<Option<Feed>>,
    // The way to the plugin's own side, if it has one: what it says
    // goes to the page as it comes.
    side: RefCell<Option<ScopeLink>>,
    // Where the host's song is, for a page that shows it.
    song: SongFeed,
    // Who else may answer a message from the page, before the bridge.
    hear: RefCell<Option<Hear>>,
    // The host's own menu for a setting, and what the page has asked
    // of it, done on the timer: a host may open windows of its own.
    menu: RefCell<Option<Box<dyn HostMenu>>>,
    wishes: RefCell<Vec<Wish>>,
    // Whether the themes folder is to be opened: on the timer too, for
    // the shell runs a message loop of its own.
    wants_themes: Cell<bool>,
    // Whether the page has the whole screen, whether the host's window
    // was to be seen as it took it, and what has been asked of that,
    // done on the timer: a window is not moved inside the webview's
    // own message event.
    full: Cell<Option<bool>>,
    wants_full: Cell<Option<bool>>,
    // The size the host gives the page, which it goes back to.
    size: Cell<(i32, i32)>,
    // What the person has chosen for every editor, where there is
    // somewhere to keep it.
    choices: Choices,
    // When the editor opened, which what is said of the meters is
    // timed from.
    opened: Instant,
    // A size to keep once the window has stood at it.
    sized: RefCell<Option<(Choice, u32)>>,
    // What each song used, and the host's own list of presets.
    shelf: Shelf,
    // Where what a preset carries beside its settings is found, and
    // the presets deleted while this is open.
    shelves: Shelves,
    deleted: Deleted,
    // The file the plugin's side has the page read.
    given: Given,
}

impl Link {
    fn act(&self, action: Action) {
        match action {
            Action::Ready => self.want_hello.set(true),
            Action::Blur => window::focus(self.parent),
            other => (self.on_action)(other),
        }
    }

    fn send(&self, msg: &str) {
        if let Some(view) = self.view.borrow().as_ref() {
            let _ = view.evaluate_script(&format!("window.kit && window.kit.receive({msg})"));
        }
    }

    // What a preset about to be saved is to carry: what the one it is
    // a copy of does, or else what the plugin has now.
    fn carries(&self, msg: &Value) -> Option<Parts> {
        if let Some(from) = msg.get("from") {
            return self.shelves.parts(from);
        }
        self.spec.carries?;
        let side = self.side.borrow().as_ref().and_then(way_to);
        self.spec.carried(&side?.kept()?)
    }

    // Gives the plugin's side what a preset carries, if that is what
    // the page asks. What comes of it is the side's to say.
    fn give(&self, text: &str) -> bool {
        let Some(from) = carried::asked(text) else {
            return false;
        };
        let side = self.side.borrow().as_ref().and_then(way_to);
        let parts = self.shelves.parts(&from);
        let given = side
            .zip(parts)
            .is_some_and(|(side, parts)| side.give(&parts));
        if !given {
            self.send(carried::REFUSED);
        }
        true
    }

    // Tells the plugin's side where a file is that the page was given.
    fn came(&self, file: &Path) {
        let side = self.side.borrow().as_ref().and_then(way_to);
        if let Some(side) = side {
            side.came(file);
        }
    }

    // What the plugin's own side has asked of the window. A drag runs
    // its own message loop, so it starts here on the timer and not
    // inside the webview's message event, and with nothing borrowed:
    // ticks go on under it.
    fn answer(&self) {
        let side = self.side.borrow().as_ref().and_then(way_to);
        let Some(side) = side else { return };
        side.answer(|ask| match ask {
            Ask::Keyboard => {
                window::focus(self.parent);
                Ok(())
            }
            Ask::Drag(file) => drag::drag(self.hwnd.get(), file).map(|_| ()),
            Ask::Show(file) => drag::reveal(file),
            Ask::Give(file) => self.given.offer(file).map(|told| self.send(&told)),
        });
    }

    // Asks the host what the page has wished of its menu.
    fn wish(&self) {
        let wishes = std::mem::take(&mut *self.wishes.borrow_mut());
        for wish in wishes {
            let told = match self.menu.borrow().as_ref() {
                Some(menu) => hosted::grant(&self.spec, menu.as_ref(), wish),
                None => None,
            };
            if let Some(told) = told {
                self.send(&told);
            }
        }
    }

    // Covers the screen or goes back into the host's window, as asked,
    // and goes back unasked when the host puts its window away.
    fn cover(&self) {
        let gone = self.full.get() == Some(true) && !window::shown(self.parent);
        let Some(on) = self.wants_full.take().or(gone.then_some(false)) else {
            return;
        };
        if on == self.full.get().is_some() {
            return;
        }
        let size = if on {
            let seen = window::shown(self.parent);
            let Some(size) = window::cover(self.hwnd.get(), self.parent) else {
                return;
            };
            self.full.set(Some(seen));
            size
        } else {
            self.full.set(None);
            window::uncover(self.hwnd.get(), self.parent, self.size.get());
            self.size.get()
        };
        if let Some(view) = self.view.borrow().as_ref() {
            let _ = view.set_bounds(bounds(size));
            let _ = view.focus();
        }
        self.send(&bridge::told_full(on));
    }

    // Keeps the size the window was given, once it has stood at it, or
    // at once as it shuts.
    fn keep_size(&self, at_once: bool) {
        let mut sized = self.sized.borrow_mut();
        if let Some((_, left)) = sized.as_mut()
            && *left > 0
            && !at_once
        {
            *left -= 1;
            return;
        }
        if let Some((choice, _)) = sized.take() {
            self.choices.choose(choice);
        }
    }

    fn tick(&self) {
        self.answer();
        self.wish();
        self.cover();
        if self.wants_themes.take()
            && let Some(file) = choices::file()
        {
            let _ = drag::show_folder(&file.with_file_name(themes::FOLDER));
        }
        self.keep_size(false);
        (self.pull)();
        let now: Vec<f64> = self.values.iter().map(Cell::get).collect();
        let count = self.spec.params.len().min(now.len());
        let mut sent = self.sent.borrow_mut();

        let hello = self.want_hello.replace(false);
        if hello {
            self.send(&bridge::hello(&self.spec, &now));
            self.send(&bridge::told_full(self.full.get().is_some()));
            // The person's own presets, from their files.
            if let Some(dir) = presets::dir(&self.spec) {
                self.send(&presets::message(&self.spec, &dir));
            }
        } else {
            if now[..count] != sent[..count] {
                self.send(&bridge::state(&self.spec, &now[..count]));
            }
            if now[count..] != sent[count..] {
                let at = self.opened.elapsed().as_millis() as u64;
                self.send(&bridge::meters(&self.spec, &now[count..], at));
            }
        }
        *sent = now;
        // In VST3 the way to what is kept may come after the hello.
        if hello {
            self.owes_steps.set(true);
        }
        if self.owes_steps.get()
            && let Some(left) = self.side.borrow().as_ref().and_then(steps)
        {
            self.owes_steps.set(false);
            if let Some(left) = left {
                self.send(&left);
            }
            // And what the meters were while there was no page.
            let at = self.opened.elapsed().as_millis() as u64;
            let was = self
                .side
                .borrow()
                .as_ref()
                .and_then(|link| before(link, at));
            if let Some(was) = was.flatten() {
                self.send(&was);
            }
        }
        // After the hello, so the page is there to hear it.
        for kept in self.choices.tell(hello) {
            self.send(&kept);
        }
        if hello {
            self.shelf.opened();
        }
        for told in self.shelf.tell() {
            self.send(&told);
        }
        // The side's own words, all there are by now, in one go: a
        // script for each would be a crossing into the page for each.
        let words = self.side.borrow().as_ref().map_or(Vec::new(), said);
        if !words.is_empty()
            && let Some(view) = self.view.borrow().as_ref()
        {
            // One the page trips on does not cost it the rest.
            let _ = view.evaluate_script(&format!(
                "for (const msg of [{}]) {{ \
                 try {{ window.kit?.receive(msg) }} \
                 catch (ex) {{ console.error(ex) }} }}",
                words.join(",")
            ));
        }
        let song = self
            .side
            .borrow()
            .as_ref()
            .and_then(|link| self.song.tell(link));
        if let Some(msg) = song {
            self.send(&msg);
        }
        let more = self.feed.borrow().as_ref().and_then(|feed| feed());
        if let Some(msg) = more {
            self.send(&msg);
        }
    }
}

fn way_to(link: &ScopeLink) -> Option<kit::Reach> {
    link.borrow().as_ref().and_then(|scope| scope.side())
}

/// The asset at `path`, or 404.
fn serve(spec: &Spec, path: &str) -> Response<Cow<'static, [u8]>> {
    let (status, kind, body) = match bridge::asset(spec, path) {
        Some((kind, Cow::Borrowed(body))) => (StatusCode::OK, kind, body),
        _ => (StatusCode::NOT_FOUND, "text/plain", "not found"),
    };

    // Never cached: a new build of the plugin must show its own page,
    // not one the webview kept from the last.
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, kind)
        .header(header::CACHE_CONTROL, "no-store")
        .body(Cow::Borrowed(body.as_bytes()))
        .unwrap_or_default()
}

struct Parent(Hwnd);

impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let hwnd = NonZeroIsize::new(self.0 as isize).ok_or(HandleError::Unavailable)?;
        let raw = RawWindowHandle::Win32(Win32WindowHandle::new(hwnd));
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

// WebView2 keeps a profile; by default beside the host's exe, which
// may sit in Program Files and not be writable. One per host program:
// a second process on the same profile fails with ERROR_INVALID_STATE
// unless its options match exactly, which two hosts cannot promise.
fn data_dir(spec: &Spec) -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    let host = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "host".into());
    let _ = spec;
    base.join(kit::HOME).join("webview2").join(host)
}

fn bounds((w, h): (i32, i32)) -> Rect {
    Rect {
        position: PhysicalPosition::new(0, 0).into(),
        size: PhysicalSize::new(w.max(0) as u32, h.max(0) as u32).into(),
    }
}

/// The page, open in a child window of some parent. Closing it is
/// dropping it.
pub struct Panel {
    link: Rc<Link>,
    hwnd: Hwnd,
    // Kept alive as long as the webview.
    _context: WebContext,
}

impl Panel {
    pub fn open(
        spec: Spec,
        adopt: kit::state::Adopt,
        parent: Hwnd,
        size: (i32, i32),
        values: Values,
        on_action: OnAction,
        pull: Pull,
    ) -> Option<Self> {
        let link = Rc::new(Link {
            spec,
            parent,
            hwnd: Cell::new(std::ptr::null_mut()),
            sent: RefCell::new(vec![f64::NAN; values.len()]),
            values,
            on_action,
            pull,
            view: RefCell::new(None),
            want_hello: Cell::new(false),
            owes_steps: Cell::new(false),
            feed: RefCell::new(None),
            side: RefCell::new(None),
            song: SongFeed::default(),
            hear: RefCell::new(None),
            menu: RefCell::new(None),
            wishes: RefCell::default(),
            wants_themes: Cell::new(false),
            full: Cell::new(None),
            wants_full: Cell::new(None),
            size: Cell::new(size),
            choices: Choices::installed(spec.themes),
            opened: Instant::now(),
            sized: RefCell::new(None),
            shelf: Shelf::installed(spec, adopt),
            shelves: Shelves::installed(spec, adopt),
            deleted: Deleted::default(),
            given: Given::default(),
        });

        // Each tick holds its own count on the link: a host closing the
        // editor during a tick frees this closure while it runs.
        let ticker = link.clone();
        let shuts = link.clone();
        let hwnd = window::create(
            parent,
            size.0,
            size.1,
            TICK_MS,
            Box::new(move || Rc::clone(&ticker).tick()),
            Box::new(move || shuts.wants_full.set(Some(false))),
        )?;
        link.hwnd.set(hwnd);
        let ipc = Rc::downgrade(&link);
        let given = link.given.clone();
        let mut context = WebContext::new(Some(data_dir(&spec)));
        let built = WebViewBuilder::new_with_web_context(&mut context)
            .with_asynchronous_custom_protocol(SCHEME.into(), move |_, req, to| {
                if let Err(to) = given.serve(req.uri().path(), to) {
                    to.respond(serve(&spec, req.uri().path()));
                }
            })
            .with_url(START)
            .with_bounds(bounds(size))
            .with_ipc_handler(move |req| {
                let Some(link) = ipc.upgrade() else {
                    return;
                };
                let heard = link
                    .hear
                    .borrow()
                    .as_ref()
                    .is_some_and(|hear| hear(req.body()));
                let heard = heard || link.shelf.hear(req.body()) || link.song.hear(req.body());
                if heard || link.choices.hear(req.body()) || link.give(req.body()) {
                    return;
                }
                if bridge::opens_themes(req.body()) {
                    link.wants_themes.set(true);
                    return;
                }
                if let Some(on) = bridge::full(req.body()) {
                    link.wants_full.set(Some(on));
                    return;
                }
                let folder = choices::file().map(|file| file.with_file_name(themes::FOLDER));
                if let Some(all) = themes::handle(folder.as_deref(), link.spec.themes, req.body()) {
                    all.iter().for_each(|msg| link.send(msg));
                    return;
                }
                if let Some(wish) = hosted::wish(&link.spec, req.body()) {
                    link.wishes.borrow_mut().push(wish);
                    return;
                }
                // A page a product brings is scaled from here, whole.
                if let Some(zoom) = bridge::zoom(req.body()) {
                    if let Some(view) = link.view.borrow().as_ref() {
                        let _ = view.zoom(zoom);
                    }
                    return;
                }
                let kept = link.shelves.own.as_ref().and_then(|dir| {
                    let carries = |msg: &Value| link.carries(msg);
                    presets::handle(&link.spec, dir, &link.deleted, req.body(), carries)
                });
                if let Some(now) = kept {
                    link.send(&now);
                    link.shelf.changed();
                } else if let Some(action) = bridge::parse(&link.spec, req.body()) {
                    link.act(action);
                }
            })
            .build_as_child(&Parent(hwnd));
        let Ok(view) = built else {
            window::destroy(hwnd);
            return None;
        };

        let files = Rc::downgrade(&link);
        given::listen(&view, move |file| {
            if let Some(link) = files.upgrade() {
                link.came(file);
            }
        });
        *link.view.borrow_mut() = Some(view);
        Some(Self {
            link,
            hwnd,
            _context: context,
        })
    }

    /// Has `feed` asked each tick for something more to tell the page.
    pub fn feed(&self, feed: Feed) {
        *self.link.feed.borrow_mut() = Some(feed);
    }

    /// Has what the plugin's own side says told to the page and what
    /// it asks of the window done, by the way to it that `link` holds.
    pub fn side(&self, link: ScopeLink) {
        *self.link.side.borrow_mut() = Some(link);
    }

    /// Has the host's own items for a setting read and run by `menu`.
    pub fn host_menu(&self, menu: Box<dyn HostMenu>) {
        *self.link.menu.borrow_mut() = Some(menu);
    }

    /// Has `hear` offered each message from the page first.
    pub fn hear(&self, hear: Hear) {
        *self.link.hear.borrow_mut() = Some(hear);
    }

    /// Makes the page `size` large, and keeps `keep` (`Size::resized`)
    /// once the window has stood at it a moment or is shut.
    pub fn resize(&self, size: (u32, u32), keep: Option<Choice>) {
        let size = (size.0 as i32, size.1 as i32);
        if let Some(choice) = keep {
            *self.link.sized.borrow_mut() = Some((choice, SETTLED));
        }
        self.link.size.set(size);
        // Over the whole screen it is what it goes back to.
        if self.link.full.get().is_some() {
            return;
        }
        window::resize(self.hwnd, size.0, size.1);
        if let Some(view) = self.link.view.borrow().as_ref() {
            let _ = view.set_bounds(bounds(size));
        }
    }

    /// Says where a file is that a test gives the page, as the webview
    /// does of one a person gives it.
    #[doc(hidden)]
    pub fn came(&self, file: &Path) {
        self.link.came(file);
    }

    /// Asks the webview's own developer tools for `method`, for a test of
    /// what only a person's hand could do otherwise.
    #[doc(hidden)]
    pub fn tools(&self, method: &str, about: &Value) -> bool {
        let view = self.link.view.borrow();
        view.as_ref()
            .is_some_and(|view| given::tools(view, method, about))
    }

    /// Runs `js` in the page; `done` gets the result as JSON. For tests
    /// and tools: the page itself talks through the bridge.
    pub fn eval(&self, js: &str, done: impl Fn(String) + Send + 'static) -> bool {
        self.link
            .view
            .borrow()
            .as_ref()
            .is_some_and(|view| view.evaluate_script_with_callback(js, done).is_ok())
    }
}

impl Drop for Panel {
    // The webview goes first, then its window; the context after both.
    fn drop(&mut self) {
        self.link.keep_size(true);
        self.link.given.end();
        self.link.view.borrow_mut().take();
        window::destroy(self.hwnd);
    }
}
