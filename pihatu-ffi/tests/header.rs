//! Keeps `include/pihatu.h` in step with the code. The header is checked in so that the
//! C and C++ adapters build without cbindgen.

use std::path::Path;

#[test]
fn header_is_up_to_date() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config = cbindgen::Config::from_file(root.join("cbindgen.toml")).unwrap();
    let mut generated = Vec::new();
    cbindgen::Builder::new()
        .with_config(config)
        .with_src(root.join("src/lib.rs"))
        .generate()
        .unwrap()
        .write(&mut generated);
    let generated = String::from_utf8(generated).unwrap().replace("\r\n", "\n");

    let path = root.join("include/pihatu.h");
    if std::env::var_os("PIHATU_BLESS").is_some() {
        std::fs::write(&path, &generated).unwrap();
    }
    let checked_in = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        checked_in.replace("\r\n", "\n") == generated,
        "pihatu.h is out of date; run: PIHATU_BLESS=1 cargo test -p pihatu-ffi --test header"
    );
}
