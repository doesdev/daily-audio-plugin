//! What a plugin with Learn (`kit::aim`) promises, whichever it is: what
//! is found comes out at the mark or stops short of it, never does more
//! harm than the plugin does as it opens, and the whole of it works from
//! what plays, as a host and a page drive it.

use crate::signals;
use kit::aim::{Found, LIMITER, find, loudest, most_at, told};
use kit::{Desk, Keep, Plugin, Runner, Shared, Spec};
use std::sync::Arc;
use std::time::{Duration, Instant};

const RATE: f32 = 48_000.0;

// How long anything is waited for. What is found is what is promised, not
// how soon: unoptimised, beside other tests on a small machine, finding it
// takes over a minute.
const PATIENCE: Duration = Duration::from_secs(300);

fn place<P: Plugin>(key: &str) -> usize {
    P::PARAMS.iter().position(|param| param.key == key).unwrap()
}

/// What is found for the made mix, both sides the same, with the ceiling
/// at -1 dB.
pub fn found_at<P: Plugin>(seconds: f32, open_db: f32) -> Found {
    let mix = signals::made_mix(RATE, seconds);
    let mut settings = Spec::of::<P>().defaults();
    let holds = place::<P>(LIMITER.ceiling);
    settings[holds] = P::PARAMS[holds].normalized(-1.0);
    find::<P>(
        &LIMITER,
        &settings,
        &[mix.clone(), mix],
        RATE,
        open_db,
        &|| true,
    )
    .expect("the made mix can be learned")
}

/// The settings found, each in its own terms.
pub fn settings_of<P: Plugin>(found: &Found) -> Vec<(usize, f64)> {
    let plain = |(index, norm): &(usize, f64)| (*index, P::PARAMS[*index].plain(*norm));
    found.sets.iter().map(plain).collect()
}

/// What is found at two marks is at the mark, allowed there, and no worse
/// than as it opens, and is the settings named and the push alone.
pub fn finds_the_mark<P: Plugin>(sets: &[&str]) {
    for open_db in [10.0, 8.0] {
        let found = found_at::<P>(5.0, open_db);
        let mut which: Vec<&str> = found.sets.iter().map(|(i, _)| P::PARAMS[*i].key).collect();
        assert_eq!(which.pop(), Some(LIMITER.push));
        assert_eq!(which, sets);
        assert_eq!(found.asked, -1.0 - open_db);
        assert!(found.loud <= found.asked + 0.1, "{found:?}");
        assert!(found.harm <= most_at(open_db), "{found:?}");
        // At the mark, or short of it only for the harm it would do.
        assert!(
            (found.loud - found.asked).abs() <= 0.1 || found.harm > 0.3 * most_at(open_db),
            "{found:?}"
        );
        if let Some(plain) = found.plain_harm {
            assert!(found.harm <= plain + 0.05, "{found:?}");
        }
    }
}

/// Told to start, it hears what plays; told that is enough, it says what
/// it found and has moved nothing.
pub fn learns_from_what_plays<P: Plugin>() {
    let spec = Spec::of::<P>();
    let shared = Arc::new(Shared::new(&spec));
    let keep = Arc::new(Keep::of::<P>());
    let desk = Desk::of::<P>(&shared, &keep).expect("it has a side");
    let mut runner = Runner::<P>::joined(RATE, 512, desk.common().as_ref());
    let before = shared.values();
    let tell = |what: &str| desk.reach().hear(&format!("{{\"learn\":\"{what}\"}}"));
    // The next thing it says it is.
    let until = |is: &str| {
        let since = Instant::now();
        let wanted = format!("{{\"learn\":{{\"is\":\"{is}\"");
        while since.elapsed() < PATIENCE {
            let said = desk.reach().all_said();
            if let Some(said) = said.into_iter().find(|said| said.starts_with(&wanted)) {
                return said;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("it never said {is}");
    };
    let mix = signals::made_mix(RATE, 6.0);
    tell("start");
    until("listening");
    // No faster than the side can take it.
    for part in mix.chunks(24_000) {
        runner.render(&[part.to_vec(), part.to_vec()], part.len(), 512);
        std::thread::sleep(Duration::from_millis(80));
    }
    tell("enough");
    until("working");
    let found = until("found");
    assert!(
        found.contains("\"sets\":[[") && found.contains("\"harm\":"),
        "{found}"
    );
    assert!(loudest(RATE, &[mix.clone(), mix]) > -30.0);
    assert_eq!(shared.values(), before);
}

/// Told to take the mark from a record, it says how far that record's
/// peaks stand over its loudest three seconds, and nothing moves.
pub fn takes_a_mark_from_a_record<P: Plugin>() {
    let shared = Arc::new(Shared::new(&Spec::of::<P>()));
    let keep = Arc::new(Keep::of::<P>());
    let desk = Desk::of::<P>(&shared, &keep).expect("it has a side");
    let mut runner = Runner::<P>::joined(RATE, 512, desk.common().as_ref());
    let before = shared.values();
    let mix = signals::made_mix(RATE, 6.0);
    desk.reach().hear("{\"learn\":\"mark\"}");
    let since = Instant::now();
    let mut said = Vec::new();
    let mut until = |is: &str| loop {
        said.extend(desk.reach().all_said());
        if let Some(at) = said.iter().position(|said: &String| said.contains(is)) {
            return said.swap_remove(at);
        }
        assert!(since.elapsed() < PATIENCE, "it never said {is}");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert!(until("\"listening\"").contains("\"mark\":true"));
    for part in mix.chunks(24_000) {
        runner.render(&[part.to_vec(), part.to_vec()], part.len(), 512);
        std::thread::sleep(Duration::from_millis(80));
    }
    desk.reach().hear("{\"learn\":\"enough\"}");
    let told = until("\"open\":");
    let open: f32 = told
        .split_once("\"open\":")
        .and_then(|(_, rest)| rest.trim_end_matches('}').parse().ok())
        .expect("a number");
    let top = mix.iter().fold(0.0f32, |top, x| top.max(x.abs()));
    let over = 20.0 * top.log10() - loudest(RATE, &[mix.clone(), mix]);
    // Between the samples it may be a little higher.
    assert!((-0.05..0.5).contains(&(open - over)), "{open} {over}");
    assert_eq!(shared.values(), before);
}

/// A scene of what Learn found for the made mix at the mark called Loud.
pub fn scene<P: Plugin>(name: &str, more: &str) -> String {
    let found = found_at::<P>(8.0, 6.5);
    let sets = settings_of::<P>(&found);
    let values: Vec<String> = sets
        .iter()
        .map(|(index, plain)| format!("\"{}\":{plain}", P::PARAMS[*index].key))
        .collect();
    let holds = (place::<P>(LIMITER.ceiling), -1.0);
    let all: Vec<(usize, f64)> = sets.into_iter().chain([holds]).collect();
    let tells = crate::scenes::tells::<P>(RATE, &signals::made_mix(RATE, 10.0), &all);
    format!(
        "{{\"name\":\"{name}\"{more},\"values\":{{{},\"output\":-1,\"aim\":6.5}},\"steps\":[{tells},[\"click\",\".kit-tab:nth-child(1)\"],[\"tell\",{{\"type\":\"side\",\"data\":{{\"learn\":{}}}}}]]}}",
        values.join(","),
        told(&found)
    )
}
