//! What a host says of a stream it hands over: whether it saves or
//! opens a project or a preset, and what file that is. Few say.

use kit_webui::song;
use vst3::ComRef;
use vst3::Steinberg::Vst::{IAttributeListTrait, IStreamAttributes, IStreamAttributesTrait};
use vst3::Steinberg::Vst::{PresetAttributes, StateType, TChar};
use vst3::Steinberg::{IBStream, kResultOk};

/// What a state was asked for.
#[derive(Debug, Clone, PartialEq)]
pub enum Saved {
    /// A project, by its name where the host gives its file. A host
    /// that says nothing is taken to save a project.
    Project(Option<String>),
    /// A preset, a track's or a default.
    Other,
}

// As the format's own example reads a path.
const ROOM: usize = 1024;

pub fn of(stream: &ComRef<'_, IBStream>) -> Saved {
    let Some(says) = stream.cast::<IStreamAttributes>() else {
        return Saved::Project(None);
    };
    // The list is the host's to keep and is not given a count for us.
    let list = unsafe { says.getAttributes() };
    let Some(list) = (unsafe { ComRef::from_raw(list) }) else {
        return Saved::Project(None);
    };
    let said = |id| {
        let mut text = [0 as TChar; ROOM];
        let size = std::mem::size_of_val(&text) as u32;
        let got = unsafe { list.getString(id, text.as_mut_ptr(), size) };
        // Whatever the host wrote, it ends inside the buffer.
        let end = text.iter().position(|c| *c == 0).unwrap_or(ROOM);
        (got == kResultOk && end > 0).then(|| String::from_utf16_lossy(&text[..end]))
    };
    let project = unsafe { std::ffi::CStr::from_ptr(StateType::kProject) };
    match said(PresetAttributes::kStateType) {
        Some(kind) if kind.as_bytes() != project.to_bytes() => Saved::Other,
        _ => {
            let path = said(PresetAttributes::kFilePathStringType);
            // A preset's file, from a host that does not say it is one.
            let preset = path
                .as_ref()
                .is_some_and(|path| path.to_lowercase().ends_with(".vstpreset"));
            match preset {
                true => Saved::Other,
                false => Saved::Project(path.as_deref().and_then(song::of_path)),
            }
        }
    }
}
