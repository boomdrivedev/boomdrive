# Spec Delta

## ADDED Requirements

### Requirement: sluice's daemon runs as a launchd agent of the login

Setup SHALL write `~/Library/LaunchAgents/io.github.agentplot.sluice.plist`, sluice's nix-darwin agent's keys under setup's label, whose program waits on `/bin/wait4path /nix/store`, then `exec`s `sluice daemon` (Boom: `the-service-manager-starts-each-resident`). Setup SHALL run no `sluice`, and SHALL write no file sluice reads.

#### Scenario: The daemon's agent

- **WHEN** setup runs with every answer, for a home `/h`
- **THEN** the plist names the label `io.github.agentplot.sluice`, the program `/bin/sh -c '/bin/wait4path /nix/store && exec sluice daemon'`, `RunAtLoad`, `KeepAlive`, `ThrottleInterval` 30, `ProcessType` `Interactive`, `AbandonProcessGroup` false, `ExitTimeOut` 75, `HOME` `/h`, `PATH` `/h/.nix-profile/bin:/h/.local/state/nix/profile/bin:/nix/var/nix/profiles/default/bin:/h/.local/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin`, and the log `/h/Library/Logs/sluice-daemon.log`

## MODIFIED Requirements

### Requirement: The agent is loaded, and loaded again only where it changed

Setup SHALL load sluice's daemon's agent, then the runner's, each by the same steps. It SHALL write an agent's plist only where its bytes differ. It SHALL run `launchctl bootstrap gui/<uid> <plist>` where `launchctl print gui/<uid>/<label>` finds no agent. Where an agent is loaded and its plist changed, it SHALL first run `launchctl bootout` on it. Where the plist is unchanged and the agent loaded, it SHALL run neither. A refusal of `launchctl`'s SHALL refuse setup with its words (core.13).

#### Scenario: First loaded

- **WHEN** setup runs with every answer, and `launchctl print` finds no agent
- **THEN** it runs `launchctl bootstrap gui/<uid>` with sluice's daemon's plist, then with the runner's, and no `bootout`, and its answer says each agent was loaded

#### Scenario: Changed and loaded

- **WHEN** setup runs where the runner's plist there differs from the one it renders and sluice's daemon's is the one it renders, and `launchctl print` finds both agents
- **THEN** it runs `launchctl bootout gui/<uid>/io.github.agentplot.boomdrive`, then `launchctl bootstrap` with the runner's plist, and runs neither for sluice's daemon, and its answer says the runner's agent was reloaded and sluice's daemon's was running

#### Scenario: Loaded and unchanged

- **WHEN** setup runs again with the answers it was given before, and `launchctl print` finds both agents
- **THEN** it runs no `bootstrap` and no `bootout`, neither plist is written, and its answer says each agent was running

### Requirement: Setup answers in one object

With `--json`, setup SHALL print one object, `{"set_up": {…}}`. It SHALL hold `account`, `drive`, `repositories`, `control_plane`, `config`, `sluice_daemon`, `service`, `plugins` and `missing`. `control_plane` is the implementation's answer: crew's holds `state_repository`, `drive`, crew's answer, and `start`, `crew main up <drive>`. `sluice_daemon` is sluice's daemon's agent and `service` the runner's. Each of the others holds its file or folder with its outcome, and `missing` holds each with its fix. Without `--json`, setup SHALL say one line a step, ending with `start`.

#### Scenario: The answer

- **WHEN** setup runs with every answer and `--json` on a scratch home with both plugins in its profile
- **THEN** it prints one object `{"set_up": …}` with the account, the drive, the repositories, crew's answer, `start` `crew main up home`, `config`, `sluice_daemon`, `service`, both plugins linked and nothing missing, and exits 0

### Requirement: Run again, setup changes nothing

Run again with the answers it was given, setup SHALL write no file, make no repository, link no plugin and load no agent, and SHALL run crew with the same flags (record 0009 as amended 2026-11-09).

#### Scenario: Run again

- **WHEN** setup runs twice with the same answers
- **THEN** the second run makes no repository, writes neither the runner's file nor either plist, links no plugin, runs no `bootstrap` or `bootout`, and runs crew with the same flags as the first
