//! The repositories that the cloud registers to each drive the host's
//! attachments name, read as a layer over the runner's configuration
//! (a-connected-host-clones-each-repository-registered-to-its-drives).
//!
//! flume host keeps each drive's registered repositories in its account's
//! `host.toml`, in the top-level table `registered_repositories`, one key
//! for each drive's id, each the array of that drive's `<owner>/<name>`.
//! The runner reads the table from each `host.toml` of flume's accounts
//! folder through `weir_attach`, in the walk it reads the drives by
//! (a-hosts-attachment-lies-in-flumes-configuration-folder), and takes a
//! key only for a drive that the same file's `drives` names. It writes
//! nothing in the folder and keeps no copy of what it reads: each read
//! reads each file again
//! (a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer).

use crate::attached::{self, Attachments};
use crate::config::Address;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The table of `host.toml` that holds each drive's registered
/// repositories, by the drive's id.
pub const TABLE: &str = "registered_repositories";

/// The registered repositories, as one read of the accounts folder gave
/// them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registered {
    /// Each drive that a file's `drives` names and its table keys, in
    /// order of id.
    pub drives: Vec<RegisteredDrive>,
    /// Each file that does not read, or whose table, or a value of a
    /// drive it names, is not of the form, with why, in order of the
    /// files.
    pub unread: Vec<(PathBuf, String)>,
    /// Each entry that is no repository's address, in order of the files.
    pub not_addresses: Vec<NotAddress>,
}

/// A drive in the cloud with its registered repositories.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisteredDrive {
    /// The drive's id.
    pub id: String,
    /// Each name a `host.toml` that reads gives the drive, each once, in
    /// order of the files; none where every file names it with no name.
    pub names: Vec<String>,
    /// Each repository registered to it, in each file that names it, each
    /// once, in order of address.
    pub repositories: Vec<Address>,
}

/// An entry of a drive's registered repositories that is no address of
/// the configuration's form, passed over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotAddress {
    /// The `host.toml` that holds it.
    pub file: PathBuf,
    /// The id of the drive it is registered to.
    pub drive: String,
    /// The entry, as written.
    pub entry: String,
}

impl Attachments {
    /// The registered repositories of the attachments, read now: none
    /// where neither variable of the environment names an accounts
    /// folder.
    pub fn registered(&self) -> Registered {
        self.folder()
            .map(|folder| read(&folder))
            .unwrap_or_default()
    }
}

/// The order of addresses: by owner then name, without case, as an
/// address is compared.
fn order(address: &Address) -> (String, String) {
    (
        address.owner().to_ascii_lowercase(),
        address.name().to_ascii_lowercase(),
    )
}

/// The registered repositories of each `host.toml` under the accounts
/// folder `folder`, in one walk of it: for each key of a file's table that
/// is the id of a drive the same file's `drives` names, its addresses. A
/// key of a drive the file does not name is passed over and named
/// nowhere, since flume host may hold it between an attach and its next
/// connection.
pub fn read(folder: &Path) -> Registered {
    let mut names: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut repositories: BTreeMap<String, Vec<Address>> = BTreeMap::new();
    let mut registered = Registered::default();
    for account in attached::attachments_in(folder) {
        let attachment = match account.read {
            Ok(attachment) => attachment,
            Err(why) => {
                registered.unread.push((account.file, why));
                continue;
            }
        };
        for drive in &attachment.drives {
            let named = names.entry(drive.id.clone()).or_default();
            if let Some(name) = &drive.name {
                if !named.contains(name) {
                    named.push(name.clone());
                }
            }
        }
        let table = match attachment.tools.get(TABLE) {
            None => continue,
            Some(toml::Value::Table(table)) => table,
            Some(other) => {
                registered.unread.push((
                    account.file,
                    format!(
                        "`{TABLE}` is {}, and the runner reads a table of each drive's \
                         repositories",
                        kind(other)
                    ),
                ));
                continue;
            }
        };
        let mut faults = Vec::new();
        for drive in &attachment.drives {
            let Some(value) = table.get(&drive.id) else {
                continue;
            };
            let entries = match strings(value) {
                Some(entries) => entries,
                None => {
                    faults.push(format!(
                        "`{TABLE}.{}` is {}, and the runner reads an array of repositories' \
                         addresses",
                        drive.id,
                        kind(value)
                    ));
                    continue;
                }
            };
            let kept = repositories.entry(drive.id.clone()).or_default();
            for entry in entries {
                match Address::parse(entry) {
                    Ok(address) => {
                        if !kept.contains(&address) {
                            kept.push(address);
                        }
                    }
                    Err(_) => registered.not_addresses.push(NotAddress {
                        file: account.file.clone(),
                        drive: drive.id.clone(),
                        entry: entry.to_string(),
                    }),
                }
            }
        }
        if !faults.is_empty() {
            registered.unread.push((account.file, faults.join("; ")));
        }
    }
    registered.drives = repositories
        .into_iter()
        .map(|(id, mut repositories)| {
            repositories.sort_by_key(order);
            RegisteredDrive {
                names: names.remove(&id).unwrap_or_default(),
                id,
                repositories,
            }
        })
        .collect();
    registered
}

