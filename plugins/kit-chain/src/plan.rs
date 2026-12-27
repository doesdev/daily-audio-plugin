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
pub const LANES: usize = 4;
/// The most splits a chain has.
pub const SPLITS: usize = 4;
/// Where a plugin may sit, or what parts the sound for a split: a seat
/// for each, and as many again for the understudies that play while
/// steps change places.
pub const SEATS: usize = 2 * (STEPS + SPLITS);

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
    /// What whatever is in this seat gives for this lane.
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
}

/// Every seat with nobody in it.
pub const NOBODY: [Seated; SEATS] = [Seated {
    late: None,
    no_sooner: 0,
    key: None,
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
        let mut roads = vec![Road {
            from: Joint::In,
            late: 0,
            gain: 1.0,
        }];
        for place in places {
            match place {
                Place::Step(seat) => plan.step(*seat, seated, &mut roads),
                Place::Alike(lanes) if lanes.is_empty() => (),
                Place::Parted(_, lanes) if lanes.is_empty() => (),
                Place::Parted(seat, lanes) => {
                    let Some(at) = plan.run(*seat, seated, &roads) else {
                        continue;
                    };
                    let before = (0..lanes.len()).map(|lane| {
                        vec![Road {
                            from: Joint::Lane(*seat, lane),
                            late: at,
                            gain: 1.0,
                        }]
                    });
                    roads = plan.lanes(lanes, before.collect(), 1.0, seated);
                }
                Place::Alike(lanes) => {
                    // Each lane hears all of it, as loud as it is: what
                    // is in them may well care.
                    let share = 1.0 / lanes.len() as f64;
                    let before = vec![roads.clone(); lanes.len()];
                    roads = plan.lanes(lanes, before, share, seated);
                }
            }
        }
        plan.late = latest(&roads).max(told);
        plan.gives = taps(&roads, plan.late);
        plan
    }

    // Each lane from what comes into it, and `share` of all of them
    // together.
    fn lanes(
        &mut self,
        lanes: &[Vec<usize>],
        before: Vec<Vec<Road>>,
        share: f64,
        seated: &[Seated; SEATS],
    ) -> Vec<Road> {
        let mut roads = Vec::new();
        for (lane, mut within) in lanes.iter().zip(before) {
            for seat in lane {
                self.step(*seat, seated, &mut within);
            }
            for road in within {
                let gain = road.gain * share;
                join(&mut roads, Road { gain, ..road });
            }
        }
        roads
    }

    // Has whoever is in `seat` run on what comes by `roads`. How late
    // what it makes is, or `None` where nobody is there.
    fn run(&mut self, seat: usize, seated: &[Seated; SEATS], roads: &[Road]) -> Option<usize> {
        let Seated {
            late,
            no_sooner,
            key,
        } = *seated.get(seat)?;
        let late = late?;
        let key = key.and_then(|from| {
            let late = match from {
                Joint::In | Joint::Key => 0,
                Joint::After(other) | Joint::Lane(other, _) => {
                    self.nodes.iter().find(|node| node.seat == other)?;
                    self.arrives[other] + seated[other].late?
                }
            };
            let gain = 1.0;
            Some(Road { from, late, gain })
        });
        let key = key.as_slice();
        let at = latest(roads).max(latest(key)).max(no_sooner);
        self.nodes.push(Node {
            seat,
            takes: taps(roads, at),
            keys: taps(key, at),
        });
        self.arrives[seat] = at;
        Some(at + late)
    }

    fn step(&mut self, seat: usize, seated: &[Seated; SEATS], roads: &mut Vec<Road>) {
        if let Some(late) = self.run(seat, seated, roads) {
            *roads = vec![Road {
                from: Joint::After(seat),
                late,
                gain: 1.0,
            }];
        }
    }

    /// The same, but with what comes out of `seat` to be heard, and
    /// nothing after it: whoever sits there is `late` samples late.
    pub fn alone(&self, seat: usize, late: usize) -> Self {
        let mut plan = self.clone();
        if self.nodes.iter().any(|node| node.seat == seat) {
            plan.gives = vec![Tap {
                from: Joint::After(seat),
                back: self.late - (self.arrives[seat] + late),
                gain: 1.0,
            }];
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
    let same = |r: &&mut Road| r.from == road.from && r.late == road.late;
    match roads.iter_mut().find(same) {
        Some(known) => known.gain += road.gain,
        None => roads.push(road),
    }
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
