//! Where each setting of a held VST3 is, as its audio half last knew.
//!
//! The format has two halves that never speak: what the audio half is
//! told, or says it has moved, reaches the half with the words in it
//! only when the host carries it there. It is left here by one thread
//! and carried by the other, and neither waits.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

struct Row {
    id: u32,
    // Whether a host may move it. A meter is one it may not.
    movable: bool,
    at: AtomicU64,
    news: AtomicBool,
}

#[derive(Default)]
pub struct Values {
    // By id.
    rows: Box<[Row]>,
    news: AtomicBool,
}

// What a value may come back as from a plugin that keeps singles.
const SAME: f64 = 1e-6;

impl Values {
    /// Of settings as (id, whether it may be moved, where it is).
    pub fn new(all: impl Iterator<Item = (u32, bool, f64)>) -> Self {
        let mut rows: Vec<Row> = all
            .map(|(id, movable, at)| Row {
                id,
                movable,
                at: AtomicU64::new(at.to_bits()),
                news: AtomicBool::new(false),
            })
            .collect();
        rows.sort_by_key(|row| row.id);
        Self {
            rows: rows.into(),
            news: AtomicBool::new(false),
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    fn row(&self, id: u32) -> Option<&Row> {
        let at = self.rows.binary_search_by_key(&id, |row| row.id).ok()?;
        self.rows.get(at)
    }

    /// Where one now is, for the other half to be told of. Whether it
    /// has moved, and is one that a person could have.
    pub fn put(&self, id: u32, value: f64) -> bool {
        let Some(row) = self.row(id) else {
            return false;
        };
        let was = f64::from_bits(row.at.swap(value.to_bits(), Ordering::Relaxed));
        // Not equal rather than apart, so that what is not a number is
        // never news for ever.
        let moved = (was - value).abs() > SAME;
        if moved {
            row.news.store(true, Ordering::Release);
            self.news.store(true, Ordering::Release);
        }
        moved && row.movable
    }

    /// The same of what the other half said itself, and so knows.
    pub fn heard(&self, id: u32, value: f64) {
        if let Some(row) = self.row(id) {
            row.at.store(value.to_bits(), Ordering::Relaxed);
        }
    }

    /// Everything the other half has not been told.
    pub fn news(&self, mut tell: impl FnMut(u32, f64)) {
        if !self.news.swap(false, Ordering::AcqRel) {
            return;
        }
        for row in &self.rows {
            if row.news.swap(false, Ordering::AcqRel) {
                tell(row.id, f64::from_bits(row.at.load(Ordering::Relaxed)));
            }
        }
    }
}
