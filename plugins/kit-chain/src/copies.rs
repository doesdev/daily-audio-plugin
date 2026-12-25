//! A second chain, made of copies of every step, that nobody hears:
//! for Kit Introspect to put its tests through (`kit::look::Copier`),
//! and to find what each step is worth (`missed`).
//!
//! The held plugins are made, started and let go on the host's own
//! thread. The sound goes through them on a thread of the asker's.

use crate::KitChain;
use crate::crew::Shop;
use crate::layout::Layout;
use crate::side::Shared;
use crate::stage::Stage;
use kit::look::{Copier, Trial, Tried, copy, run_through};
use kit::{Common, Hand, Runner};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

// How long a copy is kept for the next test: one is asked for after
// another, and to make another maker's plugin can take a second.
const KEPT: Duration = Duration::from_secs(8);

type States = Vec<(u32, Vec<u8>)>;

/// The copy that is kept between tests, and what it is a copy of.
#[derive(Default)]
pub struct Kept(Option<(Arc<Shared>, Layout, States, Instant)>);

/// What the chain is made of now, or `None` while a held plugin is
/// busy.
pub fn as_it_is(shared: &Shared) -> Option<(Shop, Layout, States)> {
    shared.crew.with(|crew| {
        let states = crew.save();
        (crew.shop().clone(), crew.layout().clone(), states)
    })
}

/// A chain of copies. On the host's own thread, where it is let go of
/// too (`Shared::end`).
pub fn made(shop: Shop, layout: &Layout, states: &States) -> Arc<Shared> {
    let copy = Arc::new(Shared::of_copies(shop));
    copy.crew
        .with(|crew| crew.open(layout.clone(), states.clone()));
    copy
}

impl Kept {
    // Nothing plays on it when it is asked for: there is one test at a
    // time, and the last has gone.
    fn ready(&mut self, shared: &Shared, trial: &Trial) -> Option<Runner<KitChain>> {
        let (shop, layout, states) = as_it_is(shared)?;
        let same = |(_, of, was, _): &(_, Layout, States, _)| *of == layout && *was == states;
        if !self.0.as_ref().is_some_and(same) {
            self.end();
            self.0 = Some((made(shop, &layout, &states), layout, states, Instant::now()));
        }
        let (kept, .., at) = self.0.as_mut()?;
        *at = Instant::now();
        // Whoever played the last test starts afresh for this one.
        kept.lets_go_of_stage();
        let common: Common = kept.clone();
        Some(copy::<KitChain>(trial, Some(&common)))
    }

    /// Lets go of it once nobody has asked for a while.
    pub fn tend(&mut self) {
        let idle = |(kept, .., at): &(Arc<Shared>, Layout, States, Instant)| {
            at.elapsed() > KEPT && Arc::strong_count(kept) == 1
        };
        if self.0.as_ref().is_some_and(idle) {
            self.end();
        }
    }

    pub fn end(&mut self) {
        if let Some((kept, ..)) = self.0.take() {
            kept.end();
        }
    }
}

/// How a chain is copied for a test. The answer comes on whichever
/// thread asks, which is not the host's.
pub fn copier(shared: &Arc<Shared>, hand: &Hand) -> Copier {
    let (weak, main): (Weak<Shared>, _) = (Arc::downgrade(shared), hand.main());
    Arc::new(move |trial: &Trial, stop: &AtomicBool| -> Option<Tried> {
        let weak = weak.clone();
        let like = Trial {
            values: trial.values.clone(),
            parts: trial.parts.clone(),
            sound: Default::default(),
            ..*trial
        };
        let mut runner = main.fetch(stop, move |_| {
            let shared = weak.upgrade()?;
            shared.kept.with(|kept| kept.ready(&shared, &like))?
        })??;
        // When this goes, what was on its stage waits on the copy to be
        // let go of where it was made.
        run_through(&mut runner, trial, stop)
    })
}

/// A stage of copies with nothing round it but the chain, and the
/// chain it is of.
pub struct Bare {
    pub shared: Arc<Shared>,
    pub stage: Option<Stage>,
}

impl Drop for Bare {
    // The copies wait on the chain for its own thread to end them.
    fn drop(&mut self) {
        if let Some(stage) = self.stage.take() {
            self.shared.park(stage);
        }
        self.shared.over.store(true, Ordering::Release);
    }
}
