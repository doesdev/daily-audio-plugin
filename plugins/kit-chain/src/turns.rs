//! Going from one arrangement to another while the music plays.
//!
//! The audio thread can fade from one plan to the next without a jump
//! as long as whoever is heard stays where they are and hears the same
//! moment of the song. So an edit is made in turns, each of which
//! leaves that so: whoever is new comes in unheard and is faded to;
//! whoever leaves is faded from and then goes.
//!
//! One that has to change places cannot do it while it is heard. Its
//! understudy, a copy of it, takes the new place first and is faded
//! to. The real one then goes to its place unheard, gets used to what
//! it hears there, and is faded back to, since it is the one with a
//! person's hands on it. Where there is no understudy, the sound goes
//! down for the moment it takes, and comes back.

use crate::plan::{Gives, Joint, Node, Place, Plan, SEATS, Seated};

/// One change for the audio thread, and how long to leave it be.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    pub plan: Plan,
    /// Who takes a seat with it, and who is out of theirs after it.
    pub comes: Vec<usize>,
    pub goes: Vec<usize>,
    /// How many samples are to go by, once it is made, before the next.
    pub then: usize,
}

/// How long is left for things to settle, in samples.
#[derive(Debug, Clone, Copy)]
pub struct Waits {
    /// For whoever comes in, beyond how late the chain is.
    pub enter: usize,
    /// For the real one to get used to its new place.
    pub settle: usize,
}

// How whoever is in each seat stands, as `Edit::of` is told of them.
type They<'a> = (
    &'a [Option<usize>; SEATS],
    &'a [Option<Joint>; SEATS],
    &'a [Gives; SEATS],
    &'a [usize; SEATS],
);

/// An edit worked out as far as who has to change places.
pub struct Edit<'a> {
    now: &'a Plan,
    places: &'a [Place],
    lates: &'a [Option<usize>; SEATS],
    keys: &'a [Option<Joint>; SEATS],
    gives: &'a [Gives; SEATS],
    apart: &'a [usize; SEATS],
    want: Plan,
    /// The seats of those who would hear another moment of the song,
    /// or run before one they ran after. Each wants an understudy.
    pub moved: Vec<usize>,
}

fn seats(plan: &Plan) -> Vec<usize> {
    plan.nodes.iter().map(|node| node.seat).collect()
}

fn node(plan: &Plan, seat: usize) -> Option<&Node> {
    plan.nodes.iter().find(|node| node.seat == seat)
}

// The most of `a` that are in the same order in `b`. Two who change
// places leave a choice of whom to keep: the one who ran first, or the
// one who now does.
fn in_order(a: &[usize], b: &[usize], first: bool) -> Vec<usize> {
    let mut most = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, x) in a.iter().enumerate().rev() {
        for (k, y) in b.iter().enumerate().rev() {
            most[i][k] = match x == y {
                true => most[i + 1][k + 1] + 1,
                false => most[i + 1][k].max(most[i][k + 1]),
            };
        }
    }
    let (mut i, mut k, mut kept) = (0, 0, Vec::new());
    while i < a.len() && k < b.len() {
        if a[i] == b[k] {
            kept.push(a[i]);
            (i, k) = (i + 1, k + 1);
        } else {
            let (skip_a, skip_b) = (most[i + 1][k], most[i][k + 1]);
            match skip_a > skip_b || (skip_a == skip_b && !first) {
                true => i += 1,
                false => k += 1,
            }
        }
    }
    kept
}

// Everyone of both, each after all it takes from in either. Whoever is
// in both, in the same order, takes what they take in `heard`.
fn both(first: &Plan, second: &Plan, heard: &Plan) -> Plan {
    let shared = in_order(&seats(first), &seats(second), true);
    let (mut a, mut b) = (first.nodes.iter(), second.nodes.iter());
    let mut nodes: Vec<Node> = Vec::new();
    for seat in &shared {
        nodes.extend(a.by_ref().take_while(|n| n.seat != *seat).cloned());
        nodes.extend(b.by_ref().take_while(|n| n.seat != *seat).cloned());
        nodes.extend(node(heard, *seat).cloned());
    }
    nodes.extend(a.cloned());
    nodes.extend(b.cloned());
    Plan {
        nodes,
        ..heard.clone()
    }
}

impl<'a> Edit<'a> {
    /// To `places`, from what is `now` being played. `lates` is how late
    /// whoever is in each seat is, `keys` what their sidechains hear,
    /// `gives` what is heard of the notes they play and `apart` for how
    /// many lanes they play apart. Of the ways to keep people in their
    /// places it is the one that has the fewest change them.
    pub fn of(
        now: &'a Plan,
        places: &'a [Place],
        lates: &'a [Option<usize>; SEATS],
        keys: &'a [Option<Joint>; SEATS],
        gives: &'a [Gives; SEATS],
        apart: &'a [usize; SEATS],
    ) -> Self {
        let they = (lates, keys, gives, apart);
        let ways = [true, false].map(|first| Self::keeping(now, places, they, first));
        let [one, other] = ways;
        match other.moved.len() < one.moved.len() {
            true => other,
            false => one,
        }
    }

