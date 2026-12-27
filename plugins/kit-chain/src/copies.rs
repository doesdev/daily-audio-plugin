//! A second chain, made of copies of every step, that nobody hears:
//! for Kit Introspect to put its tests through (`kit::look::Copier`),
//! and to find what each step is worth (`missed`).
//!
//! The held plugins are made, started and let go on the host's own
//! thread. The sound goes through them on a thread of the asker's.

use crate::crew::Shop;
use crate::layout::{Hears, Item, Layout, Step};
use crate::side::Shared;
use crate::stage::Stage;
use crate::worn::Wear;
use crate::{KitChain, MATCH};
use kit::look::{Copier, Trial, Tried, copy, run_through};
use kit::{Common, Hand, Main, Plugin, Runner};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

// How long a copy is kept for the next test: one is asked for after
// another, and to make another maker's plugin can take a second.
const KEPT: Duration = Duration::from_secs(8);

type States = Vec<(u32, Vec<u8>)>;

/// What a copy is of: a chain, what each step in it saves, and where
/// the settings of the one that is tried have been put, if they have.
#[derive(Clone, PartialEq)]
struct Of {
    layout: Layout,
    states: States,
    turned: Option<Vec<f64>>,
}

/// The copy that is kept between tests, and what it is a copy of.
#[derive(Default)]
pub struct Kept(Option<(Arc<Shared>, Of, Instant)>);

/// What the chain is made of now, or `None` while a held plugin is
/// busy.
pub fn as_it_is(shared: &Shared) -> Option<(Shop, Layout, States)> {
    shared.crew.with(|crew| {
        let states = crew.save();
        (crew.shop().clone(), crew.layout().clone(), states)
    })
}

/// The first step that a person said is never to be copied.
pub fn never(layout: &Layout) -> Option<&Step> {
    layout.steps().find(|step| step.alone)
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
    fn ready(&mut self, shop: Shop, of: Of, trial: &Trial) -> Option<Runner<KitChain>> {
        if never(&of.layout).is_some() {
            return None;
        }
        if !self.0.as_ref().is_some_and(|(_, was, _)| *was == of) {
            self.end();
            let copy = made(shop, &of.layout, &of.states);
            self.0 = Some((copy, of, Instant::now()));
        }
        let (kept, _, at) = self.0.as_mut()?;
        *at = Instant::now();
        // Whoever played the last test starts afresh for this one.
        kept.lets_go_of_stage();
        let common: Common = kept.clone();
        Some(copy::<KitChain>(trial, Some(&common)))
    }

    /// Lets go of it once nobody has asked for a while.
    pub fn tend(&mut self) {
        let idle = |(kept, _, at): &(Arc<Shared>, Of, Instant)| {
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

// All of a trial but its sound.
fn quiet(trial: &Trial, values: Vec<f64>) -> Trial {
    Trial {
        values,
        parts: trial.parts.clone(),
        sound: Default::default(),
        ..*trial
    }
}

/// How a chain is copied for a test. The answer comes on whichever
/// thread asks, which is not the host's.
pub fn copier(shared: &Arc<Shared>, hand: &Hand) -> Copier {
    let (weak, main): (Weak<Shared>, _) = (Arc::downgrade(shared), hand.main());
    Arc::new(move |trial: &Trial, stop: &AtomicBool| -> Option<Tried> {
        let weak = weak.clone();
        let like = quiet(trial, trial.values.clone());
        let mut runner = main.fetch(stop, move |_| {
            let shared = weak.upgrade()?;
            let (shop, layout, states) = as_it_is(&shared)?;
            let of = Of {
                layout,
                states,
                turned: None,
            };
            shared.kept.with(|kept| kept.ready(shop, of, &like))?
        })??;
        // When this goes, what was on its stage waits on the copy to be
        // let go of where it was made.
        run_through(&mut runner, trial, stop)
    })
}

// A chain with nothing in it but `step`, which adds nothing to it.
fn only(step: &Step) -> Layout {
    let wear = Wear {
        matched: false,
        ..Wear::default()
    };
    Layout {
        items: vec![Item::Step(Step {
            wear,
            hears: Hears::default(),
            ..step.clone()
        })],
        last: step.key,
        ..Layout::default()
    }
}

// Where the chain's own settings are to add nothing either.
fn bare() -> Vec<f64> {
    let rows = KitChain::PARAMS.iter().enumerate();
    rows.map(|(k, row)| if k == MATCH { 0.0 } else { row.default })
        .zip(KitChain::PARAMS)
        .map(|(plain, row)| row.normalized(plain))
        .collect()
}

// How long one that was turned is given to get there.
const TURNS_SECONDS: f32 = 0.25;

/// How the step `key` is copied for a test of it alone. The values of
/// the trial are those of its own settings, as whoever looks at it was
/// told of them (`Crew::rows`).
pub fn copier_of(weak: Weak<Shared>, main: Main, key: u32) -> Copier {
    Arc::new(move |trial: &Trial, stop: &AtomicBool| -> Option<Tried> {
        let ready = |turned: Option<Vec<f64>>, states: Option<States>| {
            let (weak, like) = (weak.clone(), quiet(trial, bare()));
            main.fetch(stop, move |_| {
                let shared = weak.upgrade()?;
                let (shop, layout, now) = as_it_is(&shared)?;
                let mut now: States = now.into_iter().filter(|(of, _)| *of == key).collect();
                if let Some(states) = states {
                    now = states;
                }
                let of = Of {
                    layout: only(layout.step(key)?),
                    states: now,
                    turned,
                };
                let all = |steps: &mut BTreeMap<u32, Kept>| {
                    let kept = steps.entry(key).or_default();
                    let runner = kept.ready(shop, of, &like)?;
                    Some((runner, kept.0.as_ref()?.0.clone()))
                };
                shared.kept_steps.with(all)?
            })?
        };
        let values = trial.values.clone();
        let (shared, asks) = (weak.clone(), values.clone());
        let turns = main.fetch(stop, move |_| {
            let shared = shared.upgrade()?;
            shared.crew.with(|crew| crew.turns(key, &asks))?
        })??;
        let (mut runner, copy) = ready(None, None)?;
        if !turns.is_empty() {
            // It is turned as it plays, and another is made of what it
            // then saves: how late it is may hang on where it is set.
            let to = copy.clone();
            main.fetch(stop, move |_| {
                to.crew.with(|crew| {
                    let each = turns.iter();
                    each.for_each(|(id, value)| crew.set(key, *id, *value));
                })
            })??;
            let long = (trial.rate * TURNS_SECONDS) as usize;
            let silence = Trial {
                sound: std::array::from_fn(|_| vec![0.0; long]),
                ..quiet(trial, Vec::new())
            };
            run_through(&mut runner, &silence, stop)?;
            drop(runner);
            let states = main.fetch(stop, move |_| copy.crew.with(|crew| crew.save()))??;
            runner = ready(Some(values), Some(states))?.0;
        }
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
