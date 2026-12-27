//! Tries every plugin in a file, step by step, as a chain would use it:
//! `cargo run -p kit-hold --example kit-hold-tried -- FILE [NAME]`.
//! A step is said before it is done, so whoever takes the process down
//! is known by the last line. It opens no device. An editor is put in a
//! window that is never shown.

use kit_hold::{Held, Library, Listed, Runs, Song};
use std::path::Path;
use std::time::Instant;

const BLOCK: usize = 512;

#[cfg(windows)]
mod window {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::time::{Duration, Instant};

    #[link(name = "user32")]
    unsafe extern "system" {
        #[allow(clippy::too_many_arguments)]
        fn CreateWindowExW(
            more: u32,
            class: *const u16,
            title: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: *mut c_void,
            menu: *mut c_void,
            instance: *mut c_void,
            own: *mut c_void,
        ) -> *mut c_void;
        fn DestroyWindow(window: *mut c_void) -> i32;
        fn PeekMessageW(m: *mut [u64; 6], w: *mut c_void, lo: u32, hi: u32, take: u32) -> i32;
        fn TranslateMessage(m: *const [u64; 6]) -> i32;
        fn DispatchMessageW(m: *const [u64; 6]) -> isize;
    }
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn OleInitialize(none: *mut c_void) -> i32;
    }

    pub fn begin() {
        // SAFETY: it takes nothing, and this is the only thread.
        unsafe { OleInitialize(null_mut()) };
    }

    /// Does what is waiting for this thread's windows for a while.
    pub fn pump(ms: u64) {
        let began = Instant::now();
        let mut m = [0u64; 6];
        while began.elapsed() < Duration::from_millis(ms) {
            // SAFETY: a message fits in 48 bytes, and it outlives each call.
            unsafe {
                while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Lends `with` a window nobody sees.
    pub fn hidden<R>((w, h): (u32, u32), with: impl FnOnce(*mut c_void) -> R) -> R {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        const POPUP: u32 = 0x8000_0000;
        const CLIPS: u32 = 0x0200_0000;
        let none = null_mut();
        // SAFETY: the class is the system's own and its name ends in nought.
        let window = unsafe {
            let (w, h) = (w as i32, h as i32);
            let class = class.as_ptr();
            CreateWindowExW(
                0,
                class,
                null(),
                POPUP | CLIPS,
                0,
                0,
                w,
                h,
                none,
                none,
                none,
                none,
            )
        };
        let out = with(window);
        // SAFETY: it was made here, and whoever was in it has gone.
        unsafe { DestroyWindow(window) };
        out
    }
}

fn step(what: &str) {
    use std::io::Write;
    println!("    {what}");
    std::io::stdout().flush().ok();
}

// What it plays: a voice-like sum of tones for an effect, two keys for
// an instrument.
struct Played {
    left: Vec<f32>,
    // The loudest sample, and whether every one was a number.
    peak: f32,
    is_sound: bool,
    // The share of real time it took, and its longest block.
    took: f64,
    worst: f64,
}

fn play(held: &Held, runs: &mut Runs, rate: f64, secs: f64, sizes: &[usize]) -> Played {
    let (ins, outs) = held.channels();
    let total = (rate * secs) as usize;
    let mut out = Played {
        left: Vec::with_capacity(total),
        peak: 0.0,
        is_sound: true,
        took: 0.0,
        worst: 0.0,
    };
    let (mut at, mut turn) = (0, 0);
    while at < total {
        let n = sizes[turn % sizes.len()].min(total - at);
        turn += 1;
        for ch in 0..if runs.takes_sound() { ins } else { 0 } {
            for (i, x) in runs.input(ch)[..n].iter_mut().enumerate() {
                let t = (at + i) as f64 / rate;
                let tone = |hz: f64| (t * hz * std::f64::consts::TAU).sin();
                *x = (0.15 * (tone(220.0) + tone(1370.0) + 0.5 * tone(5200.0))) as f32;
            }
        }
        for key in 0..held.keys().len() {
            for ch in 0..held.keys()[key] {
                runs.key(key, ch)[..n].fill(0.0);
            }
        }
        if at == 0 {
            runs.midi([0x90, 57, 100], 0);
            runs.midi([0x90, 64, 90], (n as u32) / 2);
        }
        let song = Song::default();
        let began = Instant::now();
        let done = runs.block(n, Some(&song));
        let took = began.elapsed().as_secs_f64();
        out.took += took;
        out.worst = out.worst.max(took / (n as f64 / rate));
        if !done {
            step("!! it would not play a block");
        }
        for ch in 0..outs {
            for x in &runs.output(ch)[..n] {
                out.is_sound &= x.is_finite();
                out.peak = out.peak.max(x.abs());
            }
        }
        if outs > 0 {
            out.left.extend_from_slice(&runs.output(0)[..n]);
        }
        at += n;
    }
    runs.midi([0x80, 57, 0], 0);
    runs.midi([0x80, 64, 0], 0);
    out.took /= secs;
    out
}

fn apart(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max)
}

fn says(played: &Played) -> String {
    let Played {
        peak,
        is_sound,
        took,
        worst,
        ..
    } = played;
    let bad = if *is_sound { "" } else { "!! NOT NUMBERS, " };
    let (took, worst) = (took * 100.0, worst * 100.0);
    format!("{bad}peak {peak:.3}, {took:.2}% of a core, longest block {worst:.0}% of its time")
}

fn tried(library: &'static Library, one: &Listed) -> Result<(), kit_hold::Refused> {
    println!("  {} ({}, {})", one.name, one.maker, one.version);
    step("make");
    let mut held = library.make(&one.id)?;
    let (ins, outs) = held.channels();
    step(&format!(
        "{ins} in, {outs} out, sidechains {:?}, instrument {}, notes {}, editor {}",
        held.keys(),
        held.is_instrument(),
        held.takes_notes(),
        held.has_editor()
    ));
    let settings = held.settings();
    let (mut words, mut back) = (0, 0);
    for s in &settings {
        let now = held.value(s.id).unwrap_or(s.default);
        let Some(said) = held.words(s.id, now) else {
            continue;
        };
        words += 1;
        let near = |v: f64| (v - now).abs() <= 0.02 * (s.hi - s.lo).abs();
        back += usize::from(held.read(s.id, &said).is_some_and(near));
    }
    let count = settings.len();
    step(&format!(
        "{count} settings, {words} with words, {back} read back"
    ));

    step("start at 48 kHz");
    let mut runs = held.start(48_000.0, BLOCK)?;
    held.tend();
    step(&format!("{} late, rings {:?}", held.latency(), held.tail()));
    let first = play(&held, &mut runs, 48_000.0, 2.0, &[BLOCK]);
    step(&says(&first));
    step("reset, and blocks of every size");
    runs.reset();
    let odd = play(&held, &mut runs, 48_000.0, 2.0, &[1, 64, 17, 512, 300, 33]);
    let off = apart(&first.left, &odd.left);
    step(&format!("{}, {off:.5} off the first", says(&odd)));

    step("start again at 96 kHz");
    drop(runs);
    let mut runs = held.start(96_000.0, BLOCK)?;
    step(&says(&play(&held, &mut runs, 96_000.0, 1.0, &[BLOCK])));

    step("move every setting there and back while it plays");
    let movable = |s: &&kit_hold::Setting| s.can_be_moved && !s.shows && !s.bypass;
    for some in settings
        .iter()
        .filter(movable)
        .collect::<Vec<_>>()
        .chunks(64)
    {
        for to in [0.3, 0.7] {
            for s in some {
                let to = s.lo + (s.hi - s.lo) * to;
                let to = if s.stepped { to.round() } else { to };
                runs.set(s.id, held.to_play(s.id, to), s.id % 64);
            }
            let moved = play(&held, &mut runs, 96_000.0, 0.03, &[256]);
            if !moved.is_sound {
                step("!! NOT NUMBERS while its settings moved");
            }
        }
    }
    let asked = held.tend();
    step(&format!(
        "asked for: restart {}, latency {}",
        asked.restart, asked.latency
    ));

    step("save");
    match held.save() {
        Err(ex) => step(&format!("!! {ex}")),
        Ok(kept) => {
            step(&format!("{} bytes, opened in another of it", kept.len()));
            let other = library.make(&one.id)?;
            other.open(&kept)?;
            let differs = |s: &&kit_hold::Setting| {
                let (a, b) = (held.value(s.id), other.value(s.id));
                !s.shows
                    && a.zip(b)
                        .is_none_or(|(a, b)| (a - b).abs() > 1e-3 * (s.hi - s.lo).abs().max(1e-9))
            };
            let off: Vec<_> = settings.iter().filter(differs).collect();
            step(&format!("{} settings came back otherwise", off.len()));
            for s in off.iter().take(6) {
                let (a, b) = (held.value(s.id), other.value(s.id));
                step(&format!(
                    "  {}: {a:?} came back {b:?}, stepped {}",
                    s.title, s.stepped
                ));
            }
        }
    }

    #[cfg(windows)]
    if held.has_editor() {
        step("its editor");
        let editor = held.editor(1.0)?;
        let size = editor.size();
        let put = window::hidden(size, |window| {
            let put = editor.put_in(window);
            window::pump(700);
            let now = editor.size();
            play(&held, &mut runs, 96_000.0, 0.2, &[BLOCK]);
            window::pump(200);
            drop(editor);
            window::pump(50);
            put.map(|()| now)
        });
        step(&format!("{size:?} and then {put:?}"));
        step("its editor again");
        let editor = held.editor(1.5)?;
        let size = editor.size();
        window::hidden(size, |window| {
            let put = editor.put_in(window);
            window::pump(200);
            drop(editor);
            step(&format!("{put:?} at {size:?}"));
        });
    }
    step("let go");
    drop(runs);
    drop(held);
    #[cfg(windows)]
    window::pump(50);
    step("done");
    Ok(())
}

fn main() {
    #[cfg(windows)]
    window::begin();
    let mut args = std::env::args().skip(1);
    let file = args.next().expect("which file");
    let only = args.next();
    println!("{file}");
    let library = match Library::open(Path::new(&file)) {
        Ok(library) => library,
        Err(ex) => return println!("  !! {ex}"),
    };
    for one in library.plugins() {
        let kind = match (one.is_instrument(), one.is_effect()) {
            (true, _) => "instrument",
            (_, true) => "effect",
            _ => "other",
        };
        println!("  has {} [{kind}] {:?}", one.name, one.features);
    }
    let wanted = |one: &&Listed| only.as_ref().is_none_or(|only| one.name.contains(only));
    for one in library.plugins().iter().filter(wanted) {
        if let Err(ex) = tried(library, one) {
            println!("    !! {ex}");
        }
    }
    println!("all done, {} told so", Library::leave());
}
