//! Parameters and saved state, both straight from the spec. CLAP
//! values are plain: a list's index, a range in its own units.

use crate::instance::{Core, exchange};
use clap_sys::events::{clap_input_events, clap_output_events};
use clap_sys::ext::params::*;
use clap_sys::ext::state::{CLAP_EXT_STATE, clap_plugin_state};
use clap_sys::ext::state_context::{
    CLAP_EXT_STATE_CONTEXT, CLAP_STATE_CONTEXT_FOR_PRESET, CLAP_STATE_CONTEXT_FOR_PROJECT,
    clap_plugin_state_context, clap_plugin_state_context_type,
};
use clap_sys::id::clap_id;
use clap_sys::plugin::clap_plugin;
use clap_sys::stream::{clap_istream, clap_ostream};
use kit::{Call, Kind, Param, state};
use std::ffi::{CStr, c_char, c_void};

fn flags(p: &Param) -> clap_param_info_flags {
    // Stepped, to CLAP, means whole numbers only. A range that moves in
    // tenths still has steps, but a host told it is stepped would round
    // it, and clap-validator refuses one whose ends are not whole.
    let whole = match p.kind {
        Kind::List(_) => true,
        Kind::Range { lo, step, .. } => step > 0.0 && lo.fract() == 0.0 && step.fract() == 0.0,
        Kind::Level | Kind::Fraction => false,
    };
    let stepped = if p.steps() > 0 && whole {
        CLAP_PARAM_IS_STEPPED
    } else {
        0
    };
    let list = if p.is_list() { CLAP_PARAM_IS_ENUM } else { 0 };
    // The host's own bypass button and the plugin's are then one.
    let bypass = if p.is_bypass() {
        CLAP_PARAM_IS_BYPASS
    } else {
        0
    };
    CLAP_PARAM_IS_AUTOMATABLE | stepped | list | bypass
}

// Into a fixed C string, cut short if need be, always terminated.
fn copy(text: &str, out: &mut [c_char]) {
    let Some(room) = out.len().checked_sub(1) else {
        return;
    };

    let bytes = &text.as_bytes()[..text.len().min(room)];
    for (slot, &b) in out.iter_mut().zip(bytes) {
        *slot = b as c_char;
    }
    out[bytes.len()] = 0;
}

unsafe extern "C" fn count(plugin: *const clap_plugin) -> u32 {
    unsafe { Core::from(plugin) }.map_or(0, |core| core.spec.params.len() as u32)
}

unsafe extern "C" fn get_info(
    plugin: *const clap_plugin,
    index: u32,
    info: *mut clap_param_info,
) -> bool {
    let (Some(core), Some(info)) = (unsafe { Core::from(plugin) }, unsafe { info.as_mut() }) else {
        return false;
    };
    let Some(p) = core.spec.params.get(index as usize) else {
        return false;
    };

    info.id = p.id;
    info.flags = flags(p);
    info.cookie = std::ptr::null_mut();
    copy(p.title, &mut info.name);
    copy(&p.path(), &mut info.module);
    info.min_value = p.plain(0.0);
    info.max_value = p.plain(1.0);
    info.default_value = p.default;
    true
}

unsafe extern "C" fn get_value(plugin: *const clap_plugin, id: clap_id, out: *mut f64) -> bool {
    let (Some(core), Some(out)) = (unsafe { Core::from(plugin) }, unsafe { out.as_mut() }) else {
        return false;
    };
    let Some(index) = core.spec.setting_of(id) else {
        return false;
    };
    let Some(norm) = core.shared.value(index) else {
        return false;
    };

    *out = core.spec.params[index].plain(norm);
    true
}

unsafe extern "C" fn value_to_text(
    plugin: *const clap_plugin,
    id: clap_id,
    value: f64,
    out: *mut c_char,
    capacity: u32,
) -> bool {
    let Some(p) = unsafe { Core::from(plugin) }.and_then(|c| c.setting(id)) else {
        return false;
    };
    if out.is_null() || capacity == 0 {
        return false;
    }

    let out = unsafe { std::slice::from_raw_parts_mut(out, capacity as usize) };
    copy(&p.display(p.normalized(value)), out);
    true
}

unsafe extern "C" fn text_to_value(
    plugin: *const clap_plugin,
    id: clap_id,
    text: *const c_char,
    out: *mut f64,
) -> bool {
    let p = unsafe { Core::from(plugin) }.and_then(|c| c.setting(id));
    let (Some(p), Some(out)) = (p, unsafe { out.as_mut() }) else {
        return false;
    };
    if text.is_null() {
        return false;
    }

    let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    let Some(norm) = p.parse(&text) else {
        return false;
    };
    *out = p.plain(norm);
    true
}

unsafe extern "C" fn flush(
    plugin: *const clap_plugin,
    in_events: *const clap_input_events,
    out: *const clap_output_events,
) {
    if let Some(core) = unsafe { Core::from(plugin) } {
        core.shared.calls().over_and_over(Call::Flush, [0.0; 3]);
        exchange(core, in_events, out);
    }
}

