//! The set's Flume's own write of an account's `host.toml`, with no cloud
//! and no credential store of the host's: Flume's attach, against the
//! cloud's address it is given, its key kept in memory, as Flume's own
//! tests attach; and then Flume's write of the repositories registered to
//! a drive, as flume host makes it when the cloud names them. It is built
//! inside Flume's crate at the set's tag (nix/flume-programs.nix), so each
//! byte of the file is that Flume's, and it runs no `flume` command.
//!
//! `flume-attach <address> <code> <accounts> <drive> <repository>`

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Mutex;

use flume::host::attach::{attach, TheCloud};
use flume::host::socket::{keep_registered, Registered};
use flume_core::Answer;
use weir_attach::{HostKey, KeyError, KeyName, KeyStore};

/// A key store in memory: each key by its name's account.
#[derive(Default)]
struct Memory(Mutex<BTreeMap<String, HostKey>>);

impl KeyStore for Memory {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        let mut keys = self.0.lock().expect("the keys");
        keys.insert(name.account().to_string(), key.clone());
        Ok(())
    }

    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
        let keys = self.0.lock().expect("the keys");
        Ok(keys.get(name.account()).cloned())
    }
}

fn write(args: &[String]) -> Result<(), String> {
    let [address, code, accounts, drive, repository] = args else {
        return Err("takes an address, a code, a folder, a drive and a repository".into());
    };
    let keys = Memory::default();
    let answer = attach(
        address,
        code,
        false,
        Path::new(accounts),
        "studio",
        &TheCloud,
        Ok(&keys),
    );
    let Answer::Attached { file, .. } = &answer else {
        return Err(answer.to_json());
    };
    match keep_registered(Path::new(file), drive, &[repository.clone()].into())? {
        Registered::Written(_) => Ok(()),
        other => Err(format!(
            "{repository} is not registered to {drive}: {other:?}"
        )),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match write(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("flume-attach: {why}");
            ExitCode::FAILURE
        }
    }
}
