## ADDED Requirements

### Requirement: Setup takes where a drive's release history is kept as flags

`--releases` SHALL say where the drive's release history is kept: `cloud`, in timber's cloud at `https://app.timber.dev` under an account on any of its plans, or `own`, in a timber that the person runs. `--cloud <address>` SHALL name the address of a timber that the person hosts, with `own` alone. `--code <code>` SHALL give the attach code that the cloud's page shows (Boom: `boomdrive-setup-asks-where-a-drives-release-history-is-kept`).

#### Scenario: The history in timber's cloud, every answer given

- **WHEN** `boomdrive setup --account own --drive home --state-repository example/state --repository agentplot/flume --releases cloud --code ABCD-1234 --json` runs with no terminal on a scratch home that no attachment names
- **THEN** it attaches the host to `https://app.timber.dev` with the code `ABCD-1234`, sets up the drive `home`, and asks nothing

### Requirement: A terminal is asked where the history is kept

Where neither a flag nor the host gives it, setup SHALL ask on a terminal, after the repositories, the question of `boomdrive-setup-asks-where-a-drives-release-history-is-kept` in its words, which name no plan, and read `1` as `cloud` and `2` as `own`. After `2`, it SHALL ask for the address of the person's timber, an empty answer keeping the history on this host. Any other answer SHALL be a usage error naming `--releases` and the answer.

#### Scenario: The question's words

- **WHEN** setup's answers are gathered with a terminal, the flags giving every answer but `--releases`, on a home setup has not set up
- **THEN** it says on standard error, in this order, `Releases: timber versions, signs and promotes what this drive lands.`, `Where should its history be kept?`, `  1. timber Cloud: an account at app.timber.dev, on the plan you choose` and `  2. Your own timber: on this machine, or one you host`, then reads the answer

#### Scenario: Your own timber, on this machine

- **WHEN** the answers read to the question are `2`, then an empty line
- **THEN** the history is kept on this host, and no attach code is asked

#### Scenario: An answer that is neither choice

- **WHEN** the answer read to the question is `3`
- **THEN** setup exits 2, naming `--releases` and `3`, and runs no program

### Requirement: A drive set up before keeps where its history is kept

Where setup's runner file holds the drive and `--releases` is not given, setup SHALL take where the drive's release history is kept from the host as it stands. It SHALL ask nothing of it, open no page and attach nothing, and its answer's `releases` SHALL be `{"outcome":"unchanged"}`.

#### Scenario: A repository added later

- **WHEN** setup runs with `--add-repository agentplot/crew` alone and no terminal, where setup's runner file names the drive `home`
- **THEN** it asks nothing, runs no `flume` and no `open`, exits 0, and its answer's `releases` is `{"outcome":"unchanged"}`

### Requirement: The history's answers are checked before any program runs

Before it runs any program, setup SHALL refuse as a usage error, naming the flag and the value: a `--releases` other than `cloud` or `own`; a `--cloud` given with `cloud`; a `--cloud` whose origin weir's attachment does not take, with weir's reason; a `--code` given with `own` and no `--cloud`; and a `--cloud` or `--code` given with no `--releases`.

#### Scenario: A place that is neither

- **WHEN** setup runs with every other answer and `--releases github`
- **THEN** it exits 2, naming `--releases`, `github`, `cloud` and `own`, and runs no program

#### Scenario: An address for timber's cloud

- **WHEN** setup runs with every other answer, `--releases cloud` and `--cloud https://timber.example.com`
- **THEN** it exits 2, naming `--cloud` as given with `own` alone, and runs no program

#### Scenario: A code with nothing to attach

- **WHEN** setup runs with every other answer, `--releases own` and `--code ABCD-1234`
- **THEN** it exits 2, naming `--code` and `--cloud`, and runs no program

### Requirement: The answer for a cloud attaches the host by flume's own command

