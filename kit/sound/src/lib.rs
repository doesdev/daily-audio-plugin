//! A sound brought into an instrument.
//!
//! A person drops a file on an editor, or picks one of the kit's own,
//! and the instrument plays with it from then on. The page reads the
//! file, since a webview reads every kind there is, and hands the
//! start of it over in one channel at `RATE`. `Sounds` is the side it
//! comes to: it takes the sound apart on a thread of its own
//! (`kit_dsp::Body`), keeps both as one part, and tells the page what
//! it found. What is kept goes with the project, and with a preset
//! where the plugin says so (`CARRIES`).
//!
//! What was found is kept beside the sound and not found again, so a
//! project opens at once, and as it was, whatever a later release
//! makes of the same file.
//!
//! A plugin says four things:
//!
//! ```ignore
//! const CARRIES: Option<Carries> = Some(kit_sound::CARRIES);
//!
//! fn side() -> Option<Box<dyn Side>> {
//!     Some(Box::new(kit_sound::Sounds::new()))
//! }
//!
//! fn build(parts: &Parts) -> Option<Built> {
//!     // `None` in it is that there is no sound now.
//!     Some(Box::new(Sound::kept(parts).map(Mine::of)))
//! }
//!
//! // And in `process`:
//! let mine = block.kept::<Option<Mine>>().and_then(Option::as_ref);
//! ```
//!
//! and its page `soundPick(ui)`, from `kit/sound.js`.

mod made;
mod places;
mod side;
mod sound;

pub use made::{STARTERS, Starter, starter};
pub use side::{FILE_S, LEAST_S, Sounds, card, starters};
pub use sound::{CARRIES, LONGEST_S, PART, RATE, Sound};
