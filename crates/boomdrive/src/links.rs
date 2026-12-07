//! The links of the runner's drives to drives in the cloud.
//!
//! A configured drive that names no `cloud_id` is linked once, by its
//! name, to the one drive that the host's attachments name whose name in
//! `host.toml` matches it: in lower case, with each space and each `_`
//! read as `-`, it is the drive's name. The link is kept by the cloud
//! drive's id, so a rename in the cloud moves nothing, in the runner's own
//! file, `<data>/drive-links.json`, never in a file of the configuration
//! or of flume's
//! (a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer).
//! A `cloud_id` wins over a link, and a drive that two or more attached
//! drives match is linked to none, which is said once while those
//! matches stand
//! (a-launch-goes-to-the-cloud-drive-its-repositorys-drive-names).

use crate::attached::{CloudDrive, Named};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// The runner's file of links, in its data directory.
pub const FILE: &str = "drive-links.json";

/// Whether `name`, a drive's name in `host.toml`, matches the configured
/// drive `drive`: in lower case, with each space and each `_` read as
/// `-`, it is the drive's name.
pub fn matches(name: &str, drive: &str) -> bool {
    reading(name) == drive
}

/// `name` in lower case, with each space and each `_` read as `-`.
pub(crate) fn reading(name: &str) -> String {
    name.chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c == ' ' || c == '_' { '-' } else { c })
        .collect()
}

/// The configured drive that keeps a repository: its name, and its
/// `cloud_id` where either layer sets one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfiguredDrive {
    /// The drive's name, its key in the configuration.
    pub name: String,
    /// Its `cloud_id`, none where neither layer sets one.
    pub cloud_id: Option<String>,
}

/// The file's form: each drive by its name, with the id of the drive in
/// the cloud it is linked to.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Form {
    links: BTreeMap<String, String>,
}

/// The links, read at the runner's start and kept while it runs, shared
/// by the loop and every part's thread behind one lock.
#[derive(Debug)]
pub struct Links {
    file: PathBuf,
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    /// Each linked drive, by its name, with its cloud drive's id.
    links: BTreeMap<String, String>,
    /// Whether the file did not read at the start: no drive is then
    /// linked in the run, and the file is never written.
    unread: bool,
    /// For each drive that two or more attached drives match, the ids of
    /// the matches last said.
    said: BTreeMap<String, Vec<String>>,
}

impl Links {
    /// The links of `<data>/drive-links.json`, read now, and the line the
    /// start says where the file is there and does not read: a missing
    /// file is no links, and a file that does not read links no drive in
    /// the run.
    pub fn read(data: &Path) -> (Links, Option<String>) {
        let file = data.join(FILE);
        let (state, line) = match fs::read_to_string(&file) {
            Ok(text) => match read_form(&text) {
                Ok(links) => (
                    State {
                        links,
                        ..State::default()
                    },
                    None,
                ),
                Err(why) => (
                    State {
                        unread: true,
                        ..State::default()
                    },
                    Some(unread_line(&file, &why)),
                ),
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => (State::default(), None),
            Err(error) => (
                State {
                    unread: true,
                    ..State::default()
                },
                Some(unread_line(&file, &error.to_string())),
            ),
        };
        (
            Links {
                file,
                state: Mutex::new(state),
            },
            line,
        )
    }

    /// The drive in the cloud that the configured drive `drive` names: its
    /// `cloud_id` where it names one, and no link is made or read; else its
    /// link; else, where exactly one drive of `named`, the attachments read
    /// now, matches its name, that drive, which it is linked to, the link
    /// kept and its line said. Where two or more match, none, and the
    /// matches are said where they differ from the ones last said of the
    /// drive; where one or none matches, what was last said is forgotten.
    pub fn cloud_drive(
        &self,
        drive: &str,
        cloud_id: Option<&str>,
        named: &[Named],
        say: &mut dyn FnMut(String),
    ) -> Option<CloudDrive> {
        let cloud = |id: &str| CloudDrive {
            drive: drive.to_string(),
            id: id.to_string(),
        };
        if let Some(id) = cloud_id {
            return Some(cloud(id));
        }
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.unread {
            return None;
        }
        if let Some(id) = state.links.get(drive) {
            return Some(cloud(id));
        }
        let matched: Vec<(&str, &str)> = named
            .iter()
            .filter_map(|attached| {
                attached
                    .names
                    .iter()
                    .find(|name| matches(name, drive))
                    .map(|name| (attached.id.as_str(), name.as_str()))
            })
            .collect();
        match matched.as_slice() {
            [] => {
                state.said.remove(drive);
                None
            }
            [(id, name)] => {
                state.said.remove(drive);
                state.links.insert(drive.to_string(), (*id).to_string());
                say(format!(
                    "boomdrive: the drive {drive} is linked to the cloud drive {id}, which \
                     host.toml names {name}"
                ));
                if let Err(why) = write(&self.file, &state.links) {
                    say(format!(
                        "boomdrive: the link of the drive {drive} cannot be kept: {why}"
                    ));
                }
                Some(cloud(id))
            }
            several => {
                let ids: Vec<String> = several.iter().map(|(id, _)| (*id).to_string()).collect();
                if state.said.get(drive) != Some(&ids) {
                    let each: Vec<String> = several
                        .iter()
                        .map(|(id, name)| format!("{id} ({name})"))
                        .collect();
                    say(format!(
                        "boomdrive: the drive {drive} matches the cloud drives {}, so it is \
                         linked to none: name one as its cloud_id",
                        each.join(", ")
                    ));
                    state.said.insert(drive.to_string(), ids);
                }
                None
            }
        }
    }

    /// Each linked drive, by its name, with its cloud drive's id: none
    /// where the file did not read.
    pub fn linked(&self) -> BTreeMap<String, String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .links
            .clone()
    }
}

