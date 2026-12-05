//! The drives the host's attachments name, and the drive each launch
//! names (the change the-runner-launches-into-each-drives-store, design
//! Decisions 2 and 3).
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
//! A launch names the one drive the attachments name; `local` where they
//! name none, as on a host with no attachment
//! (a-host-that-is-not-attached-serves-one-drive-named-local); and `local`
//! where they name more than one, since no offer tells which drive a
//! launch is of, and the runner guesses none
//! (a-places-drive-is-the-one-its-launch-names;
//! the-runner-launches-into-the-one-drive-its-host-is-attached-to).

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The file that holds one account's attachment, in that account's folder.
const FILE: &str = "host.toml";

/// The drive a launch names where the attachments name no one drive: the
/// host's own (a-host-that-is-not-attached-serves-one-drive-named-local).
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
    /// that does not read name no drive.
    pub fn drives(&self) -> Vec<String> {
        self.folder()
            .map(|folder| drives_in(&folder))
            .unwrap_or_default()
    }

    /// The drive a launch names, read now.
    pub fn drive(&self) -> Drive {
        Drive::of(self.drives())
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

/// Each drive id that the `host.toml` of an account under `folder` names
/// where `weir_attach` reads it, the accounts in order of their folder's
/// name, each id once, sorted.
pub fn drives_in(folder: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path().join(FILE))
        .filter(|path| path.exists())
        .collect();
    files.sort();
    let drives: BTreeSet<String> = files
        .iter()
        .filter_map(|path| weir_attach::read_attachment(path).ok().flatten())
        .flat_map(|attachment| attachment.drives.into_iter().map(|drive| drive.id))
        .collect();
    drives.into_iter().collect()
}

/// The drive a launch names, by the drives the attachments name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drive {
    /// The attachments name this one drive.
    One(String),
    /// They name none.
    None,
    /// They name these, more than one, each once, sorted.
    Several(Vec<String>),
}

impl Drive {
    /// The drive a launch names where the attachments name `drives`.
    pub fn of(mut drives: Vec<String>) -> Drive {
        match drives.len() {
            0 => Drive::None,
            1 => Drive::One(drives.remove(0)),
            _ => Drive::Several(drives),
        }
    }

    /// The drive's id, as `flume launch --drive` takes it: the one drive,
    /// else `local`.
    pub fn id(&self) -> &str {
        match self {
            Drive::One(id) => id,
            Drive::None | Drive::Several(_) => LOCAL,
        }
    }
}

/// What the runner last said of several attached drives, kept across a
/// part's control passes beside its [`crate::carry::Least`], so the line
/// is said once while the drives it read stand, and again once they
/// change.
#[derive(Debug, Default)]
pub struct Several {
    said: RefCell<Option<Vec<String>>>,
}

