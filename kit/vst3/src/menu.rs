//! What the host offers for a setting (`IComponentHandler3`), read
//! into the editor's own menu and run from it.

use crate::controller::Handler;
use crate::strings::read_wstring;
use kit::Spec;
use kit_webui::hosted::{HostMenu, Offered, plain, within};
use std::cell::RefCell;
use vst3::ComPtr;
use vst3::Steinberg::Vst::IContextMenuItem_::Flags_;
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;

// One the host gave us, by the number it knows it by. Its target is
// the menu's, which is held for as long as this is.
type Run = (i32, *mut IContextMenuTarget);

pub struct Menu {
    spec: Spec,
    handler: Handler,
    view: *mut IPlugView,
    open: RefCell<Option<(ComPtr<IContextMenu>, Vec<Run>)>>,
}

impl Menu {
    pub fn new(spec: Spec, handler: Handler, view: *mut IPlugView) -> Self {
        Self {
            spec,
            handler,
            view,
            open: RefCell::new(None),
        }
    }

    fn read(menu: &ComPtr<IContextMenu>) -> (Vec<Offered>, Vec<Run>) {
        let (mut offered, mut runs, mut groups) = (Vec::new(), Vec::new(), Vec::new());
        for at in 0..unsafe { menu.getItemCount() } {
            let mut item: IContextMenuItem = unsafe { std::mem::zeroed() };
            let mut target = std::ptr::null_mut();
            // The target is not let go of: whether a host counts the
            // one it hands over is not written down, and letting go of
            // one it did not count would bring the host down.
            if unsafe { menu.getItem(at, &mut item, &mut target) } != kResultOk {
                continue;
            }
            let name = unsafe { read_wstring(item.name.as_ptr()) }.unwrap_or_default();
            // A flag may be of two bits, one of them another's.
            let has = |flag: i32| item.flags & flag == flag;
            if has(Flags_::kIsGroupStart as i32) {
                groups.push(name);
            } else if has(Flags_::kIsGroupEnd as i32) {
                groups.pop();
            } else if !has(Flags_::kIsSeparator as i32) && !target.is_null() {
                offered.push(Offered {
                    name: plain(&name),
                    groups: within(&groups),
                    can: !has(Flags_::kIsDisabled as i32),
                    on: has(Flags_::kIsChecked as i32),
                });
                runs.push((item.tag, target));
            }
        }
        (offered, runs)
    }
}

impl HostMenu for Menu {
    fn items(&self, index: usize) -> Vec<Offered> {
        self.shut();
        let Some(param) = self.spec.params.get(index) else {
            return Vec::new();
        };
        // Held apart from the handler's cell: the host may change it
        // while it answers.
        let host = self.handler.borrow().clone();
        let menu = host
            .and_then(|host| host.cast::<IComponentHandler3>())
            .and_then(|host| unsafe {
                let id: ParamID = param.id;
                ComPtr::from_raw(host.createContextMenu(self.view, &id))
            });
        let Some(menu) = menu else {
            return Vec::new();
        };
        let (offered, runs) = Self::read(&menu);
        *self.open.borrow_mut() = Some((menu, runs));
        offered
    }

    fn run(&self, nth: usize) {
        let open = self.open.borrow_mut().take();
        let Some((_menu, runs)) = open else { return };
        if let Some(&(tag, target)) = runs.get(nth) {
            // Safety: the menu it is of is held until this returns.
            if let Some(target) = unsafe { vst3::ComRef::from_raw(target) } {
                unsafe { target.executeMenuItem(tag) };
            }
        }
    }

