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
//!
//! The layer is read over the configuration in memory, at each read of it
//! that serves repositories, and adds repositories without taking any
//! away. A drive of the configuration that names no `cloud_id` first takes
//! the cloud drive that registers the most of its own repositories, as if
//! its local layer set it, and none where two or more register as many; no
//! drive is matched to a cloud drive by its name
//! (`a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names`). A
//! registered repository that a drive of the configuration keeps stays
//! there; else it is kept in the first drive of the configuration that
//! names its cloud drive by `cloud_id` or by the cloud drive it takes; else
//! in a drive of the attachments' own for that cloud drive, named from
//! `host.toml`.

use crate::attached::{self, Attachments};
use crate::config::{self, Address, Config, Drive, RegisteredLayer};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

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

/// `config` with the registered layer `registered` read over it. First,
/// each drive of the configuration that names no `cloud_id` takes the
/// cloud drive that [`take`] gives it, and ties for the ones it gives.
/// Then, for each registered drive in order of id, each of its
/// repositories in order of address: a repository that a drive already
/// keeps, of the configuration or of the attachments' own, stays there, so
/// no repository is kept twice; else it is kept in the first drive of the
/// configuration that names the cloud drive by its `cloud_id` or, naming
/// none, by the cloud drive it takes; else in the cloud drive's drive of
/// the attachments' own, made for it, after every drive of the
/// configuration, named by [`name`]. How the layer was read is `Read`, or
/// `NotRead` with each file that did not read. Nothing is written.
pub fn over(mut config: Config, registered: &Registered) -> Config {
    for drive in config
        .accounts
        .iter_mut()
        .flat_map(|account| &mut account.drives)
    {
        let (taken, tied) = match drive.cloud_id {
            Some(_) => (None, Vec::new()),
            None => take(drive, registered),
        };
        drive.registered_cloud_id = taken;
        drive.tied = tied;
    }
    for drive in &registered.drives {
        for address in &drive.repositories {
            if config.drive_of(address).is_some() {
                continue;
            }
            let naming = config
                .accounts
                .iter_mut()
                .flat_map(|account| &mut account.drives)
                .find(|configured| configured.cloud() == Some(drive.id.as_str()));
            if let Some(configured) = naming {
                configured.registered.push(address.clone());
                continue;
            }
            let at = match config
                .attached_drives
                .iter()
                .position(|attached| attached.cloud_id.as_ref() == Some(&drive.id))
            {
                Some(at) => at,
                None => {
                    let name = name(&config, drive);
                    config.attached_drives.push(Drive {
                        name,
                        repositories: Vec::new(),
                        cloud_id: Some(drive.id.clone()),
                        registered: Vec::new(),
                        registered_cloud_id: None,
                        tied: Vec::new(),
                    });
                    config.attached_drives.len() - 1
                }
            };
            config.attached_drives[at].registered.push(address.clone());
        }
    }
    config.registered = if registered.unread.is_empty() {
        RegisteredLayer::Read
    } else {
        RegisteredLayer::NotRead {
            files: registered.unread.clone(),
        }
    };
    config
}

/// The cloud drive that the configured drive `drive`, naming no
/// `cloud_id`, takes among the drives of `registered`, and the ids of the
/// ones that tie for it: the one that registers more of the drive's own
/// repositories, both layers', than every other; none where two or more
/// register as many and none more, their ids then in order; neither where
/// none registers one. Addresses are compared without case.
fn take(drive: &Drive, registered: &Registered) -> (Option<String>, Vec<String>) {
    let counts: Vec<(&str, usize)> = registered
        .drives
        .iter()
        .map(|cloud| {
            let count = drive
                .repositories
                .iter()
                .filter(|own| cloud.repositories.contains(own))
                .count();
            (cloud.id.as_str(), count)
        })
        .collect();
    let most = counts.iter().map(|(_, count)| *count).max().unwrap_or(0);
    if most == 0 {
        return (None, Vec::new());
    }
    let mut ids: Vec<String> = counts
        .into_iter()
        .filter(|(_, count)| *count == most)
        .map(|(id, _)| id.to_string())
        .collect();
    match ids.len() {
        1 => (ids.pop(), Vec::new()),
        _ => (None, ids),
    }
}

/// `name` in lower case, with each space and each `_` read as `-`: a
/// drive's name in `host.toml` read as a name of the configuration's form.
pub(crate) fn reading(name: &str) -> String {
    name.chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c == ' ' || c == '_' { '-' } else { c })
        .collect()
}

/// The name of the drive of the attachments' own for the cloud drive
/// `drive`, among the drives `config` holds: its first name in
/// `host.toml`, read by [`reading`], where that is of the
/// configuration's form of a drive's name and no drive of `config` has
/// it; else `drive-` and the first eight letters and digits of its id in
/// lower case, with `-2`, `-3` and on where that is taken. A drive of the
/// attachments' own of a smaller id is among `config`'s drives by then.
fn name(config: &Config, drive: &RegisteredDrive) -> String {
    let taken = |name: &str| config.drives().any(|kept| kept.name == name);
    if let Some(first) = drive.names.first() {
        let read = reading(first);
        if config::in_form(&read) && !taken(&read) {
            return read;
        }
    }
    let letters: String = drive
        .id
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(8)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    let base = format!("drive-{letters}");
    let mut name = base.clone();
    let mut next = 2;
    while taken(&name) {
        name = format!("{base}-{next}");
        next += 1;
    }
    name
}

