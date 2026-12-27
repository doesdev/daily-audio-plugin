//! That whoever a chain holds is told when the chain itself is done
//! with. In a file of its own, since it is all that this process holds
//! that is told.

use kit_chain::crew::Shop;
use kit_chain::layout::Which;
use kit_hold::Format;

#[test]
fn those_it_holds_are_told_as_the_chain_is_let_go_of() {
    let folder = kit::built::scratch("kit-chain-leaving");
    let built = kit::built::folder()
        .join("examples")
        .join(kit_hold::file_of("kit-chain-held-stranger"));
    let file = folder.join("Old Faithful.clap");
    std::fs::copy(&built, &file).expect("`cargo test -p kit-chain` builds it, with no `--test`");
    // SAFETY: it is ours, and so is the function.
    let library = unsafe { libloading::Library::new(&file) }.unwrap();
    let ask = unsafe { library.get::<extern "C" fn() -> usize>(b"how_many_have_it_open\0") };
    let ask = ask.unwrap();

    let shop = Shop {
        folders: vec![folder],
        wire: None,
        songs: None,
    };
    let which = Which {
        file: "Old Faithful".into(),
        format: Format::Clap,
        id: "com.somebody.faithful".into(),
        name: "Old Faithful".into(),
        ..Which::default()
    };
    // As a host does for each format it opens the chain in, and twice
    // where it lets it go and takes it up again.
    for _ in 0..2 {
        kit::leaving::came();
        kit::leaving::came();
        let held = shop.make(&which, None).unwrap();
        assert_eq!(ask(), 1);
        drop(held);
        kit::leaving::went();
        assert_eq!(ask(), 1, "somebody has the chain still");
        kit::leaving::went();
        assert_eq!(ask(), 0);
    }
}
