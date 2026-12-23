//! What the binary says of itself, in place of any version: the revision
//! it was built from and the build that made it, in the form of timber's
//! own binary (`timbers-binary-names-its-revision-and-its-build`,
//! `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
//! The flake gives the revision as BOOMDRIVE_REVISION, since a nix build
//! has no `.git`; a cargo build in a checkout reads git's HEAD, and runs
//! again whenever HEAD or the branch it names moves, so no two builds of
//! one commit stamp two revisions. This file is boomdrivedev/flume's
//! `crates/flume/build.rs` at `b3eee8ab`, named for boomdrive. No one
//! compares the runner's version, so it reads none when it runs.

use std::path::Path;
use std::process::Command;

#[path = "build/revision.rs"]
mod revision;

/// git as the checkout's own user runs it.
fn git() -> Command {
    Command::new("git")
}

fn main() {
    let checkout = Path::new(".");
    let given = std::env::var("BOOMDRIVE_REVISION").ok();
    let revision = revision::chosen(given.as_deref(), git, checkout);
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compiler = Command::new(&rustc)
        .arg("-V")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "rustc".to_string());
    let target = std::env::var("TARGET").unwrap_or_default();
    println!("cargo:rustc-env=BOOMDRIVE_REVISION={revision}");
    println!("cargo:rustc-env=BOOMDRIVE_BUILD={compiler} for {target}");
    println!("cargo:rerun-if-env-changed=BOOMDRIVE_REVISION");
    for path in revision::watched(git, checkout) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}
