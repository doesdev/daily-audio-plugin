use super::*;
use crate::songs::tests::{THING, desk, moment, scratch};

const NONE: Adopt = |_| None;

fn places(dir: &Path) -> Vec<String> {
    let all = under(dir, DEEP);
    let mut all: Vec<String> = all
        .iter()
        .map(|p| {
            p.strip_prefix(dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    all.sort();
    all
}

struct Room {
    all: PathBuf,
    host: PathBuf,
    own: PathBuf,
    songs: PathBuf,
}

// A person's preset and a song's, and an empty folder of the host's.
fn room(name: &str) -> Room {
    let all = scratch(&format!("listed-{name}"));
    let (host, own, songs) = (all.join("host"), all.join("own"), all.join("songs"));
    presets::save(&THING, &own, "Warm", &json!({ "drive": 0.25 }), None).unwrap();
    desk(&songs).keep(1, &moment("Slow Water", "Bass", 0.5));
    Room {
        all,
        host,
        own,
        songs,
    }
}

impl Room {
    fn sync(&self, shown: Shown) {
        let (own, songs) = (Some(self.own.as_path()), Some(self.songs.as_path()));
        sync(&self.host, own, songs, shown, &THING, NONE);
    }
}

const WARM: &str = "Mine/Warm.vstpreset";
const BASS: &str = "Songs/Slow Water/Bass, Slow Water.vstpreset";

#[test]
fn the_host_is_shown_what_was_chosen_and_no_more() {
    let room = room("shown");
    let cases = [
        (Shown::Nothing, vec![]),
        (Shown::Songs, vec![WARM, BASS]),
        (Shown::Mine, vec![WARM]),
        (Shown::Nothing, vec![]),
    ];
    for (shown, want) in cases {
        room.sync(shown);
        assert_eq!(places(&room.host), want, "{shown:?}");
    }
    assert!(!room.host.join("Songs").exists(), "an empty folder is left");
    let _ = fs::remove_dir_all(&room.all);
}

#[test]
fn a_copy_loads_as_what_it_is_a_copy_of() {
    let room = room("loads");
    room.sync(Shown::Songs);
    for (at, drive) in [(WARM, 0.25), (BASS, 0.5)] {
        let preset = read(&room.host.join(at)).unwrap();
        assert_eq!(preset.class, vstpreset::class(THING.info));
        let loaded = kit::state::load(&THING, NONE, &preset.state).unwrap();
        assert_eq!(loaded.values, [drive, 1.0], "{at}");
        assert!(preset.about("MediaComment").unwrap().starts_with("Drive"));
    }
    let _ = fs::remove_dir_all(&room.all);
}

#[test]
fn what_a_person_put_there_is_never_written_over_or_taken_away() {
    let room = room("theirs");
    let state = kit::state::encode(&THING, &[0.75, 1.0]);
    let theirs = vstpreset::encode(&Preset {
        class: vstpreset::class(THING.info),
        state,
        about: Vec::new(),
    });
    // One where ours would go, one in our folder and one beside it.
    let at = [WARM, "Mine/Other.vstpreset", "Loose.vstpreset"];
    for at in at {
        songs::write(&room.host.join(at), &theirs).unwrap();
    }
    for shown in [Shown::Songs, Shown::Nothing] {
        room.sync(shown);
        for at in at {
            assert_eq!(fs::read(room.host.join(at)).unwrap(), theirs, "{at}");
        }
    }
    // And those are what our own browser is told of, not the copies.
    room.sync(Shown::Songs);
    let told: Value = serde_json::from_str(&message(&room.host, &THING, NONE)).unwrap();
    let names: Vec<_> = told["list"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| &p["name"])
        .collect();
    assert_eq!(names, ["Loose", "Other", "Warm"]);
    assert_eq!(told["list"][0]["values"]["drive"], 0.75);
    let _ = fs::remove_dir_all(&room.all);
}

#[test]
fn a_song_kept_again_is_shown_as_it_now_is() {
    let room = room("again");
    room.sync(Shown::Songs);
    desk(&room.songs).keep(1, &moment("Slow Water", "Bass", 0.75));
    room.sync(Shown::Songs);
    let preset = read(&room.host.join(BASS)).unwrap();
    let loaded = kit::state::load(&THING, NONE, &preset.state).unwrap();
    assert_eq!(loaded.values[0], 0.75);
    let _ = fs::remove_dir_all(&room.all);
}

#[test]
fn a_folder_is_named_as_the_format_says() {
    assert_eq!(named("A/B: \"C\"|*?<>\\"), "A_B_ _C_______");
    #[cfg(windows)]
    assert!(documents().unwrap().is_absolute());
}
