//! The command line of `boomdrive`, the runner on each host, over the
//! library: the program hands it its build, and exits as it says. A usage
//! error prints the usage on standard error and exits 2.

use crate::forge_token::Operation;
use crate::version::Build;
use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

/// The runner on each host: keeps the clones of the repositories its
/// configuration names, and carries its control plane's work into Flume.
#[derive(Parser)]
#[command(name = "boomdrive")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Keep the configured repositories, a pass at once and then one on
    /// the timer, and carry the control plane's work on a timer of its
    /// own, until stopped.
    Run {
        /// The configuration file, in place of
        /// `$XDG_CONFIG_HOME/boomdrive/config.toml`.
        #[arg(long, value_name = "FILE")]
        config: Option<PathBuf>,
        /// Make one keeping pass, then one control pass where the
        /// configuration names a control plane, and exit: 0 where every
        /// git call succeeded and the control pass pulled and reported, 1
        /// otherwise.
        #[arg(long)]
        once: bool,
    },
    /// Enroll this host with a control plane, by the whole command its
    /// page gives, the one-time token read from standard input: the drive
    /// names the partition and its account, and where the runner's file
    /// is missing or its own, on macOS, enroll writes it and loads the
    /// runner's agent.
    Enroll {
        /// The configuration file, in place of
        /// `$XDG_CONFIG_HOME/boomdrive/config.toml`.
        #[arg(long, value_name = "FILE")]
        config: Option<PathBuf>,
        /// Answer as one JSON object on standard output.
        #[arg(long)]
        json: bool,
        /// The control plane's address, under which the runner enrolls.
        #[arg(long = "control-plane", value_name = "URL")]
        control_plane: String,
        /// The drive's name, which names the partition and its account.
        #[arg(long, value_name = "NAME")]
        drive: String,
        /// A repository the drive keeps, once for each.
        #[arg(long = "repository", value_name = "OWNER/NAME", required = true)]
        repositories: Vec<String>,
    },
    /// Set up one drive of one account on this Mac, which Nix does not
    /// manage: its account's crew state repository made where none
    /// exists, the drive named in crew's file, the runner's file written,
    /// the set's herdr plugins linked and the runner loaded as an agent of
    /// the login, and the host attached by `flume host attach` where the
    /// drive's release history is kept in a cloud. Each answer is a flag;
    /// a terminal is asked what no flag and nothing setup left on the host
    /// gives. Run again with the same answers, it changes nothing.
    Setup {
        /// The account the drive is of.
        #[arg(long, value_name = "NAME")]
        account: Option<String>,
        /// The drive's name.
        #[arg(long, value_name = "NAME")]
        drive: Option<String>,
        /// The account's crew state repository, made private where none
        /// exists.
        #[arg(long, value_name = "OWNER/NAME")]
        state_repository: Option<String>,
        /// A repository the drive keeps, once for each: the drive's whole
        /// list.
        #[arg(
            long = "repository",
            value_name = "OWNER/NAME",
            conflicts_with_all = ["add_repositories", "remove_repositories"]
        )]
        repositories: Vec<String>,
        /// A repository added after the drive's own, once for each.
        #[arg(long = "add-repository", value_name = "OWNER/NAME")]
        add_repositories: Vec<String>,
        /// A repository the drive no longer keeps, once for each.
        #[arg(long = "remove-repository", value_name = "OWNER/NAME")]
        remove_repositories: Vec<String>,
        /// The drive's blueprints repository, once for each, the first its
        /// default: one the drive keeps.
        #[arg(long, value_name = "OWNER/NAME")]
        blueprints: Vec<String>,
        /// How a role of crew's runs, `standing` or `on-demand`, once for
        /// each role changed.
        #[arg(long, num_args = 2, value_names = ["ROLE", "HOW"])]
        runs: Vec<String>,
        /// How many of the drive's changes, or how many hours, make a
        /// review's batch due.
        #[arg(
            long,
            num_args = 2,
            value_names = ["AFTER_CHANGES", "AFTER_HOURS"],
            action = clap::ArgAction::Set
        )]
        review: Option<Vec<String>>,
        /// Where the drive's release history is kept: `cloud`, in
        /// timber's cloud under an account on any of its plans, or
        /// `self-hosted`, in a timber that you run, on this machine or at
        /// the address `--cloud` names.
        #[arg(long, value_name = "cloud|self-hosted")]
        releases: Option<String>,
        /// The address of a timber that you host, which the host is
        /// attached to: with `--releases self-hosted` alone.
        #[arg(long, value_name = "ADDRESS")]
        cloud: Option<String>,
        /// The attach code that the cloud's page shows once you sign up
        /// or sign in.
        #[arg(long, value_name = "CODE")]
        code: Option<String>,
        /// Answer as one JSON object on standard output.
        #[arg(long)]
        json: bool,
    },
    /// Give a served repository's forge token in git's credential-helper
    /// protocol, minted from the Boomdrive App's key the configuration's
    /// `[forge]` names: `get` reads git's request on standard input and
    /// answers on standard output alone, and `erase` revokes nothing.
    ForgeToken {
        /// The configuration file, in place of
        /// `$XDG_CONFIG_HOME/boomdrive/config.toml`.
        #[arg(long, value_name = "FILE")]
        config: Option<PathBuf>,
        /// What git asks: `get` or `erase`.
        #[arg(value_enum)]
        operation: Operation,
    },
    /// Print the runner's status of the views it leaves: one line for each
    /// view it leaves away from origin's default branch, with how far
    /// behind it is, as of its last pass. It reads the status the runner
    /// keeps in its data directory alone, takes no lock and writes
    /// nothing.
    Status {
        /// Print the status as one JSON object on standard output.
        #[arg(long)]
        json: bool,
    },
}