/// The links `text` holds, or why it does not read as links.
fn read_form(text: &str) -> Result<BTreeMap<String, String>, String> {
    let form: Form = serde_json::from_str(text).map_err(|error| error.to_string())?;
    match form.links.iter().find(|(_, id)| id.is_empty()) {
        Some((drive, _)) => Err(format!("the link of the drive {drive} names no id")),
        None => Ok(form.links),
    }
}

/// The start's line of a links file that does not read.
fn unread_line(file: &Path, why: &str) -> String {
    format!(
        "boomdrive: the links in {} cannot be read ({why}), so no drive is linked",
        file.display()
    )
}

/// Writes `links` whole to `file`: to a file beside it, synced, then
/// renamed over it, so a stop leaves the old file or the new one.
fn write(file: &Path, links: &BTreeMap<String, String>) -> Result<(), String> {
    let partial = file.with_extension("json.partial");
    let written = || -> io::Result<()> {
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let form = Form {
            links: links.clone(),
        };
        let text = serde_json::to_string_pretty(&form)? + "\n";
        let mut out = File::create(&partial)?;
        out.write_all(text.as_bytes())?;
        out.sync_all()?;
        fs::rename(&partial, file)
    };
    written().map_err(|error| format!("{} cannot be written: {error}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attached::{attach_named, Attachments};
    use proptest::prelude::*;

    /// A drive's name of the configuration's form: 1 to 32 lower-case
    /// letters, digits and `-`, starting with a letter.
    fn a_drive_name() -> impl Strategy<Value = String> {
        "[a-z][a-z0-9-]{0,31}"
    }

    /// `drive` written as `host.toml` may name it: each letter in either
    /// case, each `-` as `-`, ` ` or `_`, chosen by `ways`.
    fn written(drive: &str, ways: &[(bool, u8)]) -> String {
        drive
            .chars()
            .zip(ways)
            .map(|(c, (upper, sep))| match c {
                '-' => ['-', ' ', '_'][usize::from(*sep % 3)],
                c if *upper => c.to_ascii_uppercase(),
                c => c,
            })
            .collect()
    }

    proptest! {
        /// A name matches its drive in any case, with each `-` written as
        /// `-`, ` ` or `_`; a name whose reading is another drive's, or
        /// the drive's with more after it, does not.
        #[test]
        fn a_name_matches_its_drive_in_any_case_with_spaces_or_underscores(
            drive in a_drive_name(),
            other in a_drive_name(),
            ways in proptest::collection::vec((any::<bool>(), any::<u8>()), 32),
            more in "[a-zA-Z0-9 _.-]{1,3}",
        ) {
            let name = written(&drive, &ways);
            prop_assert!(matches(&name, &drive), "{name:?} matches {drive:?}");
            let longer = format!("{name}{more}");
            prop_assert!(!matches(&longer, &drive), "{longer:?} does not match {drive:?}");
            prop_assume!(other != drive);
            let others = written(&other, &ways);
            prop_assert!(!matches(&others, &drive), "{others:?} does not match {drive:?}");
        }
    }

    /// A name in another case matches its drive, and one with more after
    /// the drive's name does not.
    #[test]
    fn afterthought_matches_afterthought() {
        assert!(matches("Afterthought", "afterthought"));
        assert!(!matches("Willdan Innovation", "willdan"));
    }

    /// The links of a scratch data directory, read at a start, with the
    /// start's line.
    fn start(data: &Path) -> (Links, Option<String>) {
        Links::read(data)
    }

    /// The drive in the cloud that `links` gives the drive `drive` with
    /// no `cloud_id` over `named`, and the lines it says.
    fn read(links: &Links, drive: &str, named: &[Named]) -> (Option<String>, Vec<String>) {
        let mut lines = Vec::new();
        let cloud = links.cloud_drive(drive, None, named, &mut |line| lines.push(line));
        (cloud.map(|cloud| cloud.id), lines)
    }

    /// The link's line.
    fn linked(drive: &str, id: &str, name: &str) -> String {
        format!(
            "boomdrive: the drive {drive} is linked to the cloud drive {id}, which host.toml \
             names {name}"
        )
    }

    /// The two-match line, over `matches`, each an id with its name.
    fn matched(drive: &str, matches: &[(&str, &str)]) -> String {
        let each: Vec<String> = matches
            .iter()
            .map(|(id, name)| format!("{id} ({name})"))
            .collect();
        format!(
            "boomdrive: the drive {drive} matches the cloud drives {}, so it is linked to \
             none: name one as its cloud_id",
            each.join(", ")
        )
    }

    /// The links file of `data`, as JSON.
    fn kept(data: &Path) -> serde_json::Value {
        serde_json::from_str(&fs::read_to_string(data.join(FILE)).unwrap()).unwrap()
    }

    /// A scratch home: its data directory and its accounts folder.
    struct Scratch {
        _dir: tempfile::TempDir,
        data: PathBuf,
        accounts: PathBuf,
    }

    impl Scratch {
        fn new() -> Scratch {
            let dir = tempfile::tempdir().unwrap();
            let data = dir.path().join("data");
            fs::create_dir_all(&data).unwrap();
            let accounts = dir.path().join("accounts");
            Scratch {
                _dir: dir,
                data,
                accounts,
            }
        }

        /// `account`'s `host.toml`, naming `drives`.
        fn attach(&self, account: &str, drives: &[(&str, Option<&str>)]) {
            attach_named(&self.accounts, account, drives);
        }

        /// The attached drives, as `Attachments::named` reads them now.
        fn named(&self) -> Vec<Named> {
            Attachments::At(self.accounts.clone()).named()
        }
    }

    /// A start keeps the link: the next start reads it from the file,
    /// though the drive's name in `host.toml` is gone.
    #[test]
    fn a_start_keeps_the_link() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-b", Some("Afterthought"))]);
        let (links, line) = start(&scratch.data);
        assert_eq!(line, None);
        assert_eq!(
            read(&links, "afterthought", &scratch.named()),
            (
                Some("drv-b".to_string()),
                vec![linked("afterthought", "drv-b", "Afterthought")]
            )
        );
        drop(links);
        scratch.attach("acct-1", &[("drv-b", None)]);
        let (links, line) = start(&scratch.data);
        assert_eq!(line, None);
        assert_eq!(
            read(&links, "afterthought", &scratch.named()),
            (Some("drv-b".to_string()), vec![])
        );
    }

    /// A links file that is not JSON, or not of the links' form: the start
    /// says so, no drive is linked in the run, a `cloud_id` still names its
    /// drive, and the file is never written.
    #[test]
    fn a_links_file_that_is_not_json() {
        let scratch = Scratch::new();
        let file = scratch.data.join(FILE);
        fs::write(&file, "not json").unwrap();
        scratch.attach("acct-1", &[("drv-b", Some("Afterthought"))]);
        let (links, line) = start(&scratch.data);
        let line = line.expect("the start's line");
        assert!(
            line.starts_with(&format!(
                "boomdrive: the links in {} cannot be read (",
                file.display()
            )),
            "{line}"
        );
        assert!(line.ends_with("), so no drive is linked"), "{line}");
        assert_eq!(
            read(&links, "afterthought", &scratch.named()),
            (None, vec![])
        );
        let mut lines = Vec::new();
        let cloud = links.cloud_drive("willdan", Some("drv-c"), &scratch.named(), &mut |line| {
            lines.push(line)
        });
        assert_eq!(cloud.map(|cloud| cloud.id), Some("drv-c".to_string()));
        assert_eq!(fs::read_to_string(&file).unwrap(), "not json");
        for text in [
            r#"{"links":{"afterthought":7}}"#,
            r#"{"links":{"afterthought":""}}"#,
            r#"{"links":{},"more":1}"#,
            r#"{}"#,
        ] {
            fs::write(&file, text).unwrap();
            let (links, line) = start(&scratch.data);
            assert!(line.is_some(), "{text} does not read");
            assert_eq!(read(&links, "afterthought", &scratch.named()).0, None);
            assert_eq!(fs::read_to_string(&file).unwrap(), text);
        }
    }

    /// No links file is no links: the start says nothing and writes
    /// nothing.
    #[test]
    fn no_links_file() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-c", Some("Willdan Innovation"))]);
        let (links, line) = start(&scratch.data);
        assert_eq!(line, None);
        assert_eq!(read(&links, "willdan", &scratch.named()), (None, vec![]));
        assert!(!scratch.data.join(FILE).exists());
        assert_eq!(fs::read_dir(&scratch.data).unwrap().count(), 0);
    }

    /// A drive linked by its name: each drive is linked to the attached
    /// drive whose name matches it, and the links are written whole.
    #[test]
    fn a_drive_linked_by_its_name() {
        let scratch = Scratch::new();
        scratch.attach(
            "acct-1",
            &[
                ("drv-a", Some("BoomDrive")),
                ("drv-b", Some("Afterthought")),
            ],
        );
        let (links, _) = start(&scratch.data);
        let named = scratch.named();
        assert_eq!(
            read(&links, "boomdrive", &named),
            (
                Some("drv-a".to_string()),
                vec![linked("boomdrive", "drv-a", "BoomDrive")]
            )
        );
        assert_eq!(
            read(&links, "afterthought", &named),
            (
                Some("drv-b".to_string()),
                vec![linked("afterthought", "drv-b", "Afterthought")]
            )
        );
        assert_eq!(
            kept(&scratch.data),
            serde_json::json!({"links": {"afterthought": "drv-b", "boomdrive": "drv-a"}})
        );
        assert!(!scratch.data.join(format!("{FILE}.partial")).exists());
    }

    /// Spaces and underscores read as hyphens.
    #[test]
    fn spaces_and_underscores_read_as_hyphens() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-a", Some("Swan Cloud"))]);
        scratch.attach("acct-2", &[("drv-b", Some("boom_drive"))]);
        let (links, _) = start(&scratch.data);
        let named = scratch.named();
        assert_eq!(read(&links, "swan-cloud", &named).0, Some("drv-a".into()));
        assert_eq!(read(&links, "boom-drive", &named).0, Some("drv-b".into()));
    }

    /// No drive of its name: the drive is linked to none.
    #[test]
    fn no_drive_of_its_name() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-c", Some("Willdan Innovation"))]);
        let (links, _) = start(&scratch.data);
        assert_eq!(read(&links, "willdan", &scratch.named()), (None, vec![]));
        assert!(links.linked().is_empty());
    }

    /// A drive with no name in `host.toml` matches no configured drive.
    #[test]
    fn a_drive_with_no_name_in_host_toml() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-a", None)]);
        let (links, _) = start(&scratch.data);
        assert_eq!(read(&links, "home", &scratch.named()), (None, vec![]));
        assert!(links.linked().is_empty());
    }

    /// A drive with a cloud id is not linked: the id names its cloud drive,
    /// and nothing is said or written.
    #[test]
    fn a_drive_with_a_cloud_id_is_not_linked() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-d", Some("Willdan"))]);
        let (links, _) = start(&scratch.data);
        let mut lines = Vec::new();
        let cloud = links.cloud_drive("willdan", Some("drv-c"), &scratch.named(), &mut |line| {
            lines.push(line)
        });
        assert_eq!(
            cloud,
            Some(CloudDrive {
                drive: "willdan".to_string(),
                id: "drv-c".to_string(),
            })
        );
        assert!(lines.is_empty());
        assert!(links.linked().is_empty());
        assert!(!scratch.data.join(FILE).exists());
    }

    /// A link is said once, however often it is read.
    #[test]
    fn a_link_is_said_once() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-b", Some("Afterthought"))]);
        let (links, _) = start(&scratch.data);
        let said: Vec<String> = (0..4)
            .flat_map(|_| read(&links, "afterthought", &scratch.named()).1)
            .collect();
        assert_eq!(said, [linked("afterthought", "drv-b", "Afterthought")]);
    }

    /// A rename in the cloud keeps the link, which is kept by the cloud
    /// drive's id.
    #[test]
    fn a_rename_in_the_cloud_keeps_the_link() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-b", Some("Afterthought"))]);
        let (links, _) = start(&scratch.data);
        read(&links, "afterthought", &scratch.named());
        scratch.attach(
            "acct-1",
            &[
                ("drv-b", Some("Afterthought Studio")),
                ("drv-e", Some("Afterthought")),
            ],
        );
        assert_eq!(
            read(&links, "afterthought", &scratch.named()),
            (Some("drv-b".to_string()), vec![])
        );
    }

    /// A link removed by hand while the runner is stopped is made again at
    /// the next start, to the drive that matches then.
    #[test]
    fn a_link_removed_by_hand_while_the_runner_is_stopped() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-b", Some("Afterthought"))]);
        let (links, _) = start(&scratch.data);
        read(&links, "afterthought", &scratch.named());
        drop(links);
        fs::write(scratch.data.join(FILE), r#"{"links":{}}"#).unwrap();
        scratch.attach("acct-1", &[("drv-e", Some("Afterthought"))]);
        let (links, line) = start(&scratch.data);
        assert_eq!(line, None);
        assert_eq!(
            read(&links, "afterthought", &scratch.named()),
            (
                Some("drv-e".to_string()),
                vec![linked("afterthought", "drv-e", "Afterthought")]
            )
        );
        assert_eq!(
            kept(&scratch.data),
            serde_json::json!({"links": {"afterthought": "drv-e"}})
        );
    }

    /// Two matches are said once, and link the drive to none.
    #[test]
    fn two_matches_said_once() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-a", Some("Home"))]);
        scratch.attach("acct-2", &[("drv-b", Some("home"))]);
        let (links, _) = start(&scratch.data);
        let reads: Vec<(Option<String>, Vec<String>)> = (0..3)
            .map(|_| read(&links, "home", &scratch.named()))
            .collect();
        assert_eq!(
            reads,
            [
                (
                    None,
                    vec![matched("home", &[("drv-a", "Home"), ("drv-b", "home")])]
                ),
                (None, vec![]),
                (None, vec![]),
            ]
        );
        assert!(links.linked().is_empty());
        assert!(!scratch.data.join(FILE).exists());
    }

    /// A third match is said again, since the matches changed.
    #[test]
    fn a_third_match_said_again() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-a", Some("Home"))]);
        scratch.attach("acct-2", &[("drv-b", Some("home"))]);
        let (links, _) = start(&scratch.data);
        read(&links, "home", &scratch.named());
        scratch.attach("acct-3", &[("drv-c", Some("HOME"))]);
        assert_eq!(
            read(&links, "home", &scratch.named()),
            (
                None,
                vec![matched(
                    "home",
                    &[("drv-a", "Home"), ("drv-b", "home"), ("drv-c", "HOME")]
                )]
            )
        );
    }

    /// One match left links it.
    #[test]
    fn one_match_left_links_it() {
        let scratch = Scratch::new();
        scratch.attach("acct-1", &[("drv-a", Some("Home"))]);
        scratch.attach("acct-2", &[("drv-b", Some("home"))]);
        let (links, _) = start(&scratch.data);
        read(&links, "home", &scratch.named());
        fs::remove_file(scratch.accounts.join("acct-2").join("host.toml")).unwrap();
        assert_eq!(
            read(&links, "home", &scratch.named()),
            (
                Some("drv-a".to_string()),
                vec![linked("home", "drv-a", "Home")]
            )
        );
    }
}
