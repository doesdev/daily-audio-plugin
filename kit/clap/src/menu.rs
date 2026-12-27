//! What the host offers for a setting (`clap.context-menu`), read into
//! the editor's own menu and run from it.

use crate::instance::Core;
use clap_sys::ext::context_menu::*;
use clap_sys::host::clap_host;
use kit_webui::hosted::{HostMenu, Offered, plain, within};
use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_void};

pub struct Menu {
    // The instance outlives its editor, and so this.
    core: *const Core,
    open: RefCell<Option<(clap_context_menu_target, Vec<u32>)>>,
}

// What is gathered while the host says what it has.
#[derive(Default)]
struct Gathers {
    groups: Vec<String>,
    offered: Vec<Offered>,
    actions: Vec<u32>,
}

unsafe fn words(from: *const c_char) -> String {
    match from.is_null() {
        true => String::new(),
        false => unsafe { CStr::from_ptr(from) }.to_string_lossy().into(),
    }
}

unsafe extern "C" fn supports(
    _: *const clap_context_menu_builder,
    _: clap_context_menu_item_kind,
) -> bool {
    true
}

unsafe extern "C" fn add_item(
    builder: *const clap_context_menu_builder,
    kind: clap_context_menu_item_kind,
    data: *const c_void,
) -> bool {
    let into = unsafe { builder.as_ref() }.map(|b| b.ctx.cast::<Gathers>());
    let Some(into) = into.and_then(|into| unsafe { into.as_mut() }) else {
        return false;
    };
    let mut offer = |label, can, on, action| {
        into.offered.push(Offered {
            name: plain(&unsafe { words(label) }),
            groups: within(&into.groups),
            can,
            on,
        });
        into.actions.push(action);
    };
    match kind {
        CLAP_CONTEXT_MENU_ITEM_ENTRY => {
            let Some(it) = (unsafe { data.cast::<clap_context_menu_entry>().as_ref() }) else {
                return false;
            };
            offer(it.label, it.is_enabled, false, it.action_id);
        }
        CLAP_CONTEXT_MENU_ITEM_CHECK_ENTRY => {
            let it = unsafe { data.cast::<clap_context_menu_check_entry>().as_ref() };
            let Some(it) = it else { return false };
            offer(it.label, it.is_enabled, it.is_checked, it.action_id);
        }
        CLAP_CONTEXT_MENU_ITEM_BEGIN_SUBMENU => {
            let it = unsafe { data.cast::<clap_context_menu_submenu>().as_ref() };
            let label = it.map_or(std::ptr::null(), |it| it.label);
            into.groups.push(unsafe { words(label) });
        }
        CLAP_CONTEXT_MENU_ITEM_END_SUBMENU => {
            into.groups.pop();
        }
        // A line across, or a heading: nothing to choose.
        _ => {}
    }
    true
}

impl Menu {
    pub fn of(core: &Core) -> Self {
        Self {
            core,
            open: RefCell::new(None),
        }
    }

    fn host(&self) -> Option<(&clap_host, &clap_host_context_menu)> {
        let core = unsafe { self.core.as_ref() }?;
        core.host_extension(CLAP_EXT_CONTEXT_MENU)
            .or_else(|| core.host_extension(CLAP_EXT_CONTEXT_MENU_COMPAT))
    }
}

impl HostMenu for Menu {
    fn items(&self, index: usize) -> Vec<Offered> {
        self.shut();
        let Some((host, menu)) = self.host() else {
            return Vec::new();
        };
        let id = unsafe { self.core.as_ref() }
            .and_then(|core| core.spec.params.get(index))
            .map(|param| param.id);
        let (Some(id), Some(populate)) = (id, menu.populate) else {
            return Vec::new();
        };
        let target = clap_context_menu_target {
            kind: CLAP_CONTEXT_MENU_TARGET_KIND_PARAM,
            id,
        };
        let mut gathers = Gathers::default();
        let builder = clap_context_menu_builder {
            ctx: (&raw mut gathers).cast(),
            add_item: Some(add_item),
            supports: Some(supports),
        };
        if !unsafe { populate(host, &target, &builder) } {
            return Vec::new();
        }
        *self.open.borrow_mut() = Some((target, gathers.actions));
        gathers.offered
    }

    fn run(&self, nth: usize) {
        let open = self.open.borrow_mut().take();
        let action = open.and_then(|(target, all)| Some((target, *all.get(nth)?)));
        let perform = self
            .host()
            .and_then(|(host, menu)| Some((host, menu.perform?)));
        if let (Some((target, action)), Some((host, perform))) = (action, perform) {
            unsafe { perform(host, &target, action) };
        }
    }

