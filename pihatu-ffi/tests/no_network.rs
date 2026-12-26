//! Pihatu never talks to a network. This keeps out the crates that would make it possible,
//! whoever pulls them in.

use std::path::Path;

const NETWORKING: &[&str] = &[
    "async-std",
    "curl",
    "curl-sys",
    "h2",
    "hyper",
    "isahc",
    "mio",
    "native-tls",
    "openssl",
    "openssl-sys",
    "quinn",
    "reqwest",
    "rustls",
    "smol",
    "socket2",
    "surf",
    "tokio",
    "tungstenite",
    "ureq",
    "websocket",
];

#[test]
fn no_networking_crates() {
    let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Cargo.lock");
    let lock = std::fs::read_to_string(lock).unwrap();
    let packages: Vec<&str> = lock
        .lines()
        .filter_map(|line| line.strip_prefix("name = \"")?.strip_suffix('"'))
        .collect();
    assert!(
        packages.contains(&"pihatu-core"),
        "failed to read Cargo.lock"
    );
    for package in packages {
        assert!(!NETWORKING.contains(&package), "{package} is not allowed");
    }
}

/// The `windows` crate offers sockets too, behind features.
#[test]
fn no_networking_features() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../pihatu-win/Cargo.toml");
    let manifest = std::fs::read_to_string(manifest).unwrap();
    assert!(manifest.contains("Win32_UI_TextServices"));
    assert!(!manifest.contains("Networking"));
}
