//! What the host asked of the plugin that is looked at, in words, and
//! what is worth knowing in it (`kit::Record`).

use crate::found::Found;
use kit::{Call, Called, Record};
use serde_json::{Value, json};

// The most a page is told of: a list longer than that is not read.
const MOST: usize = 120;

// A call the host's own thread waits this long for is felt.
const LONG_MS: f64 = 400.0;

fn many(n: f64, one: &str) -> String {
    match n {
        1.0 => format!("1 {one}"),
        n => format!("{n:.0} {one}s"),
    }
}

fn khz(rate: f64) -> String {
    let said = format!("{:.1}", rate / 1000.0);
    format!("{} kHz", said.trim_end_matches(".0"))
}

fn kind(mode: f64) -> &'static str {
    match mode as i64 {
        1 => "to play ahead of time",
        2 => "to write a file",
        _ => "to play",
    }
}

/// One call as a person would say it.
pub fn words(called: &Called) -> String {
    let [a, b, c, d] = called.numbers;
    let on = a != 0.0;
    let which = |yes: &str, no: &str| if on { yes } else { no }.to_string();
    match called.call {
        Call::Begin if called.shown => "Made its editor's half ready".into(),
        Call::Begin => "Made it ready".into(),
        Call::End if called.shown => "Let go of its editor's half".into(),
        Call::End => "Let go of it".into(),
        Call::Connect => "Introduced its two halves".into(),
        Call::Disconnect => "Parted its two halves".into(),
        Call::Arrange => format!("Gave it {} and {}", many(a, "input"), many(b, "output")),
        Call::Bus => {
            let what = if a == 0.0 { "sound" } else { "notes" };
            let way = if b == 0.0 { "in" } else { "out" };
            let on = if d != 0.0 { "on" } else { "off" };
            format!("Turned {what} {way} {} {on}", c as i64 + 1)
        }
        Call::Setup => format!(
            "Set it up {} at {}, up to {b:.0} samples at once",
            kind(c),
            khz(a)
        ),
        Call::Active => which("Switched it on", "Switched it off"),
        Call::Processing => which("Started the sound", "Stopped the sound"),
        Call::Reset => "Had it forget what it heard".into(),
        Call::Render => which("Said a file is to be written", "Said it is to play"),
        Call::Blocks if b == c => format!("Played {} of {b:.0}", many(a, "block")),
        Call::Blocks => format!("Played {} of {b:.0} to {c:.0}", many(a, "block")),
        Call::Flush => "Sent settings with no sound".into(),
        Call::Save if b != 0.0 => format!("Saved a preset of it, {}", many(a, "byte")),
        Call::Save => format!("Saved it, {}", many(a, "byte")),
        Call::Load => format!("Opened what was saved, {}", many(a, "byte")),
        Call::LoadShown => "Told its editor what was opened".into(),
        Call::Latency => format!("Heard it is {} late", many(a, "sample")),
        Call::Editor => "Asked for its editor".into(),
        Call::Attached => "Showed its editor".into(),
        Call::Removed => "Shut its editor".into(),
        Call::Size => format!("Made its editor {a:.0} by {b:.0}"),
    }
}

/// What a page is told: the latest first, as the moves are.
pub fn told(record: &Record) -> Value {
    let end = record
        .calls
        .iter()
        .map(|c| c.at + c.took.unwrap_or(0))
        .max();
    let ms = |ns: u64| (ns as f64 / 1e4).round() / 100.0;
    let calls: Vec<Value> = (record.calls.iter().rev())
        .take(MOST)
        .map(|called| {
            let ended = called.at + called.took.unwrap_or(0);
            json!({
                "said": words(called),
                // Before the last thing that is known of.
                "ago_ms": ms(end.unwrap_or(0).saturating_sub(ended)),
                "took_ms": called.took.map(ms),
                "blocks": called.call == Call::Blocks,
                "thread": called.thread,
            })
        })
        .collect();
    json!({
        "host": record.host, "format": record.format, "lost": record.lost, "calls": calls,
    })
}

