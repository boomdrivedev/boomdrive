//! The drives the host's attachments name, and the drive each launch
//! names.
//!
//! `flume host attach` writes one `host.toml` for each account, at
//! `$XDG_CONFIG_HOME/flume/accounts/<account id>/host.toml`, else under
//! `~/.config/flume/accounts`, each naming the drives its account held
//! at the attach (a-hosts-attachment-lies-in-flumes-configuration-folder).
//! The runner reads them by the rule flume reads them by: each `host.toml`
//! of the accounts folder that `weir-attach` reads, each drive once, in
//! order of its id; a file that does not read names no drive. It reads
//! them only through `weir_attach::read_attachment`, which reads the file
//! alone and no key, and writes nothing in the folder
//! (a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer).
//!
//! A launch names the `cloud_id` of the configured drive that keeps its
//! repository, where an attachment of the host names it; and `local`
//! otherwise: where that drive names no `cloud_id`, and where no
//! attachment names the one it names, as on a host with no attachment
//! (a-host-that-is-not-attached-serves-one-drive-named-local). It never
//! names a drive in the cloud that the launch's own drive does not name
//! (a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names;
//! a-places-drive-is-the-one-its-launch-names). A `cloud_id` that no
//! attachment names is said once while it stands, so a person sees why
//! that drive's places stay on the host.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The file that holds one account's attachment, in that account's folder.
const FILE: &str = "host.toml";

/// The drive a launch names where no attachment names its drive's cloud
/// drive: the host's own
/// (a-host-that-is-not-attached-serves-one-drive-named-local).
pub const LOCAL: &str = "local";

/// The drive in the cloud that a launch's own drive names: the configured
/// drive that keeps the launch's repository, by its name, and its
/// `cloud_id` (a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloudDrive {
    /// The configured drive's name.
    pub drive: String,
    /// Its `cloud_id`, the id of its drive in the cloud as `host.toml`
    /// names it.
    pub id: String,
}

/// Where the runner finds the host's attachments: the accounts folder by
/// the rule of [`accounts_from`] over the environment it started in, found
/// again at each read, as [`crate::flume_host::Where`] keeps the variables
/// it reads; or at a folder a test gives.
#[derive(Clone, Debug)]
pub enum Attachments {
    Env(Vec<(String, OsString)>),
    At(PathBuf),
}

impl Attachments {
    /// The variables of `var` that [`accounts_from`] reads.
    pub fn from_env(var: impl Fn(&str) -> Option<OsString>) -> Attachments {
        Attachments::Env(
            ["XDG_CONFIG_HOME", "HOME"]
                .into_iter()
                .filter_map(|name| var(name).map(|value| (name.to_string(), value)))
                .collect(),
        )
    }

    /// The accounts folder, or none where neither variable names one.
    pub fn folder(&self) -> Option<PathBuf> {
        match self {
            Attachments::At(folder) => Some(folder.clone()),
            Attachments::Env(vars) => accounts_from(|name| {
                vars.iter()
                    .find(|(key, _)| key == name)
                    .map(|(_, value)| value.clone())
            }),
        }
    }

    /// Each drive id the attachments name, read now: each once, sorted.
    /// No folder, a missing folder, a folder that cannot be read and a file
    /// that does not read name no drive. They are the ids of [`Self::named`].
    pub fn drives(&self) -> Vec<String> {
        self.named().into_iter().map(|named| named.id).collect()
    }

    /// Each drive the attachments name, read now, with each name a
    /// `host.toml` gives it: each id once, sorted.
    pub fn named(&self) -> Vec<Named> {
        self.folder()
            .map(|folder| named_in(&folder))
            .unwrap_or_default()
    }

    /// The drive a launch names, from the drive in the cloud its
    /// repository's configured drive names, `cloud_drive`, none where it
    /// names none, and the drives the attachments name, read now.
    pub fn target(&self, cloud_drive: Option<CloudDrive>) -> Target {
        target_in(&self.named(), cloud_drive)
    }

