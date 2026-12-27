//! What a host offers for one setting: its automation, its own way to
//! map a controller, whatever it has. Each format has a way to ask for
//! them, and the page puts them in the setting's own menu.

use kit::Spec;
use serde_json::{Value, json};

/// One thing a host offers, by its name as the host words it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offered {
    pub name: String,
    /// The groups it is in, the outermost first.
    pub groups: Vec<String>,
    /// Whether it can be chosen now.
    pub can: bool,
    /// Whether it is ticked.
    pub on: bool,
}

/// A host's menu for a setting. Every call is on the host's thread.
pub trait HostMenu {
    /// What is offered for the setting at `index`. The last one asked
    /// about is the one `run` is of.
    fn items(&self, index: usize) -> Vec<Offered>;
    /// Does the `nth` of those last given.
    fn run(&self, nth: usize);
    /// The menu is put away.
    fn shut(&self);
}

/// What the page asks of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wish {
    Items(usize),
    Run(usize),
    Shut,
}

/// More than this is not told: room for every controller of every
/// channel, in the groups a host puts them in, and for what else it has.
pub const MOST: usize = 3000;

pub fn wish(spec: &Spec, text: &str) -> Option<Wish> {
    let msg: Value = serde_json::from_str(text).ok()?;
    match msg.get("type")?.as_str()? {
        "host-menu" => match msg.get("id") {
            None | Some(Value::Null) => Some(Wish::Shut),
            Some(id) => spec
                .setting_of(u32::try_from(id.as_u64()?).ok()?)
                .map(Wish::Items),
        },
        "host-do" => Some(Wish::Run(usize::try_from(msg.get("nth")?.as_u64()?).ok()?)),
        _ => None,
    }
}

/// Does what `wish` asks. Gives back what the page is told, if anything.
pub fn grant(spec: &Spec, menu: &dyn HostMenu, wish: Wish) -> Option<String> {
    match wish {
        Wish::Items(index) => {
            let mut all = menu.items(index);
            all.truncate(MOST);
            let row = |one: Offered| {
                let mut row = json!({ "name": one.name, "can": one.can, "on": one.on });
                if !one.groups.is_empty() {
                    row["in"] = json!(one.groups);
                }
                row
            };
            let items: Vec<Value> = all.into_iter().map(row).collect();
            let id = spec.params.get(index)?.id;
            Some(json!({ "type": "host-menu", "id": id, "items": items }).to_string())
        }
        Wish::Run(nth) => {
            menu.run(nth);
            None
        }
        Wish::Shut => {
            menu.shut();
            None
        }
    }
}

/// A name as it is shown. Names come with marks for a key to press,
/// which mean nothing here.
pub fn plain(name: &str) -> String {
    let name = name.replace("&&", "\0").replace('&', "");
    name.replace('\0', "&").trim().to_string()
}

/// The groups something is in, as they are shown: one with no name is
/// no group to open.
pub fn within(groups: &[String]) -> Vec<String> {
    let groups = groups.iter().map(|name| plain(name));
    groups.filter(|name| !name.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::{Info, Role};
    use std::cell::RefCell;

    #[derive(Default)]
    struct Says(RefCell<Vec<String>>);

    impl HostMenu for Says {
        fn items(&self, index: usize) -> Vec<Offered> {
            self.0.borrow_mut().push(format!("items {index}"));
            (0..MOST + 5)
                .map(|n| Offered {
                    name: format!("Lane {n}"),
                    groups: if n == 3 {
                        vec!["More".into()]
                    } else {
                        Vec::new()
                    },
                    can: n != 1,
                    on: n == 2,
                })
                .collect()
        }

        fn run(&self, nth: usize) {
            self.0.borrow_mut().push(format!("run {nth}"));
        }

        fn shut(&self) {
            self.0.borrow_mut().push("shut".into());
        }
    }

    const PARAMS: [kit::Param; 2] = [
        kit::range(4, "gain", "Gain", "", (0.0, 1.0, 0.5), ""),
        kit::range(9, "tone", "Tone", "", (0.0, 1.0, 0.5), ""),
    ];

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
    fn a_page_asks_by_the_settings_id_and_never_past_what_is_there() {
        let cases = [
            (r#"{"type":"host-menu","id":9}"#, Some(Wish::Items(1))),
            (r#"{"type":"host-menu","id":null}"#, Some(Wish::Shut)),
            (r#"{"type":"host-menu","id":5}"#, None),
            (r#"{"type":"host-menu","id":"x"}"#, None),
            (r#"{"type":"host-do","nth":3}"#, Some(Wish::Run(3))),
            (r#"{"type":"host-do","nth":-3}"#, None),
            (r#"{"type":"set","id":9}"#, None),
        ];
        for (text, want) in cases {
            assert_eq!(wish(&spec(), text), want, "{text}");
        }
    }

    #[test]
    fn what_is_offered_is_told_by_the_settings_id_and_no_more_than_a_menu_holds() {
        let (menu, spec) = (Says::default(), spec());
        let told = grant(&spec, &menu, Wish::Items(1)).unwrap();
        let told: Value = serde_json::from_str(&told).unwrap();
        assert_eq!(
            (&told["type"], &told["id"]),
            (&json!("host-menu"), &json!(9))
        );
        let items = told["items"].as_array().unwrap();
        assert_eq!(items.len(), MOST);
        assert_eq!(
            items[1],
            json!({ "name": "Lane 1", "can": false, "on": false })
        );
        assert_eq!(
            items[2],
            json!({ "name": "Lane 2", "can": true, "on": true })
        );
        assert_eq!(items[3]["in"], json!(["More"]));
        assert_eq!(grant(&spec, &menu, Wish::Run(2)), None);
        assert_eq!(grant(&spec, &menu, Wish::Shut), None);
        assert_eq!(*menu.0.borrow(), ["items 1", "run 2", "shut"]);
    }

    #[test]
    fn a_name_and_its_groups_drop_the_mark_of_a_key() {
        let groups = ["&Controllers ".to_string(), String::new()];
        assert_eq!(within(&groups), ["Controllers"]);
        assert_eq!(plain("CC &1"), "CC 1");
        assert_eq!(plain("Drums && bass"), "Drums & bass");
    }
}
