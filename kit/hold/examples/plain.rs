//! A library with nothing of a plugin in it, for a test to be refused
//! by.

#[unsafe(no_mangle)]
pub extern "C" fn nothing_to_do_with_sound() -> u32 {
    7
}
