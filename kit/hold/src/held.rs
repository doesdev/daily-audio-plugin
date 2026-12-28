//! One plugin, as the thread that made it has it, whatever format it
//! is in.

use crate::editor::{Editor, Shows, Within};
use crate::runs::{Moved, Plays, Runs, Shape, What};
use crate::{Refused, clap, vst3};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::rc::Rc;
use std::sync::Arc;

/// A setting of a held plugin, in its own words and units.
#[derive(Debug, Clone, PartialEq)]
pub struct Setting {
    pub id: u32,
    pub title: String,
    /// Where it is among the others, as a path.
    pub group: String,
    pub lo: f64,
    pub hi: f64,
    pub default: f64,
    /// Whether it is whole numbers only.
    pub stepped: bool,
    /// Whether a host may move it.
    pub can_be_moved: bool,
    /// Whether it is a reading of the plugin's own, as a meter is, and
    /// nothing to be set.
    pub shows: bool,
    /// Whether its maker would rather it was not shown.
    pub hidden: bool,
    /// Whether it is the plugin's own bypass.
    pub bypass: bool,
}

/// One of the places a plugin's sound comes out of.
#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    /// What its maker calls it.
    pub name: String,
    pub channels: usize,
}

/// What a plugin has asked for since it was last tended.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Asked {
    /// To be stopped and started again.
    pub restart: bool,
    /// To be asked how late it is.
    pub latency: bool,
    /// That what it saves is not what it saved.
    pub changed: bool,
    /// To have the values of its settings read again.
    pub values: bool,
    /// To have its settings themselves read again.
    pub settings: bool,
    /// What was moved in its editor while it was not playing. While it
    /// plays, `Runs::moved` tells of it.
    pub moved: Vec<Moved>,
}

/// What a format does for the half of a plugin that stays on the
/// thread that made it. Each is as `Held` has it.
pub(crate) trait Holds {
    /// Tells it what to hold on to for as long as it lives.
    fn of_library(&mut self, lives: Arc<()>);
    fn shape(&self) -> Shape;
    /// What each output is called, in the order `shape` has them.
    fn out_names(&self) -> Vec<String>;
    fn every_output(&self, on: bool);
    fn start(&mut self, rate: f64, block: usize) -> Result<Box<dyn Plays>, Refused>;
    fn tend(&self) -> Asked;
    fn uid(&self) -> Option<u64>;
    fn latency(&self) -> u32;
    fn tail(&self) -> Option<u32>;
    fn rendering(&self, on: bool) -> bool;
    fn on_track(&self, name: &str);
    fn settings(&self) -> Vec<Setting>;
    fn value(&self, id: u32) -> Option<f64>;
    fn words(&self, id: u32, value: f64) -> Option<String>;
    fn read(&self, id: u32, written: &str) -> Option<f64>;
    /// A setting's value as the half that plays is told it.
    fn to_play(&self, _id: u32, value: f64) -> f64 {
        value
    }
    /// And as this half has it, from that.
    fn own(&self, _id: u32, told: f64) -> f64 {
        told
    }
    fn save(&self) -> Result<Vec<u8>, Refused>;
    fn open(&self, kept: &[u8]) -> Result<(), Refused>;
    fn has_editor(&self) -> bool;
    fn editor(&self) -> Result<Rc<dyn Shows>, Refused>;
}

/// The plugin itself, which both halves have, and what is done to it
/// on the thread that made it.
pub(crate) trait Made: Send + Sync {
    /// Makes it ready to play.
    fn ready(&self, rate: f64, block: usize) -> bool;
    /// And no longer.
    fn rest(&self);
    /// Ends it. It is resting.
    fn end(&self);
}

/// The one of two halves that lets go of a plugin.
pub(crate) struct Owned<M: Made> {
    made: Arc<M>,
    // Between being made ready to play and being let rest.
    ready: bool,
    // Says to its library that it lives, for as long as this is here:
    // so it comes last.
    lives: Option<Arc<()>>,
}

impl<M: Made> Owned<M> {
    pub fn new(made: M) -> Self {
        Self {
            made: Arc::new(made),
            ready: false,
            lives: None,
        }
    }

    pub fn of_library(&mut self, lives: Arc<()>) {
        self.lives = Some(lives);
    }

    pub fn made(&self) -> &Arc<M> {
        &self.made
    }

    pub fn is_ready(&self) -> bool {
        self.ready
    }

    pub fn start(&mut self, rate: f64, block: usize) -> Result<(), Refused> {
        if !self.rest() {
            return Err(Refused::Running);
        }
        self.ready = self.made.ready(rate, block);
        match self.ready {
            true => Ok(()),
            false => Err(Refused::WouldNotRun),
        }
    }