impl Several {
    /// Takes the drive a launch of the part `label` names, and says the
    /// line where the attachments name several drives that were not the
    /// last said.
    pub fn read(&self, label: &str, drive: &Drive, say: &mut dyn FnMut(String)) {
        let Drive::Several(drives) = drive else {
            self.said.replace(None);
            return;
        };
        if self.said.borrow().as_ref() == Some(drives) {
            return;
        }
        say(format!(
            "boomdrive: {label}: the host's attachments name the drives {}, so each place goes to the drive {LOCAL}",
            drives.join(", ")
        ));
        self.said.replace(Some(drives.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;
    use weir_attach::{write_attachment, Attachment, Origin};

    /// `account`'s `host.toml` under `accounts`, written by weir's own
    /// write, naming `drives` at a cloud origin where nothing answers.
    fn attach(accounts: &Path, account: &str, drives: &[&str]) {
        let folder = accounts.join(account);
        fs::create_dir_all(&folder).unwrap();
        let attachment = Attachment {
            host_id: format!("hst-{}", "0".repeat(32)),
            account_id: account.to_string(),
            cloud_origin: Origin::read("http://127.0.0.1:9").unwrap(),
            drives: drives
                .iter()
                .map(|id| weir_attach::Drive {
                    id: (*id).to_string(),
                    name: None,
                })
                .collect(),
            tools: toml::Table::new(),
        };
        write_attachment(&folder.join(FILE), &attachment).unwrap();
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

    /// The work-into-flume spec's "A host attached to one drive".
    #[test]
    fn a_host_attached_to_one_drive() {
        let dir = tempfile::tempdir().unwrap();
        attach(dir.path(), "acct-1", &["drv-a"]);
        let attachments = Attachments::At(dir.path().to_path_buf());
        assert_eq!(attachments.drives(), ["drv-a"]);
        assert_eq!(attachments.drive(), Drive::One("drv-a".to_string()));
        assert_eq!(attachments.drive().id(), "drv-a");
    }

    /// The work-into-flume spec's "A host attached to none": a missing
    /// folder, and an empty one.
    #[test]
    fn a_host_attached_to_none() {
        let dir = tempfile::tempdir().unwrap();
        let missing = Attachments::At(dir.path().join("accounts"));
        assert_eq!(missing.drives(), [] as [String; 0]);
        assert_eq!(missing.drive(), Drive::None);
        assert_eq!(missing.drive().id(), "local");
        let empty = Attachments::At(dir.path().to_path_buf());
        assert_eq!(empty.drive().id(), "local");
    }

    /// The work-into-flume spec's "Two accounts that name one drive".
    #[test]
    fn two_accounts_that_name_one_drive() {
        let dir = tempfile::tempdir().unwrap();
        attach(dir.path(), "acct-1", &["drv-a"]);
        attach(dir.path(), "acct-2", &["drv-a"]);
        let attachments = Attachments::At(dir.path().to_path_buf());
        assert_eq!(attachments.drives(), ["drv-a"]);
        assert_eq!(attachments.drive().id(), "drv-a");
    }

    /// The work-into-flume spec's "A host attached to two drives": each
    /// once, sorted, whatever the accounts' order.
    #[test]
    fn a_host_attached_to_two_drives() {
        let dir = tempfile::tempdir().unwrap();
        attach(dir.path(), "acct-1", &["drv-b"]);
        attach(dir.path(), "acct-2", &["drv-a", "drv-b"]);
        let attachments = Attachments::At(dir.path().to_path_buf());
        assert_eq!(attachments.drives(), ["drv-a", "drv-b"]);
        assert_eq!(
            attachments.drive(),
            Drive::Several(vec!["drv-a".to_string(), "drv-b".to_string()])
        );
        assert_eq!(attachments.drive().id(), "local");
    }

    /// The work-into-flume spec's "A host.toml that does not read": it
    /// names no drive, and the others stand; a file in the accounts folder
    /// that is no account's folder names none either.
    #[test]
    fn a_host_toml_that_does_not_read() {
        let dir = tempfile::tempdir().unwrap();
        attach(dir.path(), "acct-1", &["drv-a"]);
        fs::create_dir_all(dir.path().join("acct-2")).unwrap();
        fs::write(dir.path().join("acct-2").join(FILE), "not = [toml").unwrap();
        fs::write(dir.path().join("notes"), "a file of a person's").unwrap();
        let attachments = Attachments::At(dir.path().to_path_buf());
        assert_eq!(attachments.drives(), ["drv-a"]);
        assert_eq!(attachments.drive().id(), "drv-a");
    }

    /// The work-into-flume spec's "An attachment made while the runner
    /// runs": each read finds the files as they stand.
    #[test]
    fn an_attachment_written_between_two_reads() {
        let dir = tempfile::tempdir().unwrap();
        let attachments = Attachments::At(dir.path().join("accounts"));
        assert_eq!(attachments.drive().id(), "local");
        attach(&dir.path().join("accounts"), "acct-1", &["drv-a"]);
        assert_eq!(attachments.drive().id(), "drv-a");
    }

    /// The work-into-flume spec's "A scratch configuration home": the
    /// folder is found from `XDG_CONFIG_HOME`, and left as it was.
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

    /// The work-into-flume spec's "No XDG_CONFIG_HOME": the folder is
    /// found under `HOME`, as it is where `XDG_CONFIG_HOME` names no
    /// absolute folder.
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
        assert_eq!(neither.drive().id(), "local");
    }

    /// What `several` says of the drives `read`, in turn, each a launch's.
    fn said(several: &Several, reads: &[&[&str]]) -> Vec<Vec<String>> {
        reads
            .iter()
            .map(|drives| {
                let mut lines = Vec::new();
                let drive = Drive::of(drives.iter().map(|id| (*id).to_string()).collect());
                several.read("home", &drive, &mut |line| lines.push(line));
                lines
            })
            .collect()
    }

    const LINE: &str = "boomdrive: home: the host's attachments name the drives drv-a, drv-b, \
                        so each place goes to the drive local";

    /// The work-into-flume spec's "Said once while they stand".
    #[test]
    fn said_once_while_they_stand() {
        let several = Several::default();
        assert_eq!(
            said(&several, &[&["drv-a", "drv-b"], &["drv-a", "drv-b"]]),
            [vec![LINE.to_string()], vec![]]
        );
    }

    /// The work-into-flume spec's "Said again once they change": again
    /// after one drive, and again for other several drives.
    #[test]
    fn said_again_once_they_change() {
        let several = Several::default();
        assert_eq!(
            said(
                &several,
                &[&["drv-a", "drv-b"], &["drv-a"], &["drv-a", "drv-b"]]
            ),
            [vec![LINE.to_string()], vec![], vec![LINE.to_string()]]
        );
        let other = said(&several, &[&["drv-a", "drv-c"]]);
        assert_eq!(other.len(), 1);
        assert_eq!(other[0].len(), 1, "{other:?}");
        assert!(other[0][0].contains("drv-a, drv-c"), "{other:?}");
    }
}
