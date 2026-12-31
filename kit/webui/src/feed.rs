//! The sound on its way to the page: what an editor's tick sends when
//! there is something new to draw.

use crate::beside::Besides;
use crate::bridge;
use crate::lasting::Lasting;
use crate::pitches::{Pitches, reach};
use crate::spread::{Spread, WIDE};
use crate::thirds::Thirds;
use kit::send::Told;
use kit::{EqSet, LONG, Pair, Scope, Spec, long_for};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

/// The scope an editor draws from, once it has one: at once in CLAP,
/// and in VST3 when the host has connected the processor.
pub type ScopeLink = Rc<RefCell<Option<Arc<Scope>>>>;

/// Asked each tick: a message for the page, or `None` for nothing new.
pub type Feed = Box<dyn Fn() -> Option<String>>;

/// How many samples go to the page each way: a wave to draw, and a
/// spectrum of half as many bins.
pub const SHOWN: usize = 1024;
// How much of each pitch is on the sides goes with every this many
// sendings of the sound.
const SPREAD_EVERY: usize = 3;
// And how much there is in each third of an octave with every this many: as
// they are read from a third of a second and there are thirty in one, each
// moment is in two of them.
const THIRDS_EVERY: usize = 5;

/// Asked with each message from the page: whether it was one of ours,
/// and so dealt with.
pub type Hear = Box<dyn Fn(&str) -> bool>;

// How many ticks pass between tellings of what has been learned when
// nothing has changed: a page that opened late still hears within a
// second.
const RETELL: u32 = 30;
// And between looks at who sends and who takes, which is told only
// where it has changed.
const LOOKS: u32 = 6;

/// The feed for everything the audio thread and the editor share:
/// what has been learned, whenever it changes and now and then besides,
/// and otherwise the sound itself while audio runs.
pub fn live(spec: Spec, link: ScopeLink) -> Feed {
    let sound = signal(link.clone());
    let told = Cell::new(None);
    let tied = Cell::new(None);
    let ticks = Cell::new(0);
    let worded = Cell::new(0);
    let posted: RefCell<Option<Told>> = RefCell::new(None);
    let shown = Cell::new(0);
    Box::new(move || {
        // What the plugin's own side has meters say comes first, when
        // that has changed, and now and then for a page that opened
        // late.
        let words = link.borrow().as_ref().and_then(|scope| scope.side());
        let words = words.map(|reach| reach.words());
        if let Some((version, words)) = words
            && (version != worded.get() || (version != 0 && ticks.get() == RETELL / 3))
        {
            worded.set(version);
            ticks.set((ticks.get() + 1) % RETELL);
            return Some(bridge::says(&words));
        }
        let versions = link
            .borrow()
            .as_ref()
            .map(|scope| (scope.learn.version(), scope.links.version()));
        let tick = ticks.replace((ticks.get() + 1) % RETELL);
        let (learnt, linked) = (versions.map(|v| v.0), versions.map(|v| v.1));
        if learnt.is_some() && (tick == 0 || told.get() != learnt) {
            told.set(learnt);
            let link = link.borrow();
            return Some(bridge::learn(&spec, &link.as_ref()?.learn));
        }
        // Who is linked, half a turn after: one message a tick.
        if linked.is_some() && (tick == RETELL / 2 || tied.get() != linked) {
            tied.set(linked);
            let link = link.borrow();
            return Some(bridge::links(&spec, &link.as_ref()?.links));
        }
        // The other instances, while the page shows them. Every second
        // tick at most: their meters never rest, and a message a tick is
        // all there is for everything else too.
        if tick.is_multiple_of(2)
            && let Some(scope) = link.borrow().as_ref()
            && scope.links.others.is_wanted()
        {
            let (to, news) = scope.links.others.since(shown.get());
            shown.set(to);
            if !news.is_empty() {
                return Some(bridge::others(&news));
            }
        }
        if tick % LOOKS == LOOKS / 2 {
            let link = link.borrow();
            let told = link.as_ref().map(|scope| scope.sends.told(&scope.links));
            // Once a turn all the same, for a page that opened late.
            if told.is_some() && (*posted.borrow() != told || tick == LOOKS / 2) {
                let rate = link.as_ref()?.rate();
                let said = told.as_ref().map(|told| bridge::sends(told, rate));
                *posted.borrow_mut() = told;
                return said;
            }
        }
        sound()
    })
}

/// Everything the plugin's own side has said to its page since the
/// last tick, in order, as messages for it. All of it every tick: a
/// side that shows something moving may say several things between two
/// ticks, and a page handed one of them at a time falls further
/// behind for as long as it goes on.
pub fn said(link: &ScopeLink) -> Vec<String> {
    let side = link.borrow().as_ref().and_then(|scope| scope.side());
    side.map_or(Vec::new(), |reach| {
        reach.all_said().iter().map(|s| bridge::side(s)).collect()
    })
}

/// What an earlier page of this instance left for this one, as a
/// message for it: nothing until there is a scope to ask, and then
/// once.
pub fn steps(link: &ScopeLink) -> Option<Option<String>> {
    let link = link.borrow();
    let scope = link.as_ref()?;
    // A project's may have been spoiled, and is a page's to read only
    // where it is what a page writes.
    let whole = |kept: &String| {
        serde_json::from_str::<serde_json::Value>(kept).is_ok_and(|said| said.is_object())
    };
    let kept = scope.steps.kept().filter(whole);
    Some(kept.map(|kept| bridge::steps(&kept)))
}

/// What the meters were before this page was there: nothing until there
/// is a scope to ask, and then once.
pub fn before(link: &ScopeLink, at: u64) -> Option<Option<String>> {
    let link = link.borrow();
    let scope = link.as_ref()?;
    Some(bridge::before(&scope.past.all(), at))
}

/// Where the host's song is, for a page that asks for it with `song`:
/// told whenever it is somewhere else, and not at all to any other.
#[derive(Default)]
pub struct SongFeed {
    wanted: Cell<bool>,
    sent: RefCell<String>,
    // How much sound had gone by at the last tick, and how many ticks
    // have found no more.
    gone: Cell<(u64, u32)>,
}

// How many ticks without a block are a host that has stopped: longer
// than the longest block there is.
const STOPPED: u32 = 20;

impl SongFeed {
    /// Whether the message was this one's.
    pub fn hear(&self, message: &str) -> bool {
        let Ok(msg) = serde_json::from_str::<serde_json::Value>(message) else {
            return false;
        };
        let ours = msg["type"] == "song";
        if ours {
            self.wanted.set(msg["on"] == true);
            // Whoever asks has been told nothing yet.
            self.sent.borrow_mut().clear();
        }
        ours
    }

    pub fn tell(&self, link: &ScopeLink) -> Option<String> {
        let link = link.borrow();
        let scope = link.as_ref()?;
        scope.song.watch(self.wanted.get());
        if !self.wanted.get() {
            return None;
        }
        let (gone, still) = self.gone.get();
        let written = scope.written();
        let still = if written == gone {
            still.saturating_add(1)
        } else {
            0
        };
        self.gone.set((written, still));
        let said = bridge::song(&scope.song.now()?, still < STOPPED);
        if *self.sent.borrow() == said {
            return None;
        }
        self.sent.replace(said.clone());
        Some(said)
    }
}