/// The command line's words, parsed: its `--version` and `-V` print
/// `build`'s words after the name.
fn parsed(build: Build) -> Result<Cli, clap::Error> {
    let mut command = Cli::command().version(build.to_string());
    let matches = command.try_get_matches_from_mut(std::env::args_os())?;
    Cli::from_arg_matches(&matches).map_err(|error| error.format(&mut command))
}

/// Runs the process's command line for the program of `build`, and gives
/// its exit code. A usage error, `--help` and `--version` end the process.
pub fn main(build: Build) -> ExitCode {
    let cli = parsed(build).unwrap_or_else(|error| with_usage(error).exit());
    match cli.command {
        Command::Run { config, once } => crate::run::main(config.as_deref(), once, build),
        Command::Enroll {
            config,
            json,
            control_plane,
            drive,
            repositories,
        } => crate::enroll::main(
            config.as_deref(),
            json,
            &crate::enroll::Asked {
                control_plane,
                drive,
                repositories,
            },
        ),
        Command::Setup {
            account,
            drive,
            state_repository,
            repositories,
            add_repositories,
            remove_repositories,
            blueprints,
            runs,
            review,
            releases,
            cloud,
            code,
            json,
        } => {
            let pairs = |words: Vec<String>| -> Vec<(String, String)> {
                words
                    .chunks(2)
                    .map(|pair| (pair[0].clone(), pair[1].clone()))
                    .collect()
            };
            let flags = crate::setup::Flags {
                account,
                drive,
                state_repository,
                repositories,
                add_repositories,
                remove_repositories,
                blueprints,
                runs: pairs(runs),
                review: review.and_then(|words| pairs(words).into_iter().next()),
                releases,
                cloud,
                code,
            };
            crate::setup::main(&flags, json)
        }
        Command::ForgeToken { config, operation } => {
            crate::forge_token::main(config.as_deref(), operation)
        }
        Command::Status { json } => crate::status::main(json),
    }
}

/// clap's `error`, carrying the usage of the command named first where
/// clap gives none, as for a value that is none of an argument's, so every
/// usage error prints the usage: `forge-token store` among them.
fn with_usage(mut error: clap::Error) -> clap::Error {
    if error.kind() != ErrorKind::InvalidValue || error.get(ContextKind::Usage).is_some() {
        return error;
    }
    let mut cli = Cli::command();
    cli.build();
    let usage = match std::env::args_os().nth(1) {
        Some(named) => match cli.find_subcommand_mut(named) {
            Some(command) => command.render_usage(),
            None => cli.render_usage(),
        },
        None => cli.render_usage(),
    };
    error.insert(ContextKind::Usage, ContextValue::StyledStr(usage));
    error
}

#[cfg(test)]
mod tests {
    use super::Cli;
    use clap::error::ErrorKind;
    use clap::{CommandFactory as _, Parser as _};

    #[test]
    fn the_command_line_is_well_formed() {
        Cli::command().debug_assert();
    }

    /// A one-time token as a person would paste it.
    const TOKEN: &str = "secret-enrollment-token";

    /// `boomdrive enroll` parsed with `words` after it, as `main` parses
    /// it before it reads a token or enrolls anything: a usage error here
    /// exits 2 having read no token and written nothing.
    fn enroll(words: &[&str]) -> clap::Error {
        let parsed = Cli::try_parse_from(["boomdrive", "enroll"].iter().chain(words));
        parsed.err().expect("a usage error")
    }

    /// The flags every enrollment names.
    const FLAGS: [&str; 6] = [
        "--control-plane",
        "https://control.example",
        "--drive",
        "home",
        "--repository",
        "example/app",
    ];

    /// A flag missing: `--drive` missing is a usage error naming it.
    #[test]
    fn a_flag_missing() {
        let error = enroll(&[
            "--control-plane",
            "https://control.example",
            "--repository",
            "example/app",
        ]);

        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
        assert_eq!(error.exit_code(), 2);
        assert!(error.to_string().contains("--drive"), "{error}");
    }

    /// A token flag: `--token` is a usage error naming it, and its words
    /// hold no token.
    #[test]
    fn a_token_flag() {
        let mut words = vec!["--token", TOKEN];
        words.extend(FLAGS);

        let error = enroll(&words);

        assert_eq!(error.kind(), ErrorKind::UnknownArgument);
        assert_eq!(error.exit_code(), 2);
        assert!(error.to_string().contains("--token"), "{error}");
        assert!(!error.to_string().contains(TOKEN), "{error}");
    }

    /// No positional label is taken: the form of before is a usage error.
    #[test]
    fn a_label_of_before() {
        let mut words = vec!["home"];
        words.extend(FLAGS);

        let error = enroll(&words);

        assert_eq!(error.kind(), ErrorKind::UnknownArgument);
        assert_eq!(error.exit_code(), 2);
    }
}
