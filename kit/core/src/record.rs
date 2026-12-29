//! What a host asked of an instance, as text: what one that is looked
//! at hands over, what a capture keeps, and what a test runs again
//! (`docs/decisions/0029-what-a-host-asks-of-a-plugin.md`).
//!
//! A line to each call, its parts a tab apart: the call, which half it
//! was asked of, when and how long in microseconds, the thread, and
//! its numbers. It can be read by eye and written by hand.

use crate::calls::{Call, Called, Calls, NUMBERS};
use std::path::{Path, PathBuf};

/// What the first line of one is. Another shape needs another name.
pub const SCHEMA: &str = "dap-host-calls-1";
/// Names a folder in which every instance leaves its record as it goes.
/// It is for us: unset, nothing is ever written.
pub const FOLDER: &str = "DAP_HOST_CALLS";

// How many lines of one are read, whoever wrote it.
const MOST: usize = 4096;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Record {
    /// The host, by the name it gives itself, and nothing if none.
    pub host: String,
    pub format: String,
    pub plugin: String,
    pub version: String,
    /// How many calls came between the first and the latest that are
    /// kept, and are not here.
    pub lost: u64,
    pub calls: Vec<Called>,
}

fn plain(text: &str) -> String {
    text.replace(['\t', '\n', '\r'], " ")
}

impl Record {
    pub fn of(calls: &Calls) -> Self {
        let [plugin, version] = calls.whose();
        let all = calls.all();
        Self {
            host: plain(calls.host().unwrap_or_default()),
            format: calls.format().unwrap_or_default().into(),
            plugin: plain(plugin),
            version: plain(version),
            lost: calls.count().saturating_sub(all.len() as u64),
            calls: all,
        }
    }

    pub fn write(&self) -> String {
        let mut lines = vec![
            SCHEMA.to_string(),
            format!("host\t{}", self.host),
            format!("format\t{}", self.format),
            format!("plugin\t{}\t{}", self.plugin, self.version),
            format!("lost\t{}", self.lost),
        ];
        lines.extend(self.calls.iter().map(|called| {
            let half = if called.shown { "editor" } else { "sound" };
            let took = called.took.map_or("-".into(), |ns| (ns / 1000).to_string());
            let mut parts = vec![
                called.call.word().to_string(),
                half.into(),
                (called.at / 1000).to_string(),
                took,
                called.thread.to_string(),
            ];
            // Those after the last that says anything are left off.
            let said = called.numbers.iter().rposition(|n| *n != 0.0);
            let numbers = &called.numbers[..said.map_or(0, |at| at + 1)];
            parts.extend(numbers.iter().map(f64::to_string));
            parts.join("\t")
        }));
        lines.push(String::new());
        lines.join("\n")
    }

    /// Reads one, whoever wrote it. A line it does not know is left
    /// out, as one from a newer build would be; a text that is no
    /// record at all is nothing.
    pub fn read(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()?.trim() != SCHEMA {
            return None;
        }
        let mut out = Self::default();
        for text in lines.take(MOST) {
            let parts: Vec<&str> = text.split('\t').collect();
            let part = |at: usize| parts.get(at).map_or("", |part| part.trim());
            match part(0) {
                "host" => out.host = part(1).into(),
                "format" => out.format = part(1).into(),
                "plugin" => {
                    out.plugin = part(1).into();
                    out.version = part(2).into();
                }
                "lost" => out.lost = part(1).parse().unwrap_or(0),
                word => {
                    let nth = out.calls.len() as u64;
                    out.calls.extend(called(word, nth, part));
                }
            }
        }
        Some(out)
    }
}

fn called<'a>(word: &str, nth: u64, part: impl Fn(usize) -> &'a str) -> Option<Called> {
    let call = *Call::ALL.iter().find(|call| call.word() == word)?;
    let us = |at: usize| part(at).parse::<u64>().ok();
    let number = |at: usize| part(5 + at).parse::<f64>().ok().filter(|n| n.is_finite());
    let numbers: [f64; NUMBERS] = std::array::from_fn(|at| number(at).unwrap_or(0.0));
    Some(Called {
        nth,
        shown: part(1) == "editor",
        call,
        at: us(2).unwrap_or(0).saturating_mul(1000),
        took: us(3).map(|us| us.saturating_mul(1000)),
        thread: part(4).parse().unwrap_or(0),
        numbers,
    })
}

