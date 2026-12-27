//! That a library is told when it is done with. In a file of its own,
//! since it is every library this process has open that is told.

use kit_hold::{Format, Library, Refused};

#[test]
fn a_library_is_told_it_is_done_with_once_nothing_of_it_lives() {
    let file = kit::built::folder()
        .join("examples")
        .join(kit_hold::file_of("kit-hold-held"));
    // SAFETY: it is ours, and so is the function.
    let library = unsafe { libloading::Library::new(&file) }.unwrap();
    let ask = unsafe { library.get::<extern "C" fn() -> usize>(b"how_many_have_it_open\0") };
    let ask = ask.unwrap();
    assert_eq!(ask(), 0);

    for format in [Format::Clap, Format::Vst3] {
        let open = || Library::open_as(&file, format).unwrap();
        let id = open().plugins()[0].id.clone();
        assert_eq!(ask(), 1, "{format:?} is entered once");

        let mut held = open().make(&id).unwrap();
        assert_eq!((Library::leave(), ask()), (0, 1), "one lives");
        let runs = held.start(48_000.0, 64).unwrap();
        drop(runs);
        drop(held);
        let before = open();
        assert_eq!((Library::leave(), ask()), (1, 0), "{format:?}");
        assert_eq!(Library::leave(), 0, "and is told once");
        assert_eq!(before.make(&id).err(), Some(Refused::WouldNotStart));

        assert!(open().make(&id).is_ok(), "it is opened again");
        assert_eq!((Library::leave(), ask()), (1, 0));

        // One let go while it plays is left alive, and its library is
        // never done with.
        if format == Format::Vst3 {
            let mut held = open().make(&id).unwrap();
            let mut runs = held.start(48_000.0, 64).unwrap();
            drop(held);
            assert_eq!((Library::leave(), ask()), (0, 1));
            assert!(runs.block(64, None), "and plays on");
        }
    }
}
