//! Whose sounds an equaliser's picture has beside its own, as a project
//! keeps them.
//!
//! An instance has a new number each time it is opened, which is what
//! the links go by, so that is no use to a project. What lasts is the
//! number it is given as it is first looked at, which its own project
//! keeps and which it says to the others (`Sends::known`). So that is
//! what is kept here, with what it was called and the track it was on:
//! for choosing between two with one number, as a copied track makes,
//! and for finding one that had not said its number yet.

use crate::send::tidy;
use crate::{Links, Named, Parts, Peer};
use std::sync::{Mutex, MutexGuard};

// The parts of a saved project that are this: the first of them, and any
// more, a line each. A build that knew of one reads the first.
const PART: &str = "kit.beside";
const MORE: &str = "kit.besides";

/// How many there can be at once.
pub const MOST_BESIDE: usize = 4;

/// One that was chosen.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Other {
    /// The number links go by, or nought while nobody here is it.
    pub uid: u64,
    /// As it was last seen to go by.
    pub named: Named,
}

#[derive(Default)]
struct Kept {
    now: Other,
    // The number that lasts, or nought until it has said one.
    id: u64,
    // How the links stood when it was last looked for.
    looked: Option<u64>,
}

impl Kept {
    // Finds it among `all`: the one it already is where that is still
    // here, or the one with its number, or, for one whose number was
    // never known, the only one that goes by all it went by.
    fn look(&mut self, all: &[Peer]) {
        let named = |peer: &Peer| Named {
            name: tidy(&peer.called),
            track: tidy(&peer.track),
            plugin: tidy(&peer.name),
        };
        let same = |peer: &&Peer| tidy(&peer.name) == self.now.named.plugin;
        let was = |peer: &Peer| {
            let (is, was) = (named(peer), &self.now.named);
            (is.name != was.name, is.track != was.track)
        };
        let still = all.iter().find(|peer| peer.uid == self.now.uid);
        let by_number = || {
            let of_it = all.iter().filter(same);
            let of_it = of_it.filter(|peer| self.id != 0 && peer.id == self.id);
            of_it.min_by_key(|peer| was(peer))
        };
        let by_name = || {
            let mut of_it = all.iter().filter(same);
            let mut next = || of_it.by_ref().find(|peer| was(peer) == (false, false));
            let first = next().filter(|_| self.id == 0);
            first.filter(|_| next().is_none())
        };
        if let Some(it) = still.or_else(by_number).or_else(by_name) {
            self.now = Other {
                uid: it.uid,
                named: named(it),
            };
            if it.id != 0 {
                self.id = it.id;
            }
        }
    }
}

/// Those chosen, in the order they were, and where each is found again.
#[derive(Default)]
pub struct Beside(Mutex<Vec<Kept>>);

impl Beside {
    fn all(&self) -> MutexGuard<'_, Vec<Kept>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn with<R>(&self, links: &Links, does: impl FnOnce(&[Kept]) -> R) -> R {
        let mut kept = self.all();
        // Read before they are, so that a change meanwhile is seen next.
        let version = links.version();
        if kept.iter().any(|one| one.looked != Some(version)) {
            look_all(&mut kept, &links.peers());
            kept.iter_mut().for_each(|one| one.looked = Some(version));
        }
        does(&kept)
    }

    /// From the editor: the one instance to have beside this one, by the
    /// number links go by, or nought for none.
    pub fn choose(&self, uid: u64) {
        self.all().clear();
        self.add(uid);
    }

    /// One more, if it is not one of them and there is room.
    pub fn add(&self, uid: u64) {
        let mut kept = self.all();
        if uid == 0 || kept.len() >= MOST_BESIDE || kept.iter().any(|one| one.now.uid == uid) {
            return;
        }
        let mut one = Kept::default();
        one.now.uid = uid;
        kept.push(one);
    }

    /// Lets go of one, by its place among them: one that is not here has
    /// no number.
    pub fn let_go(&self, at: usize) {
        let mut kept = self.all();
        if at < kept.len() {
            kept.remove(at);
        }
    }

    /// Whoever they are. Cheap where nothing has changed among the others
    /// since it was last asked.
    pub fn now(&self, links: &Links) -> Vec<Other> {
        self.with(links, |kept| {
            kept.iter().map(|one| one.now.clone()).collect()
        })
    }

    /// What is to be saved, or nothing for nobody.
    pub(crate) fn save(&self, links: &Links) -> Option<Vec<u8>> {
        self.with(links, |kept| {
            let line = |one: &Kept| {
                let Named {
                    name,
                    track,
                    plugin,
                } = &one.now.named;
                let known = one.id != 0 || !plugin.is_empty();
                known.then(|| format!("{}\t{name}\t{track}\t{plugin}", one.id))
            };
            let lines: Vec<String> = kept.iter().filter_map(line).collect();
            (!lines.is_empty()).then(|| lines.join("\n").into_bytes())
        })
    }

    /// Puts back what was saved. A state that says nothing of it leaves
    /// it as it is: it is how somebody looks and no setting, so another
    /// preset does not take it away.
    pub(crate) fn load(&self, saved: Option<&[u8]>) {
        let Some(saved) = saved else {
            return;
        };
        let read = |line: &str| {
            let mut parts = line.split('\t');
            let id = parts.next().and_then(|id| id.parse().ok()).unwrap_or(0);
            let mut next = || tidy(parts.next().unwrap_or(""));
            let named = Named {
                name: next(),
                track: next(),
                plugin: next(),
            };
            let one = Kept {
                now: Other { uid: 0, named },
                id,
                looked: None,
            };
            (one.now != Other::default() || id != 0).then_some(one)
        };
        let text = String::from_utf8_lossy(saved);
        *self.all() = text.lines().filter_map(read).take(MOST_BESIDE).collect();
    }
}