Where the answer is a cloud, timber's or one the person hosts, and no attachment of the host is at its address, setup SHALL run `flume host attach --cloud <address> <code> --json` once, after GitHub's sign-in is read and before the state repository is made or crew is run, and carry flume's answer as flume printed it. Setup SHALL write no file of flume's (Boom: `a-host-has-no-runner`, `a-tools-file-is-written-only-by-its-own-module-by-hand-or-by-a-local-layer`).

#### Scenario: Attached to timber's cloud

- **WHEN** setup runs with every answer, `--releases cloud` and `--code ABCD-1234`, on a host that no attachment names, and flume answers `{"attached":{"account":"acct_a"}}`
- **THEN** flume is run once as `flume host attach --cloud https://app.timber.dev ABCD-1234 --json`, before any `gh repo` and any `crew`, and the answer's `releases` is `{"kept":"timber_cloud","cloud":"https://app.timber.dev","outcome":"attached","attach":{"attached":{"account":"acct_a"}}}`

### Requirement: The page is opened where a terminal asks for the code

Where the answer attaches the host, no `--code` is given and standard input is a terminal, setup SHALL open the cloud's address for the person's sign-up or sign-in, by `open <address>`, once every other answer is read and checked, then ask for the attach code that its page shows. Where `open` is not found or fails, setup SHALL name the address and ask. With no terminal, a missing `--code` SHALL be a usage error naming it.

#### Scenario: Asked for the code

- **WHEN** setup's answers are gathered with a terminal, the flags giving every answer but the code, `--releases cloud` among them, on a host that no attachment names, and the answer read is `ABCD-1234`
- **THEN** it runs `open https://app.timber.dev`, then asks for the attach code, and the code is `ABCD-1234`

#### Scenario: No code and no terminal

- **WHEN** setup runs with every other answer and `--releases cloud`, no `--code` and no terminal, on a host that no attachment names
- **THEN** it exits 2, naming `--code` as missing, and runs no program and writes no file

### Requirement: A timber the person runs keeps the history on this host or at its address

`--releases own` with no `--cloud` SHALL keep the drive's release history in timber's store on this host: setup SHALL open no page, ask no code and run no `flume`. With `--cloud <address>`, setup SHALL attach the host to that address as it attaches timber's cloud (Boom: `an-account-on-a-timber-plan-alone-syncs-timbers-store-alone`).

#### Scenario: On this machine

- **WHEN** setup runs with every answer and `--releases own`
- **THEN** it runs no `flume` and no `open`, exits 0, and its answer's `releases` is `{"kept":"own_timber","cloud":null,"outcome":"on_this_host","attach":null}`

#### Scenario: One the person hosts

- **WHEN** setup runs with every answer, `--releases own`, `--cloud https://timber.example.com` and `--code ABCD-1234`, on a host that no attachment names
- **THEN** flume is run once as `flume host attach --cloud https://timber.example.com ABCD-1234 --json`, and the answer's `releases` has `kept` `own_timber` and `cloud` `https://timber.example.com`

### Requirement: A host attached at the address is not attached again

Where a `host.toml` of flume's accounts folder has the answer's address as its `cloud_origin`, each compared as weir's attachment reads an origin, setup SHALL run no `flume`, open no page, ask no code and spend no `--code` given, and its answer's `releases.outcome` SHALL be `was_attached` (Boom: `a-hosts-attachment-lies-in-flumes-configuration-folder`).

#### Scenario: Already attached to timber's cloud

- **WHEN** setup runs with every answer and `--releases cloud`, no `--code` and no terminal, where `~/.config/flume/accounts/acct_a/host.toml` names `cloud_origin = "https://app.timber.dev"`
- **THEN** it runs no `flume` and no `open`, exits 0, and its answer's `releases.outcome` is `was_attached`

### Requirement: flume's refusal of the attach refuses setup