    fn shut(&self) {
        self.open.borrow_mut().take();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Descriptor;
    use crate::testing::no_host;
    use kit::{Block, Info, Param, Plugin, Role, range};
    use std::sync::Mutex;

    struct Gain;

    impl Plugin for Gain {
        const INFO: &'static Info = &Info {
            name: "Menu test",
            vendor: "kit",
            url: "",
            description: "",
            version: "0.0.0",
            clap_id: "dev.kit.menu-test",
            vst3_processor: [11, 2, 3, 4],
            vst3_controller: [15, 6, 7, 8],
            role: Role::Effect,
            audio_in: 2,
            audio_out: 2,
            midi_in: false,
            midi_out: false,
            size: (480, 300),
            min_size: (320, 200),
        };
        const PARAMS: &'static [Param] = &[range(40, "gain", "Gain", "", (0.0, 1.0, 0.5), "")];

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, _block: &mut Block) {}
    }

    static HEARD: Mutex<Vec<String>> = Mutex::new(Vec::new());

    unsafe extern "C" fn populate(
        _: *const clap_host,
        target: *const clap_context_menu_target,
        builder: *const clap_context_menu_builder,
    ) -> bool {
        let target = unsafe { &*target };
        assert_eq!(target.kind, CLAP_CONTEXT_MENU_TARGET_KIND_PARAM);
        HEARD.lock().unwrap().push(format!("for {}", target.id));
        let add = unsafe { (*builder).add_item }.unwrap();
        let entry = |label: &CStr, is_enabled, action_id| {
            let it = clap_context_menu_entry {
                label: label.as_ptr(),
                is_enabled,
                action_id,
            };
            unsafe {
                add(
                    builder,
                    CLAP_CONTEXT_MENU_ITEM_ENTRY,
                    (&raw const it).cast(),
                )
            };
        };
        let group = clap_context_menu_submenu {
            label: c"Modulate".as_ptr(),
            is_enabled: true,
        };
        let ticked = clap_context_menu_check_entry {
            label: c"LFO 1".as_ptr(),
            is_enabled: true,
            is_checked: true,
            action_id: 21,
        };
        entry(c"Show in lane", true, 7);
        unsafe {
            add(builder, CLAP_CONTEXT_MENU_ITEM_SEPARATOR, std::ptr::null());
            add(
                builder,
                CLAP_CONTEXT_MENU_ITEM_BEGIN_SUBMENU,
                (&raw const group).cast(),
            );
            add(
                builder,
                CLAP_CONTEXT_MENU_ITEM_CHECK_ENTRY,
                (&raw const ticked).cast(),
            );
            add(
                builder,
                CLAP_CONTEXT_MENU_ITEM_END_SUBMENU,
                std::ptr::null(),
            );
        }
        entry(c"Remove", false, 9);
        true
    }

    unsafe extern "C" fn perform(
        _: *const clap_host,
        target: *const clap_context_menu_target,
        action: u32,
    ) -> bool {
        let id = unsafe { (*target).id };
        HEARD.lock().unwrap().push(format!("did {action} for {id}"));
        true
    }

    static OFFERS: clap_host_context_menu = clap_host_context_menu {
        populate: Some(populate),
        perform: Some(perform),
        can_popup: None,
        popup: None,
    };

    unsafe extern "C" fn extension(_: *const clap_host, id: *const c_char) -> *const c_void {
        match unsafe { CStr::from_ptr(id) } == CLAP_EXT_CONTEXT_MENU {
            true => (&raw const OFFERS).cast(),
            false => std::ptr::null(),
        }
    }

    #[test]
    fn what_the_host_offers_for_a_setting_is_read_and_the_one_chosen_is_done() {
        let mut host = no_host();
        let desc = Descriptor::of::<Gain>();
        let with = |host: &clap_host, then: &dyn Fn(Menu)| {
            let plugin = crate::create::<Gain>(desc.raw(), host);
            then(Menu::of(unsafe { Core::from(plugin) }.expect("plugin")));
            unsafe { (*plugin).destroy.expect("destroy")(plugin) };
        };
        with(&host, &|menu| {
            assert!(menu.items(0).is_empty(), "this host has none");
            menu.run(0);
        });

        host.get_extension = Some(extension);
        with(&host, &|menu| {
            let all = menu.items(0);
            let all: Vec<_> = all.iter().map(|o| (&*o.name, o.can, o.on)).collect();
            assert_eq!(
                all,
                [
                    ("Show in lane", true, false),
                    ("LFO 1", true, true),
                    ("Remove", false, false),
                ]
            );
            let groups: Vec<_> = menu.items(0).into_iter().map(|o| o.groups).collect();
            assert_eq!(groups, [vec![], vec!["Modulate".to_string()], vec![]]);
            menu.run(1);
            menu.run(1);
            assert_eq!(
                *HEARD.lock().unwrap(),
                ["for 40", "for 40", "did 21 for 40"]
            );
            menu.items(0);
            menu.shut();
            menu.run(0);
            assert_eq!(HEARD.lock().unwrap().len(), 4);
            assert!(menu.items(10_000).is_empty(), "no such setting");
        });
    }
}
