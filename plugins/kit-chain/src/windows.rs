//! The windows of held plugins' own editors, each apart from the
//! chain's own and over it, on the host's own thread.

use crate::crew::Crew;
#[cfg(windows)]
use kit_hold::Editor;
use kit_hold::Refused;
#[cfg(windows)]
use kit_webui::apart::{Apart, Of, active};
#[cfg(windows)]
use std::cell::RefCell;
#[cfg(windows)]
use std::rc::Rc;

// The editor is let go of when its window says it is about to go, so
// both that and we have it.
#[cfg(windows)]
type Slot = Rc<RefCell<Option<Rc<Editor>>>>;

#[cfg(windows)]
struct Window {
    key: u32,
    // First, so that a window dropped with its editor still in it says
    // that it goes while the slot is there.
    apart: Apart,
    slot: Slot,
}

#[derive(Default)]
pub struct Windows {
    #[cfg(windows)]
    all: Vec<Window>,
}

#[cfg(windows)]
impl Windows {
    /// Whether a step has an editor that can be opened here.
    pub fn can_open(crew: &Crew, key: u32) -> bool {
        crew.with(key, |held| held.has_editor()).unwrap_or(false)
    }

    /// Opens the editor of a step, or brings it to the front. What it
    /// is shown in is made first, and the crew is let be while it is
    /// put there: that may take a while, and the host goes on.
    pub fn make(&self, crew: &Crew, key: u32, title: &str) -> Result<Opening, Refused> {
        if let Some(window) = self.all.iter().find(|one| one.key == key)
            && window.apart.is_open()
        {
            window.apart.show();
            return Ok(Opening(None));
        }
        let slot = Slot::default();
        let inside = slot.clone();
        let does = move |of: Of| {
            let editor = inside.borrow().clone();
            match (of, editor) {
                (Of::Sized(w, h), Some(editor)) => _ = editor.resize((w, h)),
                (Of::Scaled(scale), Some(editor)) => editor.scaled(scale),
                (Of::Shut, _) => drop(inside.borrow_mut().take()),
                _ => (),
            }
        };
        let apart = Apart::open(active(), title, does).ok_or(Refused::WouldNotShow)?;
        let scale = apart.scale();
        let editor = crew.with(key, |held| held.editor(scale));
        let editor = Rc::new(editor.unwrap_or(Err(Refused::Missing))?);
        apart.set_sizable(editor.is_sizable());
        apart.resize(editor.size());
        *slot.borrow_mut() = Some(editor);
        Ok(Opening(Some(Window { key, apart, slot })))
    }

    pub fn put(&mut self, opened: Opening) {
        let Some(window) = opened.0 else {
            return;
        };
        self.all.retain(|one| one.key != window.key);
        self.all.push(window);
    }

    /// To be called now and then: gives each window the size its
    /// editor asks for, and shuts those with nothing left to show.
    pub fn tend(&mut self) {
        self.all.retain(|window| {
            let editor = window.slot.borrow().clone();
            let Some(editor) = editor.filter(|one| !one.is_gone()) else {
                return false;
            };
            if let Some(size) = editor.wants() {
                window.apart.resize(size);
            }
            window.apart.is_open()
        });
    }

    pub fn clear(&mut self) {
        self.all.clear();
    }
}

/// A window that is made and has yet to have its editor put in it.
#[cfg(windows)]
pub struct Opening(Option<Window>);

#[cfg(windows)]
impl Opening {
    pub fn fill(&self) -> Result<(), Refused> {
        let Some(window) = &self.0 else {
            return Ok(());
        };
        let editor = window.slot.borrow().clone();
        editor
            .ok_or(Refused::WouldNotShow)?
            .put_in(window.apart.hwnd())?;
        window.apart.show();
        Ok(())
    }
}

// Nowhere else is there a window of ours to put one in.
#[cfg(not(windows))]
impl Windows {
    pub fn can_open(_: &Crew, _: u32) -> bool {
        false
    }

    pub fn make(&self, _: &Crew, _: u32, _: &str) -> Result<Opening, Refused> {
        Err(Refused::NoEditor)
    }

    pub fn put(&mut self, _: Opening) {}

    pub fn tend(&mut self) {}

    pub fn clear(&mut self) {}
}

#[cfg(not(windows))]
pub struct Opening;

#[cfg(not(windows))]
impl Opening {
    pub fn fill(&self) -> Result<(), Refused> {
        Ok(())
    }
}
