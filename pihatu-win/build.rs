use std::env::var;

fn main() {
    if var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo::rerun-if-changed=pihatu.rc");
    println!("cargo::rerun-if-changed=../assets/pihatu.ico");

    let part = |name| var(format!("CARGO_PKG_VERSION_{name}")).unwrap();
    let commas = [part("MAJOR"), part("MINOR"), part("PATCH"), "0".into()].join(",");
    let string = var("CARGO_PKG_VERSION").unwrap();
    embed_resource::compile_for_everything(
        "pihatu.rc",
        [
            format!("VERSION_COMMAS={commas}"),
            format!("VERSION_STRING=\"{string}\""),
        ],
    )
    .manifest_required()
    .unwrap();

    println!("cargo::rerun-if-changed=pihatu-tray.manifest");
    if var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let manifest = format!(
            "{}/pihatu-tray.manifest",
            var("CARGO_MANIFEST_DIR").unwrap()
        );
        for argument in ["/MANIFEST:EMBED", &format!("/MANIFESTINPUT:{manifest}")] {
            println!("cargo::rustc-link-arg-bin=pihatu-tray={argument}");
        }
    }
}