/// Leaves the record of `calls` in `dir`, in a file of its own, and
/// says which.
pub(crate) fn leave(calls: &Calls, dir: &Path) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let record = Record::of(calls);
    let name: String = (record.plugin.chars())
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let pid = std::process::id();
    let named = |n: u32| dir.join(format!("{name}-{pid}-{n}.txt").to_ascii_lowercase());
    let mut last = std::io::ErrorKind::AlreadyExists.into();
    for path in (1..10_000).map(named) {
        // Made, and not looked for first: two may be going at once.
        match std::fs::File::create_new(&path) {
            Ok(mut file) => {
                std::io::Write::write_all(&mut file, record.write().as_bytes())?;
                return Ok(path);
            }
            Err(ex) if ex.kind() == std::io::ErrorKind::AlreadyExists => last = ex,
            Err(ex) => return Err(ex),
        }
    }
    Err(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sort;
    use std::sync::Arc;

    fn calls() -> Calls {
        let calls = Calls::default();
        calls.is_of("Gain\tstage", "0.1.0");
        calls.speaks("VST3");
        calls.is_held_by("A host\n12");
        drop(calls.asked(Call::Begin, &[]));
        drop(calls.asked(Call::Setup, &[44_100.0, 512.0, 2.0]));
        calls.block(512, Sort::Rendering);
        calls
    }

    #[test]
    fn a_record_is_read_back_as_it_was_written() {
        let other = Arc::<Calls>::default();
        drop(other.asked(Call::LoadShown, &[596.0]));
        let calls = calls();
        calls.join(other);
        let _still_going = calls.asked(Call::Save, &[]);
        let record = Record::of(&calls);
        let read = Record::read(&record.write()).expect("a record");
        assert_eq!(read.write(), record.write());
        assert_eq!((&*read.host, &*read.format), ("A host 12", "VST3"));
        assert_eq!((&*read.plugin, &*read.version), ("Gain stage", "0.1.0"));
        let what = |record: &Record| -> Vec<_> {
            let one = |c: &Called| (c.call, c.shown, c.numbers, c.thread, c.took.is_some());
            record.calls.iter().map(one).collect()
        };
        assert_eq!(what(&read), what(&record));
    }

    #[test]
    fn what_is_not_there_any_more_is_counted() {
        let calls = calls();
        (0..1000).for_each(|_| drop(calls.asked(Call::Reset, &[])));
        let record = Record::of(&calls);
        assert_eq!(record.lost + record.calls.len() as u64, 1003);
        assert!(record.lost > 0);
    }

    #[test]
    fn what_somebody_else_wrote_is_read_as_far_as_it_makes_sense() {
        let read = |text: &str| Record::read(&format!("{SCHEMA}\n{text}"));
        assert_eq!(Record::read("anything"), None);
        assert_eq!(Record::read(""), None);
        assert_eq!(read(""), Some(Record::default()));
        // By hand, with only what matters.
        let by_hand = read("setup\t\t\t\t\t48000\t64\nactive\t\t\t\t\t1\n").unwrap();
        assert_eq!(by_hand.calls[0].numbers, [48_000.0, 64.0, 0.0, 0.0]);
        assert_eq!(by_hand.calls[1].call, Call::Active);
        // Not a call, a number that is none, and far too many.
        let odd = read("frobnicate\t1\nsetup\tx\t-4\tq\tz\tNaN\tinf\t7\n").unwrap();
        assert_eq!(odd.calls.len(), 1);
        assert_eq!(odd.calls[0].numbers, [0.0, 0.0, 7.0, 0.0]);
        let many = read(&"reset\n".repeat(3 * MOST)).unwrap();
        assert_eq!(many.calls.len(), MOST);
    }

    #[test]
    fn one_is_left_behind_in_a_file_of_its_own() {
        let dir = std::env::temp_dir().join(format!("dap-calls-{}", std::process::id()));
        let calls = calls();
        let paths = [0, 1].map(|_| leave(&calls, &dir).expect("a file"));
        assert_ne!(paths[0], paths[1]);
        let text = std::fs::read_to_string(&paths[0]).expect("it");
        assert_eq!(text, Record::of(&calls).write());
        std::fs::remove_dir_all(&dir).expect("gone");
    }
}