/// The line said of each file whose registered repositories do not read,
/// and why.
pub fn not_read_line(file: &Path, why: &str) -> String {
    format!(
        "boomdrive: {}: the registered repositories are not read, so nothing is let go: {why}",
        file.display()
    )
}

/// The line said once every file reads after one did not.
pub const READ_AGAIN: &str = "boomdrive: the registered repositories are read again";

/// The line said of the cloud drive `id` kept as the drive `drive` of the
/// attachments' own.
pub fn kept_as_line(id: &str, drive: &str) -> String {
    format!(
        "boomdrive: the cloud drive {id} is kept as the drive {drive}, for the repositories \
         registered to it"
    )
}

/// The line said of an entry that is no repository's address.
pub fn not_an_address_line(entry: &NotAddress) -> String {
    format!(
        "boomdrive: {}: the cloud drive {} registers {}, which is no repository's address, so \
         it is passed over",
        entry.file.display(),
        entry.drive,
        entry.entry
    )
}

/// The line said of the configured drive `drive` taking the cloud drive
/// `id`.
pub fn takes_line(drive: &str, id: &str) -> String {
    format!(
        "boomdrive: the drive {drive} takes the cloud drive {id}, which registers its repositories"
    )
}

/// The line said of the configured drive `drive` once it takes the cloud
/// drive `id` no more, and takes none and ties for none.
pub fn takes_no_more_line(drive: &str, id: &str) -> String {
    format!("boomdrive: the drive {drive} takes the cloud drive {id} no more")
}

/// The line said of the configured drive `drive` while the cloud drives
/// `ids` tie for it.
pub fn tied_line(drive: &str, ids: &[String]) -> String {
    format!(
        "boomdrive: the cloud drives {} register as many of the drive {drive}'s repositories, so \
         it takes none and flume host is given nothing: name one as its cloud_id",
        ids.join(", ")
    )
}

/// What the runner last said of the registered layer, kept across a run's
/// keeping passes, so each line is said once each way: each drive of the
/// attachments' own under a name not last said for its id, each file that
/// does not read where its why is not the last said of it, the read-again
/// line once every file reads after one did not, each entry that is no
/// address once while it stands, and what each configured drive takes or
/// ties for where it is not what was last said of it.
#[derive(Debug, Default)]
pub struct Lines {
    said: Mutex<Said>,
}

/// What was last said of what a configured drive takes.
#[derive(Debug, PartialEq, Eq)]
enum Take {
    /// It takes the cloud drive of this id.
    Taken(String),
    /// These cloud drives tie for it, in order.
    Tied(Vec<String>),
}

#[derive(Debug, Default)]
struct Said {
    /// Each cloud drive kept as a drive of the attachments' own, by its
    /// id, with the name last said of it.
    names: BTreeMap<String, String>,
    /// Each file that did not read, with the why last said of it.
    unread: BTreeMap<PathBuf, String>,
    /// Each entry that is no address said while it stands.
    not_addresses: BTreeSet<(PathBuf, String, String)>,
    /// Each configured drive, by its name, with what was last said of
    /// what it takes.
    takes: BTreeMap<String, Take>,
}

impl Lines {
    /// Says, by `say`, the lines of a keeping pass whose configuration,
    /// `config`, holds the registered layer `registered` read over it:
    /// first each file that does not read, or the read-again line, then
    /// each entry that is no address, then each drive of the attachments'
    /// own, then what each configured drive takes or ties for. A drive no
    /// longer kept is forgotten, so it is said again once it is, but not
    /// while a file does not read, since that file may name it. While the
    /// layer is not read, nothing is said of what a drive takes and nothing
    /// of it is forgotten, since a file that does not read may hold the
    /// registration a drive takes its cloud drive from.
    pub fn pass(&self, config: &Config, registered: &Registered, say: &mut dyn FnMut(String)) {
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let was_unread = !said.unread.is_empty();
        for (file, why) in &registered.unread {
            if said.unread.get(file) != Some(why) {
                say(not_read_line(file, why));
                said.unread.insert(file.clone(), why.clone());
            }
        }
        said.unread
            .retain(|file, _| registered.unread.iter().any(|(unread, _)| unread == file));
        if was_unread && registered.unread.is_empty() {
            say(READ_AGAIN.to_string());
        }
        let standing: BTreeSet<(PathBuf, String, String)> = registered
            .not_addresses
            .iter()
            .map(|entry| (entry.file.clone(), entry.drive.clone(), entry.entry.clone()))
            .collect();
        for entry in &registered.not_addresses {
            let key = (entry.file.clone(), entry.drive.clone(), entry.entry.clone());
            if said.not_addresses.insert(key) {
                say(not_an_address_line(entry));
            }
        }
        said.not_addresses.retain(|key| standing.contains(key));
        for drive in &config.attached_drives {
            let Some(id) = &drive.cloud_id else {
                continue;
            };
            if said.names.get(id) != Some(&drive.name) {
                say(kept_as_line(id, &drive.name));
                said.names.insert(id.clone(), drive.name.clone());
            }
        }
        if registered.unread.is_empty() {
            said.names.retain(|id, _| {
                config
                    .attached_drives
                    .iter()
                    .any(|drive| drive.cloud_id.as_ref() == Some(id))
            });
        }
        if let RegisteredLayer::NotRead { .. } = config.registered {
            return;
        }
        for drive in config.configured_drives() {
            let now = match (&drive.registered_cloud_id, drive.tied.as_slice()) {
                (Some(id), _) => Take::Taken(id.clone()),
                (None, []) => continue,
                (None, tied) => Take::Tied(tied.to_vec()),
            };
            if said.takes.get(&drive.name) != Some(&now) {
                say(match &now {
                    Take::Taken(id) => takes_line(&drive.name, id),
                    Take::Tied(ids) => tied_line(&drive.name, ids),
                });
                said.takes.insert(drive.name.clone(), now);
            }
        }
        said.takes.retain(|name, take| {
            let stands = config.configured_drives().any(|drive| {
                drive.name == *name
                    && (drive.registered_cloud_id.is_some() || !drive.tied.is_empty())
            });
            if !stands {
                if let Take::Taken(id) = take {
                    say(takes_no_more_line(name, id));
                }
            }
            stands
        });
    }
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
    use proptest::prelude::*;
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