Where `flume host attach` exits other than 0, setup SHALL refuse with flume's words and exit 1, and SHALL make no repository, run no `crew`, write no runner file and load no agent.

#### Scenario: A lapsed code

- **WHEN** setup runs with every answer, `--releases cloud` and `--code ABCD-1234`, and flume exits 1 saying `the attach code has lapsed`
- **THEN** setup exits 1 with flume's words, runs no `gh repo` and no `crew`, writes no runner file and loads no agent

### Requirement: A host with no account is called Boomdrive Local

Once its steps are done, setup SHALL read the host's attachments again. Where none names an account, its answer's `host` SHALL be `Boomdrive Local` and `accounts` empty, and it SHALL say `host: Boomdrive Local, attached to no account`. Otherwise `host` SHALL be `attached`, `accounts` SHALL hold each attachment's `account` and `cloud`, and it SHALL say a line for each (Boom: `boomdrive-local`).

#### Scenario: Boomdrive Local

- **WHEN** setup runs with every answer and `--releases own` on a host that no attachment names
- **THEN** its answer's `host` is `Boomdrive Local` and `accounts` is `[]`, and its words say `host: Boomdrive Local, attached to no account`

#### Scenario: An attached host

- **WHEN** setup runs with every answer and `--releases cloud`, where `~/.config/flume/accounts/acct_a/host.toml` names the account `acct_a` and `cloud_origin = "https://app.timber.dev"`
- **THEN** its answer's `host` is `attached` and `accounts` is `[{"account":"acct_a","cloud":"https://app.timber.dev"}]`, and its words name no Boomdrive Local

### Requirement: No output but setup's question offers a product

No file of the crates' sources but setup's, and no line of `install.sh`, SHALL name a product's app address, `app.timber.dev` or `app.boomdrive.dev`, so no output of boomdrive but setup's question and the address it opens offers a product (Boom: `boomdrive-setup-asks-where-a-drives-release-history-is-kept`).

#### Scenario: Only setup names a product's app

- **WHEN** every file under `crates/*/src` and `install.sh` are read
- **THEN** only `crates/boomdrive/src/setup.rs` names `app.timber.dev`, and none names `app.boomdrive.dev`

## MODIFIED Requirements

### Requirement: Setup takes each answer as a flag

`boomdrive setup` SHALL set up one drive of one account on the host it runs on. Each answer SHALL be a flag: `--account`, `--drive`, `--state-repository`, `--repository` for each of the drive's repositories, `--add-repository`, `--remove-repository`, `--blueprints`, `--runs <role> <how>` and `--review <after_changes> <after_hours>`. `--repository` given with `--add-repository` or `--remove-repository` SHALL be a usage error (record 0009 as amended 2026-11-09; core.16).

#### Scenario: Every answer given

- **WHEN** `boomdrive setup --account own --drive home --state-repository example/state --repository agentplot/flume --repository agentplot/sluice --releases own --json` runs with no terminal on a scratch home
- **THEN** it sets up the drive `home` of the account `own`, keeping `agentplot/flume` and `agentplot/sluice`, and asks nothing

#### Scenario: The whole list beside a change to it

- **WHEN** setup runs with `--repository agentplot/flume --add-repository agentplot/sluice`
- **THEN** it exits 2, naming the two flags, and writes nothing

### Requirement: A terminal is asked what nothing else gives

Where standard input is a terminal, setup SHALL ask on standard error for each of the account, the drive, the state repository, the repositories and where the drive's release history is kept that neither a flag nor the host gives, in that order, and read each answer from standard input, the repositories one a line until an empty one. Where it is not a terminal, a missing answer SHALL be a usage error naming each missing flag, and setup SHALL run nothing and write nothing.

#### Scenario: An answer missing with no terminal

- **WHEN** `boomdrive setup --account own --drive home --json` runs with no terminal on a home setup has not set up
- **THEN** it exits 2, naming `--state-repository`, `--repository` and `--releases` as missing, and runs no program and writes no file