    // Lets it rest if nothing is playing it. Whether nothing is.
    fn rest(&mut self) -> bool {
        // Not a count: this also waits for what the other half did last.
        if Arc::get_mut(&mut self.made).is_none() {
            return false;
        }
        if std::mem::take(&mut self.ready) {
            self.made.rest();
        }
        true
    }
}

impl<M: Made> Drop for Owned<M> {
    fn drop(&mut self) {
        match self.rest() {
            true => self.made.end(),
            // Its other half is still in the audio thread's hands: it
            // is left alive for good, which costs what it holds. To
            // free it would be to free what is being played.
            false => std::mem::forget((self.made.clone(), self.lives.take())),
        }
    }
}

/// What a plugin's maker says it is, of what makes a difference to
/// whoever holds it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) enum Kind {
    #[default]
    Other,
    Instrument,
    /// It is there for the notes it plays.
    Notes,
}

/// A plugin, made and held. It stays on the thread that made it.
pub struct Held {
    // Its editor, while that is open and after.
    shown: RefCell<Option<Rc<dyn Shows>>>,
    within: Rc<Within>,
    // Let go of through `within`.
    inner: ManuallyDrop<Box<dyn Holds>>,
    // What its maker lists it as.
    kind: Kind,
    _here: PhantomData<*const ()>,
}

impl Held {
    pub(crate) fn new(inner: impl Holds + 'static, kind: Kind) -> Self {
        Self {
            kind,
            shown: RefCell::default(),
            within: Rc::default(),
            inner: ManuallyDrop::new(Box::new(inner)),
            _here: PhantomData,
        }
    }

    pub(crate) fn of_library(&mut self, lives: Arc<()>) {
        self.inner.of_library(lives);
    }

    /// A CLAP made by `make`, which is given its host. For a plugin
    /// from a file, `Library::make`.
    pub fn of(
        make: impl FnOnce(*const clap_sys::host::clap_host) -> *const clap_sys::plugin::clap_plugin,
    ) -> Result<Self, Refused> {
        let held = clap::Held::new(false, make)?;
        let kind = held.listed_as();
        Ok(Self::new(held, kind))
    }

    /// A VST3 of `class`, as `Listed::id` has it, from a factory rather
    /// than a file, which has to outlast it.
    ///
    /// # Safety
    /// `factory` must be an `IPluginFactory`.
    pub unsafe fn of_factory(
        factory: *mut std::ffi::c_void,
        class: &str,
        copy: bool,
    ) -> Result<Self, Refused> {
        unsafe { vst3::of_factory(factory, class, copy) }.map(|held| Self::new(held, Kind::Other))
    }

    /// The number one of ours goes by among the others while it lives,
    /// for whoever would look at it (`kit::look`). `None` for another
    /// maker's, and for one of ours that was built before it could say.
    pub fn uid(&self) -> Option<u64> {
        self.inner.uid().filter(|uid| *uid != 0)
    }

    /// How many channels its sound has, in and out. One with no sound
    /// put in has none in, whatever it has for sidechains.
    pub fn channels(&self) -> (usize, usize) {
        let shape = self.inner.shape();
        let first = |ports: &[usize]| ports.first().copied().unwrap_or(0);
        (first(&shape.ins[..shape.before_keys()]), first(&shape.outs))
    }

    /// Every place its sound comes out of, the main one first. Most have
    /// one. An instrument may have one for each of its drums.
    pub fn outputs(&self) -> Vec<Output> {
        let all = self.inner.out_names().into_iter();
        all.zip(self.inner.shape().outs)
            .map(|(name, channels)| Output { name, channels })
            .collect()
    }

    /// Whether it is told, from when it is next started, that all of
    /// them are listened to and not its first alone. One that is told
    /// may move to another what it would else play into its first.
    pub fn every_output(&self, on: bool) {
        self.inner.every_output(on);
    }

    /// Whether it makes a sound of its own from what is played to it:
    /// it says so, or has nowhere for a sound to go in and somewhere for
    /// one to come out.
    pub fn is_instrument(&self) -> bool {
        self.kind == Kind::Instrument || self.channels().0 == 0 && self.channels().1 > 0
    }

    /// Whether notes and controllers can be played to it.
    pub fn takes_notes(&self) -> bool {
        self.inner.shape().midi
    }

    /// Whether it may play notes of its own, as an arpeggiator does:
    /// `Runs::notes` has them.
    pub fn gives_notes(&self) -> bool {
        self.inner.shape().notes
    }

