//! Whose sound an equaliser's picture has beside its own, as a project
//! keeps it.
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
use std::sync::Mutex;

// The part of a saved project that is this.
const PART: &str = "kit.beside";

/// Whoever was chosen.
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
    fn is_nobody(&self) -> bool {
        self.now == Other::default() && self.id == 0
    }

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

/// The choice, and where it is found again.
#[derive(Default)]
pub struct Beside(Mutex<Kept>);

impl Beside {
    fn with<R>(&self, links: &Links, does: impl FnOnce(&mut Kept) -> R) -> R {
        let mut kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        // Read before they are, so that a change meanwhile is seen next.
        let version = links.version();
        if !kept.is_nobody() && kept.looked != Some(version) {
            kept.looked = Some(version);
            kept.look(&links.peers());
        }
        does(&mut kept)
    }

    /// From the editor: the instance to have beside this one, by the
    /// number links go by, or nought for none.
    pub fn choose(&self, uid: u64) {
        let mut kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        *kept = Kept::default();
        kept.now.uid = uid;
    }

    /// Whoever it is, or `None` for nobody. Cheap where nothing has
    /// changed among the others since it was last asked.
    pub fn now(&self, links: &Links) -> Option<Other> {
        self.with(links, |kept| (!kept.is_nobody()).then(|| kept.now.clone()))
    }

    /// What is to be saved, or nothing for nobody.
    pub(crate) fn save(&self, links: &Links) -> Option<Vec<u8>> {
        self.with(links, |kept| {
            let Named {
                name,
                track,
                plugin,
            } = &kept.now.named;
            let known = kept.id != 0 || !plugin.is_empty();
            known.then(|| format!("{}\t{name}\t{track}\t{plugin}", kept.id).into_bytes())
        })
    }

    /// Puts back what was saved. A state that says nothing of it leaves
    /// it as it is: it is how somebody looks and no setting, so another
    /// preset does not take it away.
    pub(crate) fn load(&self, saved: Option<&[u8]>) {
        let Some(saved) = saved else {
            return;
        };
        let text = String::from_utf8_lossy(saved);
        let mut parts = text.split('\t');
        let id = parts.next().and_then(|id| id.parse().ok()).unwrap_or(0);
        let mut next = || tidy(parts.next().unwrap_or(""));
        let named = Named {
            name: next(),
            track: next(),
            plugin: next(),
        };
        let mut kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        *kept = Kept {
            now: Other { uid: 0, named },
            id,
            looked: None,
        };
    }
}

pub(crate) fn put_in(parts: &mut Parts, saved: Option<Vec<u8>>) {
    if let Some(saved) = saved {
        parts.put(PART, &saved);
    }
}

/// Takes it out of what a project held, as `send::part_of` does.
pub(crate) fn part_of(parts: &mut Parts) -> Option<Vec<u8>> {
    let mine = parts.get(PART).map(<[u8]>::to_vec);
    parts.remove(PART);
    mine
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
        was.0.lock().unwrap().look(&[one]);
        let saved = was.save(&links).expect("something to keep");
        let opened = Beside::default();
        opened.load(Some(&saved));
        assert_eq!(opened.save(&links), Some(saved), "kept until it is here");
        opened.0.lock().unwrap().look(all);
        opened.now(&links).expect("it is still wanted").uid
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
        assert_eq!((beside.now(&links), beside.save(&links)), (None, None));
        beside.load(Some(b"77\t\tKick\tUndertow"));
        beside.load(None);
        let now = beside.now(&links).expect("as it was");
        assert_eq!((now.uid, &now.named.track[..]), (0, "Kick"));
        beside.choose(0);
        assert_eq!((beside.now(&links), beside.save(&links)), (None, None));
        // Whatever a disk has made of it.
        for spoiled in [&b""[..], b"x", b"\xff\t\t\t", b"9", b"1\t2\t3\t4\t5"] {
            beside.load(Some(spoiled));
            beside.now(&links);
        }
    }

    #[test]
    fn one_that_goes_and_comes_back_as_another_is_the_one_that_was_chosen() {
        let beside = Beside::default();
        beside.choose(5);
        let look = |all: &[Peer]| {
            let mut kept = beside.0.lock().unwrap();
            kept.look(all);
            kept.now.uid
        };
        assert_eq!(look(&[peer(5, 0, "", "Kick", "Undertow")]), 5);
        assert_eq!(look(&[peer(5, 77, "", "Kick", "Undertow")]), 5);
        // Its number is said again while it is away, so that the page
        // can tell it has gone.
        assert_eq!(look(&[]), 5);
        assert_eq!(look(&[peer(9, 77, "", "Kick", "Undertow")]), 9);
    }
}
