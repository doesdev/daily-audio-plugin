//! What the audio thread plays a chain from: the steps in the order
//! they are run, and for each, what goes into it.
//!
//! Every joint keeps what has lately gone by it (`stage::Ring`), so a
//! wait is no more than how far back that is read. A plan is then
//! only numbers. Two of them can be faded between with nothing to
//! make up for, and one can be put in place of another without a
//! sample being lost.

/// The most steps a chain has.
pub const STEPS: usize = 64;
/// The most lanes a split has.
pub const LANES: usize = 8;
/// The most splits a chain has.
pub const SPLITS: usize = 4;
/// Where a plugin may sit, or what parts the sound for a split: a seat
/// for each, and as many again for the understudies that play while
/// steps change places.
pub const SEATS: usize = 2 * (STEPS + SPLITS);

/// The most that one plugin hears notes from: what is played to the
/// chain, and those before it that play notes of their own.
pub const SOURCES: usize = 8;

/// Where notes come from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Source {
    /// What is played to the chain.
    Host,
    /// What the plugin in this seat plays of its own.
    Seat(usize),
}

/// What those after a plugin hear of the notes it plays.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Gives {
    /// None of them.
    #[default]
    Nothing,
    /// Them, and what it heard itself.
    Too,
    /// Them, and not what it heard.
    Instead,
}

impl Gives {
    pub const ALL: [Self; 3] = [Self::Nothing, Self::Too, Self::Instead];

    /// What it is called where a chain is written.
    pub fn word(self) -> &'static str {
        match self {
            Self::Nothing => "nothing",
            Self::Too => "too",
            Self::Instead => "instead",
        }
    }
}

/// A stretch of the chain, as a person lays it out.
#[derive(Debug, Clone, PartialEq)]
pub enum Place {
    /// The plugin in this seat.
    Step(usize),
    /// The whole sound through each lane, and their mean after.
    Alike(Vec<Vec<usize>>),
    /// A part of the sound through each lane, and their sum after. The
    /// first is the seat of what parts it.
    Parted(usize, Vec<Vec<usize>>),
    /// What the plugins before it play into each lane, and their sum
    /// after. The first lane is everything else.
    Outs(Vec<Vec<usize>>),
}

/// Where sound can be taken from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Joint {
    /// What comes into the chain.
    In,
    /// What comes into its sidechain.
    Key,
    /// What the plugin in this seat makes.
    After(usize),
    /// What whatever is in this seat gives for this lane. Of a plugin
    /// that is what it plays apart from the rest of its sound, for the
    /// lanes from one on.
    Lane(usize, usize),
}

/// Some of what went by a joint, `back` samples ago.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tap {
    pub from: Joint,
    pub back: usize,
    pub gain: f32,
}

/// One seat to run, and what goes into it.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub seat: usize,
    pub takes: Vec<Tap>,
    /// What goes into its sidechain, at the same moment of the song.
    pub keys: Vec<Tap>,
    /// Whose notes it hears.
    pub hears: Vec<Source>,
}

/// How whoever is in a seat stands, for a plan to be made round it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Seated {
    /// How late it is, in samples. `None` where nobody sits: the sound
    /// goes by.
    pub late: Option<usize>,
    /// How late, at the least, the sound is to be when it comes to it.
    /// A plugin that is playing is kept to what it had, or it would
    /// hear a stretch of the song twice, or not at all.
    pub no_sooner: usize,
    /// What its sidechain hears, if it has one: what comes in, or what
    /// comes after someone who runs before it.
    pub key: Option<Joint>,
    /// What those after it hear of the notes it plays.
    pub gives: Gives,
    /// For how many lanes, from one on, it keeps what it plays apart.
    /// All of them and the rest of it are what it makes.
    pub apart: usize,
}

/// Every seat with nobody in it.
pub const NOBODY: [Seated; SEATS] = [Seated {
    late: None,
    no_sooner: 0,
    key: None,
    gives: Gives::Nothing,
    apart: 0,
}; SEATS];

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Each after everything it takes from.
    pub nodes: Vec<Node>,
    /// What goes out.
    pub gives: Vec<Tap>,
    /// How late that is.
    pub late: usize,
    /// How late the sound is when it comes to each seat.
    pub arrives: [usize; SEATS],
}