    /// The configuration `text`, read as the runner reads its file alone.
    fn config(text: &str) -> Config {
        config::parse(text, Path::new("/c/config.toml"), Path::new("/h")).expect("a configuration")
    }

    /// `config` with the registered layer of the accounts folder `folder`
    /// read over it.
    fn over_folder(config: Config, folder: &Path) -> Config {
        over(config, &read(folder))
    }

    /// Each drive `config` keeps, by its name, with the repositories it
    /// keeps, as written.
    fn kept(config: &Config) -> Vec<(String, Vec<String>)> {
        config
            .drives()
            .map(|drive| {
                (
                    drive.name.clone(),
                    drive.kept().map(ToString::to_string).collect(),
                )
            })
            .collect()
    }

    /// The drive `name` keeping `repositories`.
    fn keeps(name: &str, repositories: &[&str]) -> (String, Vec<String>) {
        (
            name.to_string(),
            repositories.iter().map(|text| text.to_string()).collect(),
        )
    }

    /// A repository picked on the page: the drive `home`, naming `drv-a`,
    /// keeps its own `example/crew`, then `agentplot/flume`, and the layer
    /// was read.
    #[test]
    fn a_repository_picked_on_the_page() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-a", &["agentplot/flume"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = [\"example/crew\"]\n\
                 cloud_id = \"drv-a\"\n",
            ),
            dir.path(),
        );
        assert_eq!(
            kept(&config),
            [keeps("home", &["example/crew", "agentplot/flume"])]
        );
        let repositories: Vec<String> = config.repositories().map(ToString::to_string).collect();
        assert_eq!(repositories, ["example/crew", "agentplot/flume"]);
        assert_eq!(config.registered, RegisteredLayer::Read);
        assert!(config.attached_drives.is_empty());
    }

    /// A repository the configuration keeps too stays where it keeps it,
    /// once, whatever its case in `host.toml`.
    #[test]
    fn a_repository_the_configuration_keeps_too() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-a", &["AgentPlot/flume", "example/crew"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = [\"agentplot/flume\"]\n\
                 cloud_id = \"drv-a\"\n",
            ),
            dir.path(),
        );
        assert_eq!(
            kept(&config),
            [keeps("home", &["agentplot/flume", "example/crew"])]
        );
        assert_eq!(
            config.accounts[0].drives[0].registered,
            [address("example/crew")]
        );
    }

    /// A repository another configured drive keeps stays in that drive
    /// alone.
    #[test]
    fn a_repository_another_configured_drive_keeps() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-a", &["agentplot/sluice"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = []\n\
                 cloud_id = \"drv-a\"\n\
                 [accounts.own.drives.work]\n\
                 repositories = [\"agentplot/sluice\"]\n",
            ),
            dir.path(),
        );
        assert_eq!(
            kept(&config),
            [keeps("home", &[]), keeps("work", &["agentplot/sluice"])]
        );
    }

    /// What the configured drive `name` of `config` takes: the cloud drive
    /// it takes, and the ids that tie for it.
    fn taken(config: &Config, name: &str) -> (Option<String>, Vec<String>) {
        let drive = config
            .configured_drives()
            .find(|drive| drive.name == name)
            .expect("a configured drive");
        (drive.registered_cloud_id.clone(), drive.tied.clone())
    }

    /// Takes `id`, and ties for none.
    fn takes(id: &str) -> (Option<String>, Vec<String>) {
        (Some(id.to_string()), Vec::new())
    }

    /// Takes none, and ties for the cloud drives `ids`.
    fn ties(ids: &[&str]) -> (Option<String>, Vec<String>) {
        (None, ids.iter().map(|id| id.to_string()).collect())
    }

    /// A drive that takes its cloud drive: `atlas`, naming no `cloud_id`,
    /// takes `drv-a`, which registers its `example/crew`, and keeps its own,
    /// then `agentplot/flume`.
    #[test]
    fn a_drive_that_takes_its_cloud_drive() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-a", &["example/crew", "agentplot/flume"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.atlas]\n\
                 repositories = [\"example/crew\"]\n",
            ),
            dir.path(),
        );
        assert_eq!(taken(&config, "atlas"), takes("drv-a"));
        assert_eq!(
            config.configured_drives().next().and_then(Drive::cloud),
            Some("drv-a")
        );
        assert_eq!(
            kept(&config),
            [keeps("atlas", &["example/crew", "agentplot/flume"])]
        );
        assert!(config.attached_drives.is_empty());
    }

    /// A drive the runner linked by its name: `afterthought` takes `drv-b`,
    /// which registers its `afterthought/swancloud`, by the registration and
    /// not by the name `host.toml` gives `drv-b`.
    #[test]
    fn a_drive_the_runner_linked_by_its_name() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-b", Some("Afterthought"))],
            &[("drv-b", &["afterthought/swancloud"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.afterthought]\n\
                 repositories = [\"afterthought/swancloud\"]\n",
            ),
            dir.path(),
        );
        assert_eq!(taken(&config, "afterthought"), takes("drv-b"));
        assert_eq!(
            kept(&config),
            [keeps("afterthought", &["afterthought/swancloud"])]
        );
    }

    /// The most of its repositories: `home` takes `drv-a`, which registers
    /// two of its three, over `drv-b`, which registers one, and keeps all
    /// three.
    #[test]
    fn the_most_of_its_repositories() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None), ("drv-b", None)],
            &[
                ("drv-a", &["agentplot/flume", "agentplot/sluice"]),
                ("drv-b", &["example/crew"]),
            ],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = [\"agentplot/flume\", \"agentplot/sluice\", \"example/crew\"]\n",
            ),
            dir.path(),
        );
        assert_eq!(taken(&config, "home"), takes("drv-a"));
        assert_eq!(
            kept(&config),
            [keeps(
                "home",
                &["agentplot/flume", "agentplot/sluice", "example/crew"]
            )]
        );
    }

    /// No drive is matched by its name: `home` takes nothing of `drv-a`,
    /// which `host.toml` names `Home` and which registers none of its
    /// repositories, and `example/crew` is kept in `drive-drva`.
    #[test]
    fn no_drive_is_matched_by_its_name() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", Some("Home"))],
            &[("drv-a", &["example/crew"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = [\"agentplot/flume\"]\n",
            ),
            dir.path(),
        );
        assert_eq!(taken(&config, "home"), (None, vec![]));
        assert_eq!(
            kept(&config),
            [
                keeps("home", &["agentplot/flume"]),
                keeps("drive-drva", &["example/crew"])
            ]
        );
    }

    /// A cloud id wins: `home`, naming `drv-c`, takes no other cloud drive,
    /// though `drv-a` registers its repository, and keeps it.
    #[test]
    fn a_cloud_id_wins() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-a", &["agentplot/flume"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = [\"agentplot/flume\"]\n\
                 cloud_id = \"drv-c\"\n",
            ),
            dir.path(),
        );
        assert_eq!(taken(&config, "home"), (None, vec![]));
        assert_eq!(
            config.configured_drives().next().and_then(Drive::cloud),
            Some("drv-c")
        );
        assert_eq!(kept(&config), [keeps("home", &["agentplot/flume"])]);
    }

    /// A drive whose repositories no cloud drive registers: `garden` takes
    /// no cloud drive.
    #[test]
    fn a_drive_whose_repositories_no_cloud_drive_registers() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-a", &["agentplot/flume"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.garden]\n\
                 repositories = [\"example/crew\"]\n",
            ),
            dir.path(),
        );
        assert_eq!(taken(&config, "garden"), (None, vec![]));
        assert_eq!(
            config.configured_drives().next().and_then(Drive::cloud),
            None
        );
    }

    /// The configuration of `home`, naming no `cloud_id` and keeping
    /// `agentplot/flume` and `example/crew`.
    const HOME: &str = "[accounts.own.drives.home]\n\
                        repositories = [\"agentplot/flume\", \"example/crew\"]\n";

    /// A tie: `drv-a` and `drv-b` each register one of `home`'s two, so it
    /// takes none, ties for both, and keeps both.
    #[test]
    fn a_tie() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None), ("drv-b", None)],
            &[
                ("drv-a", &["agentplot/flume"]),
                ("drv-b", &["example/crew"]),
            ],
        );
        let config = over_folder(config(HOME), dir.path());
        assert_eq!(taken(&config, "home"), ties(&["drv-a", "drv-b"]));
        assert_eq!(
            config.configured_drives().next().and_then(Drive::cloud),
            None
        );
        assert_eq!(
            kept(&config),
            [keeps("home", &["agentplot/flume", "example/crew"])]
        );
    }

    /// A tie broken by a pick: once `drv-a` registers `example/crew` too,
    /// the next read takes `drv-a`.
    #[test]
    fn a_tie_broken_by_a_pick() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None), ("drv-b", None)],
            &[
                ("drv-a", &["agentplot/flume"]),
                ("drv-b", &["example/crew"]),
            ],
        );
        let tied = over_folder(config(HOME), dir.path());
        assert_eq!(taken(&tied, "home"), ties(&["drv-a", "drv-b"]));
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None), ("drv-b", None)],
            &[
                ("drv-a", &["agentplot/flume", "example/crew"]),
                ("drv-b", &["example/crew"]),
            ],
        );
        let picked = over_folder(config(HOME), dir.path());
        assert_eq!(taken(&picked, "home"), takes("drv-a"));
    }

    /// Two configured drives naming one cloud drive: the first of them, in
    /// the configuration's order, keeps its registered repositories.
    #[test]
    fn two_configured_drives_naming_one_cloud_drive() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-a", &["agentplot/flume"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = []\n\
                 cloud_id = \"drv-a\"\n\
                 [accounts.own.drives.work]\n\
                 repositories = []\n\
                 cloud_id = \"drv-a\"\n",
            ),
            dir.path(),
        );
        assert_eq!(
            kept(&config),
            [keeps("home", &["agentplot/flume"]), keeps("work", &[])]
        );
    }

    /// Accounts pinned: the managed layer's `pin` holds no registered
    /// repository, so the drive `home` keeps it and nothing is passed
    /// over.
    #[test]
    fn accounts_pinned() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-a", &["agentplot/flume"])],
        );
        let layers = config::parse_layers(
            "pin = [\"accounts\"]\n\
             [accounts.own.drives.home]\n\
             repositories = []\n\
             cloud_id = \"drv-a\"\n",
            Path::new("/c/config.toml"),
            Some(""),
            Path::new("/c/config.local.toml"),
            Path::new("/h"),
        )
        .expect("a configuration");
        let config = over_folder(layers, dir.path());
        assert_eq!(kept(&config), [keeps("home", &["agentplot/flume"])]);
        assert_eq!(
            config.local,
            config::LocalLayer::Taken {
                passed_over: vec![]
            }
        );
    }

    /// A drive made on the page, which no configured drive names, is kept
    /// as a drive of its own, named from `host.toml`, for its cloud drive,
    /// after the configuration's drives.
    #[test]
    fn a_drive_made_on_the_page() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-b", Some("Fubar"))],
            &[("drv-b", &["example/openmob"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = [\"example/crew\"]\n",
            ),
            dir.path(),
        );
        assert_eq!(
            kept(&config),
            [
                keeps("home", &["example/crew"]),
                keeps("fubar", &["example/openmob"])
            ]
        );
        assert_eq!(
            config.attached_drives,
            [Drive {
                name: "fubar".to_string(),
                repositories: vec![],
                cloud_id: Some("drv-b".to_string()),
                registered: vec![address("example/openmob")],
                registered_cloud_id: None,
                tied: Vec::new(),
            }]
        );
        assert_eq!(
            config
                .drive_of(&address("example/openmob"))
                .map(|drive| &drive.cloud_id),
            Some(&Some("drv-b".to_string()))
        );
    }

    /// A file that does not read leaves the layer not read, naming it, and
    /// what the others register is kept.
    #[test]
    fn a_file_not_read_leaves_the_layer_not_read() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("acct-1")).unwrap();
        fs::write(dir.path().join("acct-1").join("host.toml"), "not = [toml").unwrap();
        attach_registered(
            dir.path(),
            "acct-2",
            &[("drv-a", None)],
            &[("drv-a", &["agentplot/flume"])],
        );
        let config = over_folder(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = []\n\
                 cloud_id = \"drv-a\"\n",
            ),
            dir.path(),
        );
        assert_eq!(kept(&config), [keeps("home", &["agentplot/flume"])]);
        let RegisteredLayer::NotRead { files } = &config.registered else {
            panic!("the layer not read: {:?}", config.registered);
        };
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].0, dir.path().join("acct-1").join("host.toml"));
    }

    /// The name of the drive of the attachments' own that keeps
    /// `repository`, over the configuration `text` and the accounts folder
    /// `folder`.
    fn drive_named(text: &str, folder: &Path, repository: &str) -> String {
        let config = over_folder(config(text), folder);
        config
            .drive_of(&address(repository))
            .expect("a drive keeps it")
            .name
            .clone()
    }

    /// A name with a space is read with a `-` for it.
    #[test]
    fn a_name_with_a_space() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-b", Some("Fubar Drive"))],
            &[("drv-b", &["example/openmob"])],
        );
        assert_eq!(
            drive_named("accounts = {}\n", dir.path(), "example/openmob"),
            "fubar-drive"
        );
    }

    /// A name a configured drive has: the drive is named from its id.
    #[test]
    fn a_name_a_configured_drive_has() {
        let dir = tempfile::tempdir().unwrap();
        let id = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-a", None), (id, Some("Home"))],
            &[(id, &["example/crew"])],
        );
        assert_eq!(
            drive_named(
                "[accounts.own.drives.home]\n\
                 repositories = []\n\
                 cloud_id = \"drv-a\"\n",
                dir.path(),
                "example/crew"
            ),
            "drive-7c9e6679"
        );
    }

    /// No name: the drive is named from its id.
    #[test]
    fn no_name() {
        let dir = tempfile::tempdir().unwrap();
        let id = "16fd2706-8baf-433b-82eb-8c7fada847da";
        attach_registered(
            dir.path(),
            "acct-1",
            &[(id, None)],
            &[(id, &["example/crew"])],
        );
        assert_eq!(
            drive_named("accounts = {}\n", dir.path(), "example/crew"),
            "drive-16fd2706"
        );
    }

    /// One name for two drives: the drive of the smaller id has it, and
    /// the other is named from its id.
    #[test]
    fn one_name_for_two_drives() {
        let dir = tempfile::tempdir().unwrap();
        attach_registered(
            dir.path(),
            "acct-1",
            &[("drv-b", Some("Garden")), ("drv-c", Some("Garden"))],
            &[
                ("drv-b", &["example/openmob"]),
                ("drv-c", &["example/crew"]),
            ],
        );
        let config = over_folder(config("accounts = {}\n"), dir.path());
        assert_eq!(
            kept(&config),
            [
                keeps("garden", &["example/openmob"]),
                keeps("drive-drvc", &["example/crew"])
            ]
        );
    }

    /// A drive's name of the configuration's form.
    fn a_drive_name() -> impl Strategy<Value = String> {
        "[a-z][a-z0-9-]{0,31}"
    }

    /// A drive's id in the cloud: a UUID, an id of the tests' form, or
    /// any text that is not empty.
    fn an_id() -> impl Strategy<Value = String> {
        prop_oneof![
            "[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}",
            "drv-[a-z0-9]{0,3}",
            ".{1,12}",
        ]
    }

    /// A drive's name in `host.toml`, if any: one near another drive's or
    /// a name made from an id, or any text.
    fn a_host_toml_name() -> impl Strategy<Value = Option<String>> {
        prop_oneof![
            Just(None),
            "(Home|home|HOME|Garden|garden|Fubar Drive|fubar_drive|drive-drv|drive-drva|drive-drva-2)"
                .prop_map(Some),
            "[A-Za-z0-9 _-]{0,36}".prop_map(Some),
            ".{0,12}".prop_map(Some),
        ]
    }

    proptest! {
        /// Every drive of the attachments' own is named in the
        /// configuration's form, and its name is given to no other drive,
        /// of the configuration or of the attachments' own
        /// (a-rule-over-every-input-is-one-property-test).
        #[test]
        fn every_drive_of_its_own_is_named_once_and_in_form(
            configured in proptest::collection::btree_set(a_drive_name(), 0..6),
            attached in proptest::collection::btree_map(an_id(), a_host_toml_name(), 1..8),
        ) {
            let mut config = config("accounts = {}\n");
            config.accounts = vec![config::Account {
                name: "own".to_string(),
                control_plane: None,
                drives: configured
                    .iter()
                    .map(|name| Drive {
                        name: name.clone(),
                        repositories: vec![],
                        cloud_id: None,
                        registered: vec![],
                        registered_cloud_id: None,
                        tied: Vec::new(),
                    })
                    .collect(),
            }];
            let registered = Registered {
                drives: attached
                    .iter()
                    .enumerate()
                    .map(|(at, (id, name))| RegisteredDrive {
                        id: id.clone(),
                        names: name.iter().cloned().collect(),
                        repositories: vec![address(&format!("example/r{at}"))],
                    })
                    .collect(),
                ..Registered::default()
            };
            let config = over(config, &registered);
            prop_assert_eq!(config.attached_drives.len(), attached.len());
            let mut names = std::collections::BTreeSet::new();
            for drive in config.drives() {
                prop_assert!(names.insert(drive.name.clone()), "{} named once", drive.name);
            }
            for drive in &config.attached_drives {
                prop_assert!(config::in_form(&drive.name), "{} in form", drive.name);
            }
        }
    }

    proptest! {
        /// The cloud drive a drive takes registers the most of its
        /// repositories: each configured drive naming no `cloud_id` takes
        /// the one cloud drive whose count of its own repositories is above
        /// every other's; where two or more share the greatest count, it
        /// takes none and ties for their ids, in order; where none
        /// registers one, it takes none and ties for none
        /// (a-rule-over-every-input-is-one-property-test).
        #[test]
        fn the_cloud_drive_a_drive_takes_registers_the_most_of_its_repositories(
            configured in proptest::collection::btree_set(a_drive_name(), 1..5),
            owners in proptest::collection::vec(proptest::option::of(0usize..5), 8),
            clouds in proptest::collection::btree_map(
                an_id(),
                proptest::collection::vec((any::<bool>(), any::<bool>()), 8),
                0..5,
            ),
        ) {
            let names: Vec<String> = configured.into_iter().collect();
            let pool: Vec<String> = (0..owners.len()).map(|at| format!("example/r{at}")).collect();
            let own = |drive: usize| -> Vec<&String> {
                pool.iter()
                    .zip(&owners)
                    .filter(|(_, owner)| owner.map(|owner| owner % names.len()) == Some(drive))
                    .map(|(address, _)| address)
                    .collect()
            };
            let mut config = config("accounts = {}\n");
            config.accounts = vec![config::Account {
                name: "own".to_string(),
                control_plane: None,
                drives: names
                    .iter()
                    .enumerate()
                    .map(|(at, name)| Drive {
                        name: name.clone(),
                        repositories: own(at).into_iter().map(|text| address(text)).collect(),
                        cloud_id: None,
                        registered: vec![],
                        registered_cloud_id: None,
                        tied: Vec::new(),
                    })
                    .collect(),
            }];
            let registers: Vec<(String, Vec<String>)> = clouds
                .iter()
                .map(|(id, picks)| {
                    let mut picked: Vec<String> = pool
                        .iter()
                        .zip(picks)
                        .filter(|(_, (picked, _))| *picked)
                        .map(|(text, (_, upper))| match upper {
                            true => text.to_uppercase(),
                            false => text.clone(),
                        })
                        .collect();
                    picked.push(format!("other/{}", id.len()));
                    (id.clone(), picked)
                })
                .collect();
            let registered = Registered {
                drives: registers
                    .iter()
                    .map(|(id, picked)| RegisteredDrive {
                        id: id.clone(),
                        names: vec![],
                        repositories: picked.iter().map(|text| address(text)).collect(),
                    })
                    .collect(),
                ..Registered::default()
            };
            let config = over(config, &registered);
            for (at, name) in names.iter().enumerate() {
                let own: BTreeSet<String> = own(at).into_iter().cloned().collect();
                let counts: Vec<(&String, usize)> = registers
                    .iter()
                    .map(|(id, picked)| {
                        let count = picked
                            .iter()
                            .filter(|text| own.contains(&text.to_lowercase()))
                            .count();
                        (id, count)
                    })
                    .collect();
                let most = counts.iter().map(|(_, count)| *count).max().unwrap_or(0);
                let best: Vec<String> = counts
                    .iter()
                    .filter(|(_, count)| most > 0 && *count == most)
                    .map(|(id, _)| (*id).clone())
                    .collect();
                let expected = match best.as_slice() {
                    [] => (None, vec![]),
                    [one] => (Some(one.clone()), vec![]),
                    several => (None, several.to_vec()),
                };
                prop_assert_eq!(taken(&config, name), expected, "{}", name);
            }
        }
    }

    /// The registered layer of the drives `drives`, each an id with its
    /// name and its repositories, each file of `unread` not read with its
    /// why, and each entry of `not_addresses`, a file, a drive and the
    /// entry.
    fn layer(
        drives: &[(&str, Option<&str>, &[&str])],
        unread: &[(&str, &str)],
        not_addresses: &[(&str, &str, &str)],
    ) -> Registered {
        Registered {
            drives: drives
                .iter()
                .map(|(id, name, repositories)| RegisteredDrive {
                    id: id.to_string(),
                    names: name.iter().map(|name| name.to_string()).collect(),
                    repositories: repositories.iter().map(|text| address(text)).collect(),
                })
                .collect(),
            unread: unread
                .iter()
                .map(|(file, why)| (PathBuf::from(file), why.to_string()))
                .collect(),
            not_addresses: not_addresses
                .iter()
                .map(|(file, drive, entry)| NotAddress {
                    file: PathBuf::from(file),
                    drive: drive.to_string(),
                    entry: entry.to_string(),
                })
                .collect(),
        }
    }

    /// The lines `lines` says of each keeping pass over the registered
    /// layers `passes`, read over a configuration that names no drive.
    fn said(lines: &Lines, passes: &[Registered]) -> Vec<Vec<String>> {
        passes
            .iter()
            .map(|registered| {
                let config = over(config("accounts = {}\n"), registered);
                let mut said = Vec::new();
                lines.pass(&config, registered, &mut |line| said.push(line));
                said
            })
            .collect()
    }

    /// Said once: three passes keep `drv-b` as `fubar`, and only the first
    /// says so.
    #[test]
    fn said_once() {
        let fubar = layer(&[("drv-b", Some("Fubar"), &["example/openmob"])], &[], &[]);
        assert_eq!(
            said(&Lines::default(), &[fubar.clone(), fubar.clone(), fubar]),
            [
                vec![
                    "boomdrive: the cloud drive drv-b is kept as the drive fubar, for the \
                     repositories registered to it"
                        .to_string()
                ],
                vec![],
                vec![]
            ]
        );
    }

    /// A rename in the cloud: the next pass names the drive `garden`, and
    /// keeps its repositories there.
    #[test]
    fn a_rename_in_the_cloud() {
        let fubar = layer(&[("drv-b", Some("Fubar"), &["example/openmob"])], &[], &[]);
        let garden = layer(&[("drv-b", Some("Garden"), &["example/openmob"])], &[], &[]);
        let config = over(config("accounts = {}\n"), &garden);
        assert_eq!(kept(&config), [keeps("garden", &["example/openmob"])]);
        assert_eq!(
            said(&Lines::default(), &[fubar, garden.clone(), garden]),
            [
                vec![kept_as_line("drv-b", "fubar")],
                vec![kept_as_line("drv-b", "garden")],
                vec![]
            ]
        );
    }

    /// A fault said once: three passes with `acct-1/host.toml` not read say
    /// one line naming it, and the pass once it is mended says the
    /// registered repositories are read again; a why that differs is said
    /// again.
    #[test]
    fn a_fault_said_once() {
        let file = "/h/.config/flume/accounts/acct-1/host.toml";
        let broken = layer(&[], &[(file, "is not TOML")], &[]);
        let other = layer(&[], &[(file, "`host_id` is missing")], &[]);
        let mended = layer(&[], &[], &[]);
        assert_eq!(
            said(
                &Lines::default(),
                &[
                    broken.clone(),
                    broken.clone(),
                    broken,
                    mended.clone(),
                    mended
                ]
            ),
            [
                vec![
                    "boomdrive: /h/.config/flume/accounts/acct-1/host.toml: the registered \
                     repositories are not read, so nothing is let go: is not TOML"
                        .to_string()
                ],
                vec![],
                vec![],
                vec![READ_AGAIN.to_string()],
                vec![]
            ]
        );
        let lines = Lines::default();
        let broken = layer(&[], &[(file, "is not TOML")], &[]);
        assert_eq!(
            said(&lines, &[broken, other]),
            [
                vec![not_read_line(Path::new(file), "is not TOML")],
                vec![not_read_line(Path::new(file), "`host_id` is missing")]
            ]
        );
    }

    /// A name of dots: two passes registering `agentplot/..` and
    /// `agentplot/flume` keep `agentplot/flume`, and say once that `drv-a`
    /// registers `agentplot/..`; it is said again once it stands again.
    #[test]
    fn a_name_of_dots() {
        let file = "/h/.config/flume/accounts/acct-1/host.toml";
        let dots = layer(
            &[("drv-a", None, &["agentplot/flume"])],
            &[],
            &[(file, "drv-a", "agentplot/..")],
        );
        let gone = layer(&[("drv-a", None, &["agentplot/flume"])], &[], &[]);
        let config = over(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = []\n\
                 cloud_id = \"drv-a\"\n",
            ),
            &dots,
        );
        assert_eq!(kept(&config), [keeps("home", &["agentplot/flume"])]);
        let line = "boomdrive: /h/.config/flume/accounts/acct-1/host.toml: the cloud drive drv-a \
                    registers agentplot/.., which is no repository's address, so it is passed \
                    over";
        let lines = Lines::default();
        let mut each = Vec::new();
        for registered in [&dots, &dots, &gone, &dots] {
            let mut said = Vec::new();
            lines.pass(&config, registered, &mut |line| said.push(line));
            each.push(said);
        }
        assert_eq!(
            each,
            [
                vec![line.to_string()],
                vec![],
                vec![],
                vec![line.to_string()]
            ]
        );
    }

    /// The lines `lines` says of each keeping pass over the registered
    /// layers `passes`, read over the configuration `text`, that name the
    /// drive `drive`.
    fn said_of(lines: &Lines, text: &str, drive: &str, passes: &[Registered]) -> Vec<Vec<String>> {
        let named = format!("drive {drive}");
        passes
            .iter()
            .map(|registered| {
                let config = over(config(text), registered);
                let mut said = Vec::new();
                lines.pass(&config, registered, &mut |line| {
                    if line.contains(&named) {
                        said.push(line);
                    }
                });
                said
            })
            .collect()
    }

    /// The configuration of `home`, naming no `cloud_id` and keeping
    /// `agentplot/flume`, `example/crew` and `example/openmob`.
    const HOMES: &str = "[accounts.own.drives.home]\n\
                         repositories = [\"agentplot/flume\", \"example/crew\", \"example/openmob\"]\n";

    /// A take said once: three passes read `home` as taking `drv-a`, and
    /// only the first says so.
    #[test]
    fn a_take_said_once() {
        let taking = layer(&[("drv-a", None, &["agentplot/flume"])], &[], &[]);
        assert_eq!(
            said_of(
                &Lines::default(),
                HOMES,
                "home",
                &[taking.clone(), taking.clone(), taking]
            ),
            [
                vec![
                    "boomdrive: the drive home takes the cloud drive drv-a, which registers its \
                     repositories"
                        .to_string()
                ],
                vec![],
                vec![]
            ]
        );
    }

    /// A take that ends: once `drv-a` registers none of `home`'s
    /// repositories, the next pass says it takes `drv-a` no more, and the
    /// pass after says nothing of it.
    #[test]
    fn a_take_that_ends() {
        let taking = layer(&[("drv-a", None, &["agentplot/flume"])], &[], &[]);
        let ended = layer(&[("drv-a", None, &["example/other"])], &[], &[]);
        assert_eq!(
            said_of(
                &Lines::default(),
                HOMES,
                "home",
                &[taking, ended.clone(), ended]
            ),
            [
                vec![takes_line("home", "drv-a")],
                vec!["boomdrive: the drive home takes the cloud drive drv-a no more".to_string()],
                vec![]
            ]
        );
    }

    /// Nothing of a take said while a file does not read: `home` took
    /// `drv-a`, which only `acct-1/host.toml` names; while that file does
    /// not read for two passes, nothing is said of what `home` takes, nor
    /// at the pass after it is mended.
    #[test]
    fn nothing_of_a_take_said_while_a_file_does_not_read() {
        let file = "/h/.config/flume/accounts/acct-1/host.toml";
        let taking = layer(&[("drv-a", None, &["agentplot/flume"])], &[], &[]);
        let broken = layer(&[], &[(file, "is not TOML")], &[]);
        assert_eq!(
            said_of(
                &Lines::default(),
                HOMES,
                "home",
                &[taking.clone(), broken.clone(), broken, taking]
            ),
            [vec![takes_line("home", "drv-a")], vec![], vec![], vec![]]
        );
    }

    /// A tie said once: three passes read `home` tied between `drv-a` and
    /// `drv-b`, and only the first says so.
    #[test]
    fn a_tie_said_once() {
        let tied = layer(
            &[
                ("drv-a", None, &["agentplot/flume"]),
                ("drv-b", None, &["example/crew"]),
            ],
            &[],
            &[],
        );
        assert_eq!(
            said_of(
                &Lines::default(),
                HOMES,
                "home",
                &[tied.clone(), tied.clone(), tied]
            ),
            [
                vec![
                    "boomdrive: the cloud drives drv-a, drv-b register as many of the drive \
                     home's repositories, so it takes none and flume host is given nothing: name \
                     one as its cloud_id"
                        .to_string()
                ],
                vec![],
                vec![]
            ]
        );
    }

    /// A third drive ties: once `drv-c` registers as many of `home`'s
    /// repositories as `drv-a` and `drv-b`, the next pass says the tie
    /// again, naming the three.
    #[test]
    fn a_third_drive_ties() {
        let two = layer(
            &[
                ("drv-a", None, &["agentplot/flume"]),
                ("drv-b", None, &["example/crew"]),
            ],
            &[],
            &[],
        );
        let three = layer(
            &[
                ("drv-a", None, &["agentplot/flume"]),
                ("drv-b", None, &["example/crew"]),
                ("drv-c", None, &["example/openmob"]),
            ],
            &[],
            &[],
        );
        let ids = |ids: &[&str]| -> Vec<String> { ids.iter().map(|id| id.to_string()).collect() };
        assert_eq!(
            said_of(
                &Lines::default(),
                HOMES,
                "home",
                &[two, three.clone(), three]
            ),
            [
                vec![tied_line("home", &ids(&["drv-a", "drv-b"]))],
                vec![tied_line("home", &ids(&["drv-a", "drv-b", "drv-c"]))],
                vec![]
            ]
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
        over(config("accounts = {}\n"), &attachments.registered());
        assert_eq!(listing(dir.path()), before, "the folder as it was");
    }
}
