//! No connection comes in to the runner
//! (no-connection-comes-in-to-a-host): no crate's sources name a
//! listening socket, the control plane's implementations' among them, and
//! the workspace's lock names no HTTP or WebSocket server: no crate that only
//! serves, and hyper's crates only where an HTTP client takes them.

use std::path::{Path, PathBuf};

/// What names a listening socket, or a socket's `bind`, in Rust source.
const LISTENERS: [&str; 5] = [
    "TcpListener",
    "UnixListener",
    "UdpSocket",
    ".bind(",
    "::bind(",
];

/// The crates that only serve HTTP or WebSockets.
const SERVERS: [&str; 7] = [
    "axum",
    "actix-web",
    "warp",
    "tiny_http",
    "rouille",
    "tide",
    "poem",
];

/// The crates that serve HTTP where the crate that takes them turns their
/// server on, and are an HTTP client otherwise.
const SERVER_OR_CLIENT: [&str; 3] = ["hyper", "hyper-util", "hyper-rustls"];

/// The HTTP clients that take `SERVER_OR_CLIENT` with no server. A crate
/// that serves through hyper takes hyper itself, so it is none of these.
const CLIENTS: [&str; 3] = ["reqwest", "hyper-util", "hyper-rustls"];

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

/// Each package of a `Cargo.lock` with the name of each package it takes.
fn takes(lock: &str) -> Vec<(&str, Vec<&str>)> {
    lock.split("[[package]]")
        .filter_map(|block| {
            let name = packages(block).into_iter().next()?;
            let taken = block
                .lines()
                .skip_while(|line| *line != "dependencies = [")
                .skip(1)
                .take_while(|line| *line != "]")
                .filter_map(|line| {
                    line.trim()
                        .trim_end_matches(',')
                        .trim_matches('"')
                        .split(' ')
                        .next()
                })
                .collect();
            Some((name, taken))
        })
        .collect()
}

/// Each `taker takes taken` of a `Cargo.lock` where `taken` can serve and
/// `taker` is no HTTP client.
fn served(lock: &str) -> Vec<String> {
    takes(lock)
        .into_iter()
        .flat_map(|(taker, taken)| {
            taken
                .into_iter()
                .filter(|name| SERVER_OR_CLIENT.contains(name))
                .filter(move |_| !CLIENTS.contains(&taker))
                .map(move |name| format!("{taker} takes {name}"))
        })
        .collect()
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
    let names = packages(&lock);
    assert!(names.contains(&"boomdrive"), "Cargo.lock is not read");
    let servers: Vec<&str> = names
        .into_iter()
        .filter(|name| SERVERS.contains(name))
        .collect();
    assert_eq!(servers, Vec::<&str>::new());
    assert_eq!(served(&lock), Vec::<String>::new());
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
    let lock = "\
[[package]]
name = \"hyper\"
version = \"1.8.1\"

[[package]]
name = \"reqwest\"
version = \"0.13.5\"
dependencies = [
 \"hyper\",
 \"hyper-util\",
]

[[package]]
name = \"a-server\"
version = \"0.1.0\"
dependencies = [
 \"hyper 1.8.1\",
 \"serde\",
]
";
    assert_eq!(served(lock), ["a-server takes hyper"]);
}