    fn keeping(
        now: &'a Plan,
        places: &'a [Place],
        (lates, keys, gives, apart): They<'a>,
        first: bool,
    ) -> Self {
        let plan = |held: &dyn Fn(usize) -> bool| {
            let seated = std::array::from_fn(|seat| Seated {
                late: lates[seat],
                no_sooner: match held(seat) {
                    true => now.arrives[seat],
                    false => 0,
                },
                key: keys[seat],
                gives: gives[seat],
                apart: apart[seat],
            });
            Plan::of(places, &seated, now.late)
        };
        let here = seats(now);
        let mut want = plan(&|seat| here.contains(&seat));
        let stay = in_order(&here, &seats(&want), first);
        let both = |seat: &usize| here.contains(seat);
        let mut moved: Vec<usize> = seats(&want).into_iter().filter(both).collect();
        moved.retain(|seat| !stay.contains(seat));
        // Held to when they hear the song now, the whole may be later
        // than the host was told. It need not be, if they are let go.
        if want.late > now.late {
            moved = seats(&want).into_iter().filter(both).collect();
        }
        loop {
            want = plan(&|seat| here.contains(&seat) && !moved.contains(&seat));
            let shifts = |seat: &usize| {
                both(seat) && !moved.contains(seat) && want.arrives[*seat] != now.arrives[*seat]
            };
            let more: Vec<usize> = seats(&want).into_iter().filter(shifts).collect();
            if more.is_empty() {
                break;
            }
            moved.extend(more);
        }
        // Let go for nothing: they hear what they heard.
        if want.late <= now.late {
            moved.retain(|seat| !stay.contains(seat) || want.arrives[*seat] != now.arrives[*seat]);
        }
        Self {
            now,
            places,
            lates,
            keys,
            gives,
            apart,
            want,
            moved,
        }
    }

    /// How late the chain is after it.
    pub fn late(&self) -> usize {
        self.want.late
    }

    /// The plan with each of `stand_ins` in place of the one they stand
    /// in for: the seat of the one, and of the other.
    fn with(&self, stand_ins: &[(usize, usize)]) -> Plan {
        let who = |seat: usize| {
            let theirs = stand_ins.iter().find(|(real, _)| *real == seat);
            theirs.map_or(seat, |(_, other)| *other)
        };
        let lanes = |lanes: &Vec<Vec<usize>>| -> Vec<Vec<usize>> {
            let lane = |lane: &Vec<usize>| lane.iter().map(|seat| who(*seat)).collect();
            lanes.iter().map(lane).collect()
        };
        let places: Vec<Place> = self
            .places
            .iter()
            .map(|place| match place {
                Place::Step(seat) => Place::Step(who(*seat)),
                Place::Alike(all) => Place::Alike(lanes(all)),
                Place::Parted(seat, all) => Place::Parted(who(*seat), lanes(all)),
                Place::Outs(all) => Place::Outs(lanes(all)),
            })
            .collect();
        let mut seated: [Seated; SEATS] = std::array::from_fn(|seat| Seated {
            late: self.lates[seat],
            no_sooner: self.want.arrives[seat],
            key: self.keys[seat].map(|key| match key {
                Joint::After(seat) => Joint::After(who(seat)),
                Joint::Lane(seat, lane) => Joint::Lane(who(seat), lane),
                other => other,
            }),
            gives: self.gives[seat],
            apart: self.apart[seat],
        });
        for (real, other) in stand_ins {
            seated[*other] = seated[*real];
        }
        Plan::of(&places, &seated, self.want.late)
    }

    /// The turns it takes, with `stand_ins` as `(real, understudy)`
    /// seats. Where one who has moved has none, it is made in silence.
    pub fn turns(&self, stand_ins: &[(usize, usize)], waits: Waits) -> Vec<Turn> {
        let (now, want) = (self.now, &self.want);
        let late = want.late.max(now.late);
        let here = seats(now);
        let there = seats(want);
        let leave: Vec<usize> = here
            .iter()
            .copied()
            .filter(|s| !there.contains(s))
            .collect();
        let enter: Vec<usize> = there
            .iter()
            .copied()
            .filter(|s| !here.contains(s))
            .collect();
        let turn = |plan: Plan| Turn {
            plan,
            comes: Vec::new(),
            goes: Vec::new(),
            then: 0,
        };
        let stood_in = |seat: &usize| stand_ins.iter().any(|(real, _)| real == seat);
        if !self.moved.iter().all(stood_in) {
            let silent = |plan: &Plan| Plan {
                gives: Vec::new(),
                ..plan.clone()
            };
            return vec![
                turn(silent(now)),
                Turn {
                    comes: enter,
                    goes: leave,
                    then: late + waits.enter,
                    ..turn(silent(want))
                },
                turn(want.clone()),
            ];
        }
        if self.moved.is_empty() {
            let mut turns = Vec::new();
            if !enter.is_empty() {
                turns.push(Turn {
                    comes: enter,
                    then: late + waits.enter,
                    ..turn(both(now, want, now))
                });
            }
            turns.push(turn(both(now, want, want)));
            if !leave.is_empty() {
                turns.push(Turn {
                    goes: leave,
                    ..turn(want.clone())
                });
            }
            return turns;
        }

        let understudied = self.with(stand_ins);
        let others: Vec<usize> = stand_ins.iter().map(|(_, other)| *other).collect();
        vec![
            Turn {
                comes: enter.iter().chain(&others).copied().collect(),
                then: late + waits.enter,
                ..turn(both(now, &understudied, now))
            },
            turn(both(now, &understudied, &understudied)),
            Turn {
                goes: leave,
                then: late + waits.settle,
                ..turn(both(&understudied, want, &understudied))
            },
            turn(both(&understudied, want, want)),
            Turn {
                goes: others,
                ..turn(want.clone())
            },
        ]
    }
}
