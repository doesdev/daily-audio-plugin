//! The methods: which places swap at each change, and the rows they
//! make. Held to ui/ring.js by a test on each side.

/// The fewest and the most places in a row.
pub const LEAST_BELLS: usize = 4;
pub const MOST_BELLS: usize = 8;
/// The longest course of any method on any number of places: Plain
/// Bob on eight.
pub const LONGEST_COURSE: usize = 2 * MOST_BELLS * (MOST_BELLS - 1);

// Method's choices.
pub const HUNT: usize = 0;
pub const BOB: usize = 1;
pub const HELD: usize = 2;

/// How many changes before the method comes back round.
pub fn course(method: usize, bells: usize) -> usize {
    match method {
        HUNT => 2 * bells,
        // Each lead is a plain hunt cut short by one change, which
        // moves the rest on by one: as many leads as bells after the
        // first.
        BOB => 2 * bells * (bells - 1),
        _ => 1,
    }
}

/// Where the swaps of change `j` of the course begin: 0 swaps the
/// first two places and every pair after, 1 keeps the first and swaps
/// from the second, 2 keeps the first two. None swaps nothing.
pub fn change(method: usize, bells: usize, j: usize) -> Option<usize> {
    match method {
        HUNT => Some(j % 2),
        BOB => {
            let lead = 2 * bells;
            let k = j % lead;
            // At the lead's end the second place is made, not the
            // last: that is the whole of Plain Bob.
            Some(if k == lead - 1 { 2 } else { k % 2 })
        }
        _ => None,
    }
}

/// The place whose sound comes to `place` at a change whose swaps
/// begin at `from`.
pub fn came_from(from: Option<usize>, bells: usize, place: usize) -> usize {
    match from {
        Some(from) if place >= from => {
            if (place - from).is_multiple_of(2) {
                if place + 1 < bells { place + 1 } else { place }
            } else {
                place - 1
            }
        }
        _ => place,
    }
}

/// Row `r` of the course, from rounds at 0: which of the places as
/// played sounds at each place now.
pub fn row(method: usize, bells: usize, r: usize) -> [usize; MOST_BELLS] {
    let mut now: [usize; MOST_BELLS] = std::array::from_fn(|k| k);
    let bells = bells.clamp(LEAST_BELLS, MOST_BELLS);
    for j in 0..r % course(method, bells) {
        let from = change(method, bells, j);
        let before = now;
        for (place, bell) in now.iter_mut().enumerate().take(bells) {
            *bell = before[came_from(from, bells, place)];
        }
    }
    now
}
