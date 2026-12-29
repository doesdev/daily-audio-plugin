//! The last of a sound, a left and a right, kept for longer than who
//! wrote it keeps it: each time only what is new is read and put after
//! the rest.

#[derive(Default)]
pub(crate) struct Lasting {
    pub(crate) sound: [Vec<f32>; 2],
    // How much there had been when it was last read.
    at: Option<u64>,
}

impl Lasting {
    /// Goes on to when `head` samples have been written, and keeps the
    /// last `keep`. `most` is as much as can still be read, and `read`
    /// puts the last so many up to `head` in what it is given, or says
    /// they are not there. Where more has gone by than can be read, or
    /// what is counted has begun again, it starts from what there is.
    pub(crate) fn more(
        &mut self,
        head: u64,
        keep: usize,
        most: usize,
        read: impl FnOnce(usize, &mut [Vec<f32>; 2]) -> bool,
    ) {
        let new = self.at.and_then(|at| head.checked_sub(at));
        let new = new.filter(|new| *new <= most as u64);
        let mut came = <[Vec<f32>; 2]>::default();
        let wanted = new.unwrap_or((most as u64).min(head)) as usize;
        if wanted > 0 && !read(wanted, &mut came) {
            // Still owed, the next time.
            return;
        }
        if new.is_none() {
            self.sound.iter_mut().for_each(Vec::clear);
        }
        for (sound, came) in self.sound.iter_mut().zip(&came) {
            sound.extend_from_slice(&came[came.len().saturating_sub(wanted)..]);
            let over = sound.len().saturating_sub(keep);
            sound.drain(..over);
        }
        self.at = Some(head);
    }

    /// The last `n`, or as many as there are.
    pub(crate) fn last(&self, n: usize) -> [&[f32]; 2] {
        [0, 1].map(|k| {
            let sound = &self.sound[k];
            &sound[sound.len().saturating_sub(n)..]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_read_a_little_at_a_time_is_the_sound_whole_however_much_came_between() {
        let mut lasting = Lasting::default();
        // Every sample is its own count.
        let reads = |head: u64| {
            move |n: usize, into: &mut [Vec<f32>; 2]| {
                *into =
                    [1.0, -1.0].map(|by| (head - n as u64..head).map(|i| i as f32 * by).collect());
                true
            }
        };
        // Some, more, none, more than can be read at once, and begun again.
        for (head, first) in [(50, 0), (90, 0), (90, 0), (300, 50), (900, 800), (40, 0)] {
            lasting.more(head, 250, 100, reads(head));
            let want: Vec<f32> = (first.max(head.saturating_sub(250))..head)
                .map(|i| i as f32)
                .collect();
            // 90 to 300 is more than can be read, and is begun anew.
            let want = if head == 300 {
                &want[want.len() - 100..]
            } else {
                &want[..]
            };
            assert_eq!(lasting.sound[0], want, "{head}");
            assert_eq!(lasting.sound[1].last(), Some(&-(head as f32 - 1.0)));
        }
        // Read over as it was read: what there was stands, and what is
        // owed comes the next time.
        lasting.more(60, 250, 100, |_, _| false);
        assert_eq!(lasting.sound[0].len(), 40);
        lasting.more(70, 250, 100, reads(70));
        assert_eq!(
            lasting.sound[0],
            (0..70).map(|i| i as f32).collect::<Vec<_>>()
        );
        assert_eq!(lasting.last(3)[0], [67.0, 68.0, 69.0]);
    }
}
