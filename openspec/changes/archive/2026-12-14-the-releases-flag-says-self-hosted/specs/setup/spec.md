## MODIFIED Requirements

### Requirement: Setup takes each answer as a flag

`boomdrive setup` SHALL set up one drive of one account on the host it runs on. Each answer SHALL be a flag: `--account`, `--drive`, `--state-repository`, `--repository` for each of the drive's repositories, `--add-repository`, `--remove-repository`, `--blueprints`, `--runs <role> <how>` and `--review <after_changes> <after_hours>`. `--repository` given with `--add-repository` or `--remove-repository` SHALL be a usage error (record 0009 as amended 2026-11-09; core.16).

#### Scenario: Every answer given

- **WHEN** `boomdrive setup --account own --drive home --state-repository example/state --repository agentplot/flume --repository agentplot/sluice --releases self-hosted --json` runs with no terminal on a scratch home
- **THEN** it sets up the drive `home` of the account `own`, keeping `agentplot/flume` and `agentplot/sluice`, and asks nothing

#### Scenario: The whole list beside a change to it

- **WHEN** setup runs with `--repository agentplot/flume --add-repository agentplot/sluice`
- **THEN** it exits 2, naming the two flags, and writes nothing

### Requirement: Setup's own answers stand where the host holds none

Where neither a flag nor the host gives them, the blueprints SHALL be the drive's first repository, each of the five roles `design`, `planner`, `reviewer`, `ops` and `operator` SHALL run `standing`, and the review SHALL be `5` changes or `4` hours (record 0009 as amended 2026-11-11).

#### Scenario: The first setup's own answers

- **WHEN** setup runs with the account, the drive, the state repository, the repositories `agentplot/flume` and `agentplot/sluice` and `--releases self-hosted`, and no other answer, on a home setup has not set up
- **THEN** crew is given `agentplot/flume` as the blueprints, `standing` for each of the five roles and the review `5 4`

### Requirement: Setup takes where a drive's release history is kept as flags

`--releases` SHALL say where the drive's release history is kept: `cloud`, in timber's cloud at `https://app.timber.dev` under an account on any of its plans, or `self-hosted`, in a timber that the person runs. `--cloud <address>` SHALL name the address of a timber that the person hosts, with `self-hosted` alone. `--code <code>` SHALL give the attach code that the cloud's page shows (Boom: `boomdrive-setup-asks-where-a-drives-release-history-is-kept`).

#### Scenario: The history in timber's cloud, every answer given

- **WHEN** `boomdrive setup --account own --drive home --state-repository example/state --repository agentplot/flume --releases cloud --code ABCD-1234 --json` runs with no terminal on a scratch home that no attachment names
- **THEN** it attaches the host to `https://app.timber.dev` with the code `ABCD-1234`, sets up the drive `home`, and asks nothing

### Requirement: A terminal is asked where the history is kept

Where neither a flag nor the host gives it, setup SHALL ask on a terminal, after the repositories, the question of `boomdrive-setup-asks-where-a-drives-release-history-is-kept` in its words, which name no plan, and read `1` as `cloud` and `2` as `self-hosted`. After `2`, it SHALL ask for the address of the person's timber, an empty answer keeping the history on this host. Any other answer SHALL be a usage error naming `--releases` and the answer.

#### Scenario: The question's words

- **WHEN** setup's answers are gathered with a terminal, the flags giving every answer but `--releases`, on a home setup has not set up
- **THEN** it says on standard error, in this order, `Releases: timber versions, signs and promotes what this drive lands.`, `Where should its history be kept?`, `  1. timber Cloud: an account at app.timber.dev, on the plan you choose` and `  2. Your own timber: on this machine, or one you host`, then reads the answer

#### Scenario: Your own timber, on this machine

- **WHEN** the answers read to the question are `2`, then an empty line
- **THEN** the history is kept on this host, and no attach code is asked

#### Scenario: An answer that is neither choice

- **WHEN** the answer read to the question is `3`
- **THEN** setup exits 2, naming `--releases` and `3`, and runs no program

### Requirement: The history's answers are checked before any program runs

Before it runs any program, setup SHALL refuse as a usage error, naming the flag and the value: a `--releases` other than `cloud` or `self-hosted`; a `--cloud` given with `cloud`; a `--cloud` whose origin weir's attachment does not take, with weir's reason; a `--code` given with `self-hosted` and no `--cloud`; and a `--cloud` or `--code` given with no `--releases`.

#### Scenario: A place that is neither

- **WHEN** setup runs with every other answer and `--releases github`
- **THEN** it exits 2, naming `--releases`, `github`, `cloud` and `self-hosted`, and runs no program

#### Scenario: An address for timber's cloud

- **WHEN** setup runs with every other answer, `--releases cloud` and `--cloud https://timber.example.com`
- **THEN** it exits 2, naming `--cloud` as given with `self-hosted` alone, and runs no program

#### Scenario: A code with nothing to attach

- **WHEN** setup runs with every other answer, `--releases self-hosted` and `--code ABCD-1234`
- **THEN** it exits 2, naming `--code` and `--cloud`, and runs no program

### Requirement: A timber the person runs keeps the history on this host or at its address

`--releases self-hosted` with no `--cloud` SHALL keep the drive's release history in timber's store on this host: setup SHALL open no page, ask no code and run no `flume`. With `--cloud <address>`, setup SHALL attach the host to that address as it attaches timber's cloud (Boom: `an-account-on-a-timber-plan-alone-syncs-timbers-store-alone`).

#### Scenario: On this machine

- **WHEN** setup runs with every answer and `--releases self-hosted`
- **THEN** it runs no `flume` and no `open`, exits 0, and its answer's `releases` is `{"kept":"self_hosted_timber","cloud":null,"outcome":"on_this_host","attach":null}`

#### Scenario: One the person hosts

- **WHEN** setup runs with every answer, `--releases self-hosted`, `--cloud https://timber.example.com` and `--code ABCD-1234`, on a host that no attachment names
- **THEN** flume is run once as `flume host attach --cloud https://timber.example.com ABCD-1234 --json`, and the answer's `releases` has `kept` `self_hosted_timber` and `cloud` `https://timber.example.com`

### Requirement: A host with no account is called Boomdrive Local

Once its steps are done, setup SHALL read the host's attachments again. Where none names an account, its answer's `host` SHALL be `Boomdrive Local` and `accounts` empty, and it SHALL say `host: Boomdrive Local, attached to no account`. Otherwise `host` SHALL be `attached`, `accounts` SHALL hold each attachment's `account` and `cloud`, and it SHALL say a line for each (Boom: `boomdrive-local`).

#### Scenario: Boomdrive Local

- **WHEN** setup runs with every answer and `--releases self-hosted` on a host that no attachment names
- **THEN** its answer's `host` is `Boomdrive Local` and `accounts` is `[]`, and its words say `host: Boomdrive Local, attached to no account`

#### Scenario: An attached host

- **WHEN** setup runs with every answer and `--releases cloud`, where `~/.config/flume/accounts/acct_a/host.toml` names the account `acct_a` and `cloud_origin = "https://app.timber.dev"`
- **THEN** its answer's `host` is `attached` and `accounts` is `[{"account":"acct_a","cloud":"https://app.timber.dev"}]`, and its words name no Boomdrive Local