// One of the sounds that make up the sound at some point of the chain.
#[derive(Clone, Copy)]
struct Road {
    from: Joint,
    late: usize,
    gain: f64,
    // The lane of a split by output that it is for, or nought.
    to: usize,
}

impl Road {
    fn new(from: Joint, late: usize) -> Self {
        Self {
            from,
            late,
            gain: 1.0,
            to: 0,
        }
    }
}

// Which roads go to a lane of the next split by output, which has as
// many as `ahead`. They go straight there, past whatever is between.
fn passes(ahead: usize) -> impl Fn(&Road) -> bool {
    move |road| (1..ahead).contains(&road.to)
}

// All that `seat` makes, which is `late`.
fn made(seat: usize, apart: usize, late: usize) -> Vec<Road> {
    let whole = std::iter::once(Road::new(Joint::After(seat), late));
    let lane = |to: usize| Road {
        to,
        ..Road::new(Joint::Lane(seat, to), late)
    };
    whole.chain((1..=apart).map(lane)).collect()
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            gives: Vec::new(),
            late: 0,
            arrives: [0; SEATS],
        }
    }
}

impl Plan {
    /// The plan for `places`, no less late than `told`, which is what
    /// the host has been told.
    pub fn of(places: &[Place], seated: &[Seated; SEATS], told: usize) -> Self {
        let mut plan = Self::default();
        let mut roads = vec![Road::new(Joint::In, 0)];
        let mut notes = vec![Source::Host];
        for (nth, place) in places.iter().enumerate() {
            // How many lanes the next split by output has.
            let ahead = places[nth + 1..].iter().find_map(|place| match place {
                Place::Outs(lanes) => Some(lanes.len()),
                _ => None,
            });
            let ahead = ahead.unwrap_or(0);
            let within = (seated, ahead);
            match place {
                Place::Step(seat) => plan.step(*seat, within, &mut roads, &mut notes),
                Place::Alike(lanes) | Place::Parted(_, lanes) | Place::Outs(lanes)
                    if lanes.is_empty() => {}
                Place::Parted(seat, lanes) => {
                    let (by, goes): (Vec<Road>, _) = roads.iter().partition(|r| passes(ahead)(r));
                    let Some(at) = plan.run(*seat, seated, &goes, &[]) else {
                        continue;
                    };
                    let lane = |lane| vec![Road::new(Joint::Lane(*seat, lane), at)];
                    let before = (0..lanes.len()).map(lane).collect();
                    roads = plan.lanes(lanes, before, 1.0, within, &mut notes);
                    roads.extend(by);
                }
                Place::Outs(lanes) => {
                    let mut before = vec![Vec::new(); lanes.len()];
                    for road in roads {
                        let lane = if road.to < lanes.len() { road.to } else { 0 };
                        before[lane].push(Road { to: 0, ..road });
                    }
                    roads = plan.lanes(lanes, before, 1.0, within, &mut notes);
                }
                Place::Alike(lanes) => {
                    // Each lane hears all of it, as loud as it is: what
                    // is in them may well care.
                    let share = 1.0 / lanes.len() as f64;
                    let before = vec![roads.clone(); lanes.len()];
                    roads = plan.lanes(lanes, before, share, within, &mut notes);
                }
            }
        }
        plan.late = latest(&roads).max(told);
        plan.gives = taps(&roads, plan.late);
        plan
    }

    // Each lane from what comes into it, and `share` of all of them
    // together. Every lane hears the same notes, and whoever comes after
    // what comes out of any.
    fn lanes(
        &mut self,
        lanes: &[Vec<usize>],
        before: Vec<Vec<Road>>,
        share: f64,
        within: (&[Seated; SEATS], usize),
        notes: &mut Vec<Source>,
    ) -> Vec<Road> {
        let mut roads = Vec::new();
        let all = std::mem::take(notes);
        for (lane, mut road) in lanes.iter().zip(before) {
            let mut heard = all.clone();
            for seat in lane {
                self.step(*seat, within, &mut road, &mut heard);
            }
            heard.into_iter().for_each(|from| add(notes, from));
            for road in road {
                let gain = road.gain * share;
                join(&mut roads, Road { gain, ..road });
            }
        }
        roads
    }

