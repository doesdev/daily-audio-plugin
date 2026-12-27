//! A plugin for the tests to put in a chain that says nothing of being
//! ours, as another maker's does not: made with the kit, with the one
//! thing a host of ours asks for taken off it. As late as `LATE`, twice
//! as loud where it is not driven, and bent where it is.

use kit::{Block, Info, Param, Plugin, Role, list, range};
use kit_clap::Listed;
use kit_clap::sys::entry::clap_plugin_entry;
use kit_clap::sys::factory::plugin_factory::{CLAP_PLUGIN_FACTORY_ID, clap_plugin_factory};
use kit_clap::sys::host::clap_host;
use kit_clap::sys::plugin::{clap_plugin, clap_plugin_descriptor};
use kit_clap::sys::version::CLAP_VERSION;
use std::collections::VecDeque;
use std::ffi::{CStr, c_char, c_void};
use std::sync::OnceLock;

#[path = "../tests/stranger/mod.rs"]
mod stranger;

use stranger::{BENT, DRIVE, LATE, SHAPE, made};

pub struct Stranger {
    kept: [VecDeque<f32>; 2],
}

impl Plugin for Stranger {
    const INFO: &'static Info = &Info {
        name: "Old Faithful",
        vendor: "Somebody",
        url: "https://example.invalid",
        description: "Another maker's",
        version: "3.1",
        clap_id: "com.somebody.faithful",
        vst3_processor: [0x1111_0301, 0x2222_0302, 0x3333_0303, 0x4444_0304],
        vst3_controller: [0x5555_0305, 0x6666_0306, 0x7777_0307, 0x8888_0308],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (480, 300),
        min_size: (320, 200),
    };
    const PARAMS: &'static [Param] = &[
        range(DRIVE, "drive", "Drive", "Sound", (0.0, 10.0, 0.0), "x"),
        list(SHAPE, "shape", "Shape", "Sound", &["Straight", BENT], 1),
    ];

    fn new() -> Self {
        Self {
            kept: std::array::from_fn(|_| VecDeque::with_capacity(LATE + 1)),
        }
    }

    fn prepare(&mut self, _rate: f32, _max_block: usize) {
        for kept in &mut self.kept {
            kept.clear();
            kept.extend(std::iter::repeat_n(0.0, LATE));
        }
    }

    fn latency(&self) -> u32 {
        LATE as u32
    }

    fn process(&mut self, block: &mut Block) {
        let drive = if block.on(1) { block.value(0) } else { 0.0 };
        for (ch, kept) in self.kept.iter_mut().enumerate() {
            let (from, to) = block.io(ch);
            for (x, y) in from.iter().zip(to) {
                kept.push_back(made(*x, drive));
                *y = kept.pop_front().unwrap_or(0.0);
            }
        }
    }
}

fn list_of() -> &'static [Listed] {
    static LIST: OnceLock<Vec<Listed>> = OnceLock::new();
    LIST.get_or_init(|| vec![kit_clap::listed::<Stranger>()])
}

type Extension = unsafe extern "C" fn(*const clap_plugin, *const c_char) -> *const c_void;
static WHOLE: OnceLock<Extension> = OnceLock::new();

// All it has but the one of ours.
unsafe extern "C" fn extension(at: *const clap_plugin, id: *const c_char) -> *const c_void {
    let ours = unsafe { CStr::from_ptr(id) }
        .to_bytes()
        .starts_with(b"dev.doesdev");
    match WHOLE.get().filter(|_| !ours) {
        Some(whole) => unsafe { whole(at, id) },
        None => std::ptr::null(),
    }
}

unsafe extern "C" fn count(_: *const clap_plugin_factory) -> u32 {
    kit_clap::count(list_of())
}

unsafe extern "C" fn descriptor(
    _: *const clap_plugin_factory,
    index: u32,
) -> *const clap_plugin_descriptor {
    kit_clap::descriptor_at(list_of(), index)
}

unsafe extern "C" fn create(
    _: *const clap_plugin_factory,
    host: *const clap_host,
    id: *const c_char,
) -> *const clap_plugin {
    let made = unsafe { kit_clap::create_named(list_of(), host, id) }.cast_mut();
    if let Some(plugin) = unsafe { made.as_mut() }
        && let Some(whole) = plugin.get_extension.replace(extension)
    {
        let _ = WHOLE.set(whole);
    }
    made
}

static FACTORY: clap_plugin_factory = clap_plugin_factory {
    get_plugin_count: Some(count),
    get_plugin_descriptor: Some(descriptor),
    create_plugin: Some(create),
};

unsafe extern "C" fn init(_: *const c_char) -> bool {
    kit_clap::alone();
    kit_clap::load();
    true
}

unsafe extern "C" fn deinit() {
    kit_clap::unload();
}

unsafe extern "C" fn factory(id: *const c_char) -> *const c_void {
    match !id.is_null() && unsafe { CStr::from_ptr(id) } == CLAP_PLUGIN_FACTORY_ID {
        true => (&raw const FACTORY).cast(),
        false => std::ptr::null(),
    }
}

#[allow(non_upper_case_globals)]
#[unsafe(no_mangle)]
pub static clap_entry: clap_plugin_entry = clap_plugin_entry {
    clap_version: CLAP_VERSION,
    init: Some(init),
    deinit: Some(deinit),
    get_factory: Some(factory),
};

/// How many have this library open, for a test to ask.
#[unsafe(no_mangle)]
pub extern "C" fn how_many_have_it_open() -> usize {
    kit::leaving::inside()
}