    fn shut(&self) {
        let open = self.open.borrow_mut().take();
        drop(open);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strings::copy_wstring;
    use kit::{Info, Role};
    use std::rc::Rc;
    use vst3::{Class, ComWrapper};

    type Heard = Rc<RefCell<Vec<String>>>;

    struct Target(Heard);

    impl Class for Target {
        type Interfaces = (IContextMenuTarget,);
    }

    impl IContextMenuTargetTrait for Target {
        unsafe fn executeMenuItem(&self, tag: i32) -> tresult {
            self.0.borrow_mut().push(format!("did {tag}"));
            kResultOk
        }
    }

    // A name, a tag, its flags, and whether something answers for it.
    type Row = (&'static str, i32, i32, bool);
    const ROWS: [Row; 7] = [
        ("Show &Automation", 7, 0, true),
        ("", 0, Flags_::kIsSeparator as i32, false),
        ("Learn", 0, Flags_::kIsGroupStart as i32, false),
        ("CC 1", 11, Flags_::kIsChecked as i32, true),
        ("CC 2", 12, Flags_::kIsDisabled as i32, true),
        ("", 0, Flags_::kIsGroupEnd as i32, false),
        ("Remove", 9, 0, true),
    ];

    struct Offers {
        heard: Heard,
        target: ComPtr<IContextMenuTarget>,
    }

    impl Drop for Offers {
        fn drop(&mut self) {
            self.heard.borrow_mut().push("gone".into());
        }
    }

    impl Class for Offers {
        type Interfaces = (IContextMenu,);
    }

    impl IContextMenuTrait for Offers {
        unsafe fn getItemCount(&self) -> i32 {
            ROWS.len() as i32
        }

        unsafe fn getItem(
            &self,
            index: i32,
            item: *mut IContextMenuItem,
            target: *mut *mut IContextMenuTarget,
        ) -> tresult {
            let (name, tag, flags, answers) = ROWS[index as usize];
            let item = unsafe { &mut *item };
            copy_wstring(name, &mut item.name);
            (item.tag, item.flags) = (tag, flags);
            if answers {
                unsafe { *target = self.target.as_ptr() };
            }
            kResultOk
        }

        unsafe fn addItem(
            &self,
            _: *const IContextMenuItem,
            _: *mut IContextMenuTarget,
        ) -> tresult {
            kResultFalse
        }

        unsafe fn removeItem(
            &self,
            _: *const IContextMenuItem,
            _: *mut IContextMenuTarget,
        ) -> tresult {
            kResultFalse
        }

        unsafe fn popup(&self, _: i32, _: i32) -> tresult {
            kResultFalse
        }
    }

    struct Handles(Heard);

    impl Class for Handles {
        type Interfaces = (IComponentHandler, IComponentHandler3);
    }

    impl IComponentHandlerTrait for Handles {
        unsafe fn beginEdit(&self, _: ParamID) -> tresult {
            kResultOk
        }

        unsafe fn performEdit(&self, _: ParamID, _: ParamValue) -> tresult {
            kResultOk
        }

        unsafe fn endEdit(&self, _: ParamID) -> tresult {
            kResultOk
        }

        unsafe fn restartComponent(&self, _: i32) -> tresult {
            kResultOk
        }
    }

    impl IComponentHandler3Trait for Handles {
        unsafe fn createContextMenu(
            &self,
            _: *mut IPlugView,
            id: *const ParamID,
        ) -> *mut IContextMenu {
            self.0.borrow_mut().push(format!("for {}", unsafe { *id }));
            let target = ComWrapper::new(Target(self.0.clone()));
            ComWrapper::new(Offers {
                heard: self.0.clone(),
                target: target.to_com_ptr().unwrap(),
            })
            .to_com_ptr::<IContextMenu>()
            .unwrap()
            .into_raw()
        }
    }

    const PARAMS: [kit::Param; 1] = [kit::range(40, "gain", "Gain", "", (0.0, 1.0, 0.5), "")];

    const INFO: Info = Info {
        name: "Thing",
        vendor: "kit",
        url: "",
        description: "",
        version: "1.2.3",
        clap_id: "dev.kit.thing",
        vst3_processor: [0; 4],
        vst3_controller: [1; 4],
        role: Role::Effect,
        audio_in: 2,
        audio_out: 2,
        midi_in: false,
        midi_out: false,
        size: (1, 1),
        min_size: (1, 1),
    };

    fn spec() -> Spec {
        Spec {
            info: &INFO,
            params: &PARAMS,
            own: 0,
            sender: false,
            meters: &[],
            assets: &[],
            themes: &[],
            key_in: 0,
            keys: 0,
            category: kit::Category::Other,
            reopened: |_, _| {},
            try_out: |_, _| None,
            carries: None,
        }
    }

    #[test]
    fn what_the_host_offers_for_a_setting_is_read_and_the_one_chosen_is_done() {
        let heard = Heard::default();
        let host = ComWrapper::new(Handles(heard.clone()));
        let handler: Handler = Rc::new(RefCell::new(host.to_com_ptr()));
        let menu = Menu::new(spec(), handler.clone(), std::ptr::null_mut());

        let rows = |menu: &Menu| -> Vec<(String, bool, bool)> {
            let all = menu.items(0);
            all.into_iter().map(|o| (o.name, o.can, o.on)).collect()
        };
        let want = [
            ("Show Automation", true, false),
            ("CC 1", true, true),
            ("CC 2", false, false),
            ("Remove", true, false),
        ]
        .map(|(name, can, on)| (name.to_string(), can, on));
        assert_eq!(rows(&menu), want);
        menu.run(3);
        // Done once, and the host's menu is let go of.
        menu.run(3);
        assert_eq!(*heard.borrow(), ["for 40", "did 9", "gone"]);

        // Put away with nothing chosen, or asked for again.
        heard.borrow_mut().clear();
        menu.items(0);
        menu.items(0);
        menu.shut();
        menu.run(0);
        assert_eq!(*heard.borrow(), ["for 40", "gone", "for 40", "gone"]);

        // A setting there is not, and a host there is not.
        assert!(menu.items(1).is_empty());
        handler.borrow_mut().take();
        assert!(menu.items(0).is_empty());
    }
}