    // Has whoever is in `seat` run on what comes by `roads`. How late
    // what it makes is, or `None` where nobody is there.
    fn run(
        &mut self,
        seat: usize,
        seated: &[Seated; SEATS],
        roads: &[Road],
        notes: &[Source],
    ) -> Option<usize> {
        let Seated {
            late,
            no_sooner,
            key,
            ..
        } = *seated.get(seat)?;
        let late = late?;
        let key = key.and_then(|from| match from {
            Joint::In | Joint::Key => Some(vec![Road::new(from, 0)]),
            Joint::After(other) | Joint::Lane(other, _) => {
                self.nodes.iter().find(|node| node.seat == other)?;
                let late = self.arrives[other] + seated[other].late?;
                Some(match from {
                    Joint::After(_) => made(other, seated[other].apart, late),
                    _ => vec![Road::new(from, late)],
                })
            }
        });
        let key = key.unwrap_or_default();
        let at = latest(roads).max(latest(&key)).max(no_sooner);
        self.nodes.push(Node {
            seat,
            takes: taps(roads, at),
            keys: taps(&key, at),
            hears: notes.to_vec(),
        });
        self.arrives[seat] = at;
        Some(at + late)
    }

    fn step(
        &mut self,
        seat: usize,
        (seated, ahead): (&[Seated; SEATS], usize),
        roads: &mut Vec<Road>,
        notes: &mut Vec<Source>,
    ) {
        let (by, goes): (Vec<Road>, Vec<Road>) = roads.iter().partition(|r| passes(ahead)(r));
        if let Some(late) = self.run(seat, seated, &goes, notes) {
            match seated[seat].gives {
                Gives::Nothing => (),
                Gives::Too => add(notes, Source::Seat(seat)),
                Gives::Instead => *notes = vec![Source::Seat(seat)],
            }
            *roads = by;
            roads.extend(made(seat, seated[seat].apart, late));
        }
    }

    /// The same, but with what comes out of `seat` to be heard, and
    /// nothing after it: whoever sits there stands as `there`.
    pub fn alone(&self, seat: usize, there: &Seated) -> Self {
        let mut plan = self.clone();
        if self.nodes.iter().any(|node| node.seat == seat)
            && let Some(late) = there.late
        {
            let late = self.arrives[seat] + late;
            plan.gives = taps(&made(seat, there.apart, late), self.late);
        }
        plan
    }

    /// Whether the same plugins run in the same order in both: only
    /// then can one be faded to the other.
    pub fn runs_as(&self, other: &Self) -> bool {
        let seats = |plan: &Self| plan.nodes.iter().map(|n| n.seat).collect::<Vec<_>>();
        seats(self) == seats(other)
    }

    /// The furthest back it reads anywhere.
    pub fn reach(&self) -> usize {
        let all = self.nodes.iter();
        let all = all.flat_map(|node| node.takes.iter().chain(&node.keys));
        all.chain(&self.gives).map(|t| t.back).max().unwrap_or(0)
    }
}

// Lanes that nothing is in carry the same sound: it is taken once, for
// all of them, so there are never more roads than joints.
fn join(roads: &mut Vec<Road>, road: Road) {
    let same = |r: &&mut Road| (r.from, r.late, r.to) == (road.from, road.late, road.to);
    match roads.iter_mut().find(same) {
        Some(known) => known.gain += road.gain,
        None => roads.push(road),
    }
}

// Where there are more than one plugin hears, the first to have been
// added goes: it is the furthest from whoever is next.
fn add(notes: &mut Vec<Source>, from: Source) {
    if notes.contains(&from) {
        return;
    }
    if notes.len() == SOURCES {
        notes.remove(usize::from(notes[0] == Source::Host));
    }
    notes.push(from);
}

fn latest(roads: &[Road]) -> usize {
    roads.iter().map(|road| road.late).max().unwrap_or(0)
}

fn taps(roads: &[Road], at: usize) -> Vec<Tap> {
    let tap = |road: &Road| Tap {
        from: road.from,
        back: at - road.late,
        gain: road.gain as f32,
    };
    roads.iter().map(tap).collect()
}