/// What is worth knowing in it. None of it is the plugin's own fault
/// for sure, so none is said to be wrong.
pub fn found(record: &Record) -> Vec<Found> {
    let mut out = Vec::new();
    let mut say = |kind, said: String| {
        out.push(Found {
            kind,
            wrong: false,
            said,
        });
    };
    let calls = &record.calls;
    let over = |called: &Called| called.at + called.took.unwrap_or(0);
    let during = calls.iter().any(|blocks| {
        let inside = |other: &&Called| {
            let long = matches!(other.call, Call::Setup | Call::Load);
            long && other.thread != blocks.thread && blocks.at > other.at && blocks.at < over(other)
        };
        blocks.call == Call::Blocks && calls.iter().any(|other| inside(&other))
    });
    if during {
        say(
            "sound-while-set-up",
            "The host asked for sound while it was still being set up".into(),
        );
    }
    let mut promised = f64::INFINITY;
    let mut longest = 0.0f64;
    for called in calls {
        match called.call {
            Call::Setup => promised = called.numbers[1],
            Call::Blocks if called.numbers[2] > promised => {
                longest = longest.max(called.numbers[2]);
            }
            _ => {}
        }
    }
    if longest > 0.0 {
        say(
            "block-over-promise",
            format!("The host sent {longest:.0} samples at once, more than it said it would"),
        );
    }
    let waited = |called: &&Called| called.call != Call::Blocks;
    let slowest = calls.iter().filter(waited).max_by_key(|c| c.took);
    if let Some(called) = slowest
        && let ms = called.took.unwrap_or(0) as f64 / 1e6
        && ms >= LONG_MS
    {
        let what = match called.call {
            Call::Setup => "to be set up",
            Call::Load => "to open what was saved",
            Call::Save => "to be saved",
            Call::Attached | Call::Editor => "to show its editor",
            _ => "once",
        };
        say(
            "slow-call",
            format!("The host waited {:.1} s for it {what}", ms / 1000.0),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(lines: &str) -> Record {
        Record::read(&format!("{}\n{lines}", kit::record::SCHEMA)).expect("a record")
    }

    #[test]
    fn a_call_is_said_as_a_person_would() {
        for (line, want) in [
            (
                "setup\t\t\t\t\t44100\t512\t2",
                "Set it up to write a file at 44.1 kHz, up to 512 samples at once",
            ),
            (
                "setup\t\t\t\t\t48000\t64",
                "Set it up to play at 48 kHz, up to 64 samples at once",
            ),
            ("blocks\t\t\t\t\t1\t64\t64", "Played 1 block of 64"),
            ("blocks\t\t\t\t\t900\t1\t64", "Played 900 blocks of 1 to 64"),
            ("active\t\t\t\t\t0", "Switched it off"),
            ("bus\t\t\t\t\t0\t0\t1\t0", "Turned sound in 2 off"),
            ("latency\t\t\t\t\t1", "Heard it is 1 sample late"),
            ("begin\teditor", "Made its editor's half ready"),
        ] {
            assert_eq!(words(&record(line).calls[0]), want);
        }
    }

    #[test]
    fn every_call_has_words_of_its_own() {
        let mut all: Vec<String> = (Call::ALL.iter())
            .map(|call| words(&record(call.word()).calls[0]))
            .collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), Call::ALL.len());
    }

    #[test]
    fn what_a_host_does_that_is_worth_knowing_is_found() {
        let kinds = |lines: &str| -> Vec<&str> {
            found(&record(lines)).iter().map(|one| one.kind).collect()
        };
        let plain = "setup\tsound\t0\t9000\t1\t48000\t64\nblocks\tsound\t9001\t5\t2\t4\t64\t64";
        assert_eq!(kinds(plain), [""; 0]);
        let early = "setup\tsound\t0\t9000\t1\t48000\t64\nblocks\tsound\t500\t5\t2\t4\t64\t64";
        assert_eq!(kinds(early), ["sound-while-set-up"]);
        let long = "setup\tsound\t0\t9\t1\t48000\t64\nblocks\tsound\t20\t5\t2\t4\t64\t128";
        assert_eq!(kinds(long), ["block-over-promise"]);
        let slow = "load\tsound\t0\t900000\t1\t596";
        assert_eq!(kinds(slow), ["slow-call"]);
        assert_eq!(
            found(&record(slow))[0].said,
            "The host waited 0.9 s for it to open what was saved"
        );
        // A run of blocks is as long as the music is.
        assert_eq!(kinds("blocks\tsound\t0\t9000000\t1\t900\t64\t64"), [""; 0]);
    }

    #[test]
    fn a_page_has_the_latest_first() {
        let said = told(&record(
            "begin\tsound\t0\t10\t1\nsetup\tsound\t2000\t1000\t1\t48000\t64",
        ));
        let calls = said["calls"].as_array().unwrap();
        assert_eq!(
            calls[0]["said"],
            "Set it up to play at 48 kHz, up to 64 samples at once"
        );
        assert_eq!(calls[0]["ago_ms"], 0.0);
        assert_eq!(calls[1]["ago_ms"], 2.99);
        assert_eq!(calls[0]["took_ms"], 1.0);
    }
}