// Each looks among those no other of them already is, so a track and its
// copy, both chosen, stay two.
fn look_all(kept: &mut [Kept], all: &[Peer]) {
    for n in 0..kept.len() {
        let mine = kept[n].now.uid;
        let taken: Vec<u64> = kept.iter().map(|one| one.now.uid).collect();
        let free = |peer: &&Peer| peer.uid == mine || !taken.contains(&peer.uid);
        let free: Vec<Peer> = all.iter().filter(free).cloned().collect();
        kept[n].look(&free);
    }
}

pub(crate) fn put_in(parts: &mut Parts, saved: Option<Vec<u8>>) {
    let Some(saved) = saved else {
        return;
    };
    let first = saved.iter().position(|b| *b == b'\n');
    let (first, more) = saved.split_at(first.unwrap_or(saved.len()));
    parts.put(PART, first);
    if let Some(more) = more.get(1..) {
        parts.put(MORE, more);
    }
}

/// Takes it out of what a project held, as `send::part_of` does.
pub(crate) fn part_of(parts: &mut Parts) -> Option<Vec<u8>> {
    let [first, more] = [PART, MORE].map(|part| {
        let mine = parts.get(part).map(<[u8]>::to_vec);
        parts.remove(part);
        mine
    });
    let mut mine = first?;
    if let Some(more) = more {
        mine.push(b'\n');
        mine.extend(more);
    }
    Some(mine)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer(uid: u64, id: u64, called: &str, track: &str, name: &str) -> Peer {
        Peer {
            uid,
            id,
            called: called.into(),
            track: track.into(),
            name: name.into(),
            port: 0,
            keeps: true,
            order: None,
            colour: None,
            keys: Vec::new(),
        }
    }

    // What a project opened with `all` in it finds, having been saved
    // with `one` beside it.
    fn found(one: Peer, all: &[Peer]) -> u64 {
        let links = Links::default();
        let was = Beside::default();
        was.choose(one.uid);
        look_all(&mut was.all(), &[one]);
        let saved = was.save(&links).expect("something to keep");
        let opened = Beside::default();
        opened.load(Some(&saved));
        assert_eq!(opened.save(&links), Some(saved), "kept until it is here");
        look_all(&mut opened.all(), all);
        opened.now(&links)[0].uid
    }

    #[test]
    fn the_one_chosen_is_found_again_by_what_lasts_and_nobody_else_is_taken_for_it() {
        let kick = || peer(5, 77, "", "Kick", "Undertow");
        let unknown = || peer(5, 0, "", "Kick", "Undertow");
        let cases = [
            ("it", kick(), vec![peer(8, 77, "", "Kick", "Undertow")], 8),
            (
                "its track was named another way",
                kick(),
                vec![peer(8, 77, "", "BD", "Undertow")],
                8,
            ),
            (
                "it is not here yet",
                kick(),
                vec![peer(8, 78, "", "Kick", "Undertow")],
                0,
            ),
            (
                "a copied track has its number too",
                kick(),
                vec![
                    peer(7, 77, "", "Kick copy", "Undertow"),
                    peer(8, 77, "", "Kick", "Undertow"),
                ],
                8,
            ),
            (
                "another plugin has its number",
                kick(),
                vec![peer(8, 77, "", "Kick", "Kit EQ")],
                0,
            ),
            (
                "saved before it said its number",
                unknown(),
                vec![
                    peer(7, 3, "", "Snare", "Undertow"),
                    peer(8, 4, "", "Kick", "Undertow"),
                ],
                8,
            ),
            (
                "two that nothing tells apart",
                unknown(),
                vec![
                    peer(7, 3, "", "Kick", "Undertow"),
                    peer(8, 4, "", "Kick", "Undertow"),
                ],
                0,
            ),
            ("nobody is here", kick(), vec![], 0),
        ];
        for (said, one, all, uid) in cases {
            assert_eq!(found(one, &all), uid, "{said}");
        }
    }

    #[test]
    fn nobody_beside_it_says_nothing_and_a_state_that_says_nothing_changes_nothing() {
        let links = Links::default();
        let beside = Beside::default();
        assert_eq!((beside.now(&links), beside.save(&links)), (vec![], None));
        beside.load(Some(b"77\t\tKick\tUndertow"));
        beside.load(None);
        let now = &beside.now(&links)[0];
        assert_eq!((now.uid, &now.named.track[..]), (0, "Kick"));
        beside.choose(0);
        assert_eq!((beside.now(&links), beside.save(&links)), (vec![], None));
        // Whatever a disk has made of it.
        for spoiled in [&b""[..], b"x", b"\xff\t\t\t", b"9", b"1\t2\t3\t4\t5"] {
            beside.load(Some(spoiled));
            beside.now(&links);
        }
    }

    #[test]
    fn several_are_kept_in_their_order_and_a_track_and_its_copy_stay_two() {
        let links = Links::default();
        let was = Beside::default();
        let uids = |beside: &Beside| {
            let all = beside.now(&links);
            all.iter().map(|one| one.uid).collect::<Vec<_>>()
        };
        for uid in [5, 6, 5, 0, 7] {
            was.add(uid);
        }
        assert_eq!(uids(&was), [5, 6, 7], "none of them twice, nor nobody");
        let all = [
            peer(5, 77, "", "Kick", "Undertow"),
            peer(6, 77, "", "Kick copy", "Undertow"),
            peer(7, 9, "", "Bass", "Kit EQ"),
        ];
        look_all(&mut was.all(), &all);
        let saved = was.save(&links).expect("three to keep");

        // In two parts, of which a build that knew of one reads the first.
        let mut parts = Parts::default();
        put_in(&mut parts, Some(saved.clone()));
        assert_eq!(parts.get(PART), Some(&b"77\t\tKick\tUndertow"[..]));
        assert_eq!(part_of(&mut parts), Some(saved.clone()));
        assert!(parts.get(MORE).is_none());

        let opened = Beside::default();
        opened.load(Some(&saved));
        let now = [
            peer(12, 77, "", "Kick copy", "Undertow"),
            peer(11, 77, "", "Kick", "Undertow"),
        ];
        look_all(&mut opened.all(), &now);
        assert_eq!(uids(&opened), [11, 12, 0], "the bass is not open yet");
        opened.let_go(2);
        opened.let_go(9);
        opened.let_go(0);
        assert_eq!(uids(&opened), [12]);
        (20..30).for_each(|uid| opened.add(uid));
        assert_eq!(uids(&opened).len(), MOST_BESIDE);
        opened.choose(3);
        assert_eq!(uids(&opened), [3], "one alone in place of them all");
    }

    #[test]
    fn one_that_goes_and_comes_back_as_another_is_the_one_that_was_chosen() {
        let beside = Beside::default();
        beside.choose(5);
        let look = |all: &[Peer]| {
            let mut kept = beside.all();
            look_all(&mut kept, all);
            kept[0].now.uid
        };
        assert_eq!(look(&[peer(5, 0, "", "Kick", "Undertow")]), 5);
        assert_eq!(look(&[peer(5, 77, "", "Kick", "Undertow")]), 5);
        // Its number is said again while it is away, so that the page
        // can tell it has gone.
        assert_eq!(look(&[]), 5);
        assert_eq!(look(&[peer(9, 77, "", "Kick", "Undertow")]), 9);
    }
}