    /// Each attachment of the host that `weir_attach` reads, read now, in
    /// order of its account folder's name. No folder, a missing folder and
    /// a file that does not read give none.
    pub fn read(&self) -> Vec<weir_attach::Attachment> {
        self.folder()
            .map(|folder| attachments_in(&folder))
            .unwrap_or_default()
            .into_iter()
            .filter_map(|account| account.read.ok())
            .collect()
    }
}

/// The drive a launch names, from the drive in the cloud its repository's
/// configured drive names, `cloud_drive`, none where it names none, and
/// the drives the attachments name, `named`, as one read gave them.
pub fn target_in(named: &[Named], cloud_drive: Option<CloudDrive>) -> Target {
    let Some(CloudDrive { drive, id }) = cloud_drive else {
        return Target::Local;
    };
    if named.iter().any(|attached| attached.id == id) {
        Target::Cloud { drive, id }
    } else {
        Target::Unattached { drive, id }
    }
}

/// flume's accounts folder for the process whose environment `var` reads:
/// `$XDG_CONFIG_HOME/flume/accounts` where it names an absolute folder,
/// else `$HOME/.config/flume/accounts`, as flume finds its configuration
/// folder; none where neither is set.
pub fn accounts_from(var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let config = match var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
    {
        Some(dir) => dir,
        None => PathBuf::from(var("HOME")?).join(".config"),
    };
    Some(config.join("flume").join("accounts"))
}

/// A drive that the host's attachments name: its id, and each name that a
/// `host.toml` gives it, the drive's name in the cloud as `flume host
/// attach` wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// The drive's id.
    pub id: String,
    /// Each name a `host.toml` gives the drive, each once, in order of the
    /// account folders; none where every file names it with no name.
    pub names: Vec<String>,
}

/// Each drive id that the `host.toml` of an account under `folder` names
/// where `weir_attach` reads it, the accounts in order of their folder's
/// name, each id once, sorted.
pub fn drives_in(folder: &Path) -> Vec<String> {
    named_in(folder).into_iter().map(|named| named.id).collect()
}

/// One account's `host.toml`, as a walk of the accounts folder read it:
/// the file, and its attachment, or the words of why it does not read.
#[derive(Debug)]
pub struct AccountFile {
    /// The file, `<accounts>/<account>/host.toml`.
    pub file: PathBuf,
    /// Its attachment as `weir_attach` reads it, or why it does not read,
    /// in words that do not name the file.
    pub read: Result<weir_attach::Attachment, String>,
}

/// Each `<account>/host.toml` under `folder` that is there, in one walk of
/// the folder, in order of its account folder's name, each with its
/// attachment or why it does not read. No folder, a folder that cannot be
/// read and a file that is gone by its read give none.
pub fn attachments_in(folder: &Path) -> Vec<AccountFile> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path().join(FILE))
        .filter(|path| path.exists())
        .collect();
    files.sort();
    files
        .into_iter()
        .filter_map(|file| match weir_attach::read_attachment(&file) {
            Ok(Some(attachment)) => Some(AccountFile {
                file,
                read: Ok(attachment),
            }),
            Ok(None) => None,
            Err(error) => Some(AccountFile {
                file,
                read: Err(unread(&error)),
            }),
        })
        .collect()
}

/// Why a `host.toml` does not read, in words that do not name the file:
/// each of weir's refusals, its key first where it names one, or the
/// error of its read.
fn unread(error: &weir_attach::AttachmentError) -> String {
    match error {
        weir_attach::AttachmentError::Io { error, .. } => format!("it cannot be read: {error}"),
        weir_attach::AttachmentError::Refused { refusals, .. } => refusals
            .iter()
            .map(|refusal| match refusal.key.as_str() {
                "" => refusal.reason.clone(),
                key => format!("`{key}` {}", refusal.reason),
            })
            .collect::<Vec<_>>()
            .join("; "),
        other => other.to_string(),
    }
}