/// Does what the page asks of MIDI learn and of linking. `learn`
/// with a setting's id has it wait for a controller, `learn` with
/// none stops the waiting, and `forget` frees a setting from its
/// controller; `press` says whether a press of it turns the setting over
/// (`on`) or the setting follows it. `tie` links a setting with the same one of the
/// instance `peer`, and with `keeps` the two keep the distance between
/// them where they would else be the same; `untie` takes that peer's out of the group, or
/// with no peer this instance's own. `alone` has a linked setting, which
/// is `at` so much, move without the others while it is `on`, and off
/// again it keeps the distance it was left at. `default` makes `plain` where a
/// setting starts from now on, for this plugin or, with `reach` as
/// `all`, for every DAP plugin. `hear` with an equaliser's `set`
/// (`eq`, `pre`, `post` or `key`) and a `band` from one has that band heard
/// alone, and with no band the whole sound again; with `how` of
/// `change` it is only what that band adds or takes away. `around`
/// with a `set` of `pre` or `post` says which of a plugin's two
/// equalisers is open, and with none that neither is. `call`
/// names this instance for those that take its sound, and `takes` has
/// sidechain `input` take the sound of the instance `peer`, or with no
/// peer of nobody. `watch` has the page told of every other instance,
/// for a few seconds from each time it says so, `have` being those whose
/// lists it holds, and `unwatch` ends it; `put` sets `key` of the
/// instance `peer` to `value`, from nought to one. `beside` has the sound
/// of the instance `peer` told with this one's, in place of any other or
/// with `more` as well as them, `less` lets go of the one at that place
/// among them, and with neither it is of nobody. `parts` has what comes
/// out of an equaliser told as two as well, `of` the `sides` (the middle
/// and the sides) or the `ears` (the left and the right), or with neither
/// as one; and `level` with a `set` and a `band` from one has how loud
/// what that band listens to is told, and with no band ends it for that
/// equaliser.
pub fn learner(spec: Spec, link: ScopeLink) -> Hear {
    Box::new(move |text| {
        let Ok(msg) = serde_json::from_str::<serde_json::Value>(text) else {
            return false;
        };
        let kind = msg.get("type").and_then(|t| t.as_str());
        // The plugin's own words go to its own side, as they came.
        if kind == Some("side") {
            if let Some(reach) = link.borrow().as_ref().and_then(|scope| scope.side()) {
                reach.hear(
                    &msg.get("data")
                        .unwrap_or(&serde_json::Value::Null)
                        .to_string(),
                );
            }
            return true;
        }
        // What the page would have the next one know, as it came.
        if kind == Some("steps") {
            if let (Some(scope), Some(data)) = (link.borrow().as_ref(), msg.get("data")) {
                let saved = msg.get("saved").filter(|saved| saved.is_object());
                let saved = saved.map(|saved| saved.to_string());
                scope.steps.keep(data.to_string(), saved);
            }
            return true;
        }
        let index = msg
            .get("id")
            .and_then(|id| u32::try_from(id.as_u64()?).ok())
            .and_then(|id| spec.setting_of(id));
        let peer = msg
            .get("peer")
            .and_then(|p| p.as_str())
            .and_then(|p| p.parse::<u64>().ok());
        let key = index.map(|i| spec.params[i].key);
        let link = link.borrow();
        match (kind, link.as_ref(), index) {
            (Some("call"), Some(scope), _) => {
                scope
                    .sends
                    .call(msg.get("name").and_then(|n| n.as_str()).unwrap_or(""));
            }
            (Some("takes"), Some(scope), _) => {
                let input = msg.get("input").and_then(|i| i.as_u64()).unwrap_or(0);
                scope
                    .sends
                    .choose(input as usize, peer.unwrap_or(0), &scope.links);
            }
            (Some("learn"), Some(scope), index) => scope.learn.listen(index),
            (Some("forget"), Some(scope), Some(index)) => scope.learn.bind(index, None),
            (Some("press"), Some(scope), Some(index)) => {
                let on = msg.get("on").and_then(|on| on.as_bool()) == Some(true);
                scope.learn.press(index, on);
            }
            // What a new instance is to start with: what this one
            // follows, or nothing; or this one is to follow that.
            (Some("map"), Some(scope), _) => {
                let keep = |map: kit::Map| {
                    let kept = |dir: std::path::PathBuf| {
                        kit::defaults::keep_map(&dir, &spec, &map).is_ok()
                    };
                    if scope.links.kept_in().is_none_or(kept) {
                        scope.learn.start_with(map);
                    }
                };
                match msg.get("to").and_then(|to| to.as_str()) {
                    Some("keep") => keep(scope.learn.map()),
                    Some("drop") => keep(kit::Map::new()),
                    Some("use") => scope.learn.take(&scope.learn.starts()),
                    _ => {}
                }
            }
            (Some("tie"), Some(scope), Some(index)) => {
                if let (Some(peer), Some(key)) = (peer, key) {
                    // A choice has no distance to keep: linked with
                    // settings that do, it is the same in each.
                    let keeps = msg.get("keeps").and_then(|k| k.as_bool()) == Some(true)
                        && !spec.params[index].is_list();
                    scope.links.tie(index, key, peer, keeps);
                }
            }
            (Some("untie"), Some(scope), Some(index)) => {
                let alone = msg.get("peer").is_none();
                if peer.is_some() || alone {
                    scope.links.untie(index, key.unwrap_or(""), peer);
                }
            }
            (Some("alone"), Some(scope), Some(index)) => {
                let at = msg.get("at").and_then(|at| at.as_f64());
                let at = at.filter(|at| at.is_finite()).map(|at| at.clamp(0.0, 1.0));
                match (msg.get("on").and_then(|on| on.as_bool()), at) {
                    (Some(true), Some(at)) => scope.links.go_alone(index, &spec.params[index], at),
                    (Some(false), Some(at)) => scope.links.go_with(index, at),
                    _ => {}
                }
            }
            (Some("default"), Some(scope), Some(_)) => {
                let plain = msg.get("plain").and_then(|p| p.as_f64());
                let all = msg.get("reach").and_then(|r| r.as_str()) == Some("all");
                let plugin = (!all).then_some(spec.info.name);
                if let (Some(plain), Some(key)) = (plain, key) {
                    scope.links.make_default(plugin, key, plain);
                }
            }
            (Some("rule"), Some(scope), _) => {
                let rule = msg.get("name").and_then(|name| name.as_str());
                let on = msg.get("on").and_then(|on| on.as_bool());
                if let (Some(rule), Some(on)) = (rule.and_then(kit::Rule::called), on) {
                    scope.links.rule(rule, on);
                }
            }
            // Where the bands of the Stereo sheet part.
            (Some("borders"), Some(scope), _) => {
                let at = |k: usize| msg.get("hz")?.get(k)?.as_f64();
                if let (Some(a), Some(b), Some(c), Some(d)) = (at(0), at(1), at(2), at(3)) {
                    scope.part([a, b, c, d].map(|hz| hz as f32));
                }
            }
            // How far back the two stereo readings look.
            (Some("look-back"), Some(scope), _) => {
                if let Some(seconds) = msg.get("seconds").and_then(|s| s.as_f64()) {
                    scope.look_back(seconds as f32);
                }
            }
            (Some("hear"), Some(scope), _) => {
                // Which equaliser, by the start of its keys, and
                // which band of it from one; anything else is the
                // whole sound.
                let (set, most) = match msg.get("set").and_then(|s| s.as_str()) {
                    Some("eq") => (1, kit::EQ_BANDS),
                    Some("pre") => (2, kit::EQ_BANDS),
                    Some("post") => (3, kit::EQ_BANDS),
                    // Those in front of what a plugin follows.
                    Some("key") => (kit::HEARS_KEY, kit::KEY_BANDS),
                    // What the guard for bass on the sides takes.
                    Some("guard") => (kit::HEARS_GUARD, 1),
                    // The Mix's own bands, which the runner sees to.
                    Some("mix") => (kit::HEARS_MIX, kit::MOST_BANDS),
                    _ => (0, 0),
                };
                let band = msg.get("band").and_then(|b| b.as_u64()).unwrap_or(0);
                let fits = (1..=most as u64).contains(&band);
                // `how` of "change" is only what the band adds or
                // takes away, not the sound round it.
                // And of "ear" what it goes by as it follows the level.
                let how = msg.get("how").and_then(|h| h.as_str());
                let change = how == Some("change");
                let how = match how {
                    Some("change") => kit::HEARS_CHANGE,
                    Some("ear") if set <= 3 => kit::HEARS_EAR,
                    // And of "in" the sound before any band changed it.
                    Some("in") if set <= 3 => kit::HEARS_IN,
                    _ => 0,
                };
                // Of the whole sound, only what is changed.
                let all = change && set == kit::HEARS_MIX && band == 0;
                // And how loud it is to be, in dB.
                let loud = msg.get("db").and_then(|db| db.as_f64()).unwrap_or(0.0);
                scope.hear(if fits || all {
                    kit::hears_db(loud as f32) | how | set << 8 | band as u32
                } else {
                    0
                });
            }
            (Some("watch"), Some(scope), _) => {
                let have = msg.get("have").and_then(|have| have.as_array());
                let have: Vec<u64> = have
                    .into_iter()
                    .flatten()
                    .filter_map(|uid| uid.as_str()?.parse().ok())
                    .collect();
                scope.links.others.watch(&have);
            }
            (Some("unwatch"), Some(scope), _) => scope.links.others.stop(),
            (Some("put"), Some(scope), _) => {
                let key = msg.get("key").and_then(|key| key.as_str());
                let value = msg.get("value").and_then(|value| value.as_f64());
                if let (Some(peer), Some(key), Some(value)) = (peer, key, value) {
                    scope.links.others.put(peer, key, value);
                }
            }
            (Some("around"), Some(scope), _) => {
                let set = msg.get("set").and_then(|s| s.as_str());
                scope.watch_eq(EqSet::ALL.into_iter().find(|one| Some(one.name()) == set));
            }
            // Whether the lowest notes are told apart for a longer wait.
            (Some("finely"), Some(scope), _) => {
                let on = msg.get("on").and_then(|on| on.as_bool());
                scope.look_finely(on == Some(true));
            }
            // What comes out of an equaliser told as two, or as one.
            (Some("parts"), Some(scope), _) => {
                scope.part_sound(match msg.get("of").and_then(|of| of.as_str()) {
                    Some("sides") => Some(Pair::Sides),
                    Some("ears") => Some(Pair::Ears),
                    _ => None,
                });
            }
            // The middle, the sides, the left and the right of all of it, to
            // match a tone by.
            (Some("halves"), Some(scope), _) => {
                let on = msg.get("on").and_then(|on| on.as_bool());
                scope.match_halves(on == Some(true));
            }
            // The band whose level is shown beside its threshold.
            (Some("level"), Some(scope), _) => {
                let set = msg.get("set").and_then(|s| s.as_str());
                let set = EqSet::ALL.into_iter().find(|one| Some(one.name()) == set);
                let band = msg.get("band").and_then(|b| b.as_u64()).unwrap_or(0);
                let band = (1..=kit::EQ_BANDS as u64)
                    .contains(&band)
                    .then(|| band as usize - 1);
                if let Some(set) = set {
                    scope.watch_level(set, band);
                }
            }
            // Whose sounds are drawn beside this one's: one alone or nobody,
            // one more, or one less by its place among them.
            (Some("beside"), Some(scope), _) => {
                let flag = |key: &str| msg.get(key).and_then(|v| v.as_bool()) == Some(true);
                match (msg.get("less").and_then(|v| v.as_u64()), peer) {
                    (Some(at), _) => scope.beside.let_go(at as usize),
                    (None, Some(peer)) if flag("more") => scope.beside.add(peer),
                    (None, peer) => scope.beside.choose(peer.unwrap_or(0)),
                }
            }
            (
                Some(
                    "learn" | "forget" | "press" | "map" | "tie" | "untie" | "alone" | "default"
                    | "rule" | "hear" | "borders" | "look-back" | "around" | "call" | "takes"
                    | "watch" | "unwatch" | "put" | "beside" | "finely" | "parts" | "level",
                ),
                _,
                _,
            ) => {}
            _ => return false,
        }
        true
    })
}

