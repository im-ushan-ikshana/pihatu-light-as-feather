fn main() {
    #[cfg(feature = "ibus")]
    build_ibus_engine();
}

#[cfg(feature = "ibus")]
fn build_ibus_engine() {
    println!("cargo::rerun-if-changed=ibus/engine.c");
    println!("cargo::rerun-if-changed=../pihatu-ffi/include/pihatu.h");

    // `IBUS_ENGINE_PREEDIT_COMMIT`, which the engine depends on, is older than this.
    let ibus = pkg_config::Config::new()
        .atleast_version("1.5.20")
        .cargo_metadata(false)
        .probe("ibus-1.0")
        .expect("the ibus-1.0 development files are required");

    cc::Build::new()
        .file("ibus/engine.c")
        .include("../pihatu-ffi/include")
        .includes(&ibus.include_paths)
        .std("c11")
        .warnings(true)
        .extra_warnings(true)
        // GObject's class and instance callbacks rarely use every argument.
        .flag("-Wno-unused-parameter")
        .compile("pihatu_ibus");

    // After our own library, so that the linker sees who needs them first.
    for path in &ibus.link_paths {
        println!("cargo::rustc-link-search=native={}", path.display());
    }
    for library in &ibus.libs {
        println!("cargo::rustc-link-lib={library}");
    }
}