    /// Whether the notes it plays are what it is there for, in place of
    /// those played to it: it is listed so, or gives no sound.
    pub fn is_note_effect(&self) -> bool {
        self.gives_notes() && (self.kind == Kind::Notes || self.channels().1 == 0)
    }

    /// How many channels each of its sidechains has.
    pub fn keys(&self) -> Vec<usize> {
        let shape = self.inner.shape();
        shape.ins[shape.before_keys()..].to_vec()
    }

    /// Makes it ready to play blocks of up to `block` at `rate`, and
    /// gives the half of it that does. Dropping that is how it is
    /// stopped, anywhere but in the audio thread's own time.
    pub fn start(&mut self, rate: f64, block: usize) -> Result<Runs, Refused> {
        let block = block.max(1);
        let plays = self.inner.start(rate, block)?;
        Ok(Runs::new(plays, &self.inner.shape(), block))
    }

    /// To be called now and then: does what the plugin has asked to
    /// have done here, and says what else it asked for.
    pub fn tend(&self) -> Asked {
        self.inner.tend()
    }

    /// How late it is, in frames. Asked again once it is started.
    pub fn latency(&self) -> u32 {
        self.inner.latency()
    }

    /// How long it rings on after its sound ends, in frames. `None` is
    /// for as long as it likes.
    pub fn tail(&self) -> Option<u32> {
        self.inner.tail()
    }

    /// Says whether it is rendered to a file or played. One that is
    /// later in a render asks to be started again. Whether it took it.
    pub fn rendering(&self, on: bool) -> bool {
        self.inner.rendering(on)
    }

    /// Says which track it is on.
    pub fn on_track(&self, name: &str) {
        self.inner.on_track(name);
    }

    /// Every setting it tells a host of, in its own order.
    pub fn settings(&self) -> Vec<Setting> {
        self.inner.settings()
    }

    /// Where a setting is, in its own units.
    pub fn value(&self, id: u32) -> Option<f64> {
        self.inner.value(id)
    }

    /// What the plugin calls a value of one of its settings.
    pub fn words(&self, id: u32, value: f64) -> Option<String> {
        self.inner.words(id, value)
    }

    /// The value it makes of what a person wrote for a setting.
    pub fn read(&self, id: u32, written: &str) -> Option<f64> {
        self.inner.read(id, written)
    }

    /// A value of a setting as `Runs::set` is given it, and a Hand moves
    /// between two of. A CLAP plays in the units it shows. A VST3 plays
    /// everything from 0 to 1, and only this half knows what that is in
    /// its own.
    pub fn to_play(&self, id: u32, value: f64) -> f64 {
        self.inner.to_play(id, value)
    }

    /// What `Runs::moved` tells of, in the plugin's own units.
    pub fn from_play(&self, moved: Moved) -> Moved {
        let what = match moved.what {
            What::To(told) => What::To(self.inner.own(moved.id, told)),
            other => other,
        };
        Moved { what, ..moved }
    }

    /// The steps a stepped setting plays in, from one to the next.
    pub fn step_in_play(&self, setting: &Setting) -> f64 {
        let at = |value| self.to_play(setting.id, value);
        (at(setting.hi) - at(setting.lo)) / (setting.hi - setting.lo).max(1.0)
    }

    /// What it would have a project keep.
    pub fn save(&self) -> Result<Vec<u8>, Refused> {
        self.inner.save()
    }

    /// Opens it as it was when `kept` was saved.
    pub fn open(&self, kept: &[u8]) -> Result<(), Refused> {
        self.inner.open(kept)
    }

    /// Whether it has an editor that can be put in a window.
    pub fn has_editor(&self) -> bool {
        self.inner.has_editor()
    }

    /// Its editor, made for a screen that shows things `scale` times
    /// their size, and in no window yet.
    pub fn editor(&self, scale: f64) -> Result<Editor, Refused> {
        if !self.has_editor() {
            return Err(Refused::NoEditor);
        }
        if self.shown.borrow().as_ref().is_some_and(|s| s.is_open()) {
            return Err(Refused::Showing);
        }
        let shown = self.inner.editor()?;
        *self.shown.borrow_mut() = Some(shown.clone());
        let editor = Editor::new(shown, self.within.clone());
        editor.scaled(scale);
        Ok(editor)
    }
}

impl Drop for Held {
    // Before the plugin itself goes.
    fn drop(&mut self) {
        if let Some(shown) = self.shown.take() {
            shown.close();
        }
        // Safety: this is the last there is of `self`.
        self.within
            .let_go(unsafe { ManuallyDrop::take(&mut self.inner) });
    }
}
