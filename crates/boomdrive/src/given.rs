//! The drives' repositories that each keeping pass gives flume host
//! (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`):
//! each drive in the cloud that a configured drive names by its `cloud_id`
//! or its link, with the address of each repository that the
//! configuration gives the drives naming it, whole at every keeping pass,
//! so a flume host that starts again holds them at the next pass, and
//! flume host, not the runner, sends the cloud only what changed. A drive
//! that names no cloud drive gives nothing, and an id that no attachment
//! names is given too, since flume host sends a drive's repositories only
//! to an account whose `host.toml` names it. Only the configuration's own
//! drives and their own repositories are given, never a repository the
//! registered layer adds nor a drive of the attachments' own: what the
//! host gives is its registration, so a registered repository given back
//! would stay on its drive after a member removed it on the page.
//!
//! [`Given`], kept across a run's keeping passes, asks nothing where no
//! drive names a cloud drive, but once after a pass that gave drives: one
//! ask naming no drive, so flume host holds none of the runner's. It says
//! when flume host does not take the ask, once while its why stands, and
//! when it takes one again.

use crate::config::{Address, Config};
use crate::links::Links;

/// One drive in the cloud, by its id, with the repositories that the
/// configuration gives the drives naming it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GivenDrive {
    /// The drive's id in the cloud.
    pub id: String,
    /// Each repository, in the configuration's order, each once.
    pub repositories: Vec<Address>,
}

/// The drives a keeping pass over `config` gives flume host, `links`
/// holding each drive's link: each id that a drive of the configuration
/// names by its `cloud_id` or, naming none, by its link, once, in the
/// order the configuration first names it, with every repository the
/// configuration gives each drive naming it, in the configuration's
/// order, each once, whether or not its clone is made.
pub fn drives(config: &Config, links: &Links) -> Vec<GivenDrive> {
    let linked = links.linked();
    let mut given: Vec<GivenDrive> = Vec::new();
    for drive in config.configured_drives() {
        let Some(id) = drive.cloud_id.as_ref().or_else(|| linked.get(&drive.name)) else {
            continue;
        };
        let at = match given.iter().position(|named| &named.id == id) {
            Some(at) => at,
            None => {
                given.push(GivenDrive {
                    id: id.clone(),
                    repositories: Vec::new(),
                });
                given.len() - 1
            }
        };
        for address in &drive.repositories {
            if !given[at].repositories.contains(address) {
                given[at].repositories.push(address.clone());
            }
        }
    }
    given
}

/// The line said when flume host does not take the ask, and why.
pub fn not_taken(why: &str) -> String {
    format!("boomdrive: flume host did not take the drives' repositories: {why}")
}

/// The line said when flume host takes the ask after one it did not.
pub const TAKEN_AGAIN: &str = "boomdrive: flume host takes the drives' repositories again";

/// The give across a run's keeping passes: whether flume host may hold
/// drives of the runner's, and the why last said of an ask not taken.
#[derive(Debug, Default)]
pub struct Given {
    /// Whether an ask naming drives went since the last ask naming none
    /// that flume host took.
    gave: bool,
    /// The why last said of an ask flume host did not take, none once it
    /// took one.
    unsaid: Option<String>,
}

