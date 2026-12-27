use super::*;
use kit::{Info, Param, Role, range};

const INFO: Info = Info {
    name: "Thing",
    vendor: "kit",
    url: "",
    description: "",
    version: "1.2.3",
    clap_id: "dev.kit.thing",
    vst3_processor: [1, 2, 3, 4],
    vst3_controller: [5, 6, 7, 8],
    role: Role::Effect,
    audio_in: 2,
    audio_out: 2,
    midi_in: false,
    midi_out: false,
    size: (1, 1),
    min_size: (1, 1),
};
pub(crate) const OTHER: Info = Info {
    name: "Other",
    vst3_processor: [9, 9, 9, 9],
    ..INFO
};
const PARAMS: &[Param] = &[
    range(1, "drive", "Drive", "G", (0.0, 10.0, 0.0), "dB"),
    range(2, "mix", "Mix", "G", (0.0, 100.0, 100.0), "%"),
];

const fn spec(info: &'static Info) -> Spec {
    Spec {
        info,
        params: PARAMS,
        own: 2,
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

pub(crate) const THING: Spec = spec(&INFO);

pub(crate) fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kit-songs-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

pub(crate) fn moment(song: &str, channel: &str, drive: f64) -> Moment {
    let shared = kit::Shared::new(&THING);
    shared.set(0, drive);
    Moment {
        song: song.into(),
        by_title: false,
        channel: channel.into(),
        called: String::new(),
        state: kit::state::encode_whole(&THING, &[drive, 1.0], &[], &[], &kit::Parts::new()),
        values: vec![drive, 1.0],
        ..Moment::default()
    }
}

// Where each kept file is, in order of place.
fn places(root: &Path) -> Vec<String> {
    let mut all: Vec<String> = files(root)
        .iter()
        .filter_map(|(path, _)| id_of(root, path))
        .collect();
    all.sort();
    all
}

pub(crate) fn place(root: &Path) -> Place {
    Place {
        root: root.into(),
        choices: None,
        listed: None,
        own: None,
        title: || Some("Song 2".into()),
        who: (1, 1),
        spec: THING,
        adopt: |_| None,
    }
}

impl Desk {
    /// Has it keep another plugin's.
    pub(crate) fn at_with(&mut self, spec: Spec) {
        self.at.spec = spec;
    }
}

pub(crate) fn desk(root: &Path) -> Desk {
    Desk {
        at: place(root),
        claims: HashMap::new(),
    }
}

fn told(root: &Path, text: &str) -> Value {
    serde_json::from_str(&handle(root, &THING, |_| None, text).unwrap()).unwrap()
}

#[test]
fn an_instance_is_kept_under_its_song_and_channel_and_found_again() {
    let root = scratch("kept");
    desk(&root).keep(1, &moment("Slow Water", "Bass", 0.5));

    let all = list(&root, &THING, |_| None);
    assert_eq!(all.len(), 1);
    let one = &all[0];
    assert_eq!(one["song"], "Slow Water");
    assert_eq!(one["channel"], "Bass");
    assert_eq!(one["plugin"], "Thing");
    assert_eq!(one["values"]["drive"], 0.5);
    assert_eq!(one["values"]["mix"], 1.0);
    // In words, and only what was moved.
    assert_eq!(
        one["moved"],
        PARAMS[0].title.to_string() + " " + &PARAMS[0].display(0.5)
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn another_plugins_are_told_in_words_and_without_settings_to_load() {
    let root = scratch("others");
    let mut other = desk(&root);
    other.at.spec = spec(&OTHER);
    other.keep(1, &moment("Slow Water", "Bass", 0.5));

    let all = list(&root, &THING, |_| None);
    assert_eq!(all[0]["plugin"], "Other");
    assert!(all[0]["values"].is_null());
    assert!(all[0]["moved"].as_str().unwrap().starts_with("Drive"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn saved_again_it_is_one_file_and_two_on_a_channel_are_two() {
    let root = scratch("two");
    let mut desk = desk(&root);
    for drive in [0.1, 0.2] {
        desk.keep(1, &moment("Song", "Bass", drive));
        desk.keep(2, &moment("Song", "Bass", drive + 0.5));
    }
    assert_eq!(
        places(&root),
        ["Song/Bass/Thing 2.vstpreset", "Song/Bass/Thing.vstpreset"]
    );
    let all = list(&root, &THING, |_| None);
    let drive = |name: &str| {
        let one = all.iter().find(|one| one["name"] == name).unwrap();
        one["values"]["drive"].as_f64().unwrap()
    };
    assert_eq!((drive("Thing"), drive("Thing 2")), (0.2, 0.7));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_same_plugin_from_two_libraries_in_one_host_is_two_files() {
    let root = scratch("libraries");
    let from = |program, library| {
        let mut desk = desk(&root);
        desk.at.who = (program, library);
        desk
    };
    let (mut direct, mut held) = (from(1, 1), from(1, 2));
    for _ in 0..2 {
        direct.keep(1, &moment("Song", "Bass", 0.1));
        held.keep(1, &moment("Song", "Bass", 0.9));
    }
    let both = ["Song/Bass/Thing 2.vstpreset", "Song/Bass/Thing.vstpreset"];
    assert_eq!(places(&root), both);
    // The next time the song is open they take the same two names.
    from(2, 7).keep(1, &moment("Song", "Bass", 0.1));
    from(2, 8).keep(1, &moment("Song", "Bass", 0.9));
    assert_eq!(places(&root), both);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_renamed_channel_takes_its_file_and_a_new_song_leaves_the_old_as_it_was() {
    let root = scratch("moved");
    let mut desk = desk(&root);
    desk.keep(1, &moment("Song", "Audio 01", 0.1));
    desk.keep(1, &moment("Song", "Bass", 0.1));
    assert_eq!(places(&root), ["Song/Bass/Thing.vstpreset"]);
    assert!(
        !root.join("Song/Audio 01").exists(),
        "an empty folder is left"
    );

    desk.keep(1, &moment("Song 2", "Bass", 0.9));
    assert_eq!(
        places(&root),
        ["Song 2/Bass/Thing.vstpreset", "Song/Bass/Thing.vstpreset"]
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_instance_gone_leaves_its_file_and_its_name_free() {
    let root = scratch("gone");
    let worker = Worker::start(place(&root));
    let first = Keeper::with(THING, worker.clone());
    first.keep(moment("Song", "Bass", 0.1));
    // Gone at once: what it had to say is still written.
    drop(first);
    let second = Keeper::with(THING, worker.clone());
    second.keep(moment("Song", "Bass", 0.3));
    drop((second, worker));

    assert_eq!(places(&root), ["Song/Bass/Thing.vstpreset"]);
    assert_eq!(list(&root, &THING, |_| None)[0]["values"]["drive"], 0.3);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn of_a_host_that_asks_at_every_change_only_the_last_word_is_written() {
    let root = scratch("often");
    let worker = Worker::start(place(&root));
    let keeper = Keeper::with(THING, worker.clone());
    for n in 0..200 {
        keeper.keep(moment("Song", "Bass", f64::from(n) / 200.0));
    }
    assert!(places(&root).is_empty(), "written before the last word");
    drop((keeper, worker));
    assert_eq!(list(&root, &THING, |_| None)[0]["values"]["drive"], 0.995);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn saved_as_another_song_it_is_kept_as_that_and_the_first_is_left() {
    let root = scratch("save-as");
    let worker = Worker::start(place(&root));
    let titled = Keeper::with(THING, worker.clone());
    let told = Keeper::with(THING, worker.clone());
    // The window still says the old name as the plugins are asked.
    titled.keep(Moment {
        by_title: true,
        ..moment("Song", "Bass", 0.1)
    });
    // One whose host said so itself is not asked about again.
    told.keep(moment("Song", "Drums", 0.1));
    for _ in 0..500 {
        if places(&root).len() == 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        places(&root),
        ["Song 2/Bass/Thing.vstpreset", "Song/Drums/Thing.vstpreset"]
    );
    drop((titled, told, worker));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn with_no_song_named_nothing_is_kept_and_nothing_is_made() {
    let root = scratch("none");
    let worker = Worker::start(place(&root));
    let keeper = Keeper::with(THING, worker.clone());
    for song in ["", "  ", "???"] {
        keeper.keep(moment(song, "Bass", 0.1));
    }
    drop((keeper, worker));
    assert!(!root.exists());
}

#[test]
fn a_person_can_have_none_kept_or_none_of_one_plugin() {
    let root = scratch("choice");
    fs::create_dir_all(&root).unwrap();
    let file = root.join("choices.json");
    let cases = [
        (r#"{}"#, true),
        (r#"{"songs":"off"}"#, false),
        (r#"{"songs":"on"}"#, true),
        (r#"{"songs.thing":"off"}"#, false),
        (r#"{"songs":"off","songs.thing":"on"}"#, true),
        (r#"{"songs.other":"off"}"#, true),
        (r#"{"songs":"off","songs.thing":"all"}"#, false),
        (r#"{"songs.thing":"all"}"#, true),
    ];
    for (text, want) in cases {
        fs::write(&file, text).unwrap();
        assert_eq!(wanted(Some(&file), "Thing"), want, "{text}");
    }
    assert!(wanted(None, "Thing"));
    assert_eq!(choice_of("Kit EQ"), "songs.kit-eq");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_name_no_file_system_would_take_is_still_a_folder() {
    let cases = [
        ("AC/DC: Live?", Some("ACDC Live")),
        ("con", Some("con_")),
        ("COM1", Some("COM1_")),
        ("Comet", Some("Comet")),
        ("removed", Some("removed_")),
        ("..", None),
        ("Fin.", Some("Fin")),
    ];
    for (name, want) in cases {
        assert_eq!(plain(name).as_deref(), want, "{name:?}");
    }
}

#[test]
fn what_is_taken_out_can_be_put_back_the_last_first() {
    let root = scratch("back");
    let mut desk = desk(&root);
    desk.keep(1, &moment("Song", "Bass", 0.1));
    desk.keep(2, &moment("Song", "Drums", 0.2));
    desk.keep(3, &moment("Song 2", "Bass", 0.3));
    let all = places(&root);

    let ask = r#"{"type":"songs-remove","ids":["Song/Bass/Thing.vstpreset","Song/Drums/Thing.vstpreset"]}"#;
    let now = told(&root, ask);
    assert_eq!(now["list"].as_array().unwrap().len(), 1);
    assert_eq!(now["back"], true);
    assert!(!root.join("Song").exists(), "an empty song is left");
    told(
        &root,
        r#"{"type":"songs-remove","ids":["Song 2/Bass/Thing.vstpreset"]}"#,
    );
    assert_eq!(told(&root, r#"{"type":"songs-restore"}"#)["back"], true);
    assert_eq!(places(&root), ["Song 2/Bass/Thing.vstpreset"]);
    assert_eq!(told(&root, r#"{"type":"songs-restore"}"#)["back"], false);
    assert_eq!(places(&root), all);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn what_was_kept_anew_is_not_written_over_by_what_is_put_back() {
    let root = scratch("anew");
    let mut desk = desk(&root);
    desk.keep(1, &moment("Song", "Bass", 0.1));
    remove(&root, &["Song/Bass/Thing.vstpreset"], 5);
    desk.keep(1, &moment("Song", "Bass", 0.9));
    restore(&root);
    assert_eq!(list(&root, &THING, |_| None)[0]["values"]["drive"], 0.9);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn what_was_taken_out_is_let_go_of_after_a_month_and_not_before() {
    let root = scratch("month");
    desk(&root).keep(1, &moment("Song", "Bass", 0.1));
    remove(&root, &["Song/Bass/Thing.vstpreset"], 1000);
    let month = KEPT_REMOVED.as_secs();
    forget(&root, 1000 + month);
    assert_eq!(removed(&root).len(), 1);
    forget(&root, 1001 + month);
    assert!(removed(&root).is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_page_can_ask_for_nothing_outside_the_folder() {
    let root = scratch("outside");
    let cases = [
        "../../x.vstpreset",
        "a/../x.vstpreset",
        "/a/b.vstpreset",
        "a/b/c/d.vstpreset",
        "a/b/c.json",
        "C:/b/c.vstpreset",
        "a\\..\\b/c/d.vstpreset",
        "Removed/5/c.vstpreset",
        "",
    ];
    for id in cases {
        assert_eq!(path_of(&root, id), None, "{id:?}");
    }
    assert!(path_of(&root, "Song/Bass/Thing.vstpreset").is_some());
}

#[test]
fn a_file_that_is_not_one_of_these_is_passed_over() {
    let root = scratch("strange");
    desk(&root).keep(1, &moment("Song", "Bass", 0.1));
    fs::write(root.join("Song/Bass/spoiled.vstpreset"), b"VST3").unwrap();
    fs::write(root.join("Song/Bass/notes.txt"), b"notes").unwrap();
    fs::write(root.join("Song/loose.vstpreset"), b"VST3").unwrap();
    assert_eq!(list(&root, &THING, |_| None).len(), 1);
    assert!(handle(&root, &THING, |_| None, r#"{"type":"set"}"#).is_none());
    let _ = fs::remove_dir_all(&root);
}

// What an editor's shelf says next, waited for.
fn next(shelf: &Shelf) -> Value {
    for _ in 0..500 {
        if let Some(text) = shelf.tell().pop() {
            return serde_json::from_str(&text).unwrap();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("nothing was said");
}

#[test]
fn an_editors_shelf_answers_off_the_hosts_thread_and_only_about_songs() {
    let root = scratch("shelf");
    desk(&root).keep(1, &moment("Song", "Bass", 0.5));
    let shelf = Shelf::start(Some(place(&root)));
    assert!(!shelf.hear(r#"{"type":"set","index":0,"value":1}"#));
    assert!(!shelf.hear("nothing"));

    assert!(shelf.hear(r#"{"type":"songs"}"#));
    assert_eq!(next(&shelf)["list"].as_array().unwrap().len(), 1);
    assert!(shelf.hear(r#"{"type":"songs-remove","ids":["Song/Bass/Thing.vstpreset"]}"#));
    assert_eq!(next(&shelf)["back"], true);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_shelf_with_nowhere_to_look_says_nothing() {
    let shelf = Shelf::start(None);
    shelf.opened();
    assert!(shelf.hear(r#"{"type":"songs"}"#));
    assert!(shelf.tell().is_empty());
}

#[test]
fn what_the_host_lists_follows_the_choice_as_it_is_made() {
    let root = scratch("follow");
    let host = root.join("host");
    let mut at = place(&root.join("songs"));
    at.listed = Some(host.clone());
    desk(&at.root).keep(1, &moment("Song", "Bass", 0.5));
    let copy = host.join("Songs/Song/Bass, Song.vstpreset");

    let shelf = Shelf::start(Some(at));
    shelf.opened();
    assert_eq!(next(&shelf)["type"], "host-presets");
    assert!(!host.exists(), "written before it was asked for");
    for (value, there) in [("songs", true), ("off", false)] {
        // Left for whoever keeps choices.
        assert!(!shelf.hear(&format!(
            r#"{{"type":"choice","key":"host-presets","value":"{value}"}}"#
        )));
        shelf.opened();
        // It answers in turn, so by now the choice was acted on.
        next(&shelf);
        assert_eq!(copy.exists(), there, "{value}");
    }
    let _ = fs::remove_dir_all(&root);
}

// One on "Bass" in "Song", by when it was made and what it goes by.
fn made(at: u64, called: &str) -> Moment {
    Moment {
        called: called.into(),
        made: at,
        ..moment("Song", "Bass", 0.1)
    }
}

fn names(channel: &Channel) -> Vec<&str> {
    channel.all.iter().map(|one| one.name.as_str()).collect()
}

#[test]
fn a_channel_is_told_in_the_order_its_plugins_were_made() {
    let root = scratch("channel");
    let mut desk = desk(&root);
    for (id, at, called) in [(1, 30, "Last"), (2, 10, "First"), (3, 20, "Second")] {
        desk.keep(id, &made(at, called));
    }
    desk.keep(4, &moment("Song", "Drums", 0.1));
    let all = channels(&root);
    let told: Vec<_> = all.iter().map(|one| (&*one.song, &*one.channel)).collect();
    assert_eq!(told, [("Song", "Bass"), ("Song", "Drums")]);
    assert_eq!(names(&all[0]), ["First", "Second", "Last"]);
    // One nobody wrote the time of leaves the order unknown, and it is
    // said to be, by name.
    assert_eq!(all[0].order, Order::Made);
    desk.keep(5, &made(0, "Older"));
    let all = channels(&root);
    assert_eq!(all[0].order, Order::Unknown);
    assert_eq!(names(&all[0]), ["First", "Last", "Older", "Second"]);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn one_inside_a_plugin_that_holds_others_is_not_on_the_channel_itself() {
    let root = scratch("within");
    let mut desk = desk(&root);
    desk.keep(1, &made(10, "Outside"));
    let inside = Moment {
        within: true,
        ..made(20, "Inside")
    };
    desk.keep(2, &inside);
    let all = channels(&root);
    assert_eq!((all.len(), names(&all[0])), (1, vec!["Outside"]));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn one_that_was_gone_by_the_channels_last_save_is_counted_and_left_out() {
    let root = scratch("left");
    let mut desk = desk(&root);
    desk.keep(1, &made(10, "Gone"));
    desk.keep(2, &made(20, "There"));
    let gone = root.join("Song/Bass/Gone.vstpreset");
    let file = fs::File::options().write(true).open(gone).unwrap();
    let hour = Duration::from_secs(60 * 60);
    file.set_modified(SystemTime::now() - hour).unwrap();
    let all = channels(&root);
    assert_eq!((names(&all[0]), all[0].left), (vec!["There"], 1));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn each_is_made_after_the_one_before_it() {
    let worker = Worker::start(place(&scratch("made")));
    let made: Vec<u64> = (0..50)
        .map(|_| Keeper::with(THING, worker.clone()).made)
        .collect();
    assert!(made[0] > 1_700_000_000_000_000, "{made:?}");
    assert!(made.windows(2).all(|pair| pair[1] > pair[0]), "{made:?}");
}
