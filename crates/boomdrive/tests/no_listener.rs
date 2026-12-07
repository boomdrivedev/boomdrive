//! No connection comes in to the runner
//! (no-connection-comes-in-to-a-host): no crate's sources name a
//! listening socket, the control plane's implementations' among them, and
//! the workspace's lock names no HTTP or WebSocket server. hyper and
//! hyper-util serve HTTP and also call it, so the lock may hold them as an
//! HTTP client's alone: weir-attach calls the cloud with reqwest, which
//! builds on them with their client features and not their server's.

use std::path::{Path, PathBuf};

/// What names a listening socket, or a socket's `bind`, in Rust source.
const LISTENERS: [&str; 5] = [
    "TcpListener",
    "UnixListener",
    "UdpSocket",
    ".bind(",
    "::bind(",
];

/// The crates that serve HTTP or WebSockets.
const SERVERS: [&str; 7] = [
    "axum",
    "actix-web",
    "warp",
    "tiny_http",
    "rouille",
    "tide",
    "poem",
];

/// The crates that serve HTTP and also call it, held only by a client.
const BOTH_WAYS: [&str; 2] = ["hyper", "hyper-util"];

/// The HTTP clients that build on hyper as a client.
const CLIENTS: [&str; 3] = ["reqwest", "hyper-rustls", "hyper-util"];

/// Each `.rs` file under `dir`.
fn sources(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).expect("the sources") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(sources(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    found
}

/// Each line of `text` that names a listener.
fn listeners(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| LISTENERS.iter().any(|listener| line.contains(listener)))
        .collect()
}

/// The name of each package a `Cargo.lock` holds.
fn packages(lock: &str) -> Vec<&str> {
    lock.lines()
        .filter_map(|line| line.strip_prefix("name = \"")?.strip_suffix('"'))
        .collect()
}

/// Each package a `Cargo.lock` holds, by its name, with the name of each
/// package it depends on.
fn dependencies(lock: &str) -> Vec<(&str, Vec<&str>)> {
    lock.split("[[package]]")
        .filter_map(|block| {
            let name = packages(block).into_iter().next()?;
            let taken = block
                .lines()
                .skip_while(|line| !line.starts_with("dependencies = ["))
                .skip(1)
                .take_while(|line| !line.starts_with(']'))
                .filter_map(|line| {
                    let entry = line.trim().trim_end_matches(',').strip_prefix('"')?;
                    entry.strip_suffix('"')?.split_whitespace().next()
                })
                .collect();
            Some((name, taken))
        })
        .collect()
}

/// Each server a `Cargo.lock` holds: each server crate, and each crate of
/// `BOTH_WAYS` that a package other than a client takes, with that package.
fn servers(lock: &str) -> Vec<String> {
    let mut found: Vec<String> = packages(lock)
        .into_iter()
        .filter(|name| SERVERS.contains(name))
        .map(str::to_string)
        .collect();
    for (name, taken) in dependencies(lock) {
        if CLIENTS.contains(&name) {
            continue;
        }
        for both in taken.into_iter().filter(|taken| BOTH_WAYS.contains(taken)) {
            found.push(format!("{both}, taken by {name}"));
        }
    }
    found
}

/// The `src` of every crate under `crates/`.
fn crates_sources(crates: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(crates)
        .expect("crates/")
        .map(|entry| entry.expect("an entry").path().join("src"))
        .filter(|src| src.is_dir())
        .collect()
}

#[test]
fn no_listener_in_the_code() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dirs = crates_sources(&crate_dir.join(".."));
    for name in ["boomdrive", "boomdrive-control", "boomdrive-crew"] {
        assert!(
            dirs.iter().any(|dir| dir.ends_with(format!("{name}/src"))),
            "{name}'s sources are not read: {dirs:?}"
        );
    }
    for dir in dirs {
        let files = sources(&dir);
        assert!(!files.is_empty(), "no sources read in {}", dir.display());
        for file in files {
            let text = std::fs::read_to_string(&file).expect("a source");
            assert_eq!(listeners(&text), Vec::<&str>::new(), "{}", file.display());
        }
    }
    let lock = std::fs::read_to_string(crate_dir.join("../../Cargo.lock")).expect("Cargo.lock");
    assert!(
        packages(&lock).contains(&"boomdrive"),
        "Cargo.lock is not read"
    );
    assert_eq!(servers(&lock), Vec::<String>::new());
}

#[test]
fn a_listener_is_seen() {
    for line in [
        "let listener = std::net::TcpListener::bind(address)?;",
        "let socket = UdpSocket::bind(address)?;",
        "let server = UnixListener::bind(path)?;",
        "socket.bind(&address.into())?;",
    ] {
        assert_eq!(listeners(line), [line]);
    }
    assert_eq!(
        packages("[[package]]\nname = \"hyper\"\nversion = \"1.8.1\"\n"),
        ["hyper"]
    );
    let hyper = "[[package]]\nname = \"hyper\"\nversion = \"1.8.1\"\n";
    let reqwest = "[[package]]\nname = \"reqwest\"\nversion = \"0.13.5\"\n\
        dependencies = [\n \"hyper\",\n \"hyper-util\",\n]\n";
    let runner = "[[package]]\nname = \"boomdrive\"\nversion = \"0.0.0\"\n\
        dependencies = [\n \"hyper 1.8.1\",\n \"reqwest\",\n]\n";
    let axum = "[[package]]\nname = \"axum\"\nversion = \"0.8.4\"\n";
    assert_eq!(
        servers(&format!("{hyper}\n{reqwest}")),
        Vec::<String>::new()
    );
    assert_eq!(
        servers(&format!("{hyper}\n{reqwest}\n{runner}")),
        ["hyper, taken by boomdrive"]
    );
    assert_eq!(servers(&format!("{reqwest}\n{axum}")), ["axum"]);
}