impl Given {
    /// Gives `drives` by `give`, as a keeping pass does: no ask where
    /// `drives` is empty, but one naming no drive where the run gave
    /// drives and flume host has not taken one naming none since; each
    /// line by `say`.
    pub fn pass(
        &mut self,
        drives: &[GivenDrive],
        give: &mut dyn FnMut(&[GivenDrive]) -> Result<(), String>,
        say: &mut dyn FnMut(String),
    ) {
        let names_drives = !drives.is_empty();
        if !names_drives && !self.gave {
            return;
        }
        if names_drives {
            self.gave = true;
        }
        match give(drives) {
            Ok(()) => {
                if !names_drives {
                    self.gave = false;
                }
                if self.unsaid.take().is_some() {
                    say(TAKEN_AGAIN.to_string());
                }
            }
            Err(why) => {
                if self.unsaid.as_deref() != Some(why.as_str()) {
                    say(not_taken(&why));
                    self.unsaid = Some(why);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The configuration `text`, read as the runner reads its file.
    fn config(text: &str) -> Config {
        crate::config::parse(text, Path::new("/home/config.toml"), Path::new("/home"))
            .expect("the configuration")
    }

    /// The links of a scratch data directory whose `drive-links.json`
    /// holds `links`.
    fn links(data: &Path, links: &[(&str, &str)]) -> Links {
        let form = serde_json::json!({
            "links": links
                .iter()
                .map(|(drive, id)| (drive.to_string(), serde_json::Value::from(*id)))
                .collect::<serde_json::Map<_, _>>()
        });
        std::fs::write(data.join(crate::links::FILE), form.to_string()).expect("the links");
        let (links, unread) = Links::read(data);
        assert_eq!(unread, None);
        links
    }

    fn drive(id: &str, repositories: &[&str]) -> GivenDrive {
        GivenDrive {
            id: id.to_string(),
            repositories: repositories
                .iter()
                .map(|address| Address::parse(address).expect("an address"))
                .collect(),
        }
    }

    /// A drive's repositories given: `boomdrive`, linked to `drv-a`, gives
    /// its two repositories, and `madswan`, which names no cloud drive,
    /// gives nothing.
    #[test]
    fn a_drives_repositories_given() {
        let data = tempfile::tempdir().expect("a data directory");
        let config = config(
            "[accounts.own.drives.boomdrive]\n\
             repositories = [\"boomdrivedev/flume\", \"boomdrivedev/sluice\"]\n\
             [accounts.own.drives.madswan]\n\
             repositories = [\"madswan-dev/website\"]\n",
        );
        let links = links(data.path(), &[("boomdrive", "drv-a")]);
        assert_eq!(
            drives(&config, &links),
            [drive(
                "drv-a",
                &["boomdrivedev/flume", "boomdrivedev/sluice"]
            )]
        );
    }

    /// Two drives that name one cloud drive give `drv-a` once, with each
    /// drive's repository, in the configuration's order.
    #[test]
    fn two_drives_that_name_one_cloud_drive() {
        let data = tempfile::tempdir().expect("a data directory");
        let config = config(
            "[accounts.own.drives.home]\n\
             repositories = [\"agentplot/flume\"]\n\
             cloud_id = \"drv-a\"\n\
             [accounts.own.drives.work]\n\
             repositories = [\"example/crew\"]\n\
             cloud_id = \"drv-a\"\n",
        );
        let (links, _) = Links::read(data.path());
        assert_eq!(
            drives(&config, &links),
            [drive("drv-a", &["agentplot/flume", "example/crew"])]
        );
    }

    /// A drive no attachment names is given too: the give reads no
    /// attachment.
    #[test]
    fn a_drive_no_attachment_names_is_given_too() {
        let data = tempfile::tempdir().expect("a data directory");
        let config = config(
            "[accounts.willdan.drives.willdan]\n\
             repositories = [\"WilldanGroup/atlas-kit\"]\n\
             cloud_id = \"drv-c\"\n",
        );
        let (links, _) = Links::read(data.path());
        assert_eq!(
            drives(&config, &links),
            [drive("drv-c", &["WilldanGroup/atlas-kit"])]
        );
    }

    /// A repository whose clone is not made is given: the data directory
    /// holds no clone, and the repository is given.
    #[test]
    fn a_repository_whose_clone_is_not_made() {
        let data = tempfile::tempdir().expect("a data directory");
        let config = config(
            "[accounts.own.drives.home]\n\
             repositories = [\"agentplot/flume\"]\n\
             cloud_id = \"drv-a\"\n",
        );
        let (links, _) = Links::read(data.path());
        assert!(!data.path().join("repositories").exists(), "no clone made");
        assert_eq!(
            drives(&config, &links),
            [drive("drv-a", &["agentplot/flume"])]
        );
    }

    /// A registered repository is not given: `home`, naming `drv-a`, keeps
    /// its own `example/crew` and the registered `agentplot/flume`, and
    /// gives `drv-a` with `example/crew` alone.
    #[test]
    fn a_registered_repository_is_not_given() {
        let data = tempfile::tempdir().expect("a data directory");
        let accounts = tempfile::tempdir().expect("an accounts folder");
        crate::attached::attach_registered(
            accounts.path(),
            "acct-1",
            &[("drv-a", None)],
            &[("drv-a", &["example/crew", "agentplot/flume"])],
        );
        let (links, _) = Links::read(data.path());
        let config = crate::registered::over(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = [\"example/crew\"]\n\
                 cloud_id = \"drv-a\"\n",
            ),
            &crate::registered::read(accounts.path()),
            &links.linked(),
        );
        let kept: Vec<String> = config.repositories().map(ToString::to_string).collect();
        assert_eq!(kept, ["example/crew", "agentplot/flume"]);
        assert_eq!(drives(&config, &links), [drive("drv-a", &["example/crew"])]);
    }

    /// A drive of the attachments' own is not given: `drv-b`, which no
    /// configured drive names, is kept as `fubar`, and nothing is given.
    #[test]
    fn a_drive_of_the_attachments_own_is_not_given() {
        let data = tempfile::tempdir().expect("a data directory");
        let accounts = tempfile::tempdir().expect("an accounts folder");
        crate::attached::attach_registered(
            accounts.path(),
            "acct-1",
            &[("drv-b", Some("Fubar"))],
            &[("drv-b", &["example/openmob"])],
        );
        let (links, _) = Links::read(data.path());
        let config = crate::registered::over(
            config(
                "[accounts.own.drives.home]\n\
                 repositories = [\"example/crew\"]\n",
            ),
            &crate::registered::read(accounts.path()),
            &links.linked(),
        );
        let names: Vec<&str> = config.drives().map(|drive| drive.name.as_str()).collect();
        assert_eq!(names, ["home", "fubar"]);
        assert_eq!(drives(&config, &links), []);
    }

    /// A give of the test's: each ask's drives recorded, and each ask
    /// refused with the words `refusing` holds, where it holds any.
    struct Gives {
        asked: Vec<Vec<GivenDrive>>,
        refusing: Option<String>,
    }

    impl Gives {
        fn new() -> Gives {
            Gives {
                asked: Vec::new(),
                refusing: None,
            }
        }

        /// One keeping pass of `given` over `drives`, and its lines.
        fn pass(&mut self, given: &mut Given, drives: &[GivenDrive]) -> Vec<String> {
            let mut lines = Vec::new();
            given.pass(
                drives,
                &mut |drives| {
                    self.asked.push(drives.to_vec());
                    match &self.refusing {
                        Some(words) => Err(words.clone()),
                        None => Ok(()),
                    }
                },
                &mut |line| lines.push(line),
            );
            lines
        }
    }

    /// The last cloud id removed: a pass gives `drv-a`, the next, with no
    /// drive, gives one ask naming no drive, and the third gives nothing.
    #[test]
    fn the_last_cloud_id_removed() {
        let mut given = Given::default();
        let mut gives = Gives::new();
        let home = [drive("drv-a", &["agentplot/flume"])];
        assert_eq!(gives.pass(&mut given, &[]), [] as [String; 0]);
        assert_eq!(gives.asked, [] as [Vec<GivenDrive>; 0], "no drive yet");
        gives.pass(&mut given, &home);
        gives.pass(&mut given, &[]);
        gives.pass(&mut given, &[]);
        assert_eq!(gives.asked, [home.to_vec(), Vec::new()]);
    }

    /// An ask naming no drive that flume host does not take is asked again
    /// at the next pass, until it is taken.
    #[test]
    fn an_ask_naming_no_drive_asked_until_taken() {
        let mut given = Given::default();
        let mut gives = Gives::new();
        let home = [drive("drv-a", &["agentplot/flume"])];
        gives.pass(&mut given, &home);
        gives.refusing = Some("no flume host answers".to_string());
        gives.pass(&mut given, &[]);
        gives.refusing = None;
        gives.pass(&mut given, &[]);
        gives.pass(&mut given, &[]);
        assert_eq!(gives.asked, [home.to_vec(), Vec::new(), Vec::new()]);
    }

    /// flume host stops and comes back: two passes not taken say one line,
    /// the next taken says it is taken again, and every pass gives `drv-a`.
    #[test]
    fn flume_host_stops_and_comes_back() {
        let mut given = Given::default();
        let mut gives = Gives::new();
        let home = [drive("drv-a", &["agentplot/flume"])];
        let why = "no flume host answers on /tmp/host.sock: No such file or directory";
        gives.refusing = Some(why.to_string());
        let mut lines = gives.pass(&mut given, &home);
        lines.extend(gives.pass(&mut given, &home));
        gives.refusing = None;
        lines.extend(gives.pass(&mut given, &home));
        lines.extend(gives.pass(&mut given, &home));
        assert_eq!(lines, [not_taken(why), TAKEN_AGAIN.to_string()]);
        assert_eq!(gives.asked, vec![home.to_vec(); 4]);
    }

    /// A flume host that refuses the ask: two passes refused with
    /// `unknown ask` say the line once, naming the words.
    #[test]
    fn a_flume_host_that_refuses_the_ask() {
        let mut given = Given::default();
        let mut gives = Gives::new();
        let home = [drive("drv-a", &["agentplot/flume"])];
        gives.refusing = Some("unknown ask".to_string());
        let mut lines = gives.pass(&mut given, &home);
        lines.extend(gives.pass(&mut given, &home));
        assert_eq!(
            lines,
            ["boomdrive: flume host did not take the drives' repositories: unknown ask"]
        );
        assert_eq!(gives.asked.len(), 2);
    }

    /// A why that differs from the last said is said again.
    #[test]
    fn another_why_said_again() {
        let mut given = Given::default();
        let mut gives = Gives::new();
        let home = [drive("drv-a", &["agentplot/flume"])];
        gives.refusing = Some("one".to_string());
        let mut lines = gives.pass(&mut given, &home);
        gives.refusing = Some("two".to_string());
        lines.extend(gives.pass(&mut given, &home));
        assert_eq!(lines, [not_taken("one"), not_taken("two")]);
    }
}