#### Scenario: Asked on a terminal

- **WHEN** setup's answers are gathered with a terminal, the flags giving the account alone, and the answers read are `home`, `example/state`, then `agentplot/flume` and an empty line, then `2` and an empty line
- **THEN** it asks for the drive, the state repository, the repositories and where the history is kept, in that order, and sets up the drive `home` keeping `agentplot/flume`, its history on this host

### Requirement: Setup's own answers stand where the host holds none

Where neither a flag nor the host gives them, the blueprints SHALL be the drive's first repository, each of the five roles `design`, `planner`, `reviewer`, `ops` and `operator` SHALL run `standing`, and the review SHALL be `5` changes or `4` hours (record 0009 as amended 2026-11-11).

#### Scenario: The first setup's own answers

- **WHEN** setup runs with the account, the drive, the state repository, the repositories `agentplot/flume` and `agentplot/sluice` and `--releases own`, and no other answer, on a home setup has not set up
- **THEN** crew is given `agentplot/flume` as the blueprints, `standing` for each of the five roles and the review `5 4`

### Requirement: Each program setup runs is found before it runs one

Before it writes anything or asks anything of a forge, setup SHALL refuse as a host to fix each of `crew`, `gh`, `herdr`, `hostname` and `launchctl` that is not on its `PATH`, and `flume` where the answer attaches the host, naming where it comes from. It SHALL also refuse a host whose name, as `hostname -s` gives it, is not one crew takes, lower-case letters, digits and `-`, naming the command that sets one.

#### Scenario: crew missing

- **WHEN** setup runs with every answer, and no `crew` is on its `PATH`
- **THEN** it exits 2, naming `crew` and `github:boomdrivedev/boomdrive#crew`, and runs no `gh`, writes no file and loads no agent

#### Scenario: flume missing where the host is attached

- **WHEN** setup runs with every answer, `--releases cloud` and `--code ABCD-1234`, on a host that no attachment names, and no `flume` is on its `PATH`
- **THEN** it exits 2, naming `flume` and `github:boomdrivedev/boomdrive#flume`, and runs no `gh`, writes no file and loads no agent

#### Scenario: A host name crew refuses

- **WHEN** setup runs with every answer, and `hostname -s` says `Pats-MacBook-Air`
- **THEN** it exits 2, naming `Pats-MacBook-Air` and `sudo scutil --set HostName`, and writes nothing

### Requirement: Setup's exit says how it ended

Setup SHALL exit 0 answered, a missing sign-in, plugin or plugin link among its answer. It SHALL exit 1 refused, on a host Nix manages or where gh, crew, flume or `launchctl` refused, and 2 for a usage error or a host to fix. A refusal under `--json` SHALL be `{"refused":{"refusal":{"reason":…}}}` on standard output (core.39).

#### Scenario: A refusal in JSON

- **WHEN** `boomdrive setup --json --account Own --drive home --state-repository example/state --repository agentplot/flume` runs
- **THEN** it prints `{"refused":{"refusal":{"reason":…}}}`, the reason naming `Own`, and exits 2

### Requirement: Run again, setup changes nothing

Run again with the answers it was given, setup SHALL write no file, make no repository, attach no host, link no plugin and load no agent, and SHALL run crew with the same flags (record 0009 as amended 2026-11-09).

#### Scenario: Run again

- **WHEN** setup runs twice with the same answers
- **THEN** the second run makes no repository, writes neither the runner's file nor either plist, links no plugin, runs no `bootstrap` or `bootout`, and runs crew with the same flags as the first

#### Scenario: Run again once attached

- **WHEN** setup runs again with `--releases cloud` and the same `--code`, where the first run attached the host and flume wrote `host.toml` with `cloud_origin = "https://app.timber.dev"`
- **THEN** the second run runs no `flume`, and its answer's `releases.outcome` is `was_attached`