static PARAMS_EXT: clap_plugin_params = clap_plugin_params {
    count: Some(count),
    get_info: Some(get_info),
    get_value: Some(get_value),
    value_to_text: Some(value_to_text),
    text_to_value: Some(text_to_value),
    flush: Some(flush),
};

unsafe extern "C" fn save(plugin: *const clap_plugin, stream: *const clap_ostream) -> bool {
    // A host that does not say what for is taken to save the project.
    unsafe { save_for(plugin, stream, CLAP_STATE_CONTEXT_FOR_PROJECT) }
}

unsafe extern "C" fn save_for(
    plugin: *const clap_plugin,
    stream: *const clap_ostream,
    what_for: clap_plugin_state_context_type,
) -> bool {
    let (Some(core), Some(stream)) = (unsafe { Core::from(plugin) }, unsafe { stream.as_ref() })
    else {
        return false;
    };
    let Some(write) = stream.write else {
        return false;
    };

    let going = core.shared.calls().asked(Call::Save, &[]);
    let mut bytes = state::save(&core.spec, &core.shared, &core.keep);
    // A preset is one set of settings, and what a song used is too.
    let alone = state::without_steps(&bytes);
    if what_for == CLAP_STATE_CONTEXT_FOR_PRESET {
        bytes.clone_from(&alone);
    }
    let preset = what_for == CLAP_STATE_CONTEXT_FOR_PRESET;
    going.number(0, bytes.len() as f64);
    going.number(1, f64::from(u8::from(preset)));
    let mut at = 0;
    while at < bytes.len() {
        let rest = &bytes[at..];
        let n = unsafe { write(stream, rest.as_ptr() as *const c_void, rest.len() as u64) };
        if n <= 0 {
            return false;
        }
        at += n as usize;
    }
    if what_for == CLAP_STATE_CONTEXT_FOR_PROJECT {
        core.songs.saved(&core.shared, core.songs.song(), &alone);
    }
    true
}

// What a state is loaded for makes no difference to how it is read.
unsafe extern "C" fn load_for(
    plugin: *const clap_plugin,
    stream: *const clap_istream,
    _: clap_plugin_state_context_type,
) -> bool {
    unsafe { load(plugin, stream) }
}

unsafe extern "C" fn load(plugin: *const clap_plugin, stream: *const clap_istream) -> bool {
    let (Some(core), Some(stream)) = (unsafe { Core::from(plugin) }, unsafe { stream.as_ref() })
    else {
        return false;
    };
    let Some(read) = stream.read else {
        return false;
    };

    let going = core.shared.calls().asked(Call::Load, &[]);
    let mut bytes = Vec::new();
    let mut buf = [0u8; 256];
    loop {
        let n = unsafe { read(stream, buf.as_mut_ptr() as *mut c_void, buf.len() as u64) };
        // A host that fails the read at the end of what it has, or
        // part way, has still handed over what came before: that is
        // read as far as it reads. Calling it no state at all would
        // open the project as new.
        if n <= 0 {
            break;
        }
        bytes.extend_from_slice(&buf[..(n as usize).min(buf.len())]);
    }

    going.number(0, bytes.len() as f64);
    let Some(loaded) = state::load(&core.spec, core.adopt, &bytes) else {
        return false;
    };
    state::take(&core.shared, &core.keep, loaded);
    core.rescan_values();
    true
}

static STATE_EXT: clap_plugin_state = clap_plugin_state {
    save: Some(save),
    load: Some(load),
};

static CONTEXT_EXT: clap_plugin_state_context = clap_plugin_state_context {
    save: Some(save_for),
    load: Some(load_for),
};

pub fn extension(id: &CStr) -> Option<*const c_void> {
    if id == CLAP_EXT_STATE_CONTEXT {
        return Some(&CONTEXT_EXT as *const _ as *const c_void);
    }
    if id == CLAP_EXT_PARAMS {
        return Some(&PARAMS_EXT as *const _ as *const c_void);
    }
    if id == CLAP_EXT_STATE {
        return Some(&STATE_EXT as *const _ as *const c_void);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::{list, range};

    #[test]
    fn only_a_setting_of_whole_numbers_is_told_to_a_host_as_stepped() {
        let stepped = |p: Param| flags(&p) & CLAP_PARAM_IS_STEPPED != 0;
        let span = (0.0, 10.0, 1.0);
        assert!(stepped(range(0, "a", "A", "G", span, "").step(1.0)));
        assert!(stepped(list(1, "b", "B", "G", &["One", "Two"], 0)));
        assert!(!stepped(range(2, "c", "C", "G", span, "")));
        // In tenths, or from an end that is not whole: steps, but not
        // whole numbers, so not stepped as CLAP means it.
        assert!(!stepped(range(3, "d", "D", "G", span, "").step(0.1)));
        let off = (0.2, 5.0, 1.2);
        assert!(!stepped(range(4, "e", "E", "G", off, "").step(1.0)));
    }
}
