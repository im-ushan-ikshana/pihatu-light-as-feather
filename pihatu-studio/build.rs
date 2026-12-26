use std::env::var;

fn main() {
    if var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo::rerun-if-changed=studio.rc");
    println!("cargo::rerun-if-changed=../assets/pihatu.ico");

    let part = |name| var(format!("CARGO_PKG_VERSION_{name}")).unwrap();
    let commas = [part("MAJOR"), part("MINOR"), part("PATCH"), "0".into()].join(",");
    let string = var("CARGO_PKG_VERSION").unwrap();
    embed_resource::compile(
        "studio.rc",
        [
            format!("VERSION_COMMAS={commas}"),
            format!("VERSION_STRING=\"{string}\""),
        ],
    )
    .manifest_required()
    .unwrap();

    // Tests need the manifest as much as the program does: GPUI does not load without it.
    let manifest = format!(
        "{}/../pihatu-win/pihatu-tray.manifest",
        var("CARGO_MANIFEST_DIR").unwrap()
    );
    println!("cargo::rerun-if-changed={manifest}");
    println!("cargo::rustc-link-arg=/MANIFEST:EMBED");
    println!("cargo::rustc-link-arg=/MANIFESTINPUT:{manifest}");
}
