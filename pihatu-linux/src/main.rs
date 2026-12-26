//! The IBus engine process. All of it is C (`ibus/engine.c`), except for the parts that
//! know Sinhala, which that calls through the `pihatu-ffi` C ABI.

use std::ffi::c_int;

use pihatu_ffi as _; // linked for the C code to use

unsafe extern "C" {
    fn pihatu_ibus_main() -> c_int;
}

fn main() {
    // SAFETY: takes no arguments and is called once, from the main thread.
    std::process::exit(unsafe { pihatu_ibus_main() });
}
