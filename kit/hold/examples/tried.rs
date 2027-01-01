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

    #[repr(C)]
    struct Fault {
        code: u32,
        flags: u32,
        inner: *mut Fault,
        at: *mut c_void,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AddVectoredExceptionHandler(
            first: u32,
            with: unsafe extern "system" fn(*const *const Fault) -> i32,
        ) -> *mut c_void;
        fn GetModuleHandleExW(flags: u32, at: *const c_void, out: *mut *mut c_void) -> i32;
        fn GetModuleFileNameW(module: *mut c_void, name: *mut u16, most: u32) -> u32;
        fn GetCurrentThreadId() -> u32;
    }

    // Says whose code it was that failed, and on which thread, and lets it
    // fail. Whoever it was may yet catch it.
    unsafe extern "system" fn told(faults: *const *const Fault) -> i32 {
        // SAFETY: the system hands over a fault that lasts the call, and
        // the name is written to no further than its length.
        unsafe {
            let fault = &**faults;
            if [0xC000_0005, 0xC000_0094, 0xC000_001D, 0xC000_00FD].contains(&fault.code) {
                let (mut module, mut name) = (null_mut(), [0u16; 260]);
                GetModuleHandleExW(6, fault.at, &mut module);
                let long = GetModuleFileNameW(module, name.as_mut_ptr(), 260) as usize;
                let name = String::from_utf16_lossy(&name[..long]);
                let (at, thread) = (fault.at as usize - module as usize, GetCurrentThreadId());
                super::step(&format!(
                    "!! {:08X} in {name} + {at:x}, thread {thread}",
                    fault.code
                ));
            }
        }
        0
    }

    pub fn begin() {
        // SAFETY: neither takes anything that has to outlive the call, and
        // this is the only thread.
        unsafe {
            AddVectoredExceptionHandler(1, told);
            OleInitialize(null_mut());
            super::step(&format!("thread {}", GetCurrentThreadId()));
        }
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
    // How many notes of its own it played.
    notes: usize,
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
        notes: 0,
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
        let beats = at as f64 / rate * 2.0;
        // What a host says of the song, but for what TRIED_LESS names.
        let less = std::env::var("TRIED_LESS").unwrap_or_default();
        let says = |word: &str| !less.split(' ').any(|one| one == word);
        let bar = (beats / 4.0).floor() * 4.0;
        let song = Song {
            playing: says("playing"),
            tempo: says("tempo").then_some(120.0),
            beats: says("beats").then_some(beats),
            sample: says("sample").then_some(at as i64),
            signature: says("signature").then_some((4, 4)),
            bar: says("bar").then_some(bar),
            ..Song::default()
        };
        let began = Instant::now();
        let done = runs.block(n, Some(&song));
        let took = began.elapsed().as_secs_f64();
        out.took += took;
        out.worst = out.worst.max(took / (n as f64 / rate));
        out.notes += runs.notes().len();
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

// The last sample at which they are apart by more than is heard.
fn until(a: &[f32], b: &[f32]) -> usize {
    let last = a.iter().zip(b).rposition(|(a, b)| (a - b).abs() > 1e-3);
    last.map_or(0, |at| at + 1)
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
    let more = held.outputs();
    if more.len() > 1 {
        let names: Vec<_> = more.iter().map(|o| o.name.as_str()).collect();
        step(&format!("{} outputs: {}", more.len(), names.join(", ")));
    }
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
    if first.notes > 0 {
        step(&format!("{} notes of its own", first.notes));
    }
    step("reset, and blocks of every size");
    runs.reset();
    let odd = play(&held, &mut runs, 48_000.0, 2.0, &[1, 64, 17, 512, 300, 33]);
    let off = apart(&first.left, &odd.left);
    let until = until(&first.left, &odd.left);
    step(&format!(
        "{}, {off:.5} off the first, until {until} of {}",
        says(&odd),
        odd.left.len()
    ));

    step("start again at 96 kHz");
    drop(runs);
    let mut runs = held.start(96_000.0, BLOCK)?;
    step(&says(&play(&held, &mut runs, 96_000.0, 1.0, &[BLOCK])));

    if more.len() > 1 {
        step("start again with every output listened to");
        drop(runs);
        held.every_output(true);
        runs = held.start(96_000.0, BLOCK)?;
        step(&says(&play(&held, &mut runs, 96_000.0, 1.0, &[BLOCK])));
    }

    step("move every setting there and back while it plays");
    let movable = |s: &&kit_hold::Setting| s.can_be_moved && !s.shows && !s.bypass;
    // As many at once as a busy song moves, or as TRIED_AT_ONCE says, and
    // then it says which.
    let at_once = std::env::var("TRIED_AT_ONCE").ok();
    let many = at_once.as_ref().and_then(|n| n.parse().ok()).unwrap_or(64);
    for some in settings
        .iter()
        .filter(movable)
        .collect::<Vec<_>>()
        .chunks(many)
    {
        if at_once.is_some() {
            let names: Vec<_> = some.iter().map(|s| s.title.as_str()).collect();
            step(&names.join(", "));
        }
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
            // A host's own loop turns before it lets one go, and there are
            // those that fall over if it has not.
            #[cfg(windows)]
            window::pump(50);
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
