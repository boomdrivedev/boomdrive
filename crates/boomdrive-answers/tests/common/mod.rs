//! The set's tools: each one's version and source as flake.lock pins it,
//! its programs by the paths the devenv shell gives, and its answers.

pub mod boom;

use std::path::PathBuf;

use boomdrive_answers::Tool;
use serde_json::Value;

/// A variable of the devenv shell's.
pub fn given(variable: &str) -> String {
    match std::env::var(variable) {
        Ok(value) if !value.is_empty() => value,
        _ => panic!(
            "{variable} is not set: the devenv shell gives it (devenv.nix); run the tests in it, \
             `devenv shell -- moon run boomdrive-answers:test`"
        ),
    }
}

/// The set's `name`, at the version that the tag of its pin names, and the
/// folder of its source at that tag.
pub fn pinned(name: &str) -> (Tool, PathBuf) {
    let lock = concat!(env!("CARGO_MANIFEST_DIR"), "/../../flake.lock");
    let lock = std::fs::read_to_string(lock).expect("flake.lock");
    let lock: Value = serde_json::from_str(&lock).expect("flake.lock reads");
    let nodes = &lock["nodes"];
    let root = lock["root"].as_str().expect("the lock's root");
    let node = nodes[root]["inputs"][name].as_str().expect("the input");
    let tag = nodes[node]["original"]["ref"].as_str().expect("its tag");
    let sources: Value =
        serde_json::from_str(&given("BOOMDRIVE_FLAKE_INPUTS")).expect("the inputs' paths");
    let tool = Tool {
        name: name.to_owned(),
        version: tag.trim_start_matches('v').to_owned(),
    };
    (tool, sources[node].as_str().expect("its source").into())
}
