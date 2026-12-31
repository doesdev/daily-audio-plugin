//! A plugin's editor: the kit's page (`kit/ui`) and the plugin's own
//! files beside it, in the system webview, as a child of the window a
//! host hands over. The page is plain ES modules served from the
//! binary; `bridge` is everything the page and the plugin say to each
//! other. Windows only for now; elsewhere there is no editor.

#[cfg(windows)]
pub mod apart;
mod beside;
pub mod bridge;
pub mod carried;
pub mod choices;
pub mod docs;
#[cfg(windows)]
mod drag;
pub mod feed;
mod fft;
#[cfg(windows)]
mod given;
pub mod hosted;
#[cfg(windows)]
mod knock;
mod lasting;
pub mod listed;
#[cfg(windows)]
mod panel;
pub mod pitches;
pub mod presets;
mod sixty_four;
pub mod sizes;
pub mod song;
pub mod songs;
pub mod spread;
#[cfg(windows)]
#[doc(hidden)]
pub mod testing;
pub mod themes;
pub mod thirds;
pub mod vstpreset;
#[cfg(windows)]
mod window;

pub use bridge::Action;
#[cfg(windows)]
pub use knock::{Knock, Knocker};
#[cfg(windows)]
pub use panel::{OnAction, Panel, Pull, Values};
/// Call when the DLL holding panels unloads.
#[cfg(windows)]
pub use window::{Hwnd, unregister};

/// Call when the DLL holding panels unloads.
#[cfg(not(windows))]
pub fn unregister() {}