/// Each drive that the `host.toml` of an account under `folder` names
/// where `weir_attach` reads it, in one walk of the folder, the accounts in
/// order of their folder's name: each id once, sorted, with each name the
/// files give it, each once, in the order the files give them.
pub fn named_in(folder: &Path) -> Vec<Named> {
    let mut drives: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for drive in attachments_in(folder)
        .into_iter()
        .filter_map(|account| account.read.ok())
        .flat_map(|attachment| attachment.drives)
    {
        let names = drives.entry(drive.id).or_default();
        if let Some(name) = drive.name {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    drives
        .into_iter()
        .map(|(id, names)| Named { id, names })
        .collect()
}

/// The drive a launch names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// The launch's drive, `drive`, names the drive in the cloud `id`,
    /// which an attachment of the host names: the launch names it.
    Cloud { drive: String, id: String },
    /// The launch's drive names the drive in the cloud `id`, which no
    /// attachment of the host names: the launch names `local`.
    Unattached { drive: String, id: String },
    /// The launch's drive names no drive in the cloud: the launch names
    /// `local`.
    Local,
}

impl Target {
    /// The drive's id, as `flume launch --drive` takes it: the drive in
    /// the cloud, else `local`.
    pub fn id(&self) -> &str {
        match self {
            Target::Cloud { id, .. } => id,
            Target::Unattached { .. } | Target::Local => LOCAL,
        }
    }
}

/// What the runner last said of each drive whose `cloud_id` no attachment
/// names, kept across a part's control passes beside its
/// [`crate::carry::Least`]: for each drive, the `cloud_id` it last said,
/// so the line is said once while it stands, and again once it changes.
#[derive(Debug, Default)]
pub struct Unattached {
    said: RefCell<BTreeMap<String, String>>,
}

impl Unattached {
    /// Takes the drive a launch of the part `label` names, and says the
    /// line where its drive's `cloud_id` is unattached and is not the one
    /// last said for that drive. A drive whose `cloud_id` is attached is
    /// forgotten, so its line is said again once no attachment names it.
    pub fn read(&self, label: &str, target: &Target, say: &mut dyn FnMut(String)) {
        match target {
            Target::Local => {}
            Target::Cloud { drive, .. } => {
                self.said.borrow_mut().remove(drive);
            }
            Target::Unattached { drive, id } => {
                if self.said.borrow().get(drive) == Some(id) {
                    return;
                }
                say(format!(
                    "boomdrive: {label}: the drive {drive} names the cloud drive {id}, which no \
                     attachment of the host names, so each place of it goes to the drive {LOCAL}"
                ));
                self.said.borrow_mut().insert(drive.clone(), id.clone());
            }
        }
    }
}

/// `account`'s `host.toml` under `accounts`, written by weir's own write
/// at a cloud origin where nothing answers, naming each drive of `drives`
/// by its id with its name, where it has one: the attachments a unit
/// reads.
#[cfg(test)]
pub(crate) fn attach_named(accounts: &Path, account: &str, drives: &[(&str, Option<&str>)]) {
    attach_with(accounts, account, drives, toml::Table::new());
}

/// `account`'s `host.toml` under `accounts`, as [`attach_named`] writes
/// it, whose `registered_repositories` gives each drive id of
/// `registered` its array of addresses, as flume host writes the table:
/// the attachments a unit of the registered repositories reads.
#[cfg(test)]
pub(crate) fn attach_registered(
    accounts: &Path,
    account: &str,
    drives: &[(&str, Option<&str>)],
    registered: &[(&str, &[&str])],
) {
    let table: toml::Table = registered
        .iter()
        .map(|(id, addresses)| {
            let addresses = addresses
                .iter()
                .map(|address| toml::Value::from(*address))
                .collect();
            ((*id).to_string(), toml::Value::Array(addresses))
        })
        .collect();
    let mut tools = toml::Table::new();
    tools.insert(
        "registered_repositories".to_string(),
        toml::Value::Table(table),
    );
    attach_with(accounts, account, drives, tools);
}

/// `account`'s `host.toml` under `accounts`, as [`attach_named`] writes
/// it, holding `tools` beside weir's keys.
#[cfg(test)]
pub(crate) fn attach_with(
    accounts: &Path,
    account: &str,
    drives: &[(&str, Option<&str>)],
    tools: toml::Table,
) {
    let folder = accounts.join(account);
    std::fs::create_dir_all(&folder).unwrap();
    let attachment = weir_attach::Attachment {
        host_id: format!("hst-{}", "0".repeat(32)),
        account_id: account.to_string(),
        cloud_origin: weir_attach::Origin::read("http://127.0.0.1:9").unwrap(),
        drives: drives
            .iter()
            .map(|(id, name)| weir_attach::Drive {
                id: (*id).to_string(),
                name: name.map(str::to_string),
                stores: Vec::new(),
            })
            .collect(),
        tools,
    };
    weir_attach::write_attachment(&folder.join(FILE), &attachment).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;

    /// `account`'s `host.toml` under `accounts`, naming `drives` with no
    /// name.
    fn attach(accounts: &Path, account: &str, drives: &[&str]) {
        let drives: Vec<(&str, Option<&str>)> = drives.iter().map(|id| (*id, None)).collect();
        attach_named(accounts, account, &drives);
    }

    /// Each attached drive with its names: one id that two files name with
    /// two names holds both, and a drive written with no name has none.
    #[test]
    fn each_attached_drive_with_its_names() {
        let dir = tempfile::tempdir().unwrap();
        attach_named(
            dir.path(),
            "acct-1",
            &[("drv-a", Some("BoomDrive")), ("drv-b", None)],
        );
        attach_named(dir.path(), "acct-2", &[("drv-a", Some("Boom Drive"))]);
        let attachments = Attachments::At(dir.path().to_path_buf());
        assert_eq!(
            attachments.named(),
            [
                Named {
                    id: "drv-a".to_string(),
                    names: vec!["BoomDrive".to_string(), "Boom Drive".to_string()],
                },
                Named {
                    id: "drv-b".to_string(),
                    names: vec![],
                },
            ]
        );
        assert_eq!(attachments.drives(), ["drv-a", "drv-b"]);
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

    /// The cloud drive `id` of the configured drive `drive`.
    fn cloud(drive: &str, id: &str) -> Option<CloudDrive> {
        Some(CloudDrive {
            drive: drive.to_string(),
            id: id.to_string(),
        })
    }

    /// The target of a launch whose drive `drive` is attached at `id`.
    fn attached(drive: &str, id: &str) -> Target {
        Target::Cloud {
            drive: drive.to_string(),
            id: id.to_string(),
        }
    }

    /// The target of a launch whose drive `drive` names `id`, unattached.
    fn unattached(drive: &str, id: &str) -> Target {
        Target::Unattached {
            drive: drive.to_string(),
            id: id.to_string(),
        }
    }

    /// A drive whose cloud drive is attached: the launch names that cloud
    /// drive.
    #[test]
    fn a_drive_whose_cloud_drive_is_attached() {
        let dir = tempfile::tempdir().unwrap();
        attach(dir.path(), "acct-1", &["drv-a"]);
        let attachments = Attachments::At(dir.path().to_path_buf());
        assert_eq!(attachments.drives(), ["drv-a"]);
        let target = attachments.target(cloud("home", "drv-a"));
        assert_eq!(target, attached("home", "drv-a"));
        assert_eq!(target.id(), "drv-a");
    }

    /// Each drive to its own cloud drive.
    #[test]
    fn each_drive_to_its_own_cloud_drive() {
        let dir = tempfile::tempdir().unwrap();
        attach(dir.path(), "acct-1", &["drv-a"]);
        attach(dir.path(), "acct-2", &["drv-b"]);
        let attachments = Attachments::At(dir.path().to_path_buf());
        assert_eq!(attachments.target(cloud("home", "drv-a")).id(), "drv-a");
        assert_eq!(attachments.target(cloud("work", "drv-b")).id(), "drv-b");
    }

    /// A drive that names no cloud drive on an attached host: the launch
    /// names `local`.
    #[test]
    fn a_drive_that_names_no_cloud_drive_on_an_attached_host() {
        let dir = tempfile::tempdir().unwrap();
        attach(dir.path(), "acct-1", &["drv-a"]);
        let attachments = Attachments::At(dir.path().to_path_buf());
        assert_eq!(attachments.target(None), Target::Local);
        assert_eq!(attachments.target(None).id(), "local");
    }

    /// A host attached to none, by a missing folder or an empty one: the
    /// launch names `local`.
    #[test]
    fn a_host_attached_to_none() {
        let dir = tempfile::tempdir().unwrap();
        let missing = Attachments::At(dir.path().join("accounts"));
        assert_eq!(missing.drives(), [] as [String; 0]);
        let target = missing.target(cloud("home", "drv-a"));
        assert_eq!(target, unattached("home", "drv-a"));
        assert_eq!(target.id(), "local");
        let empty = Attachments::At(dir.path().to_path_buf());
        assert_eq!(empty.target(cloud("home", "drv-a")).id(), "local");
    }

    /// A `host.toml` as Flume v0.62.1 writes it, by weir's own write, whose
    /// drives list the stores the cloud keeps for each, and one whose
    /// drives give no `stores`, as a Flume before v0.60.1 wrote it: each
    /// reads, with its stores, and names the same drives.
    #[test]
    fn a_host_toml_that_lists_stores_and_one_that_lists_none() {
        let head = format!(
            "{}\n\
             format = \"weir-attachment/1\"\n\
             host_id = \"hst-{}\"\n\
             account_id = \"acct-1\"\n\
             cloud_origin = \"http://127.0.0.1:9\"\n",
            weir_attach::ATTACH_LINE,
            "0".repeat(32)
        );
        let listed = format!(
            "{head}\n\
             [[drives]]\n\
             id = \"drv-a\"\n\
             name = \"Atlas\"\n\
             stores = [\"flume\", \"millpond\"]\n\n\
             [[drives]]\n\
             id = \"drv-b\"\n\
             stores = []\n"
        );
        let none = format!(
            "{head}\n\
             [[drives]]\n\
             id = \"drv-a\"\n\
             name = \"Atlas\"\n\n\
             [[drives]]\n\
             id = \"drv-b\"\n"
        );
        let cases: [(&str, &str, &[&str]); 2] = [
            ("lists stores", &listed, &["flume", "millpond"]),
            ("lists none", &none, &[]),
        ];
        for (case, text, stores) in cases {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("acct-1").join(FILE);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, text).unwrap();
            let attachments = Attachments::At(dir.path().to_path_buf());
            let read = attachments.read();
            assert_eq!(read.len(), 1, "{case}");
            assert_eq!(read[0].drives[0].stores, stores, "{case}");
            assert!(read[0].drives[1].stores.is_empty(), "{case}");
            let named = attachments.named();
            assert_eq!(attachments.drives(), ["drv-a", "drv-b"], "{case}");
            assert_eq!(named[0].names, ["Atlas"], "{case}");
            let target = attachments.target(cloud("home", "drv-a"));
            assert_eq!(target, attached("home", "drv-a"), "{case}");
        }
        // The first text is what weir's write, Flume's own, gives.
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(FILE);
        fs::write(&file, &listed).unwrap();
        let read = weir_attach::read_attachment(&file).unwrap().unwrap();
        weir_attach::write_attachment(&file, &read).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), listed);
    }

    /// Two accounts that name one drive: it is named once.
    #[test]
    fn two_accounts_that_name_one_drive() {
        let dir = tempfile::tempdir().unwrap();
        attach(dir.path(), "acct-1", &["drv-a"]);
        attach(dir.path(), "acct-2", &["drv-a"]);
        let attachments = Attachments::At(dir.path().to_path_buf());
        assert_eq!(attachments.drives(), ["drv-a"]);
        assert_eq!(attachments.target(cloud("home", "drv-a")).id(), "drv-a");
    }

    /// A `host.toml` that does not read names no drive, and the others
    /// stand; a file in the accounts folder that is no account's folder
    /// names none either.
    #[test]
    fn a_host_toml_that_does_not_read() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("acct-1")).unwrap();
        fs::write(dir.path().join("acct-1").join(FILE), "not = [toml").unwrap();
        attach(dir.path(), "acct-2", &["drv-a"]);
        fs::write(dir.path().join("notes"), "a file of a person's").unwrap();
        let attachments = Attachments::At(dir.path().to_path_buf());
        assert_eq!(attachments.drives(), ["drv-a"]);
        assert_eq!(attachments.target(cloud("home", "drv-a")).id(), "drv-a");
    }

    /// The walk gives each account's file in order of its folder's name,
    /// with its attachment or why it does not read, naming no file in the
    /// words; a folder with no `host.toml` gives none.
    #[test]
    fn each_file_with_its_attachment_or_why() {
        let dir = tempfile::tempdir().unwrap();
        attach(dir.path(), "acct-2", &["drv-b"]);
        fs::create_dir_all(dir.path().join("acct-1")).unwrap();
        fs::write(dir.path().join("acct-1").join(FILE), "not = [toml").unwrap();
        fs::create_dir_all(dir.path().join("acct-3")).unwrap();
        let read = attachments_in(dir.path());
        let files: Vec<&Path> = read.iter().map(|account| account.file.as_path()).collect();
        assert_eq!(
            files,
            [
                dir.path().join("acct-1").join(FILE),
                dir.path().join("acct-2").join(FILE)
            ]
        );
        let why = read[0].read.as_ref().unwrap_err();
        assert!(why.contains("is not TOML"), "{why}");
        assert!(!why.contains("acct-1"), "{why}");
        assert_eq!(read[1].read.as_ref().unwrap().drives[0].id, "drv-b");
        assert!(attachments_in(&dir.path().join("none")).is_empty());
    }

    /// An attachment made while the runner runs: each read finds the files
    /// as they stand.
    #[test]
    fn an_attachment_made_while_the_runner_runs() {
        let dir = tempfile::tempdir().unwrap();
        let attachments = Attachments::At(dir.path().join("accounts"));
        assert_eq!(attachments.target(cloud("home", "drv-a")).id(), "local");
        attach(&dir.path().join("accounts"), "acct-1", &["drv-a"]);
        assert_eq!(attachments.target(cloud("home", "drv-a")).id(), "drv-a");
    }

    /// A scratch configuration home: the folder is found from
    /// `XDG_CONFIG_HOME`, and left as it was.
    #[test]
    fn a_scratch_configuration_home() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config");
        let home = dir.path().join("home");
        attach(&config.join("flume").join("accounts"), "acct-1", &["drv-a"]);
        attach(
            &home.join(".config").join("flume").join("accounts"),
            "acct-1",
            &["drv-h"],
        );
        let before = listing(dir.path());
        let attachments = Attachments::from_env(|name| match name {
            "XDG_CONFIG_HOME" => Some(config.clone().into_os_string()),
            "HOME" => Some(home.clone().into_os_string()),
            _ => None,
        });
        assert_eq!(
            attachments.folder(),
            Some(config.join("flume").join("accounts"))
        );
        assert_eq!(attachments.drives(), ["drv-a"]);
        assert_eq!(listing(dir.path()), before, "the folder as it was");
    }

    /// No `XDG_CONFIG_HOME`: the folder is found under `HOME`, as it is
    /// where `XDG_CONFIG_HOME` names no absolute folder.
    #[test]
    fn no_xdg_config_home() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        attach(
            &home.join(".config").join("flume").join("accounts"),
            "acct-1",
            &["drv-a"],
        );
        let unset = Attachments::from_env(|name| match name {
            "HOME" => Some(home.clone().into_os_string()),
            _ => None,
        });
        assert_eq!(unset.drives(), ["drv-a"]);
        let relative = Attachments::from_env(|name| match name {
            "XDG_CONFIG_HOME" => Some("config".into()),
            "HOME" => Some(home.clone().into_os_string()),
            _ => None,
        });
        assert_eq!(relative.drives(), ["drv-a"]);
        let neither = Attachments::from_env(|_| None);
        assert_eq!(neither.folder(), None);
        assert_eq!(neither.target(cloud("home", "drv-a")).id(), "local");
    }

    /// What `unattached` says of the targets `read`, in turn, each a
    /// launch's.
    fn said(unattached: &Unattached, reads: &[Target]) -> Vec<Vec<String>> {
        reads
            .iter()
            .map(|target| {
                let mut lines = Vec::new();
                unattached.read("home", target, &mut |line| lines.push(line));
                lines
            })
            .collect()
    }

    /// The line said of the drive `drive` naming `id`, unattached.
    fn line(drive: &str, id: &str) -> String {
        format!(
            "boomdrive: home: the drive {drive} names the cloud drive {id}, which no attachment \
             of the host names, so each place of it goes to the drive local"
        )
    }

    /// An unattached `cloud_id` is said once while it stands.
    #[test]
    fn said_once_while_it_stands() {
        let lines = Unattached::default();
        assert_eq!(
            said(
                &lines,
                &[unattached("home", "drv-a"), unattached("home", "drv-a"),]
            ),
            [vec![line("home", "drv-a")], vec![]]
        );
    }

    /// An unattached `cloud_id` is said again once it changes: again once
    /// an attachment has named it and then names it no more, and again for
    /// another `cloud_id` of the drive, over the attachments as they stand
    /// at each read.
    #[test]
    fn said_again_once_it_changes() {
        let dir = tempfile::tempdir().unwrap();
        let accounts = dir.path().join("accounts");
        let attachments = Attachments::At(accounts.clone());
        let lines = Unattached::default();
        let read = |target: Target| said(&lines, &[target]).remove(0);
        let first = attachments.target(cloud("home", "drv-a"));
        assert_eq!(read(first), [line("home", "drv-a")]);
        attach(&accounts, "acct-1", &["drv-a"]);
        let second = attachments.target(cloud("home", "drv-a"));
        assert_eq!(second.id(), "drv-a");
        assert_eq!(read(second), [] as [String; 0]);
        fs::remove_file(accounts.join("acct-1").join(FILE)).unwrap();
        let third = attachments.target(cloud("home", "drv-a"));
        assert_eq!(read(third), [line("home", "drv-a")]);
        let other = attachments.target(cloud("home", "drv-c"));
        assert_eq!(read(other), [line("home", "drv-c")]);
    }

    /// Each drive is said of its own.
    #[test]
    fn each_drive_said_of_its_own() {
        let lines = Unattached::default();
        assert_eq!(
            said(
                &lines,
                &[unattached("home", "drv-a"), unattached("work", "drv-b")]
            ),
            [vec![line("home", "drv-a")], vec![line("work", "drv-b")]]
        );
    }

    /// A drive with no cloud id says nothing.
    #[test]
    fn a_drive_with_no_cloud_id_says_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let attachments = Attachments::At(dir.path().to_path_buf());
        let target = attachments.target(None);
        assert_eq!(target.id(), "local");
        assert_eq!(
            said(&Unattached::default(), &[target]),
            [vec![]] as [Vec<String>; 1]
        );
    }
}