/// Each string of `value` where it is an array of strings alone.
fn strings(value: &toml::Value) -> Option<Vec<&str>> {
    value.as_array()?.iter().map(toml::Value::as_str).collect()
}

/// The type of a TOML value, as a fault names it: an array that holds
/// anything but strings is named as such.
fn kind(value: &toml::Value) -> &'static str {
    match value {
        toml::Value::String(_) => "text",
        toml::Value::Integer(_) => "a whole number",
        toml::Value::Float(_) => "a number",
        toml::Value::Boolean(_) => "true or false",
        toml::Value::Datetime(_) => "a date",
        toml::Value::Array(_) => "an array that holds more than text",
        toml::Value::Table(_) => "a table",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attached::{attach_registered, attach_with};
    use std::fs;

    /// The address `text` writes.
    fn address(text: &str) -> Address {
        Address::parse(text).expect("an address")
    }

    /// The drive `id`, named `names`, registering `repositories`.
    fn drive(id: &str, names: &[&str], repositories: &[&str]) -> RegisteredDrive {
        RegisteredDrive {
            id: id.to_string(),
            names: names.iter().map(|name| name.to_string()).collect(),
            repositories: repositories.iter().map(|text| address(text)).collect(),
        }
    }

    /// `account`'s `host.toml` under `accounts`, naming `drives`, with
    /// `registered_repositories` the TOML `table`.
    fn attach_table(accounts: &Path, account: &str, drives: &[(&str, Option<&str>)], table: &str) {
        let value: toml::Table = toml::from_str(&format!("{TABLE} = {table}")).expect("TOML");
        attach_with(accounts, account, drives, value);
    }

    /// Each drive's registered repositories read: the drives a file names
    /// and keys, each with its names and its repositories in order of
    /// address, a drive with an empty array holding none.
    #[test]
    fn each_drives_registered_repositories_read() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[
                ("drv-a", Some("Home")),
                ("drv-b", Some("Fubar")),
                ("drv-c", None),
            ],
            &[
                ("drv-a", &["example/crew", "agentplot/flume"]),
                ("drv-b", &["example/openmob"]),
                ("drv-c", &[]),
            ],
        );
        let registered = Attachments::At(dir.path().to_path_buf()).registered();
        assert_eq!(
            registered,
            Registered {
                drives: vec![
                    drive("drv-a", &["Home"], &["agentplot/flume", "example/crew"]),
                    drive("drv-b", &["Fubar"], &["example/openmob"]),
                    drive("drv-c", &[], &[]),
                ],
                unread: vec![],
                not_addresses: vec![],
            }
        );
    }

    /// A key of a drive the file does not name is passed over, and named
    /// nowhere.
    #[test]
    fn a_key_of_a_drive_the_file_does_not_name() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-x", &["agentplot/flume"])],
        );
        assert_eq!(read(dir.path()), Registered::default());
    }

    /// One drive in two files: each repository each file gives it, each
    /// once, with the names of both.
    #[test]
    fn one_drive_in_two_files() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", Some("Home"))],
            &[("drv-a", &["agentplot/flume"])],
        );
        attach_registered(
            dir.path(),
            "acct-2",
            &[("drv-a", Some("House"))],
            &[("drv-a", &["agentplot/sluice", "AgentPlot/flume"])],
        );
        assert_eq!(
            read(dir.path()).drives,
            [drive(
                "drv-a",
                &["Home", "House"],
                &["agentplot/flume", "agentplot/sluice"]
            )]
        );
    }

    /// No table: no drive, and nothing named.
    #[test]
    fn no_table() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(dir.path(), "acct-1", &[("drv-a", None)], &[]);
        attach_with(dir.path(), "acct-2", &[("drv-a", None)], toml::Table::new());
        assert_eq!(read(dir.path()), Registered::default());
        assert_eq!(read(&dir.path().join("none")), Registered::default());
    }

    /// A `host.toml` that does not read is named with why, and the others
    /// are read.
    #[test]
    fn a_host_toml_that_does_not_read() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("acct-1")).unwrap();
        fs::write(dir.path().join("acct-1").join("host.toml"), "not = [toml").unwrap();
        attach_registered(
            dir.path(),
            "acct-2",
            &[("drv-a", None)],
            &[("drv-a", &["agentplot/flume"])],
        );
        let registered = read(dir.path());
        assert_eq!(
            registered.drives,
            [drive("drv-a", &[], &["agentplot/flume"])]
        );
        let [(file, why)] = registered.unread.as_slice() else {
            panic!("one file not read: {:?}", registered.unread);
        };
        assert_eq!(file, &dir.path().join("acct-1").join("host.toml"));
        assert!(why.contains("is not TOML"), "{why}");
    }

    /// A table that is not a table names its file, and the file gives no
    /// repository.
    #[test]
    fn a_table_that_is_not_a_table() {
        let dir = tempfile::tempdir().unwrap();
        attach_table(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            "\"agentplot/flume\"",
        );
        let registered = read(dir.path());
        assert!(registered.drives.is_empty(), "{:?}", registered.drives);
        assert_eq!(
            registered.unread,
            [(
                dir.path().join("acct-1").join("host.toml"),
                "`registered_repositories` is text, and the runner reads a table of each \
                 drive's repositories"
                    .to_string()
            )]
        );
    }

    /// A value of a named drive that is not a list names its file, and the
    /// file's other drives are read.
    #[test]
    fn a_value_that_is_not_a_list() {
        let dir = tempfile::tempdir().unwrap();
        attach_table(
            dir.path(),
            "acct-1",
            &[("drv-a", None), ("drv-b", None), ("drv-c", None)],
            "{ drv-a = \"agentplot/flume\", drv-b = [\"example/crew\"], drv-c = [\"example/x\", 1] }",
        );
        let registered = read(dir.path());
        assert_eq!(registered.drives, [drive("drv-b", &[], &["example/crew"])]);
        assert_eq!(
            registered.unread,
            [(
                dir.path().join("acct-1").join("host.toml"),
                "`registered_repositories.drv-a` is text, and the runner reads an array of \
                 repositories' addresses; `registered_repositories.drv-c` is an array that \
                 holds more than text, and the runner reads an array of repositories' addresses"
                    .to_string()
            )]
        );
    }

    /// An entry that is no address is passed over and named with its file
    /// and its drive; the drive's other entries are read, and the file is
    /// read.
    #[test]
    fn an_entry_that_is_no_address() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-a", &["agentplot/..", "agentplot/flume"])],
        );
        let registered = read(dir.path());
        assert_eq!(
            registered.drives,
            [drive("drv-a", &[], &["agentplot/flume"])]
        );
        assert!(registered.unread.is_empty(), "{:?}", registered.unread);
        assert_eq!(
            registered.not_addresses,
            [NotAddress {
                file: dir.path().join("acct-1").join("host.toml"),
                drive: "drv-a".to_string(),
                entry: "agentplot/..".to_string(),
            }]
        );
    }

    /// Every file under `folder`, by its path, with its bytes.
    fn listing(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        let mut folders = vec![folder.to_path_buf()];
        while let Some(at) = folders.pop() {
            for entry in fs::read_dir(&at).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    files.insert(path.clone(), fs::read(&path).unwrap());
                }
            }
        }
        files
    }

    /// The folder as it was: a read writes nothing under it, whatever its
    /// files hold.
    #[test]
    fn the_folder_as_it_was() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", Some("Home"))],
            &[("drv-a", &["agentplot/flume", "agentplot/.."])],
        );
        attach_table(dir.path(), "acct-2", &[("drv-b", None)], "[1]");
        fs::create_dir_all(dir.path().join("acct-3")).unwrap();
        fs::write(dir.path().join("acct-3").join("host.toml"), "not = [toml").unwrap();
        let before = listing(dir.path());
        let attachments = Attachments::At(dir.path().to_path_buf());
        attachments.registered();
        attachments.registered();
        assert_eq!(listing(dir.path()), before, "the folder as it was");
    }
}