/// The feed that sends the latest of `link`'s scope while audio runs,
/// and nothing while it does not.
///
/// With it goes how many samples have clipped since the first it was
/// asked, which is when the editor opened, and how many had by then,
/// how alike the two sides were
/// measured to be and which way they lean, and on
/// every third sending, some ten times a second, how much of each
/// pitch is on the sides, worked out here from the third of a second
/// the scope keeps, with how much was before the guard for bass on the
/// sides where that is at work. Neither is sent for a plugin with one channel out.
/// On the same sendings, for a plugin with a sidechain, goes how loud
/// what it follows is at each pitch. And with every one, for a plugin
/// with the kit's equaliser on the page, how loud at each pitch what
/// goes into it is and what comes out (`Pitches`), and where that is all
/// the plugin is and it has a sidechain, how loud what is on that is.
/// Beside them goes how loud each other plugin's sound is that the page
/// has chosen (`Besides`), and where it asks, how loud each of two
/// parts of what comes out is (`Scope::part_sound`), or the middle and the
/// sides of all of it (`Scope::match_halves`), and what one band hears
/// (`Scope::watch_level`).
pub fn signal(link: ScopeLink) -> Feed {
    let last = Cell::new(0);
    let sent = Cell::new(0usize);
    // What had clipped before the editor opened is not news, as with a
    // level's lamp.
    let before = Cell::new(None);
    let samples = RefCell::new((Vec::new(), Vec::new(), Vec::new()));
    // Made when first wanted: it is a third of a megabyte.
    let spread: RefCell<Option<Spread>> = RefCell::new(None);
    let long = RefCell::new((Vec::new(), Vec::new(), Vec::new()));
    let followed = RefCell::new((Vec::new(), Vec::new()));
    let pitches: RefCell<Option<Pitches>> = RefCell::new(None);
    let thirds: RefCell<Option<Thirds>> = RefCell::new(None);
    let sides = RefCell::new(<[[Vec<f32>; 2]; 3]>::default());
    let beside = RefCell::new(Besides::default());
    // The same three of each equaliser for as long as the lowest notes
    // want, while they are looked at finely.
    let lasting = RefCell::new(<[[Lasting; 3]; 3]>::default());
    // What goes into the guard for bass on the sides, and how much of it
    // had been written when it was last looked at.
    let guarded = RefCell::new((Vec::new(), Vec::new(), Vec::new()));
    let guarded_at = Cell::new(None);
    Box::new(move || {
        let link = link.borrow();
        let scope = link.as_ref()?;
        let now = scope.written();
        let clipped = [scope.clipped_in(), scope.clipped()];
        let from: [u64; 2] = before.get().unwrap_or(clipped);
        before.set(Some(from));
        let clips = bridge::Clips {
            means: scope.averages(),
            came: clipped[0].saturating_sub(from[0]),
            went: clipped[1].saturating_sub(from[1]),
            shut: from[1],
        };
        if now == last.replace(now) {
            return None;
        }
        let mut samples = samples.borrow_mut();
        let (input, output, apart) = &mut *samples;
        let alike = scope.alike().zip(scope.leans()).map(<[f32; 2]>::from);
        let turn = sent.replace(sent.get() + 1);
        let mut long = long.borrow_mut();
        let (far, wide, shares) = &mut *long;
        let due = turn.is_multiple_of(SPREAD_EVERY);
        let mut followed = followed.borrow_mut();
        let (raw, levels) = &mut *followed;
        let heard = (due && scope.followed(LONG, raw)).then(|| {
            spread
                .borrow_mut()
                .get_or_insert_with(Spread::default)
                .levels(scope.rate(), raw, levels);
            &levels[..]
        });
        let mut bands = [None; WIDE];
        let mut guarded = guarded.borrow_mut();
        let (mid, side, came) = &mut *guarded;
        let shared = (alike.is_some() && due).then(|| {
            scope.long(LONG, far, wide);
            let mut spread = spread.borrow_mut();
            let spread = spread.get_or_insert_with(Spread::default);
            spread.of(scope.rate(), far, wide, scope.parted(), shares);
            bands.copy_from_slice(spread.bands());
            // One nothing has been written to since is of a guard that is
            // off, or of a plugin that has none.
            let at = scope.guarded.written();
            let moved = guarded_at.replace(Some(at)).is_some_and(|was| was != at);
            let before = moved.then(|| {
                scope.guarded.read(mid, side);
                spread.shares(scope.rate(), mid, side, came);
                &came[..]
            });
            (&shares[..], &bands[..], before)
        });
        let mut sides = sides.borrow_mut();
        let [went_in, came_out, key] = &mut *sides;
        let rate = scope.rate();
        let finely = scope.looks_finely();
        let mut lasting = lasting.borrow_mut();
        if !finely {
            *lasting = Default::default();
        }
        let pair = scope.parts_sound();
        let mut parted = Vec::new();
        let matching = scope.matches_halves();
        let mut halves = Vec::new();
        // For a plugin that says how loud it came in, while there is sound.
        let matched = scope.matches();
        let adds = matched.is_some() && turn.is_multiple_of(THIRDS_EVERY);
        let mut came_in = None;
        let around: Vec<_> = EqSet::ALL
            .into_iter()
            .filter(|set| scope.watches_eq(*set))
            .filter_map(|set| {
                let long = long_for(rate);
                if !scope.heard_around_until(now, set, long, went_in, came_out) {
                    return None;
                }
                if adds && set == EqSet::Main {
                    let mut thirds = thirds.borrow_mut();
                    let thirds = thirds.get_or_insert_with(Thirds::default);
                    came_in = Some(thirds.of(rate, &went_in[0], &went_in[1]));
                }
                let mut pitches = pitches.borrow_mut();
                let pitches = pitches.get_or_insert_with(Pitches::default);
                pitches.finely(finely);
                let kept = &mut lasting[set as usize];
                // With what is on the sidechain after them, while there is
                // anything, for a plugin that is one equaliser.
                let keyed = set == EqSet::Main && scope.heard_key_until(now, long, key);
                let told = [Some(&*went_in), Some(&*came_out), keyed.then_some(&*key)]
                    .into_iter()
                    .flatten()
                    .zip(kept)
                    .enumerate()
                    .map(|(way, (last, kept))| {
                        let mut levels = Vec::new();
                        let [left, right] = match finely {
                            false => last.each_ref().map(Vec::as_slice),
                            true => {
                                let whole = reach(rate, finely);
                                kept.more(now, whole, long, |n, into| {
                                    *into =
                                        last.each_ref().map(|x| x[x.len().max(n) - n..].to_vec());
                                    true
                                });
                                kept.last(whole)
                            }
                        };
                        pitches.levels(rate, left, right, &mut levels);
                        // What comes out after what went in, and what is on
                        // the sidechain after both: two parts of each.
                        if let Some(pair) = pair {
                            let [first, second] = pitches.pair(rate, left, right, pair);
                            match way {
                                0 => parted.push((set.name(), vec![first, second])),
                                _ => {
                                    let ours = parted.last_mut().expect("what went in");
                                    ours.1.extend([first, second]);
                                }
                            }
                        }
                        if matching && set == EqSet::Main {
                            let both = [Pair::Sides, Pair::Ears]
                                .map(|pair| pitches.pair(rate, left, right, pair));
                            halves.push(both.concat());
                        }
                        levels
                    })
                    .collect();
                Some((set.name(), told))
            })
            .collect();
        // Let go of with no picture to be in.
        let whose = match around.is_empty() {
            true => Vec::new(),
            false => scope.beside.now(&scope.links),
        };
        let others = beside.borrow_mut().told(whose, &scope.links, finely, pair);
        scope.latest_wide(SHOWN, input, output, apart);
        Some(bridge::signal(
            scope.rate(),
            now,
            input,
            output,
            apart,
            alike,
            clips,
            shared,
            heard,
            &around,
            &parted,
            &halves,
            EqSet::ALL
                .into_iter()
                .find_map(|set| Some((set.name(), scope.watches_level(set)?)))
                .map(|(set, band)| (set, band, [scope.level_heard(), scope.level_found()])),
            matched,
            came_in,
            others,
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn what_was_on_the_sides_before_the_guard_is_told_while_it_works() {
        let scope = Arc::new(Scope::default());
        let feed = signal(Rc::new(RefCell::new(Some(scope.clone()))));
        scope.set_rate(48_000.0);
        scope.compare((0..100).map(|i| ((i as f32).sin(), 0.0)));
        let turn = std::f32::consts::TAU * 60.0 / 48_000.0;
        // Bass in the middle going out, where it was on the sides too.
        let told = |guard: bool| -> Value {
            let mut last = Value::Null;
            for _ in 0..3 {
                for i in 0..20_000 {
                    let low = (i as f32 * turn).sin() * 0.5;
                    if guard {
                        scope.guarded.write(low, low);
                    }
                    scope.push(low, low, 0.0);
                }
                let said: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
                if said.get("spread").is_some() {
                    last = said;
                }
            }
            last
        };
        // 60 Hz is step 7 of 48.
        assert!(told(false)["before"].is_null());
        let with = told(true);
        assert_eq!(
            (&with["spread"][7], &with["before"][7]),
            (&0.into(), &500.into())
        );
        // Off again, there is nothing before it to tell, once what was
        // written since the last look has been.
        told(false);
        assert!(told(false)["before"].is_null());
    }

    #[test]
    fn what_has_clipped_is_counted_from_when_the_editor_opened() {
        let scope = Arc::new(Scope::default());
        scope.set_rate(48_000.0);
        scope.clip(1, 7);
        let link: ScopeLink = Rc::new(RefCell::new(Some(scope.clone())));
        let feed = signal(link);
        let told = || -> Value { serde_json::from_str(&feed().expect("a message")).unwrap() };
        assert_eq!(feed(), None, "it is asked as it opens");
        scope.clip(5, 2);
        scope.push(1.0, 1.0, 0.0);
        assert_eq!(told()["clipped"], 2);
        scope.push(0.0, 0.0, 0.0);
        assert_eq!(told()["clipped"], 2);
        scope.clip(0, 3);
        scope.push(1.0, 1.0, 0.0);
        // What came in is counted apart, and what had clipped before is
        // said and not counted.
        let said = told();
        assert_eq!(said["clipped"], 5);
        assert_eq!(said["clippedIn"], 5);
        assert_eq!(said["clippedShut"], 7);
        // And how loud each is on average, to a tenth of a dB.
        scope.set_rate(48_000.0);
        scope.average((0..200_000).map(|_| [0.01, 0.25]));
        scope.push(0.0, 0.0, 0.0);
        assert_eq!(told()["means"], serde_json::json!([-20.0, -6.0]));
    }

    #[test]
    fn it_sends_the_sound_while_it_moves_and_nothing_when_it_stops() {
        let link: ScopeLink = Rc::default();
        let feed = signal(link.clone());
        // No scope yet: a VST3 editor opened before the host connects.
        assert_eq!(feed(), None);

        let scope = Arc::new(Scope::default());
        scope.set_rate(48_000.0);
        *link.borrow_mut() = Some(scope.clone());
        assert_eq!(feed(), None);

        scope.push(0.5, -0.25, 0.125);
        scope.push(1.0, 3.0, 0.0);
        let told: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
        assert_eq!(told["type"], "signal");
        assert_eq!(told["rate"], 48_000.0);
        // How much sound has gone by, so the page knows what is new.
        assert_eq!(told["at"], 2);
        let scale = told["scale"].as_f64().unwrap();
        let heard = |way: &str| -> Vec<f64> {
            told[way]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap() / scale)
                .collect()
        };
        assert_eq!(heard("input"), [0.5, 1.0]);
        // Past twice full scale it is held there, not wrapped.
        assert_eq!(heard("output"), [-0.25, 2.0]);
        // The sides of what went out go with it.
        assert_eq!(heard("side"), [0.125, 0.0]);
        // How alike the two sides are is not said until the plugin
        // has measured it, and then it is: here, one upside down.
        assert!(told.get("alike").is_none());
        scope.compare((0..48_000).map(|i| (0.0, (i as f32 * 0.05).sin())));
        scope.push(0.0, 0.0, 0.0);
        let told: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
        assert_eq!(told["alike"], -1.0);
        assert_eq!(told["leans"], 0.0);
        // And with it, on every third sending, how much of each pitch
        // is on the sides: nothing yet, there being too little sound.
        let shares = |told: &Value| told.get("spread").and_then(Value::as_array).cloned();
        assert!(shares(&told).is_none());
        let mut seen = Vec::new();
        for _ in 0..6 {
            // A second of 1 kHz, all on the sides.
            let turn = std::f32::consts::TAU * 1000.0 / 48_000.0;
            (0..48_000).for_each(|i| scope.push(0.0, 0.0, (i as f32 * turn).sin() * 0.5));
            let told: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
            seen.push(shares(&told));
            // And how alike the sides are in each band, with it: a
            // sound all on the sides is upside down, and leans to
            // neither.
            let bands = told.get("bands").cloned();
            assert_eq!(bands.is_some(), shares(&told).is_some());
            let want = serde_json::json!([null, null, [-1.0, 0.0], null, null]);
            assert!(bands.is_none_or(|bands| bands == want));
        }
        let said: Vec<bool> = seen.iter().map(Option::is_some).collect();
        assert_eq!(said, [false, true, false, false, true, false]);
        let shares = seen[1].clone().unwrap();
        assert_eq!(shares.len(), crate::spread::BANDS);
        // 1 kHz is step 27 of 48 from 20 Hz to 20 kHz.
        assert_eq!(shares[27], 1000);
        assert_eq!(shares[5], crate::spread::NOTHING);
        // Nothing is said of what is followed by a plugin that
        // follows nothing; one that does is told how loud it is at
        // each pitch, on the same sendings.
        assert!(told.get("followed").is_none());
        let turn = std::f32::consts::TAU * 100.0 / 48_000.0;
        let mut seen = Vec::new();
        for _ in 0..3 {
            (0..48_000).for_each(|i| {
                scope.follow((i as f32 * turn).sin() * 0.5);
                scope.push(0.0, 0.0, 0.0);
            });
            let told: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
            seen.push(told.get("followed").and_then(Value::as_array).cloned());
        }
        let levels = seen.iter().flatten().next().expect("said once in three");
        assert_eq!(seen.iter().flatten().count(), 1);
        // 100 Hz is step 11, at half of full scale.
        assert_eq!(levels[11], -6);
        assert_eq!(levels[30], crate::spread::SILENT);

        assert_eq!(feed(), None);
    }

    use kit::{Info, Role, list, range};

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
    const SPEC: Spec = Spec {
        info: &INFO,
        params: &[
            range(4, "time", "Time", "", (0.0, 500.0, 120.0), "ms"),
            list(9, "mode", "Mode", "", &["Tape", "Clean"], 0),
        ],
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
    };

    fn linked() -> (ScopeLink, Arc<Scope>) {
        let scope = Arc::new(Scope::default());
        (Rc::new(RefCell::new(Some(scope.clone()))), scope)
    }

    #[test]
    fn what_one_page_leaves_is_told_to_the_next_and_too_much_is_not_taken() {
        let link: ScopeLink = Rc::new(RefCell::new(None));
        let hear = learner(SPEC, link.clone());
        // Before there is a scope there is nothing to say yet.
        assert_eq!(steps(&link), None);
        *link.borrow_mut() = Some(Arc::new(Scope::default()));
        assert_eq!(steps(&link), Some(None));

        assert!(hear(r#"{"type":"steps","data":{"slot":"B"}}"#));
        let told = steps(&link).flatten().expect("what was left");
        let told: serde_json::Value = serde_json::from_str(&told).unwrap();
        assert_eq!(told["type"], "steps");
        assert_eq!(told["data"]["slot"], "B");

        let long = "x".repeat(kit::MOST_STEPS);
        assert!(hear(&format!(r#"{{"type":"steps","data":"{long}"}}"#)));
        assert!(steps(&link).flatten().unwrap().len() < 100);
    }

    #[test]
    fn what_a_page_would_have_saved_is_the_project_s_and_the_first_page_s() {
        let (link, scope) = linked();
        let hear = learner(SPEC, link.clone());
        assert!(hear(
            r#"{"type":"steps","data":{"slot":"B","notes":{}},"saved":{"slot":"B"}}"#
        ));
        assert_eq!(scope.steps.saved().as_deref(), Some(r#"{"slot":"B"}"#));
        assert!(hear(r#"{"type":"steps","data":{"slot":"A"},"saved":null}"#));
        assert_eq!(scope.steps.saved(), None, "nothing is left to save");

        // [what a project had, whether a page is told of it]
        for (had, told) in [(r#"{"slot":"B"}"#, true), ("{\"slot", false), ("4", false)] {
            let (link, scope) = linked();
            scope.steps.load(Some(had.into()));
            assert_eq!(steps(&link).flatten().is_some(), told, "{had}");
        }
    }

    #[test]
    fn a_page_that_asks_is_told_where_the_song_is_as_it_moves() {
        let (link, scope) = linked();
        let feed = SongFeed::default();
        let at = |beats| kit::Transport {
            playing: true,
            tempo: Some(120.0),
            beats: Some(beats),
            signature: Some((4, 4)),
            ..kit::Transport::default()
        };
        let block = |beats| {
            scope.song.note(&at(beats));
            scope.push(0.0, 0.0, 0.0);
        };
        // Nobody asked: nothing is told, or noted.
        assert_eq!(feed.tell(&link), None);
        block(1.0);
        assert_eq!(scope.song.now(), None);

        assert!(!feed.hear(r#"{"type":"songs"}"#));
        assert!(feed.hear(r#"{"type":"song","on":true}"#));
        assert_eq!(feed.tell(&link), None);
        block(9.5);
        let told =
            |said: Option<String>| -> Value { serde_json::from_str(&said.unwrap()).unwrap() };
        let first = told(feed.tell(&link));
        assert_eq!(first["bars"], 2);
        assert_eq!(first["bar"], 8.0);
        assert_eq!(first["playing"], true);
        // Once for each place it is at.
        block(9.5);
        assert_eq!(feed.tell(&link), None);
        block(10.0);
        assert_eq!(told(feed.tell(&link))["beats"], 10.0);

        // A host that runs it no more is not playing, though it said so.
        let last: Vec<_> = (0..60).filter_map(|_| feed.tell(&link)).collect();
        assert_eq!(last.len(), 1);
        assert_eq!(told(last.first().cloned())["playing"], false);
        block(10.5);
        assert_eq!(told(feed.tell(&link))["playing"], true);

        // A page that comes after is told, though nothing has moved.
        assert!(feed.hear(r#"{"type":"song","on":true}"#));
        assert!(feed.tell(&link).is_some());
        assert!(feed.hear(r#"{"type":"song","on":false}"#));
        assert_eq!(feed.tell(&link), None);
    }

    // Answers the page with what it was told, twice over.
    struct Echo;

    impl kit::Side for Echo {
        fn hear(&mut self, message: &str, hand: &kit::Hand) {
            hand.say(message);
            hand.say("not json at all");
        }
    }

    #[test]
    fn the_plugin_s_own_words_go_between_its_page_and_its_side() {
        let shared = Arc::new(kit::Shared::new(&SPEC));
        let keep = Arc::new(kit::Keep::new(|_| None));
        let desk = kit::Desk::start(Box::new(Echo), &shared, &keep, 0);
        let link: ScopeLink = Rc::new(RefCell::new(Some(shared.scope())));
        let hear = learner(SPEC, link.clone());

        assert!(hear(r#"{"type":"side","data":{"edit":[1,2,3]}}"#));
        // The side's words reach the page as it gave them, in order.
        let told = |text: &String| serde_json::from_str::<serde_json::Value>(text).unwrap();
        assert_eq!(
            said(&link).iter().map(told).collect::<Vec<_>>(),
            [
                serde_json::json!({ "type": "side", "data": { "edit": [1, 2, 3] } }),
                serde_json::json!({ "type": "side", "data": "not json at all" }),
            ]
        );
        assert!(said(&link).is_empty());

        // With the instance gone, the page's words are still taken as
        // the plugin's own and go nowhere.
        drop(desk);
        assert!(hear(r#"{"type":"side","data":1}"#));
        assert!(said(&link).is_empty());
    }

    #[test]
    fn a_page_is_never_behind_what_its_side_says_however_much_that_is() {
        let shared = Arc::new(kit::Shared::new(&SPEC));
        let keep = Arc::new(kit::Keep::new(|_| None));
        let _desk = kit::Desk::start(Box::new(Echo), &shared, &keep, 0);
        let link: ScopeLink = Rc::new(RefCell::new(Some(shared.scope())));
        let hear = learner(SPEC, link.clone());
        // A side that says several things between two ticks, for ten
        // seconds: a line as it is sung and where a loop is. Each tick
        // the page has the newest of them, and nothing is dropped.
        for tick in 0..300 {
            for _ in 0..3 {
                assert!(hear(&format!(r#"{{"type":"side","data":{tick}}}"#)));
            }
            let now = said(&link);
            assert_eq!(now.len(), 6, "tick {tick}");
            assert_eq!(now[4], bridge::side(&tick.to_string()), "tick {tick}");
        }
    }

    // Names the one meter whatever it is told.
    struct Namer;

    impl kit::Side for Namer {
        fn hear(&mut self, message: &str, hand: &kit::Hand) {
            hand.name("out", message.trim_matches('"'));
        }
    }

    #[test]
    fn the_page_is_told_what_a_side_has_its_meters_say_when_it_changes_and_again() {
        let shared = Arc::new(kit::Shared::new(&SPEC));
        let keep = Arc::new(kit::Keep::new(|_| None));
        let _desk = kit::Desk::start(Box::new(Namer), &shared, &keep, 0);
        let link: ScopeLink = Rc::new(RefCell::new(Some(shared.scope())));
        let (hear, feed) = (learner(SPEC, link.clone()), live(SPEC, link));
        let said = |feed: &Feed| {
            let told = feed().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
            told.filter(|msg| msg["type"] == "says")
                .map(|msg| msg["texts"].clone())
        };
        // Nothing named: nothing told, however long.
        assert!((0..RETELL * 2).all(|_| said(&feed).is_none()));

        assert!(hear(r#"{"type":"side","data":"A3 +12c"}"#));
        assert_eq!(said(&feed), Some(serde_json::json!({ "out": "A3 +12c" })));
        // Not again at once, and again within a second or so for a
        // page that opened late.
        assert_eq!(said(&feed), None);
        let again = (0..RETELL * 2).filter_map(|_| said(&feed)).count();
        assert!((1..=3).contains(&again), "{again}");
        // Given back its number: told so, with nothing named.
        assert!(hear(r#"{"type":"side","data":""}"#));
        assert_eq!(said(&feed), Some(serde_json::json!({})));
    }

    #[test]
    fn a_plugin_with_no_side_takes_its_page_s_own_words_and_drops_them() {
        let (link, _scope) = linked();
        let hear = learner(SPEC, link);
        assert!(hear(r#"{"type":"side","data":{"edit":1}}"#));
    }

    static EITHER: [kit::Param; 2 * kit::EQ_BAND_SETTINGS] = kit::joined(
        kit::eq_bands::<{ kit::EQ_BAND_SETTINGS }>(EqSet::Before, 100),
        kit::eq_bands::<{ kit::EQ_BAND_SETTINGS }>(EqSet::After, 200),
    );
    static MAIN: [kit::Param; kit::EQ_BAND_SETTINGS] = kit::eq_bands(EqSet::Main, 100);

    // Half as loud going out: all there is to a plugin whose one
    // equaliser is all it is, and what one between two says of both.
    struct Halves<const TWO: bool>;

    impl<const TWO: bool> kit::Plugin for Halves<TWO> {
        const INFO: &'static Info = &INFO;
        const PARAMS: &'static [kit::Param] = if TWO { &EITHER } else { &MAIN };

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, block: &mut kit::Block) {
            for i in 0..block.frames() {
                let x = (block.input(0)[i], block.input(1)[i]);
                let half = (x.0 * 0.5, x.1 * 0.5);
                block.around(EqSet::Before, i, x, half);
                block.around(EqSet::After, i, half, (x.0 * 0.25, x.1 * 0.25));
                (block.output(0)[i], block.output(1)[i]) = half;
            }
        }
    }

    // One equaliser with a sidechain, which does nothing to anything.
    struct Keyed;

    impl kit::Plugin for Keyed {
        const INFO: &'static Info = &INFO;
        const PARAMS: &'static [kit::Param] = &MAIN;
        const KEY_IN: u32 = 2;

        fn new() -> Self {
            Self
        }

        fn prepare(&mut self, _rate: f32, _max_block: usize) {}

        fn process(&mut self, _block: &mut kit::Block) {}
    }

    // What the page is told goes either side of each equaliser, once
    // `asks` has been said, for a tone at 100 Hz and full scale: how
    // loud it is there, in tenths of a dB.
    fn told_around<P: kit::Plugin>(asks: &str) -> Value {
        let shared = kit::Shared::new(&Spec::of::<P>());
        let link: ScopeLink = Rc::new(RefCell::new(Some(shared.scope())));
        assert!(learner(Spec::of::<P>(), link.clone())(asks));
        let feed = signal(link);
        let mut runner = kit::Runner::<P>::new(48_000.0, 512);
        runner.watch(shared.scope());
        let turn = std::f32::consts::TAU * 100.0 / 48_000.0;
        let tone: Vec<f32> = (0..48_000).map(|i| (i as f32 * turn).sin()).collect();
        runner.render(&[tone.clone(), tone], 48_000, 512);
        let told: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
        // 100 Hz is step 37 of 160.
        let at = |levels: &Value| levels[37].clone();
        match told.get("around").and_then(Value::as_object) {
            Some(sets) => sets
                .iter()
                .map(|(set, ways)| {
                    assert_eq!(ways[0].as_array().unwrap().len(), crate::pitches::STEPS);
                    (set.clone(), serde_json::json!([at(&ways[0]), at(&ways[1])]))
                })
                .collect::<serde_json::Map<_, _>>()
                .into(),
            None => Value::Null,
        }
    }

    #[test]
    fn the_page_is_told_how_loud_each_pitch_is_going_into_an_equaliser_and_coming_out() {
        let none = r#"{"type":"around","set":null}"#;
        let (pre, post) = (
            r#"{"type":"around","set":"pre"}"#,
            r#"{"type":"around","set":"post"}"#,
        );
        // Of the one a plugin is, always. Of two either side of what
        // it does, the one that is open and no other.
        let cases = [
            (
                told_around::<Halves<false>>(none),
                serde_json::json!({ "eq": [0, -60] }),
            ),
            (told_around::<Halves<true>>(none), Value::Null),
            (
                told_around::<Halves<true>>(pre),
                serde_json::json!({ "pre": [0, -60] }),
            ),
            (
                told_around::<Halves<true>>(post),
                serde_json::json!({ "post": [-60, -120] }),
            ),
        ];
        for (told, want) in cases {
            assert_eq!(told, want);
        }
    }

    #[test]
    fn the_page_is_told_how_loud_each_pitch_is_on_an_equalisers_sidechain() {
        let shared = kit::Shared::new(&Spec::of::<Keyed>());
        let link: ScopeLink = Rc::new(RefCell::new(Some(shared.scope())));
        let feed = signal(link);
        let mut runner = kit::Runner::<Keyed>::new(48_000.0, 512);
        runner.watch(shared.scope());
        let turn = std::f32::consts::TAU * 100.0 / 48_000.0;
        let tone: Vec<f32> = (0..24_000).map(|i| (i as f32 * turn).sin() * 0.1).collect();
        let quiet = vec![0.0; 24_000];
        let mut told = |key: &Vec<f32>| {
            let input = [tone.clone(), tone.clone(), key.clone(), quiet.clone()];
            runner.render(&input, 24_000, 512);
            let told: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
            told["around"]["eq"].as_array().expect("its levels").clone()
        };
        // Nothing is said of a sidechain with nothing on it.
        assert_eq!(told(&quiet).len(), 2);
        let ways = told(&tone);
        assert_eq!(ways.len(), 3);
        // On one side alone, 3 dB under what it is on both.
        assert_eq!(ways[2].as_array().unwrap().len(), crate::pitches::STEPS);
        assert_eq!(
            (&ways[0][37], &ways[2][37]),
            (&(-200).into(), &(-230).into())
        );
    }

    #[test]
    fn a_sidechain_is_told_as_two_when_the_sound_is() {
        let shared = kit::Shared::new(&Spec::of::<Keyed>());
        let link: ScopeLink = Rc::new(RefCell::new(Some(shared.scope())));
        let feed = signal(link.clone());
        let hear = learner(Spec::of::<Keyed>(), link);
        let mut runner = kit::Runner::<Keyed>::new(48_000.0, 512);
        runner.watch(shared.scope());
        let turn = std::f32::consts::TAU * 100.0 / 48_000.0;
        let tone: Vec<f32> = (0..24_000).map(|i| (i as f32 * turn).sin() * 0.1).collect();
        let quiet = vec![0.0; 24_000];
        let mut told = |of: &str, key: &Vec<f32>| {
            assert!(hear(&format!(r#"{{"type":"parts","of":{of}}}"#)));
            let input = [tone.clone(), tone.clone(), key.clone(), quiet.clone()];
            runner.render(&input, 24_000, 512);
            let told: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
            told["parted"]["eq"].clone()
        };
        // On the left alone: as much of it in the middle as on the sides.
        for (of, want) in [(r#""sides""#, [-260, -260]), (r#""ears""#, [-200, -1200])] {
            let ways = told(of, &tone);
            assert_eq!(ways.as_array().expect("its parts").len(), 6, "{of}");
            for (part, want) in want.into_iter().enumerate() {
                let said = ways[4 + part][37].as_i64().unwrap();
                assert!((said - want).abs() < 3, "{of}, part {part}: {said}");
            }
        }
        assert_eq!(told(r#""ears""#, &quiet).as_array().unwrap().len(), 4);
        assert!(told("null", &tone).is_null());
    }

    #[test]
    fn the_page_is_told_how_loud_another_plugin_it_has_chosen_is_and_no_more_once_it_lets_go() {
        // Nothing here may be seen by, or see, a host that is open.
        kit::send::alone();
        let shared = |spec: &Spec| std::sync::Arc::new(kit::Shared::new(spec));
        let (own, other) = (
            shared(&Spec::of::<Halves<false>>()),
            shared(&Spec::of::<Halves<true>>()),
        );
        let keep = std::sync::Arc::new(kit::Keep::new(|_| None));
        other.scope().looks.open(Spec::of::<Halves<true>>(), &keep);
        let _tends = kit::link::tend_looks(&other).expect("a thread");
        let uid = other.scope().links.own();
        let link: ScopeLink = Rc::new(RefCell::new(Some(own.scope())));
        let feed = signal(link.clone());
        let hear = learner(Spec::of::<Halves<false>>(), link);
        let (mut ours, mut theirs) = (
            kit::Runner::<Halves<false>>::new(48_000.0, 512),
            kit::Runner::<Halves<true>>::new(48_000.0, 512),
        );
        ours.watch(own.scope());
        theirs.watch(other.scope());
        let turn = std::f32::consts::TAU * 100.0 / 48_000.0;
        let tone: Vec<f32> = (0..4_800).map(|i| (i as f32 * turn).sin()).collect();
        let quiet = vec![0.0; 4_800];
        let mut told = |loud: bool| {
            let from = if loud { &tone } else { &quiet };
            ours.render(&[quiet.clone(), quiet.clone()], 4_800, 512);
            theirs.render(&[from.clone(), from.clone()], 4_800, 512);
            let told: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
            told.get("beside").map(|all| all[0].clone())
        };
        // 100 Hz is step 37 of 160, and what goes out is 6 dB
        // down on what goes in.
        let at = |told: &Option<Value>| told.as_ref()?["levels"][37].as_i64();
        assert_eq!(told(true), None);
        assert!(hear(&format!(r#"{{"type":"beside","peer":"{uid}"}}"#)));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut last = told(true);
        assert_eq!(last.as_ref().unwrap()["peer"], uid.to_string());
        while at(&last) != Some(-60) {
            assert!(std::time::Instant::now() < until, "{last:?}");
            std::thread::sleep(std::time::Duration::from_millis(10));
            last = told(true);
        }
        // As two when the page asks: it is on both sides alike, so all of
        // it is in the middle.
        assert!(last.as_ref().unwrap().get("parted").is_none());
        assert!(hear(r#"{"type":"parts","of":"sides"}"#));
        let parted = told(true).unwrap()["parted"].clone();
        assert_eq!(parted[0][37], -60);
        assert!(parted[1][37].as_i64().unwrap() < -900, "{}", parted[1][37]);
        assert!(hear(r#"{"type":"parts","of":null}"#));
        for _ in 0..8 {
            last = told(false);
        }
        assert_eq!(at(&last), Some(crate::pitches::NONE as i64));
        // One more, that never answers, and then it alone.
        assert!(hear(r#"{"type":"beside","peer":"99","more":true}"#));
        assert_eq!(told(true).unwrap()["peer"], uid.to_string());
        assert_eq!(own.scope().beside.now(&own.scope().links).len(), 2);
        assert!(hear(r#"{"type":"beside","less":0}"#));
        assert_eq!(told(true).unwrap(), serde_json::json!({ "peer": "99" }));
        assert!(hear(r#"{"type":"beside","peer":null}"#));
        assert_eq!(told(true), None);
    }

    // Two of ours in one project, linked as a host has them, each as it
    // was saved, and what the page of the first is told of the second.
    fn beside_in(
        saved: Option<&[Vec<u8>; 2]>,
        chooses: bool,
        mut done: impl FnMut(&Value, u64) -> bool,
    ) -> [Vec<u8>; 2] {
        let specs = [Spec::of::<Halves<false>>(), Spec::of::<Halves<true>>()];
        let made = [0, 1].map(|k| {
            let shared = std::sync::Arc::new(kit::Shared::new(&specs[k]));
            let keep = std::sync::Arc::new(kit::Keep::new(|_| None));
            shared.scope().looks.open(specs[k], &keep);
            if let Some(saved) = saved {
                let loaded = kit::state::load(&specs[k], |_| None, &saved[k]).expect("ours");
                kit::state::take(&shared, &keep, loaded);
            }
            (shared, keep)
        });
        let _linked = [0, 1].map(|k| kit::link::start(&made[k].0, specs[k]).expect("a port"));
        let [(own, _), (other, _)] = &made;
        let uid = other.scope().links.own();
        let link: ScopeLink = Rc::new(RefCell::new(Some(own.scope())));
        let feed = signal(link.clone());
        let hear = learner(specs[0], link);
        let mut ours = kit::Runner::<Halves<false>>::new(48_000.0, 512);
        let mut theirs = kit::Runner::<Halves<true>>::new(48_000.0, 512);
        ours.watch(own.scope());
        theirs.watch(other.scope());
        let turn = std::f32::consts::TAU * 100.0 / 48_000.0;
        let tone: Vec<f32> = (0..4_800).map(|i| (i as f32 * turn).sin()).collect();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
        if chooses {
            assert!(hear(&format!(r#"{{"type":"beside","peer":"{uid}"}}"#)));
        }
        loop {
            ours.render(&[vec![0.0; 4_800], vec![0.0; 4_800]], 4_800, 512);
            theirs.render(&[tone.clone(), tone.clone()], 4_800, 512);
            let told: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
            // One that is looked at says the number it lasts by a moment
            // after.
            let peers = own.scope().links.peers();
            let one = peers.iter().find(|p| p.uid == uid);
            let known = one.is_some_and(|p| !chooses || p.id != 0);
            if known && done(&told["beside"][0], uid) {
                break;
            }
            assert!(std::time::Instant::now() < until, "{}", told["beside"]);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        [0, 1].map(|k| kit::state::save(&specs[k], &made[k].0, &made[k].1))
    }

    #[test]
    fn a_project_opened_again_has_the_same_track_beside_it() {
        kit::send::alone();
        let heard = |told: &Value, uid: u64| {
            told["peer"].as_str() == Some(&uid.to_string())
                && told["levels"][37].as_i64() == Some(-60)
        };
        let mut first = 0;
        let saved = beside_in(None, true, |told, uid| {
            first = uid;
            heard(told, uid)
        });
        let mut again = 0;
        beside_in(Some(&saved), false, |told, uid| {
            again = uid;
            heard(told, uid)
        });
        assert!(first != again, "each has a number of its own every time");
        // Without the other's project there is nobody who is it, and the
        // page is told who it was.
        let nobody = [
            saved[0].clone(),
            beside_in(None, false, |_, _| true)[1].clone(),
        ];
        beside_in(Some(&nobody), false, |told, _| {
            assert_eq!(told["peer"], "0");
            assert_eq!(told["away"]["name"], INFO.name);
            true
        });
    }

    #[test]
    fn all_of_it_is_told_as_middle_sides_left_and_right_while_a_tone_is_matched() {
        kit::send::alone();
        let own = std::sync::Arc::new(kit::Shared::new(&Spec::of::<Halves<false>>()));
        let link: ScopeLink = Rc::new(RefCell::new(Some(own.scope())));
        let feed = signal(link.clone());
        let hear = learner(Spec::of::<Halves<false>>(), link);
        let mut ours = kit::Runner::<Halves<false>>::new(48_000.0, 512);
        ours.watch(own.scope());
        // A tone on the left alone is as much in the middle as on the
        // sides, at half of what it was, and the plugin halves it again.
        let tone: Vec<f32> = (0..48_000)
            .map(|i| 0.5 * (i as f32 * std::f32::consts::TAU * 200.0 / 48_000.0).sin())
            .collect();
        let step = ((200.0f64 / 20.0).log10() / 3.0 * 160.0) as usize;
        let mut told = |on: bool| -> Value {
            assert!(hear(&format!(r#"{{"type":"halves","on":{on}}}"#)));
            for _ in 0..3 {
                ours.render(&[tone.clone(), vec![0.0; tone.len()]], 48_000, 512);
                feed();
            }
            ours.render(&[tone.clone(), vec![0.0; tone.len()]], 48_000, 512);
            serde_json::from_str(&feed().expect("a message")).unwrap()
        };
        let said = told(true);
        for (way, want) in [-120, -180].into_iter().enumerate() {
            for half in 0..2 {
                let level = said["halves"][way][half][step].as_i64().unwrap();
                assert!((level - want).abs() < 4, "way {way}, half {half}: {level}");
            }
            // All of it is on the left, and nothing on the right.
            let ears = [2, 3].map(|ear| said["halves"][way][ear][step].as_i64().unwrap());
            assert!((ears[0] - want - 60).abs() < 4, "way {way}: {ears:?}");
            assert!(ears[1] <= -1000, "way {way}: {ears:?}");
        }
        assert!(told(false).get("halves").is_none());
    }

    #[test]
    fn what_comes_out_of_an_equaliser_is_told_as_two_when_the_page_asks() {
        kit::send::alone();
        let own = std::sync::Arc::new(kit::Shared::new(&Spec::of::<Halves<false>>()));
        let link: ScopeLink = Rc::new(RefCell::new(Some(own.scope())));
        let feed = signal(link.clone());
        let hear = learner(Spec::of::<Halves<false>>(), link);
        let mut ours = kit::Runner::<Halves<false>>::new(48_000.0, 512);
        ours.watch(own.scope());
        // 200 Hz on both sides, and 2 kHz on the left alone: so half of
        // that is in the middle and half on the sides. Each comes
        // out at a quarter of full scale, since the plugin halves it.
        let wave = |hz: f64| -> Vec<f32> {
            (0..48_000)
                .map(|i| i as f64 * std::f64::consts::TAU / 48_000.0)
                .map(|x| 0.5 * (x * hz).sin() as f32)
                .collect()
        };
        let (low, high) = (wave(200.0), wave(2_000.0));
        let left: Vec<f32> = low.iter().zip(&high).map(|(a, b)| a + b).collect();
        let step = |hz: f64| ((hz / 20.0).log10() / 3.0 * 160.0) as usize;
        for finely in [false, true] {
            assert!(hear(&format!(r#"{{"type":"finely","on":{finely}}}"#)));
            for (of, low, high) in [
                (r#""sides""#, [-120, -1200], [-180, -180]),
                (r#""ears""#, [-120, -120], [-120, -1200]),
                ("null", [0; 2], [0; 2]),
            ] {
                assert!(hear(&format!(r#"{{"type":"parts","of":{of}}}"#)));
                for _ in 0..3 {
                    ours.render(&[left.clone(), wave(200.0)], 48_000, 512);
                    feed();
                }
                ours.render(&[left.clone(), wave(200.0)], 48_000, 512);
                let told: Value = serde_json::from_str(&feed().expect("a message")).unwrap();
                if of == "null" {
                    assert!(told.get("parted").is_none());
                    continue;
                }
                // What went in is told so before it, twice as loud.
                let ways = [(200.0, low), (2_000.0, high)].into_iter();
                let ways =
                    ways.flat_map(|(hz, want)| [(hz, want.map(|db| db + 60), 0), (hz, want, 2)]);
                for (hz, want, from) in ways {
                    for (part, want) in want.into_iter().enumerate() {
                        let said = &told["parted"]["eq"][from + part][step(hz)];
                        let said = said.as_i64().unwrap();
                        let near = match want {
                            ..-1000 => said < -900,
                            _ => (said - want).abs() < 4,
                        };
                        assert!(near, "{of} {finely}, {hz} Hz, part {part}: {said}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_page_is_told_what_one_band_hears_while_it_asks() {
        let (link, scope) = linked();
        scope.set_rate(48_000.0);
        let feed = signal(link.clone());
        let hear = learner(SPEC, link);
        let said = |db: Option<f32>| -> Value {
            scope.push(0.1, 0.1, 0.0);
            db.into_iter().for_each(|db| scope.heard_level(db));
            serde_json::from_str(&feed().expect("a message")).unwrap()
        };
        assert!(said(None).get("level").is_none());
        assert!(hear(r#"{"type":"level","set":"post","band":3}"#));
        assert_eq!(scope.watches_level(EqSet::After), Some(2));
        assert_eq!(scope.watches_level(EqSet::Main), None);
        said(Some(-12.04));
        // The loudest since it was last looked at, and then nothing.
        scope.heard_level(-3.0);
        let level = said(Some(-24.0));
        assert_eq!(
            level["level"],
            serde_json::json!({ "set": "post", "band": 3, "db": -3.0 })
        );
        assert!(said(None)["level"]["db"].is_null());
        // Where its threshold is, for as long as it finds its own.
        scope.found_level(Some(-31.26));
        assert_eq!(said(None)["level"]["found"], serde_json::json!(-31.3));
        assert_eq!(said(None)["level"]["found"], serde_json::json!(-31.3));
        scope.found_level(None);
        assert!(said(None)["level"].get("found").is_none());
        // One equaliser that wants no more of it leaves the other's be.
        for (off, left) in [
            (r#""set":"pre","band":0"#, Some(2)),
            (r#""set":"none","band":1"#, Some(2)),
            (r#""set":"post","band":0"#, None),
            (r#""set":"post","band":99"#, None),
        ] {
            assert!(hear(r#"{"type":"level","set":"post","band":3}"#));
            assert!(hear(&format!(r#"{{"type":"level",{off}}}"#)));
            assert_eq!(scope.watches_level(EqSet::After), left, "{off}");
        }
    }

    #[test]
    fn the_page_is_told_how_loud_it_came_in_and_goes_out_while_both_are_heard() {
        let (link, scope) = linked();
        scope.set_rate(48_000.0);
        let feed = signal(link);
        let said = || -> Value {
            scope.push(0.1, 0.1, 0.0);
            serde_json::from_str(&feed().expect("a message")).unwrap()
        };
        assert!(said().get("matched").is_none());
        scope.matched(Some([0.01, 0.04]));
        assert_eq!(said()["matched"], serde_json::json!([-20.0, -13.98]));
        scope.matched(None);
        assert!(said().get("matched").is_none());
    }

    #[test]
    fn the_page_is_told_how_much_there_is_in_each_third_of_what_came_in() {
        let turn = std::f32::consts::TAU * 1000.0 / 48_000.0;
        let tone: Vec<f32> = (0..24_000).map(|i| (i as f32 * turn).sin() * 0.5).collect();
        let told = |says: bool| -> Vec<Value> {
            let spec = Spec::of::<Halves<false>>();
            let shared = kit::Shared::new(&spec);
            let link: ScopeLink = Rc::new(RefCell::new(Some(shared.scope())));
            let feed = signal(link);
            let mut runner = kit::Runner::<Halves<false>>::new(48_000.0, 512);
            runner.watch(shared.scope());
            (0..10)
                .map(|_| {
                    runner.render(&[tone.clone(), tone.clone()], 24_000, 512);
                    shared.scope().matched(says.then_some([0.1, 0.1]));
                    serde_json::from_str(&feed().expect("a message")).unwrap()
                })
                .collect()
        };
        let with = |all: &[Value]| all.iter().filter(|m| m.get("thirds").is_some()).count();
        assert_eq!(with(&told(false)), 0);
        let all = told(true);
        assert_eq!(with(&all), 2);
        // Half of full scale, in the middle and not on the sides.
        let last = all.iter().rfind(|m| m.get("thirds").is_some()).unwrap();
        let level = last["thirds"][0][16].as_i64().unwrap();
        assert!((level + 90).abs() < 5, "{level}");
        assert!(last["thirds"][1][16].as_i64().unwrap() < -900);
    }

    #[test]
    fn the_page_is_told_two_low_notes_apart_when_it_asks_for_them_finely() {
        kit::send::alone();
        let own = std::sync::Arc::new(kit::Shared::new(&Spec::of::<Halves<false>>()));
        let link: ScopeLink = Rc::new(RefCell::new(Some(own.scope())));
        let feed = signal(link.clone());
        let hear = learner(Spec::of::<Halves<false>>(), link);
        let mut ours = kit::Runner::<Halves<false>>::new(48_000.0, 512);
        ours.watch(own.scope());
        // 30 and 35 Hz, for longer than either way of looking wants.
        let mut at = 0;
        let mut plays = || {
            let mut told = Value::Null;
            for _ in 0..24 {
                let sound: Vec<f32> = (at..at + 4_800)
                    .map(|i| i as f64 * std::f64::consts::TAU / 48_000.0)
                    .map(|x| 0.4 * ((x * 30.0).sin() + (x * 35.0).sin()) as f32)
                    .collect();
                at += 4_800;
                ours.render(&[sound.clone(), sound], 4_800, 512);
                told = serde_json::from_str(&feed().expect("a message")).unwrap();
            }
            told
        };
        // How far under the lower of the two the sound falls between
        // them, in tenths of a dB: 30 Hz is step 9 and 35 is step 12.
        let gap = |told: &Value| {
            let levels = &told["around"]["eq"][1];
            let at = |step: usize| levels[step].as_i64().expect("a level");
            at(9).min(at(12)) - at(10).min(at(11))
        };
        let quick = gap(&plays());
        assert!(hear(r#"{"type":"finely","on":true}"#));
        let fine = gap(&plays());
        assert!(quick < 40 && fine > 60, "{quick} and {fine}");
        assert!(hear(r#"{"type":"finely","on":false}"#));
        assert_eq!(gap(&plays()), quick);
    }

    #[test]
    fn the_page_asks_a_setting_to_learn_by_its_id_and_to_forget() {
        let (link, scope) = linked();
        let hear = learner(SPEC, link);

        assert!(hear(r#"{"type":"learn","id":9}"#));
        assert_eq!(scope.learn.waiting(), Some(1));
        assert!(hear(r#"{"type":"learn","id":null}"#));
        assert_eq!(scope.learn.waiting(), None);

        scope.learn.bind(0, Some(74));
        assert!(hear(r#"{"type":"forget","id":4}"#));
        assert_eq!(scope.learn.cc(0), None);

        // A press that turns it over, or follows again.
        assert!(hear(r#"{"type":"press","id":9,"on":true}"#));
        assert!(scope.learn.presses(1));
        assert!(hear(r#"{"type":"press","id":9,"on":false}"#));
        assert!(!scope.learn.presses(1));

        // An id that is no setting's waits for nothing, and anything
        // else is not ours to answer.
        assert!(hear(r#"{"type":"learn","id":77}"#));
        assert_eq!(scope.learn.waiting(), None);
        assert!(!hear(r#"{"type":"set","id":4,"value":0.5}"#));
        assert!(!hear("nonsense"));
    }

    #[test]
    fn the_page_has_a_new_one_start_with_what_this_one_follows() {
        let (link, scope) = linked();
        let hear = learner(SPEC, link);
        let said = || {
            let said = bridge::learn(&SPEC, &scope.learn);
            serde_json::from_str::<serde_json::Value>(&said).unwrap()["starts"].clone()
        };
        assert_eq!(said(), serde_json::json!({}));
        scope.learn.bind(0, Some(74));
        scope.learn.bind(1, Some(20));
        scope.learn.press(1, true);
        let mine = scope.learn.map();
        assert!(hear(r#"{"type":"map","to":"keep"}"#));
        assert_eq!(
            said(),
            serde_json::json!({ "4": [74, false], "9": [20, true] })
        );

        scope.learn.bind(0, None);
        scope.learn.bind(1, Some(9));
        assert!(hear(r#"{"type":"map","to":"use"}"#));
        assert_eq!(scope.learn.map(), mine);
        assert!(hear(r#"{"type":"map","to":"drop"}"#));
        assert_eq!(said(), serde_json::json!({}));
        assert_eq!(scope.learn.map(), mine, "this one keeps its own");
        assert!(hear(r#"{"type":"map"}"#));
    }

    #[test]
    fn the_page_asks_to_hear_one_band_of_one_equaliser_and_to_stop() {
        let (link, scope) = linked();
        let hear = learner(SPEC, link);
        scope.set_rate(48_000.0);

        assert!(hear(r#"{"type":"borders","hz":[60,200,2000,8000]}"#));
        assert_eq!(scope.parted(), Some([60.0, 200.0, 2000.0, 8000.0]));
        assert!(hear(r#"{"type":"borders","hz":[60,200]}"#));
        assert_eq!(scope.parted(), Some([60.0, 200.0, 2000.0, 8000.0]));
        assert!(hear(r#"{"type":"look-back","seconds":3}"#));
        assert!(hear(r#"{"type":"look-back"}"#));
        scope.compare((0..480_000).map(|_| (0.5, 0.0)));
        scope.compare((0..12_000).map(|_| (0.0, 0.5)));
        assert!(scope.alike().unwrap() > 0.8);
        assert!(hear(r#"{"type":"hear","set":"post","band":5}"#));
        assert_eq!(scope.hearing(), 3 << 8 | 5);
        assert!(hear(r#"{"type":"hear","set":"guard","band":1}"#));
        assert_eq!(scope.hearing(), kit::HEARS_GUARD << 8 | 1);
        assert!(hear(r#"{"type":"hear","set":"eq","band":1}"#));
        assert_eq!(scope.hearing(), 1 << 8 | 1);
        assert!(hear(
            r#"{"type":"hear","set":"eq","band":2,"how":"change"}"#
        ));
        assert_eq!(scope.hearing(), 0x1_0000 | 1 << 8 | 2);
        assert!(hear(r#"{"type":"hear","set":"eq","band":2,"how":"ear"}"#));
        assert_eq!(scope.hearing(), kit::HEARS_EAR | 1 << 8 | 2);
        assert!(hear(
            r#"{"type":"hear","set":"eq","band":2,"how":"in","db":-7.2}"#
        ));
        let want = kit::hears_db(-7.0) | kit::HEARS_IN | 1 << 8 | 2;
        assert_eq!(scope.hearing(), want);
        assert!(hear(r#"{"type":"hear","set":"mix","band":2,"db":12}"#));
        assert_eq!(
            scope.hearing(),
            kit::hears_db(12.0) | kit::HEARS_MIX << 8 | 2
        );
        assert!(hear(r#"{"type":"hear","set":"mix","band":2,"how":"ear"}"#));
        assert_eq!(scope.hearing(), kit::HEARS_MIX << 8 | 2);
        assert!(hear(r#"{"type":"hear","set":"key","band":6}"#));
        assert_eq!(scope.hearing(), kit::HEARS_KEY << 8 | 6);
        assert!(hear(r#"{"type":"hear","set":"mix","band":6}"#));
        assert_eq!(scope.hearing(), kit::HEARS_MIX << 8 | 6);
        assert!(hear(
            r#"{"type":"hear","set":"mix","band":null,"how":"change"}"#
        ));
        assert_eq!(scope.hearing(), kit::HEARS_CHANGE | kit::HEARS_MIX << 8);
        assert!(hear(r#"{"type":"hear","set":"eq","band":null}"#));
        assert_eq!(scope.hearing(), 0);
        // A band no equaliser has, or an equaliser there is not, is
        // the whole sound.
        for odd in [
            r#"{"type":"hear","set":"eq","band":25}"#,
            r#"{"type":"hear","set":"eq","band":0}"#,
            r#"{"type":"hear","set":"mix","band":7,"how":"change"}"#,
            r#"{"type":"hear","set":"mix","band":null}"#,
            r#"{"type":"hear","set":"key","band":7}"#,
            r#"{"type":"hear","set":"side","band":2}"#,
            r#"{"type":"hear","set":"eq","band":null,"db":12}"#,
        ] {
            assert!(hear(r#"{"type":"hear","set":"pre","band":2}"#));
            assert!(hear(odd));
            assert_eq!(scope.hearing(), 0, "{odd}");
        }
    }

    #[test]
    fn what_is_learned_is_told_when_it_changes_and_again_now_and_then() {
        let (link, scope) = linked();
        let feed = live(SPEC, link);
        let told = |msg: Option<String>| -> Option<Value> { serde_json::from_str(&msg?).ok() };

        let first = told(feed()).expect("told at once");
        assert_eq!(first["type"], "learn");
        assert_eq!(first["waiting"], Value::Null);
        // Then who is linked, and then nothing.
        assert_eq!(told(feed()).expect("and links")["type"], "links");
        assert_eq!(feed(), None);

        scope.learn.listen(Some(1));
        assert_eq!(told(feed()).unwrap()["waiting"], 9);
        assert_eq!(scope.learn.heard(74), Some(1));
        let bound = told(feed()).unwrap();
        assert_eq!(bound["waiting"], Value::Null);
        assert_eq!(bound["map"], serde_json::json!({ "9": 74 }));
        assert_eq!(bound["presses"], serde_json::json!([]));
        scope.learn.press(1, true);
        assert_eq!(told(feed()).unwrap()["presses"], serde_json::json!([9]));

        // Nothing changes, yet within a second it is said again.
        let again = (0..RETELL)
            .filter_map(|_| told(feed()))
            .filter(|msg| msg["type"] == "learn")
            .count();
        assert_eq!(again, 1);
    }

    #[test]
    fn the_page_sees_every_other_instance_and_sets_one() {
        let made = || {
            let shared = Arc::new(kit::Shared::new(&SPEC));
            let running = kit::link::start(&shared, SPEC).expect("a port");
            (shared, running)
        };
        let ((here, _one), (there, _two)) = (made(), made());
        let link: ScopeLink = Rc::new(RefCell::new(Some(here.scope())));
        let (hear, feed) = (learner(SPEC, link.clone()), live(SPEC, link));
        let uid = there.scope().links.own().to_string();
        there.set(0, 0.25);
        // What the feed says of that one, asked for as a page does.
        let told = |have: &str, wants: &dyn Fn(&Value) -> bool| {
            (0..1500).find_map(|_| {
                assert!(hear(&format!(r#"{{"type":"watch","have":[{have}]}}"#)));
                std::thread::sleep(std::time::Duration::from_millis(3));
                let msg: Value = serde_json::from_str(&feed()?).ok()?;
                let list = msg.get("list")?.as_array()?;
                let one = list.iter().find(|one| one["uid"] == uid)?;
                wants(one).then(|| one.clone())
            })
        };
        assert_eq!(
            told("", &|_| true).map(|one| one["uid"].clone()),
            Some(uid.clone().into())
        );
        let whole = told("", &|one| one["values"][0] == 0.25).expect("told");
        assert_eq!(whole["rows"].as_array().unwrap().len(), SPEC.params.len());
        assert_eq!(whole["rows"][0]["key"], SPEC.params[0].key);
        assert_eq!(whole["rows"][0]["kind"], "range");
        assert_eq!(whole["own"], SPEC.own);

        // Set from here, it is so there, and only that is told.
        let key = SPEC.params[0].key;
        assert!(hear(&format!(
            r#"{{"type":"put","peer":"{uid}","key":"{key}","value":0.75}}"#
        )));
        let have = format!("{uid:?}");
        let moved = told(&have, &|one| one["values"][0] == 0.75).expect("moved");
        assert_eq!(there.value(0), Some(0.75));
        assert!(moved.get("rows").is_none());
        assert!(hear(r#"{"type":"unwatch"}"#));
        assert!(!here.scope().links.others.is_wanted());
        // Words that are not whole set nothing.
        assert!(hear(&format!(
            r#"{{"type":"put","peer":"{uid}","key":"{key}"}}"#
        )));
    }

    #[test]
    fn the_page_is_told_who_is_linked_and_can_link_and_unlink() {
        let scope = Arc::new(Scope::default());
        let link: ScopeLink = Rc::new(RefCell::new(Some(scope.clone())));
        let hear = learner(SPEC, link.clone());
        let feed = live(SPEC, link);
        // Until something says `links`.
        let told = || {
            (0..80).find_map(|_| {
                let msg: Value = serde_json::from_str(&feed()?).ok()?;
                (msg["type"] == "links").then_some(msg)
            })
        };

        assert!(hear(r#"{"type":"tie","id":4,"peer":"42"}"#));
        let group = scope.links.group(0);
        assert_ne!(group, 0);
        let msg = told().expect("told");
        assert_eq!(msg["groups"]["4"], group.to_string());
        assert_eq!(msg["peers"], serde_json::json!([]));

        assert!(hear(r#"{"type":"untie","id":4}"#));
        assert_eq!(scope.links.group(0), 0);
        assert_eq!(told().expect("told")["groups"], serde_json::json!({}));
        // Asked to keep the distance, a number does, and a choice, which
        // has none, is linked as it always was. The page is told which.
        assert!(hear(r#"{"type":"tie","id":4,"peer":"42","keeps":true}"#));
        assert!(hear(r#"{"type":"tie","id":9,"peer":"42","keeps":true}"#));
        let kind = |index| kit::link::keeps_distance(scope.links.group(index));
        assert_eq!((kind(0), kind(1)), (true, false));
        let msg = told().expect("told");
        assert_eq!(msg["keeps"], serde_json::json!([4]));
        assert_eq!(msg["groups"].as_object().unwrap().len(), 2);
        // Moved alone, it is said to be until it is not.
        assert!(hear(r#"{"type":"alone","id":4,"on":true,"at":0.5}"#));
        assert!(hear(r#"{"type":"alone","id":9,"on":true,"at":0.5}"#));
        assert_eq!(told().expect("told")["alone"], serde_json::json!([4]));
        assert!(hear(r#"{"type":"alone","id":4,"on":false}"#));
        assert!(scope.links.is_alone(0));
        assert!(hear(r#"{"type":"alone","id":4,"on":false,"at":0.6}"#));
        assert_eq!(told().expect("told")["alone"], serde_json::json!([]));
        assert!(hear(r#"{"type":"untie","id":4}"#));
        assert!(hear(r#"{"type":"untie","id":9}"#));
        // A default is taken as said; with nowhere to keep it, as here,
        // nothing is written.
        assert!(hear(r#"{"type":"default","id":4,"reach":"all","plain":1}"#));
        assert!(hear(r#"{"type":"default","id":4}"#));
        // A rule given is told to the page from then on, and one that is
        // not known, or not said to be on or off, is nothing.
        assert_eq!(
            told().expect("told")["everywhere"],
            serde_json::json!({ "renders-best": false, "plays-light": false, "plays-soon": false })
        );
        assert!(hear(r#"{"type":"rule","name":"renders-best","on":true}"#));
        assert!(hear(r#"{"type":"rule","name":"plays-light","on":1}"#));
        assert!(hear(r#"{"type":"rule","name":"louder","on":true}"#));
        assert_eq!(
            told().expect("told")["everywhere"],
            serde_json::json!({ "renders-best": true, "plays-light": false, "plays-soon": false })
        );
        // A peer given as anything but its number in text links nothing.
        assert!(hear(r#"{"type":"tie","id":4,"peer":7}"#));
        assert!(hear(r#"{"type":"untie","id":4,"peer":7}"#));
        assert_eq!(scope.links.group(0), 0);
    }
}
