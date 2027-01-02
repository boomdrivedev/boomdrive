# service-modules Specification

## Purpose
The flake's nix-darwin and NixOS modules for the runner's service: their options, which are the runner's file under its own names, the file they render and link, the launchd agent and systemd user unit they keep and restart, the tools they put on `PATH`, and what they leave to the host, its credentials and enrollment among them (core.46; record 0020).

## Requirements

### Requirement: The modules bring each tool's own module

`darwinModules.default` and `nixosModules.default`, each the same value as the platform's `boomdrive`, SHALL import the set's module and the modules of Flume, sluice, timber and boom, each as its tool's flake gives it at the release tag the lock names, and no module of crew's. Each option of each tool's `services.<tool>` SHALL be declared in that tool's input, and in no file of this tree (core.57).

#### Scenario: Each tool's options are its own flake's

- **WHEN** a system imports the platform's `default` module
- **THEN** every option of `services.flume`, `services.sluice`, `services.timber` and `services.boom` is declared in a file of that tool's input, none is declared again in a file of this tree, and the system declares no `services.crew`, on nix-darwin and on NixOS

### Requirement: The flake re-exports each tool's module

The flake SHALL give each of Flume's, sluice's, timber's and boom's modules, as that tool's flake gives it, as `darwinModules.<tool>` and `nixosModules.<tool>`, beside `boomdrive` and `default`.

#### Scenario: The tools' modules re-exported

- **WHEN** the flake's `darwinModules` and `nixosModules` are listed, and a system imports the platform's `sluice` module alone
- **THEN** each gives `boom`, `boomdrive`, `default`, `flume`, `sluice` and `timber`, and the system declares `services.sluice` from sluice's input and no `services.boomdrive`

### Requirement: The Boomdrive module is taken once however often it is imported

The platform's `boomdrive` module SHALL carry the key `github:agentplot/boomdrive#<platform>Modules.boomdrive`, so a system that imports it more than once, as `default` and as `boomdrive`, takes it and the tools' modules it imports once. A system that imports the platform's `default` module and timber's or boom's flake's own module for the platform SHALL take that tool's module once.

#### Scenario: Imported twice

- **WHEN** a system imports the platform's `default` module and its `boomdrive` module
- **THEN** it evaluates, failing no assertion, on nix-darwin and on NixOS

#### Scenario: timber's own module beside the set's

- **WHEN** a system turns on `services.boomdrive`, importing the platform's `default` module and timber's flake's own `darwinModules.timber` or `nixosModules.timber`
- **THEN** it evaluates, failing no assertion, on nix-darwin and on NixOS

#### Scenario: boom's own module beside the set's

- **WHEN** a system turns on `services.boomdrive` and `services.boom`, importing the platform's `default` module and boom's flake's own `darwinModules.boom` or `nixosModules.boom`
- **THEN** it evaluates, failing no assertion, and its system profile holds the set's `boom` once, on nix-darwin and on NixOS

### Requirement: The set's switch turns on Flume's, sluice's and timber's modules

With `services.boomdrive.enable`, the set's switch, the modules SHALL set `services.flume.enable`, `services.sluice.enable` and `services.timber.enable` true by default, a host's own value winning. On NixOS, wherever the host names `services.boomdrive.user`, with the set's switch or without, they SHALL set `services.flume.user`, `services.sluice.user` and `services.timber.user` to it by default, a host's own value winning.

#### Scenario: A host with the runner alone

- **WHEN** a system turns on `services.boomdrive` and sets no option of Flume's, sluice's or timber's
- **THEN** `services.flume.enable`, `services.sluice.enable` and `services.timber.enable` are true, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: A host that keeps its own Flume file

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.enable = false`
- **THEN** its activation links no file of Flume's, and its system profile holds no Flume of the set's

#### Scenario: The tools' user on NixOS

- **WHEN** the NixOS module is enabled for `alice`, and again with `services.sluice.user = "bob"`
- **THEN** Flume's, sluice's and timber's `user` are `alice` in the first, and sluice's is `bob` in the second

#### Scenario: The tools' user without the runner

- **WHEN** a NixOS system leaves `services.boomdrive` off, sets `services.boomdrive.user = "alice"`, and turns on Flume's and sluice's modules, naming neither's user
- **THEN** Flume's and sluice's `user` are `alice`, and the system fails no assertion

### Requirement: The Boomdrive module writes no file of the other tools'

The modules' own activation SHALL link millpond's host configuration, link `services.boomdrive.herdr.plugins` by herdr's own `plugin link`, run `activate.sh claude` where the set's switch and Flume are on, and on nix-darwin sign Flume's copy and write or remove Claude Code's two managed documents, and do nothing else of a tool's. Each other tool's files, Flume's and sluice's `[telemetry]` among them, SHALL be written by its own module.

#### Scenario: The tools' activation is their own

- **WHEN** a system with `services.boomdrive` turned on is set beside one that imports Flume's, sluice's and timber's own modules alone, each turned on with the same settings, packages and user
- **THEN** on nix-darwin their activations are the same but for herdr's plugins' links, the signing of Flume's copy, `activate.sh claude` and the managed telemetry and transcripts documents' steps, each run once, and on NixOS their user activations are the same but for the set's own steps

#### Scenario: The tools' telemetry is their own

- **WHEN** a system with `services.boomdrive` turned on names the collector `http://localhost:4318`, and is set beside one that imports Flume's, sluice's and timber's own modules alone, as above, with Flume's and sluice's `settings.telemetry` each `{ send = true; collector = "http://localhost:4318"; }`
- **THEN** on nix-darwin their activations are the same but for what the scenario above leaves aside, and on NixOS their user activations' Flume and sluice snippets are each the same

### Requirement: The modules hold no option that installs a tool its own module installs

The modules SHALL hold no option of their own that installs a tool whose own module installs it: setting `services.boomdrive.tools` SHALL fail evaluation, naming `services.flume.package` and `services.sluice.package`. Their own options SHALL install herdr, Rex, Ghostty, worktrunk, millpond, headwater, SecretSpec and the launcher. The README's install with nix SHALL name each option that installs a tool of the set, and the shell, and no `services.boomdrive.tools`.

#### Scenario: The tools option is gone

- **WHEN** a system sets `services.boomdrive.tools = [ ]`
- **THEN** evaluation fails, naming `services.flume.package` and `services.sluice.package`

#### Scenario: The README's words

- **WHEN** the README's install with nix is read
- **THEN** it names `services.flume.package`, `services.sluice.package`, `services.boomdrive.herdr.package`, `services.boomdrive.herdr.plugins`, `services.boomdrive.rex.package`, `services.boomdrive.ghostty.package`, `services.boomdrive.worktrunk.package`, `services.boomdrive.headwater.package`, `services.boomdrive.headwater.plugin`, `services.boomdrive.secretspec.package`, `services.boomdrive.launcher.package` and `nix develop github:boomdrivedev/boomdrive`, and no `services.boomdrive.tools`, `services.crew.package` or `services.boomdrive.portless.package`

### Requirement: The modules install herdr, Ghostty and the launcher, each replaceable or dropped

`services.boomdrive.herdr.enable`, `services.boomdrive.ghostty.enable` and `services.boomdrive.launcher.enable` SHALL each be `services.boomdrive.enable` by default, a host's own value winning. Where one is on, with the set's switch or without, the modules SHALL put its `package` in the system profile: the set's for the host's system by default, a host's own installed as given, and none for `null`. Where it is off, they SHALL install none of it.

#### Scenario: The way in with the runner

- **WHEN** a system turns on `services.boomdrive` and names none of the three
- **THEN** the system profile holds the set's `herdr`, `ghostty` and `boomdrive-launcher`, on nix-darwin and on NixOS

#### Scenario: A host's own herdr

- **WHEN** `services.boomdrive.herdr.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's herdr, and the activation links the plugins with it, on nix-darwin and on NixOS

#### Scenario: No Ghostty of the set's

- **WHEN** `services.boomdrive.ghostty.package` is `null`
- **THEN** the system profile holds no Ghostty of the set's, and `services.flume.settings.host.terminal_app` is still `ghostty`, on nix-darwin and on NixOS

#### Scenario: A host's own launcher

- **WHEN** `services.boomdrive.launcher.package` is a package of the host's own
- **THEN** the system profile holds that package as given, on nix-darwin and on NixOS

#### Scenario: Not without the runner

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and turns on none of the three
- **THEN** its system profile holds none of the set's `herdr`, `ghostty` and `boomdrive-launcher`, on nix-darwin and on NixOS

#### Scenario: The way in without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.herdr.enable`, `services.boomdrive.ghostty.enable` and `services.boomdrive.launcher.enable`
- **THEN** its system profile holds the set's `herdr`, `ghostty` and `boomdrive-launcher`, on nix-darwin and on NixOS

#### Scenario: Ghostty turned off with the runner

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.ghostty.enable = false`
- **THEN** its system profile holds no Ghostty of the set's and holds the set's `herdr` and `boomdrive-launcher`, on nix-darwin and on NixOS

### Requirement: A plugin herdr refuses to link stops nothing else

A link herdr refuses SHALL be said in one line naming the plugin and herdr's words, and SHALL stop no other plugin's link and nothing else of the activation.

#### Scenario: A link herdr refuses

- **WHEN** herdr refuses the first plugin's link, saying `manifest not found`
- **THEN** one line names that plugin and `manifest not found`, the second plugin is still linked, and the step exits 0

### Requirement: The modules name herdr and Ghostty Flume's terminal and window

Where `services.boomdrive.herdr.enable` is on, the modules SHALL set `services.flume.settings.host.multiplexer` to `herdr` by default, and where `services.boomdrive.ghostty.enable` is on, `services.flume.settings.host.terminal_app` to `ghostty` by default, a host's own value winning each time, with the runner or without, and whether or not the host keeps the set's herdr and Ghostty. Where the host's `services.flume.settings.host` gives `terminal`, they SHALL set no `multiplexer`.

#### Scenario: Flume's terminal and window

- **WHEN** a system turns on `services.boomdrive` and names no key of Flume's `host`
- **THEN** `services.flume.settings.host` gives `multiplexer` `herdr` and `terminal_app` `ghostty`, on nix-darwin and on NixOS

#### Scenario: A host's own window

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.settings.host.terminal_app = "terminal"`
- **THEN** `services.flume.settings.host` gives `terminal_app` `terminal` and `multiplexer` `herdr`

#### Scenario: The word of before

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.settings.host.terminal = "herdr"`
- **THEN** `services.flume.settings.host` gives `terminal` `herdr` and no `multiplexer`

#### Scenario: Flume's terminal without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`, and not Ghostty's
- **THEN** `services.flume.settings.host` gives `multiplexer` `herdr` and leaves `terminal_app` unset, on nix-darwin and on NixOS

### Requirement: The modules install worktrunk, replaceable or dropped

`services.boomdrive.worktrunk.enable` SHALL be `services.boomdrive.enable` by default, a host's own value winning. Where it is on, with the runner or without, the modules SHALL put `services.boomdrive.worktrunk.package` in the system profile: the set's `worktrunk` for the host's system by default, a host's own replacing it, and none for `null`. Where it is off, the modules SHALL install no worktrunk. The modules SHALL write no file of worktrunk's.

#### Scenario: worktrunk with the runner

- **WHEN** a system turns on `services.boomdrive` and names no worktrunk
- **THEN** the system profile holds the set's `worktrunk`, on nix-darwin and on NixOS

#### Scenario: A host's own worktrunk

- **WHEN** `services.boomdrive.worktrunk.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's worktrunk, on nix-darwin and on NixOS

#### Scenario: No worktrunk of the set's

- **WHEN** `services.boomdrive.worktrunk.package` is `null`
- **THEN** the system evaluates and its profile holds no worktrunk of the set's, on nix-darwin and on NixOS

#### Scenario: No worktrunk without the runner

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and does not turn worktrunk on
- **THEN** its system profile holds no worktrunk of the set's, on nix-darwin and on NixOS

#### Scenario: worktrunk without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.worktrunk.enable`
- **THEN** its system profile holds the set's `worktrunk`, on nix-darwin and on NixOS

### Requirement: The modules write no file of Claude Code's but its managed telemetry and transcripts documents

No activation step, launchd job or systemd unit of the modules SHALL write a file of Claude Code's, whatever the host turns on, but the managed telemetry document in Claude Code's managed-settings folder where the host names a collector, and the managed transcripts document there wherever Flume is on. None SHALL run `claude` but `activate.sh claude`, which runs only the `claude plugin` commands its requirements name.

#### Scenario: No Claude Code of the modules'

- **WHEN** a system turns on `services.boomdrive`, with a collector named and with none
- **THEN** no activation step, launchd job or systemd unit of the system runs `claude` or names `.claude` or `CLAUDE_CONFIG_DIR` but `activate.sh claude`'s step, which is run once, on nix-darwin and on NixOS

#### Scenario: The step's commands

- **WHEN** `activate.sh claude` is read
- **THEN** the only `claude` commands it runs are `plugin marketplace add`, `plugin list`, `plugin install`, `plugin update` and `plugin uninstall`

### Requirement: Where the host names a collector, the modules write Claude Code's managed telemetry document

With `services.boomdrive.enable` on and `services.boomdrive.claude-code.telemetry.collector` set, the modules SHALL write `10-boomdrive-telemetry.json`, whole, as a regular file of mode 0644, into Claude Code's managed-settings folder: `/Library/Application Support/ClaudeCode/managed-settings.d` on nix-darwin and `/etc/claude-code/managed-settings.d` on NixOS. They SHALL write no other file of Claude Code's managed settings but the managed transcripts document.

#### Scenario: The document on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and names the collector `http://localhost:4318`
- **THEN** `/etc` holds `claude-code/managed-settings.d/10-boomdrive-telemetry.json`, mode `0644`, its text the document, and no other entry under `claude-code` but `claude-code/managed-settings.d/10-boomdrive-transcripts.json`

#### Scenario: The document on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names the collector `http://localhost:4318`
- **THEN** its activation runs, as root, the step that writes the document to `/Library/Application Support/ClaudeCode/managed-settings.d/10-boomdrive-telemetry.json`, and no step writes `managed-settings.json`

### Requirement: Every session on the host reads the document, whatever its home

Each managed document's path SHALL be the platform's managed-settings folder alone, in no Claude Code home, so every Claude Code session on the host reads it, whatever its account and configuration home.

#### Scenario: In no home

- **WHEN** a system turns on `services.boomdrive` and names a collector
- **THEN** the telemetry document's path and the transcripts document's are each in the platform's managed-settings folder, and none names a home, `.claude` or `CLAUDE_CONFIG_DIR`, on nix-darwin and on NixOS

### Requirement: The managed telemetry document holds the telemetry keys alone

The document SHALL hold `env` and no other key, each key of its `env` one of Claude Code's telemetry keys and each value a string.

#### Scenario: The telemetry keys alone

- **WHEN** a system names a collector and turns on metrics, logs and traces
- **THEN** the document's keys are `env` alone, with string values, and each key of its `env` is one of `CLAUDE_CODE_ENABLE_TELEMETRY`, `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA`, `ENABLE_BETA_TRACING_DETAILED`, `OTEL_METRICS_EXPORTER`, `OTEL_LOGS_EXPORTER`, `OTEL_TRACES_EXPORTER`, `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT`, `OTEL_EXPORTER_OTLP_LOGS_ENDPOINT`, `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT`, `OTEL_EXPORTER_OTLP_METRICS_PROTOCOL`, `OTEL_EXPORTER_OTLP_LOGS_PROTOCOL`, `OTEL_EXPORTER_OTLP_TRACES_PROTOCOL`, `OTEL_METRICS_INCLUDE_SESSION_ID`, `OTEL_METRICS_INCLUDE_ACCOUNT_UUID`, `OTEL_METRICS_INCLUDE_REPOSITORY`, `OTEL_LOG_USER_PROMPTS`, `OTEL_LOG_ASSISTANT_RESPONSES`, `OTEL_LOG_TOOL_DETAILS`, `OTEL_LOG_TOOL_CONTENT` and `OTEL_LOG_RAW_API_BODIES`, on nix-darwin and on NixOS

### Requirement: Each signal is exported as the host names it

`services.boomdrive.claude-code.telemetry.metrics`, `logs` and `traces` SHALL each say whether that signal is exported, `true`, `true` and `false` by default. The document SHALL set `CLAUDE_CODE_ENABLE_TELEMETRY` to `"1"`, each signal's exporter to `"otlp"` where it is on and `"none"` where it is off, and `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA` to `"1"` with traces on and not at all with traces off.

#### Scenario: Metrics and logs by default

- **WHEN** a system names a collector and names no signal
- **THEN** the document's `OTEL_METRICS_EXPORTER` and `OTEL_LOGS_EXPORTER` are `otlp`, its `OTEL_TRACES_EXPORTER` is `none`, and it has no `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA`

#### Scenario: Traces named

- **WHEN** a system names a collector and turns `traces` on and `logs` off
- **THEN** the document's `OTEL_TRACES_EXPORTER` is `otlp`, its `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA` is `1`, and its `OTEL_LOGS_EXPORTER` is `none`

### Requirement: Each signal on goes to the collector by its own endpoint alone

For each signal on, the document SHALL set that signal's endpoint to the collector's address, any trailing `/` dropped, followed by `/v1/<signal>`, and its protocol to `"http/protobuf"`. For a signal off it SHALL set neither. It SHALL set no general endpoint, protocol or header, no headers helper, no detailed tracing endpoint and no resource attributes.

#### Scenario: Each signal's endpoint

- **WHEN** a system names the collector `http://127.0.0.1:4318/` and turns `traces` on and `logs` off
- **THEN** the document's metrics endpoint is `http://127.0.0.1:4318/v1/metrics` and its traces endpoint `http://127.0.0.1:4318/v1/traces`, each protocol `http/protobuf`, and it has no logs endpoint or logs protocol

#### Scenario: No general endpoint

- **WHEN** a system names a collector and turns on every signal
- **THEN** the document holds no `OTEL_EXPORTER_OTLP_ENDPOINT`, `OTEL_EXPORTER_OTLP_PROTOCOL`, key ending in `HEADERS`, `otelHeadersHelper`, `BETA_TRACING_ENDPOINT` or `OTEL_RESOURCE_ATTRIBUTES`

### Requirement: The collector is on the host

`services.boomdrive.claude-code.telemetry.collector` SHALL be `null` or an `http://` address whose host is `localhost`, `127.0.0.1` or `[::1]`, with a port and at most a path, and no user, query or fragment; any other value SHALL fail evaluation, naming the option. A collector named with every signal off SHALL fail evaluation, naming `metrics`, `logs` and `traces`.

#### Scenario: A collector off the host

- **WHEN** a system names the collector `http://collector.example.com:4318`, or `https://localhost:4318`
- **THEN** evaluation fails, naming `services.boomdrive.claude-code.telemetry.collector`

#### Scenario: A collector with no signal

- **WHEN** a system names a collector and turns `metrics`, `logs` and `traces` off
- **THEN** evaluation fails, naming `metrics`, `logs` and `traces`

### Requirement: No session's words leave in what it exports

The document SHALL set each of `OTEL_LOG_USER_PROMPTS`, `OTEL_LOG_ASSISTANT_RESPONSES`, `OTEL_LOG_TOOL_DETAILS`, `OTEL_LOG_TOOL_CONTENT`, `OTEL_LOG_RAW_API_BODIES` and `ENABLE_BETA_TRACING_DETAILED` to `"0"`, whatever the host turns on.

#### Scenario: The content settings off

- **WHEN** a system names a collector and turns on every signal
- **THEN** each of the six keys is `0` in the document, on nix-darwin and on NixOS

### Requirement: Each session carries its account and repository

The document SHALL set each of `OTEL_METRICS_INCLUDE_SESSION_ID`, `OTEL_METRICS_INCLUDE_ACCOUNT_UUID` and `OTEL_METRICS_INCLUDE_REPOSITORY` to `"1"`, so each session's metrics and events carry Claude Code's own session, account and repository attributes.

#### Scenario: The account and repository attributes on

- **WHEN** a system names a collector
- **THEN** each of the three keys is `1` in the document, on nix-darwin and on NixOS

### Requirement: With no collector, or without the set's switch, the set writes no managed telemetry document

Where `services.boomdrive.claude-code.telemetry.collector` is `null`, or `services.boomdrive.enable` is off, the modules SHALL write no managed telemetry document. On NixOS they SHALL declare no `/etc` entry for it. On nix-darwin each activation of a system that imports the module SHALL remove `10-boomdrive-telemetry.json` from Claude Code's managed-settings folder where it stands, and nothing else there.

#### Scenario: No collector on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and names no collector
- **THEN** `/etc` holds no `claude-code/managed-settings.d/10-boomdrive-telemetry.json`

#### Scenario: No collector on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names no collector
- **THEN** its activation runs, as root, the step that removes `/Library/Application Support/ClaudeCode/managed-settings.d/10-boomdrive-telemetry.json`, and no step writes the telemetry document

#### Scenario: Not without the runner

- **WHEN** a system names a collector and leaves `services.boomdrive.enable` off
- **THEN** NixOS's `/etc` holds no `claude-code/managed-settings.d/10-boomdrive-telemetry.json`, and nix-darwin's activation runs the step that removes the telemetry document

### Requirement: The managed step writes the document whole, and nothing else

`activate.sh managed <path> <source>` SHALL write `<source>` to `<path>` whole, as a regular file of mode 0644, by a temporary file beside it renamed over the path, only where no regular file there has the same bytes and mode, replacing a link there. It SHALL make the path's folder, mode 0755, where it is missing, and say one line naming the path where it wrote it. A write that fails SHALL say one line naming the path, and the step SHALL exit 0.

#### Scenario: A fresh host

- **WHEN** the step runs with a source and a path whose folder is missing
- **THEN** the folder is made with mode 0755, the path holds the source's bytes as a regular file of mode 0644, one line names the path, and the step exits 0

#### Scenario: Nothing differs

- **WHEN** the step runs with a source and the path already holds its bytes with mode 0644
- **THEN** nothing is written, nothing is said, and the step exits 0

#### Scenario: A link where the document goes

- **WHEN** the step runs with a source and a link stands at the path
- **THEN** the path holds the source's bytes as a regular file of mode 0644, and the link's target is unchanged

#### Scenario: A folder it cannot write

- **WHEN** the step runs with a source and the path's folder cannot be written
- **THEN** one line names the path not written, and the step exits 0

### Requirement: The managed step removes the document alone

`activate.sh managed <path>` SHALL remove the file or link at `<path>` where one stands, saying one line naming it, and say nothing where none stands. It SHALL read, write and remove nothing else in the folder, and exit 0.

#### Scenario: The document removed

- **WHEN** the step runs with no source, the path holds a file, and the folder holds another document
- **THEN** the path holds nothing, the other document is unchanged, one line names the path, and the step exits 0

#### Scenario: Nothing to remove

- **WHEN** the step runs with no source and nothing stands at the path
- **THEN** nothing is changed, nothing is said, and the step exits 0

### Requirement: The README names the sessions' telemetry

The README's install with nix SHALL name `services.boomdrive.claude-code.telemetry` and its `collector`, `metrics`, `logs` and `traces`, the document's name and its two folders, and that every Claude Code session on the host exports to the collector alone, whatever its home. It SHALL say that nothing is written without a collector or the set's switch, and that traces are Claude Code's beta, off unless named.

#### Scenario: The README's telemetry

- **WHEN** the README's install with nix is read
- **THEN** a nix block names `services.boomdrive.claude-code.telemetry` with a `collector`, and its words name `metrics`, `logs`, `traces`, `10-boomdrive-telemetry.json`, `/Library/Application Support/ClaudeCode/managed-settings.d` and `/etc/claude-code/managed-settings.d`, and say that traces are off unless named

### Requirement: The modules install timber, replaceable or dropped

With `services.boomdrive.enable`, timber's own module, which the set's switch turns on, SHALL put `services.timber.package` in the system profile: the set's `timber` by default, a host's own where given, none for `null`. A host's `services.timber.enable = false` SHALL install no timber of the set's and link no file of timber's. Without the set's switch, timber's module SHALL be off until the host turns it on. The Boomdrive module SHALL write no file of timber's.

#### Scenario: timber with the runner

- **WHEN** a system turns on `services.boomdrive` and names no timber
- **THEN** `services.timber.enable` is true and the system profile holds the set's `timber`, on nix-darwin and on NixOS

#### Scenario: A host's own timber

- **WHEN** `services.timber.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's timber, and timber's activation links the same file it links with the set's, on nix-darwin and on NixOS

#### Scenario: No timber of the set's

- **WHEN** `services.timber.package` is `null`
- **THEN** the system evaluates, its profile holds no timber of the set's, and timber's file is still linked, on nix-darwin and on NixOS

#### Scenario: A host that keeps its own timber file

- **WHEN** a system turns on `services.boomdrive` and sets `services.timber.enable = false`
- **THEN** it evaluates, its activation links no file of timber's, and its system profile holds no timber of the set's, on nix-darwin and on NixOS

#### Scenario: No timber without the runner

- **WHEN** a system imports the platform's module and leaves `services.boomdrive` off
- **THEN** `services.timber.enable` is false and its system profile holds no timber of the set's, on nix-darwin and on NixOS

#### Scenario: timber turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on timber's module, naming no package, with its user `alice` on NixOS
- **THEN** its system profile holds the set's `timber`, on nix-darwin and on NixOS

### Requirement: timber is run by its server's job alone

The modules SHALL run the set's timber by the job of its server, `timber-serve`, alone: no other launchd daemon or agent, systemd unit or activation step of theirs SHALL run it. The README's install with nix SHALL name the set's timber, its herdr plugin and `timber serve`, and how a host runs it as a service of its own.

#### Scenario: timber run by its server's job alone

- **WHEN** a system turns on `services.boomdrive` and names no timber
- **THEN** no launchd daemon or agent, no systemd unit and no activation step of the system but `timber-serve` names the set's timber, on nix-darwin and on NixOS

#### Scenario: The README's timber

- **WHEN** the README's install with nix is read
- **THEN** it names `github:boomdrivedev/boomdrive#timber`, `timber-herdr-plugin` and `timber serve`

### Requirement: On nix-darwin the agent runs the signed copy of its own package

Wherever Flume's module declares its agent `flume-host`, the nix-darwin module SHALL give that agent the line that runs `flume host` by `/Library/Application Support/Boomdrive/flume` where `flume.source` beside it names `<package>/bin/flume`, and by `<package>/bin/flume` where it does not, so it never runs a copy of another build (on-macos-flume-hosts-service-runs-a-signed-copy).

#### Scenario: The agent runs the copy of its own package

- **WHEN** a nix-darwin system turns on `services.boomdrive`
- **THEN** the agent `flume-host`'s line waits for `/nix/store`, compares `/Library/Application Support/Boomdrive/flume.source` with Flume's package's `bin/flume`, `exec`s `/Library/Application Support/Boomdrive/flume host` where they are one, and `exec`s the package's `bin/flume host` where they are not, and the agent's other keys are Flume's module's own

### Requirement: On nix-darwin flume host keeps one code identity across builds

Wherever Flume's module declares its agent `flume-host`, each activation SHALL, as root and before nix-darwin loads its agents, keep a copy of `<package>/bin/flume` at `/Library/Application Support/Boomdrive/flume`, signed with the host's code-signing identity under the identifier `flume`, and name its program in `flume.source` beside it. It SHALL make a copy only where none is there, or where it was made from another program or is not signed with the identity.

#### Scenario: The step runs before the agents load

- **WHEN** a nix-darwin system turns on `services.boomdrive`
- **THEN** `system.activationScripts.extraActivation.text` runs `activate.sh sign` with `/Library/Keychains/System.keychain`, `/Library/Application Support/Boomdrive` and Flume's package's `bin/flume`, its failure stopping nothing, and `postActivation.text` runs no `sign`

#### Scenario: A new build

- **WHEN** the step runs for a program other than the one `flume.source` names
- **THEN** it copies the program, signs the copy by the identity's SHA-1 with `--identifier flume`, `--timestamp=none` and the keychain, removes `flume.source`, puts the copy at `flume` by a rename, puts `flume.version` in place as the package's, then writes the program's path to `flume.source`, and says one line naming the program

#### Scenario: The same build

- **WHEN** the step runs for the program `flume.source` names, the copy is signed with the identity, and `flume.version` beside it is the same bytes as the package's, or neither is there
- **THEN** it signs nothing, changes no file and says nothing

#### Scenario: A copy signed with another identity

- **WHEN** the step runs for the program `flume.source` names, and the copy is not signed with the identity
- **THEN** it signs a new copy, as for a new build

### Requirement: The copy's source never names a program the copy was not made from

The step SHALL remove `flume.source` before it replaces the copy, and SHALL write it only once the copy is in place, so an agent never runs a copy made from a program other than its package's.

#### Scenario: A copy not put in place

- **WHEN** the signed copy's rename to `flume` fails
- **THEN** `flume` is as it was, `flume.source` is not there, no other file is left in the folder, and the step says one line with the rename's words and exits 1

### Requirement: A copy that cannot be signed stops nothing

Where the copy cannot be made, signed or put in place, the step SHALL leave `flume` as it was and no other file in the folder, SHALL say one line with the words of what failed, and SHALL exit 1, and the activation SHALL go on. Where the copy cannot be made or signed, it SHALL leave `flume.source` as it was.

#### Scenario: A signing refused

- **WHEN** `codesign` refuses to sign the copy
- **THEN** `flume` and `flume.source` are as they were, no other file is left in the folder, and the step says one line with `codesign`'s words and exits 1

### Requirement: The host makes its code-signing identity once and keeps it in the System keychain

The identity SHALL be a self-signed certificate for code signing named `Boomdrive runner` with its key, kept in `/Library/Keychains/System.keychain` and made by the step where that keychain holds none. Its key SHALL be imported non-extractable and usable by `codesign` alone, and SHALL be in no file once imported.

#### Scenario: No identity yet

- **WHEN** the step runs and the keychain holds no identity for code signing named `Boomdrive runner`
- **THEN** it makes a key and a self-signed certificate for code signing with that name in a folder of its own, imports the key into the keychain with `-x` and `-T /usr/bin/codesign` and the certificate after it, removes that folder, says one line naming the identity's SHA-1, and signs the copy with it

#### Scenario: No key in a file

- **WHEN** the step has made the identity
- **THEN** no file the step made holds the key or the certificate

#### Scenario: An identity that cannot be made

- **WHEN** the keychain refuses the key's import
- **THEN** the step signs nothing, removes the folder it made, says one line with the keychain's words, and exits 1

#### Scenario: Two identities of the name

- **WHEN** the keychain holds two identities for code signing named `Boomdrive runner`
- **THEN** the step signs nothing, says one line naming the SHA-1 of each, and exits 1

### Requirement: Only root writes the signed copy's folder

The step SHALL sign into its folder only where the folder is owned by the user the step runs as, root under nix-darwin, and is writable by no other user; otherwise it SHALL make no identity, sign nothing and write nothing there.

#### Scenario: A folder another user can write

- **WHEN** the folder is writable by its group or by others, or is owned by another user
- **THEN** the step makes no identity, signs nothing, writes nothing in the folder, says one line naming the folder, and exits 1

### Requirement: Wherever the set installs Flume, the modules write Claude Code's managed transcripts document

With `services.flume.enable` on, in a system that imports the set's modules, the modules SHALL write `10-boomdrive-transcripts.json`, whole, as a regular file of mode 0644, into Claude Code's managed-settings folder beside the telemetry document: `/Library/Application Support/ClaudeCode/managed-settings.d` on nix-darwin and `/etc/claude-code/managed-settings.d` on NixOS. They SHALL write it whether or not `services.boomdrive.enable` is on and whether or not a collector is named.

#### Scenario: The transcripts document on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive`, Flume on by default, and names no collector
- **THEN** `/etc` holds `claude-code/managed-settings.d/10-boomdrive-transcripts.json`, mode `0644`, its text the document

#### Scenario: The transcripts document on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive`, Flume on by default, and names no collector
- **THEN** its activation runs once, as root and before every step of the runner's user, the step that writes the document to `/Library/Application Support/ClaudeCode/managed-settings.d/10-boomdrive-transcripts.json`

#### Scenario: Flume without the runner

- **WHEN** a system imports the set's modules, turns `services.flume` on and leaves `services.boomdrive.enable` off
- **THEN** NixOS's `/etc` holds `claude-code/managed-settings.d/10-boomdrive-transcripts.json`, and nix-darwin's activation runs the step that writes the document

### Requirement: The managed transcripts document holds the span alone

The document SHALL hold `cleanupPeriodDays` and no other key, its value a JSON number: `services.boomdrive.claude-code.cleanupPeriodDays`, `365` by default.

#### Scenario: A year by default

- **WHEN** a system turns on `services.boomdrive` and names no span
- **THEN** the document is `{"cleanupPeriodDays":365}`, on nix-darwin and on NixOS

#### Scenario: A span named

- **WHEN** a system turns on `services.boomdrive` and names `services.boomdrive.claude-code.cleanupPeriodDays = 90`
- **THEN** the document is `{"cleanupPeriodDays":90}`, on nix-darwin and on NixOS

#### Scenario: The span alone

- **WHEN** a system turns on `services.boomdrive` and names a collector with every signal on
- **THEN** the transcripts document's keys are `cleanupPeriodDays` alone, a number, and the telemetry document holds no `cleanupPeriodDays`, on nix-darwin and on NixOS

### Requirement: The span is a whole number of days, one or more

`services.boomdrive.claude-code.cleanupPeriodDays` SHALL be a whole number of one or more; any other value SHALL fail evaluation, naming the option.

#### Scenario: A span below one day

- **WHEN** a system names `services.boomdrive.claude-code.cleanupPeriodDays` as `0`, or as `-1`
- **THEN** evaluation fails, naming `services.boomdrive.claude-code.cleanupPeriodDays`, on nix-darwin and on NixOS

### Requirement: Without Flume, the set writes no managed transcripts document

Where `services.flume.enable` is off, the modules SHALL write no managed transcripts document. On NixOS they SHALL declare no `/etc` entry for it. On nix-darwin each activation of a system that imports the module SHALL remove `10-boomdrive-transcripts.json` from Claude Code's managed-settings folder where it stands, and nothing else there.

#### Scenario: No Flume on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and turns `services.flume` off
- **THEN** `/etc` holds no `claude-code/managed-settings.d/10-boomdrive-transcripts.json`

#### Scenario: No Flume on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and turns `services.flume` off
- **THEN** its activation runs once, as root, the step that removes `/Library/Application Support/ClaudeCode/managed-settings.d/10-boomdrive-transcripts.json`, and no step writes it

### Requirement: The README names the transcripts' span

The README's install with nix SHALL name `services.boomdrive.claude-code.cleanupPeriodDays` and its default of 365 days, the document's name and its two folders, and that it is written wherever Flume is on. It SHALL say that every Claude Code session on the host keeps its transcript that long, whatever its home, that a host's own document named after the set's sets the key over it, and that a shorter span, or turning Flume off, deletes the older transcripts at the next session's start.

#### Scenario: The README's transcripts

- **WHEN** the README's install with nix is read
- **THEN** a nix block names `services.boomdrive.claude-code.cleanupPeriodDays`, and its words name `365`, `10-boomdrive-transcripts.json`, `/Library/Application Support/ClaudeCode/managed-settings.d` and `/etc/claude-code/managed-settings.d`, and say that the document comes wherever Flume is on

### Requirement: The Boomdrive module's own timber option is gone

The modules SHALL hold no `services.boomdrive.timber.package`, since timber's own module installs timber: setting it SHALL fail evaluation, naming `services.timber.package` and `services.timber.enable`.

#### Scenario: The timber option is gone

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.timber.package`
- **THEN** evaluation fails, naming `services.timber.package` and `services.timber.enable`, on nix-darwin and on NixOS

### Requirement: With the set's switch on and a collector named, the modules turn Flume's and sluice's telemetry on to it

With `services.boomdrive.enable` on and `services.boomdrive.claude-code.telemetry.collector` set, the modules SHALL give `services.flume.settings.telemetry` and `services.sluice.settings.telemetry` each `send = true` and `collector`, the host's collector with one trailing `/` dropped. Each key SHALL be given apart at the modules' default priority, and the modules SHALL give no other key of either tool's `telemetry`.

#### Scenario: The host's collector reaches Flume and sluice

- **WHEN** a system turns on `services.boomdrive` and names the collector `http://localhost:4318`
- **THEN** Flume's `settings.telemetry` and sluice's, each less its `null` keys, are each `{ send = true; collector = "http://localhost:4318"; }`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: A collector's trailing slash

- **WHEN** a system turns on `services.boomdrive` and names the collector `http://127.0.0.1:4318/`
- **THEN** Flume's and sluice's `settings.telemetry.collector` are each `http://127.0.0.1:4318`, on nix-darwin and on NixOS

### Requirement: Each tool keeps which of its signals it sends

The modules SHALL give neither Flume's nor sluice's `telemetry` its `traces`, `metrics`, `logs`, `service` or `attributes`, nor sluice's its `logs_tail_bytes`, whatever `services.boomdrive.claude-code.telemetry`'s `metrics`, `logs` and `traces` say. A key a host sets in a tool's own `telemetry` SHALL be kept beside the modules' keys, and a host's `send` there SHALL win.

#### Scenario: Each tool keeps its signals

- **WHEN** a system turns on `services.boomdrive`, names a collector with `traces` on and `logs` off, and sets `services.flume.settings.telemetry.traces = false` and `services.sluice.settings.telemetry.logs = "tail"`
- **THEN** Flume's `settings.telemetry`, less its `null` keys, is `send`, `collector` and `traces = false` alone, and sluice's is `send`, `collector` and `logs = "tail"` alone, on nix-darwin and on NixOS

#### Scenario: A host turns a tool's sending off

- **WHEN** a system turns on `services.boomdrive`, names a collector, and sets `services.sluice.settings.telemetry.send = false`
- **THEN** sluice's `settings.telemetry.send` is false, its `collector` is still the host's, Flume's `send` is true, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: No tool of the set sends to a collector other than the host's

Where the modules give the tools' telemetry, evaluation SHALL fail unless Flume's and sluice's `settings.telemetry.collector`, each with one trailing `/` dropped, is the host's collector with one trailing `/` dropped, whatever priority the host gives it. The failure SHALL name the tool's option and `services.boomdrive.claude-code.telemetry.collector`.

#### Scenario: The same collector named again

- **WHEN** a system turns on `services.boomdrive`, names the collector `http://localhost:4318`, and sets `services.flume.settings.telemetry.collector = "http://localhost:4318/"`
- **THEN** the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: A collector apart from the host's

- **WHEN** a system turns on `services.boomdrive`, names the collector `http://localhost:4318`, and sets `services.flume.settings.telemetry.collector = "http://localhost:4317"`, and again with `services.sluice.settings.telemetry.collector` so set
- **THEN** evaluation fails, naming the tool's option and `services.boomdrive.claude-code.telemetry.collector`, on nix-darwin and on NixOS

#### Scenario: A forced collector apart from the host's

- **WHEN** a system turns on `services.boomdrive`, names the collector `http://localhost:4318`, and sets `services.sluice.settings.telemetry.collector = lib.mkForce "http://localhost:4317"`
- **THEN** evaluation fails, naming `services.sluice.settings.telemetry.collector` and `services.boomdrive.claude-code.telemetry.collector`, on nix-darwin and on NixOS

### Requirement: With no collector, or without the set's switch, the modules give no tool's telemetry

Where `services.boomdrive.claude-code.telemetry.collector` is `null`, or `services.boomdrive.enable` is off, the modules SHALL give no key of Flume's or sluice's `settings.telemetry`.

#### Scenario: No tool's telemetry without a collector

- **WHEN** a system turns on `services.boomdrive` and names no collector
- **THEN** Flume's and sluice's `settings.telemetry` are each `null`, on nix-darwin and on NixOS

#### Scenario: No tool's telemetry without the runner

- **WHEN** a system imports the set's modules, turns `services.flume` and `services.sluice` on, names a collector, and leaves `services.boomdrive.enable` off
- **THEN** Flume's and sluice's `settings.telemetry` are each `null`, on nix-darwin and on NixOS

### Requirement: The README says the collector is Flume's and sluice's too

The README's **Installing with nix** SHALL say that the collector the host names is Flume's and sluice's too, each turned on to send to it through `services.flume.settings.telemetry` and `services.sluice.settings.telemetry`. It SHALL say that which of its signals each tool sends stays that tool's own setting, that `send = false` there turns that tool's telemetry off, and that a tool's `collector` other than the host's fails evaluation.

#### Scenario: The README's collector

- **WHEN** the README's **Installing with nix** is read
- **THEN** it names `services.flume.settings.telemetry`, `services.sluice.settings.telemetry` and `send = false`, and says that a tool's collector other than the host's fails evaluation

### Requirement: A Mac's /bin/sh reads every script the modules and packages give it

Every script under `nix/modules` and `nix/packages`, which a Mac runs by its `/bin/sh`, `activate.sh`, which the nix-darwin module's activation runs as `/bin/sh activate.sh`, and `launcher.sh`, the launcher's script, run by its `#!/bin/sh`, SHALL be one macOS's `/bin/sh`, bash 3.2.57 in POSIX mode, reads. `nix:mac-sh` SHALL read each with that bash, as the tree pins it, on every host that runs it, and SHALL fail for a script it cannot read, naming the script and bash's words.

#### Scenario: Each script read by macOS's /bin/sh

- **WHEN** `nix:mac-sh` reads each script under `nix/modules` and `nix/packages` with bash 3.2.57 in POSIX mode and `-n`
- **THEN** each is read, none is run, and the task passes

#### Scenario: A script macOS's /bin/sh cannot read

- **WHEN** a script under `nix/modules` holds a `case` whose pattern's bare `)` stands inside `$( )`, as `activate.sh` did at `23e41810`
- **THEN** `nix:mac-sh` fails, naming the script and the line bash 3.2.57 names

### Requirement: Without the set's switch, the modules install only the tools the host turns on

A system that imports the platform's module and leaves `services.boomdrive` off SHALL get from the set only the tools it turns on, each by its own module's `enable` or by the Boomdrive module's switch for it, each as its `package`, and their herdr plugins. With none turned on, its system profile SHALL hold no package of the set's, and its activation SHALL run no step of the set's as a user.

#### Scenario: Nothing turned on

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and turns on no tool, on nix-darwin with no primary user and on NixOS with no `services.boomdrive.user`
- **THEN** it evaluates, failing no assertion, its system profile holds no package of the set's, and its activation runs no step of the set's as a user, on nix-darwin and on NixOS

#### Scenario: Only the tools turned on

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** its system profile holds the set's `flume` and `herdr` and no other package of the set's, and its activation links the set's `flume-herdr-plugin` alone, on nix-darwin and on NixOS

#### Scenario: Every tool turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on Flume's, sluice's, timber's and boom's modules and every switch of the Boomdrive module's, naming no package, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** its system profile holds the set's `flume`, `sluice`, `timber`, `boom`, `herdr`, `rex`, `ghostty`, `boomdrive-launcher`, `worktrunk`, `headwater`, `rollway` and `secretspec`, each by the store path the set gives, and no `boomdrive`, on nix-darwin and on NixOS

### Requirement: herdr's plugins by default are those of the tools the set installs

`services.boomdrive.herdr.plugins` SHALL by default hold, in this order, the set's Flume, sluice and timber plugins, each only where the set installs its tool: Flume's, sluice's or timber's module on, with that tool's package the set's own. A host's own list SHALL be linked as given.

#### Scenario: The runner's plugins

- **WHEN** a system turns on `services.boomdrive` and names no package and no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `flume-herdr-plugin`, `sluice-herdr-plugin` and `timber-herdr-plugin`, on nix-darwin and on NixOS

#### Scenario: A host's own Flume

- **WHEN** a system turns on `services.boomdrive`, gives `services.flume.package` a package of the host's own and names no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `sluice-herdr-plugin` and `timber-herdr-plugin`, on nix-darwin and on NixOS

#### Scenario: Flume's module off

- **WHEN** a system turns on `services.boomdrive`, sets `services.flume.enable = false` and names no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `sluice-herdr-plugin` and `timber-herdr-plugin`, on nix-darwin and on NixOS

#### Scenario: The plugins of the tools turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, naming no plugin
- **THEN** `services.boomdrive.herdr.plugins` is the set's `sluice-herdr-plugin` alone, on nix-darwin and on NixOS

#### Scenario: A host's own list

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.herdr.plugins` to the set's `timber-herdr-plugin` alone, with `services.timber.package` a package of the host's own
- **THEN** its activation links the set's `timber-herdr-plugin` alone, on nix-darwin and on NixOS

### Requirement: The set's user links the plugins

The step that links herdr's plugins SHALL run as the set's user: on nix-darwin `system.primaryUser`, under their home, and on NixOS `services.boomdrive.user`, in that user's activation alone. Without the set's switch, no step of the set's but those of the tools the host turns on SHALL run as that user, and the set SHALL make no user linger. Where such a step runs and no user is named, evaluation SHALL fail, naming the option to set.

#### Scenario: The plugins linked without the runner on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice`, at `/Users/alice`, leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`
- **THEN** its activation runs, as `alice` under `/Users/alice`, the step that links the set's `flume-herdr-plugin` with the set's herdr, and declares no agent `boomdrive`

#### Scenario: The plugins linked without the runner on NixOS

- **WHEN** a NixOS system leaves `services.boomdrive` off, sets `services.boomdrive.user = "alice"`, and turns on Flume's module, with its user `alice`, and `services.boomdrive.herdr.enable`
- **THEN** `alice`'s user activation runs the step that links the set's `flume-herdr-plugin` with the set's herdr, another user's runs none, no user unit `boomdrive` is declared, and `alice` does not linger

#### Scenario: No primary user on nix-darwin

- **WHEN** a nix-darwin system with no primary user leaves `services.boomdrive` off and turns on Flume's module and `services.boomdrive.herdr.enable`
- **THEN** evaluation fails, naming `services.boomdrive.herdr.enable`

#### Scenario: No user on NixOS

- **WHEN** a NixOS system leaves `services.boomdrive` off, names no `services.boomdrive.user`, and turns on `services.boomdrive.herdr.enable` and Flume's module, with its user `alice`
- **THEN** evaluation fails, naming `services.boomdrive.user`

### Requirement: With the set's switch and Flume, each activation installs the set's plugins into every Claude Code home of Flume's accounts

Where `services.boomdrive.enable` is on and `services.flume.enable` is on with a package, each activation SHALL run `activate.sh claude` once, as the set's user, with `HOME` that user's home and `PATH` the profiles' folders, then `$HOME/.local/bin`, after Flume's own step and herdr's links. It SHALL be given the host's `flume`, a `jq`, the set's marketplace, and the plugins to install, then `--` and those to remove.

#### Scenario: The step on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice`, at `/Users/alice`, turns on `services.boomdrive`
- **THEN** its activation runs, as `alice` with `HOME` `/Users/alice`, `activate.sh claude` with the set's Flume, `jq` and the set's marketplace, after Flume's link of its file and herdr's links, each once

#### Scenario: The step on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice`
- **THEN** `alice`'s user activation runs `activate.sh claude` after herdr's links, the set's user activation depends on Flume's, and another user's runs no such step

#### Scenario: No step without the runner

- **WHEN** a system imports the platform's module, turns on `services.flume` and leaves `services.boomdrive` off
- **THEN** its activation runs no `activate.sh claude`, on nix-darwin and on NixOS

#### Scenario: No step without Flume's package

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.package` to `null`
- **THEN** its activation runs no `activate.sh claude`, on nix-darwin and on NixOS

### Requirement: The homes are each Claude Code account's home Flume's status gives, and the default home

The step SHALL read the homes from `<flume> --json status`: the `home` of each account of `.status.host.pools[].accounts[]` whose `program` is `claude` and which gives one, and Claude Code's default home, with `CLAUDE_CONFIG_DIR` unset. It SHALL install into each home once, the default home first, then the others in the order status gives them. It SHALL skip an account of another program. Where Flume's status cannot be read, it SHALL say so in one line and install into the default home alone.

#### Scenario: Two accounts and the default home

- **WHEN** status gives two `claude` accounts with homes `/scratch/a` and `/scratch/b`
- **THEN** the step runs Claude Code's commands with `CLAUDE_CONFIG_DIR` unset, then `/scratch/a`, then `/scratch/b`

#### Scenario: An account with no home

- **WHEN** status gives one `claude` account with no home and one with `/scratch/a`
- **THEN** the step installs into the default home once and into `/scratch/a`

#### Scenario: Two accounts sharing one home

- **WHEN** two `claude` accounts give the same home `/scratch/a`
- **THEN** the step installs into `/scratch/a` once

#### Scenario: An account of another program

- **WHEN** status gives an account whose `program` is not `claude`, with a home
- **THEN** the step runs no command in that home

#### Scenario: Flume's status cannot be read

- **WHEN** Flume exits other than 0
- **THEN** one line says Flume's status could not be read, and the step installs into the default home alone

### Requirement: In each home the step runs only Claude Code's own commands, for the set's marketplace

In each home, with `CLAUDE_CONFIG_DIR` set to it or unset for the default, the step SHALL run `claude plugin marketplace add <marketplace> --json` and `claude plugin list --json`. Then, each naming `<plugin>@boomdrive` with `--json`, it SHALL `install` each plugin to install the list lacks, `update --scope user` each it holds at another version than the marketplace's, and `uninstall` each to remove it holds. It runs no other `claude` command.

#### Scenario: A fresh home

- **WHEN** the step runs in a home whose list holds no plugin of `boomdrive`, with `flume` and `timber` to install
- **THEN** it runs the marketplace's add, the list, then the install of `flume@boomdrive` and of `timber@boomdrive`, and no update or uninstall

#### Scenario: Nothing differs

- **WHEN** the home's list holds `flume@boomdrive` and `timber@boomdrive`, each at the marketplace's version
- **THEN** it runs the marketplace's add and the list, and nothing else

#### Scenario: A new build of a plugin

- **WHEN** the home's list holds `timber@boomdrive` at `0.6.0` and the marketplace lists `timber` at `0.7.0`
- **THEN** it runs `claude plugin update timber@boomdrive --scope user --json`, and no install of it

#### Scenario: A plugin to remove

- **WHEN** `timber` is to be removed and the home's list holds `timber@boomdrive`
- **THEN** it runs `claude plugin uninstall timber@boomdrive --json`, and no uninstall where the list does not hold it

#### Scenario: The home's own plugins

- **WHEN** the home's list holds `plannotator@plannotator` and `foo@other`
- **THEN** the step names neither in any command

### Requirement: The step stops nothing

The step SHALL exit 0. Where it finds no `claude` on its `PATH`, it SHALL say so in one line and run nothing. Each command Claude Code refuses or fails SHALL be one line naming the home, the command and Claude Code's words, and the step SHALL go on with the next command. It SHALL say nothing where every command held.

#### Scenario: No Claude Code

- **WHEN** no `claude` is on the step's `PATH`
- **THEN** one line says so, no Flume or Claude Code command runs, and it exits 0

#### Scenario: A command refused

- **WHEN** Claude Code refuses `claude plugin install timber@boomdrive --json` in `/scratch/a` with the words `no such plugin`
- **THEN** one line names `/scratch/a`, the command and `no such plugin`, the step runs the commands after it, and exits 0

#### Scenario: Every command held

- **WHEN** every command answers ok
- **THEN** the step says nothing

### Requirement: The modules install Rex, replaceable or dropped

`services.boomdrive.rex.enable` SHALL be `services.boomdrive.enable` by default, a host's own value winning. Where it is on, with the runner or without, the modules SHALL put `services.boomdrive.rex.package` in the system profile: the set's `rex` for the host's system by default, a host's own replacing it, and none for `null`. Where it is off, they SHALL install no Rex. They SHALL name Rex in no setting of Flume's, and no step, unit, daemon or agent of theirs SHALL run Rex.

#### Scenario: Rex with the runner

- **WHEN** a system turns on `services.boomdrive` and names no Rex
- **THEN** the system profile holds the set's `rex`, and Flume's `host.multiplexer` is still `herdr`, on nix-darwin and on NixOS

#### Scenario: A host's own Rex

- **WHEN** `services.boomdrive.rex.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's Rex, on nix-darwin and on NixOS

#### Scenario: No Rex of the set's

- **WHEN** `services.boomdrive.rex.package` is `null`
- **THEN** the system evaluates and its profile holds no Rex of the set's, on nix-darwin and on NixOS

#### Scenario: No Rex without the runner

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and does not turn Rex on
- **THEN** its system profile holds no Rex of the set's, on nix-darwin and on NixOS

#### Scenario: Rex without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.rex.enable`
- **THEN** its system profile holds the set's `rex`, on nix-darwin and on NixOS

#### Scenario: No Rex server of the modules'

- **WHEN** a system turns on `services.boomdrive` and names no Rex
- **THEN** no launchd daemon or agent, no systemd unit and no activation step of the system names the set's Rex, on nix-darwin and on NixOS

### Requirement: The modules install millpond by its own switch, replaceable or dropped

Wherever `services.boomdrive.millpond.enable` is on, by default where `services.boomdrive.enable` is, with the set's switch or without, the modules SHALL install `services.boomdrive.millpond.package`, the set's millpond by default, in the system profile. A host's own package SHALL replace it, and `null`, or the switch off, SHALL install none, write no millpond configuration and declare no tick of millpond's (record 0033; record 0023 as amended on 2026-11-18; core.63).

#### Scenario: The set's millpond

- **WHEN** a system turns on `services.boomdrive` and names no millpond
- **THEN** the set's millpond is in its system packages, on nix-darwin and on NixOS

#### Scenario: No millpond

- **WHEN** a system sets `services.boomdrive.millpond.package = null` and names drives
- **THEN** no millpond is installed, no configuration of millpond's is rendered, and no job `boomdrive-millpond-tick` is declared

#### Scenario: millpond without the runner

- **WHEN** a system leaves `services.boomdrive` off and names drives, first leaving `services.boomdrive.millpond.enable` as it is, then turning it on, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** the first installs no millpond and renders no configuration of millpond's; the second installs the set's millpond, renders its configuration, links it as the set's user and declares the job `boomdrive-millpond-tick`, failing no assertion, on nix-darwin and on NixOS

#### Scenario: millpond's switch off with the runner

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.millpond.enable = false` and names drives
- **THEN** no millpond is installed, no configuration of millpond's is rendered or linked, and no job `boomdrive-millpond-tick` is declared

### Requirement: Flume's resident runs with the set's switch

Where the modules install Flume's package with the set's switch, Flume's own module SHALL run `flume host`, Flume's resident, as the user's service: the launchd agent `flume-host` on nix-darwin and the user unit `flume-host` on NixOS. The Boomdrive module SHALL declare no service of Flume's of its own, give Flume's agent on nix-darwin only its line, and run no settle (core.13, core.46; `one-resident-per-tool`).

#### Scenario: Flume's resident on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and sets no option of Flume's
- **THEN** its launchd user agent `flume-host` runs the set's Flume's `flume host`, by its signed copy where that copy is of the set's Flume, and no job of the system runs `flume settle`

#### Scenario: Flume's resident on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` and sets no option of Flume's
- **THEN** its systemd user service `flume-host` runs the set's Flume's `flume host`, and no unit of the system runs `flume settle`

### Requirement: The modules install boom by its own switch, replaceable or dropped

boom's own module SHALL install boom and load its plugin only where the host sets `services.boom.enable`, with the set's switch or without. The set's switch SHALL NOT turn it on. The modules SHALL set `services.boom.package` and `services.boom.plugin` to the set's `boom` and `boom-claude-plugin` by default, a host's own value winning and `null` installing none. The Boomdrive module SHALL write no file of boom's.

#### Scenario: No boom with the runner alone

- **WHEN** a system turns on `services.boomdrive` and sets no option of boom's
- **THEN** `services.boom.enable` is false, its system profile holds no set's `boom` and no `share/boom`, and its `environment.extraInit` names no folder of boom's, on nix-darwin and on NixOS

#### Scenario: boom's package and plugin are the set's

- **WHEN** a system imports the platform's module and names no package or plugin of boom's, with the set's switch and again without it
- **THEN** `services.boom.package` is the set's `boom` and `services.boom.plugin` the set's `boom-claude-plugin`, each by the store path the set gives, on nix-darwin and on NixOS

#### Scenario: boom turned on with the runner

- **WHEN** a system turns on `services.boomdrive` and `services.boom`
- **THEN** it fails no assertion, its system profile holds the set's `boom` and the set's `boom-claude-plugin` at `share/boom/claude-code`, and its `environment.extraInit` puts `/run/current-system/sw/share/boom/claude-code` on `CLAUDE_CODE_PLUGIN_DIRS`, on nix-darwin and on NixOS

#### Scenario: boom turned on without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boom` alone, on nix-darwin with no primary user and on NixOS with no `services.boomdrive.user`
- **THEN** it fails no assertion, its system profile holds the set's `boom` and its plugin's link and no other package of the set's, and its activation runs no step of the set's as a user, on nix-darwin and on NixOS

#### Scenario: A host's own boom

- **WHEN** a system turns on `services.boom` and gives `services.boom.package` and `services.boom.plugin` a boom and a plugin of the host's own, of one version
- **THEN** its system profile holds them and neither the set's `boom` nor the set's `boom-claude-plugin`, on nix-darwin and on NixOS

#### Scenario: No boom of the set's

- **WHEN** a system turns on `services.boom` and sets `services.boom.package` to `null`
- **THEN** it evaluates, its system profile holds no `boom`, and it still holds the set's `boom-claude-plugin` at `share/boom/claude-code`, on nix-darwin and on NixOS

#### Scenario: No plugin of boom's

- **WHEN** a system turns on `services.boom` and sets `services.boom.plugin` to `null`
- **THEN** its system profile holds the set's `boom` and no `share/boom`, and its `environment.extraInit` names no folder of boom's, on nix-darwin and on NixOS

### Requirement: The set's switch keeps sluice's daemon running

With `services.boomdrive.enable`, the modules SHALL set `services.sluice.daemon.enable` true by default, a host's own value winning, so sluice's own module keeps `sluice daemon` running for the user who runs sluice (Boom: `the-service-manager-starts-each-resident`). Without the set's switch, they SHALL leave it to the host.

#### Scenario: sluice's daemon kept with the runner

- **WHEN** a system turns on `services.boomdrive` and sets no option of sluice's
- **THEN** `services.sluice.daemon.enable` is true, sluice's settings say `[daemon] managed = true`, nix-darwin's system declares the launchd user agent `sluice`, whose program runs `sluice daemon`, and NixOS's the systemd user service `sluice` for `alice`, who lingers

#### Scenario: A host that keeps sluice's daemon off

- **WHEN** a system turns on `services.boomdrive` and sets `services.sluice.daemon.enable = false`
- **THEN** `services.sluice.daemon.enable` is false, sluice's module is on, and the system declares no service of sluice's daemon, on nix-darwin and on NixOS

#### Scenario: sluice's daemon without the runner

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, naming no option of its daemon
- **THEN** `services.sluice.daemon.enable` is false and the system declares no service of sluice's daemon, on nix-darwin and on NixOS

### Requirement: The set's switch keeps each tool's server running

With `services.boomdrive.enable`, the service manager SHALL run the server of each tool that is on with a package and whose own module starts none: `timber serve` as `timber-serve`, and boom's as `boom-host`. It SHALL start it as the set's user signs in, on NixOS from boot, and again whenever it ends, but boom's not after exit 0. Without the set's switch the modules SHALL declare neither (Boom: `the-service-manager-starts-each-resident`).

#### Scenario: timber's server

- **WHEN** a system turns on `services.boomdrive` alone
- **THEN** the launchd user agent `timber-serve` on nix-darwin, and the systemd user service `timber-serve` for the set's user on NixOS, runs the set's `timber serve`, and no `boom-host` is declared

#### Scenario: A server with no settings

- **WHEN** a system that runs both servers sets nothing else of timber's or boom's
- **THEN** both jobs are declared, each with its own rule for a start again

### Requirement: boom's server starts with the first version that knows --managed

Where boom is on, the modules SHALL run `boom host --managed` as `boom-host` from the first version of boom that knows `--managed`, and not before. A boom that names no version SHALL have no job unless the host turns it on.

#### Scenario: An older boom

- **WHEN** a system's boom is 0.48.1, 0.52.0 or names no version
- **THEN** it declares no `boom-host`, on nix-darwin and on NixOS

#### Scenario: boom's server turned on

- **WHEN** a system's boom is the first version that knows `--managed`, or the host sets `services.boomdrive.servers.boom.enable = true`
- **THEN** `boom-host` runs `boom host --managed` beside `timber-serve`, on nix-darwin and on NixOS

#### Scenario: boom's first version with the flag

- **WHEN** the set's boom has `boom host --managed` in its source, and the modules name no version of it that has it
- **THEN** the nix project's test fails

### Requirement: boom's server says by its exit whether it starts again

The service manager SHALL start `boom-host` again after each exit but 0, by which boom says that a newer one has run (Boom: `an-older-client-never-ends-a-newer-resident`): by `KeepAlive` with `SuccessfulExit` false on nix-darwin, and by `Restart=on-failure` on NixOS, with 75 in `RestartForceExitStatus` and `SuccessExitStatus`.

#### Scenario: boom's restart rule

- **WHEN** a system declares `boom-host`
- **THEN** its job holds that rule, and `timber-serve` is started again whatever its exit

### Requirement: A host turns one server off alone

`services.boomdrive.servers.<tool>.enable` SHALL turn off that tool's job alone where it is `false`, and leave the tool installed. A tool that is off, or has no package, SHALL have no job.

#### Scenario: A server turned off

- **WHEN** a system that runs timber's and boom's servers sets `services.boomdrive.servers.timber.enable = false`, or turns timber off, or gives it no package
- **THEN** the system declares no `timber-serve`, and in the first it declares `boom-host`, on nix-darwin and on NixOS

### Requirement: timber's server is told that the service manager keeps it

Where timber's version is 0.33.0 or later, the job SHALL run `timber serve --managed`, by which timber stays up while nothing asks it. For an older timber, or a host's own that names no version, it SHALL run `timber serve`.

#### Scenario: timber's server by its version

- **WHEN** `services.timber.package` is of the version 0.32.1, 0.33.0 or none
- **THEN** the job runs `serve`, `serve --managed` and `serve`, on nix-darwin and on NixOS

### Requirement: Each server's job is as Flume's service

Each server's job SHALL have the PATH and the limits of open files of Flume's service, and its kind of log: `~/Library/Logs/<job>.log` on nix-darwin and the journal on NixOS. It SHALL have 20 seconds to stop. Its file SHALL hold no key and no token. It SHALL name its package's path, so a switch that changes the tool starts the server anew once.

#### Scenario: A server's environment

- **WHEN** a system declares a server's job beside `flume-host`
- **THEN** the job's PATH and limits are `flume-host`'s, and on nix-darwin its variables are `HOME` and `PATH` alone

### Requirement: Rollway's server starts with the first version that has it

The modules SHALL run `rollway host` as `rollway-host`, as each other server, from the first version of Rollway that has the command, and not before. A Rollway that names no version SHALL have no job unless the host turns it on.

#### Scenario: Rollway's server

- **WHEN** a system's Rollway is 0.9.0 or names no version, and again where the host sets `services.boomdrive.servers.rollway.enable = true`
- **THEN** the system declares no `rollway-host` in the first two, and one that runs `rollway host` in the last, on nix-darwin and on NixOS

#### Scenario: Rollway's first version with its server

- **WHEN** the set's Rollway has `rollway host` in its source, and the modules name no version of it that has it
- **THEN** the nix project's test fails

### Requirement: The set's switch keeps the host's check caches

`services.boomdrive.caches.enable` SHALL be true by default where `services.boomdrive.enable` is on and sluice's module is on with a package, a host's own value winning. Without the set's switch, or without sluice's module or its package, it SHALL be false by default (Boom: `a-places-checks-share-the-hosts-caches-with-the-merge-queue`).

#### Scenario: The caches kept with the runner

- **WHEN** a system turns on `services.boomdrive` and sets no option of `services.boomdrive.caches`
- **THEN** `services.boomdrive.caches.enable` is true, on nix-darwin and on NixOS

#### Scenario: A host that keeps its caches its own

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.caches.enable = false`
- **THEN** `services.boomdrive.caches.enable` is false, on nix-darwin and on NixOS

#### Scenario: No caches without the runner or sluice

- **WHEN** a system leaves `services.boomdrive` off and turns on sluice's module, or turns on `services.boomdrive` and sets `services.sluice.package = null`
- **THEN** `services.boomdrive.caches.enable` is false, on nix-darwin and on NixOS

### Requirement: The caches' folder is under the set's user's home

`services.boomdrive.caches.dir` SHALL be `<home>/Library/Caches/boomdrive` on nix-darwin and `<home>/.cache/boomdrive` on NixOS by default, `<home>` the set's user's home. The compiler cache SHALL be `<dir>/sccache`, the queue's server's socket `<dir>/sccache-queue.sock` and the places' server's socket `<dir>/sccache-places.sock`. A `dir` that is not absolute, or a socket's path longer than 103 bytes, SHALL fail evaluation, naming `services.boomdrive.caches.dir`.

#### Scenario: The folder on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice`, at home in `/Users/alice`, turns on `services.boomdrive`
- **THEN** `services.boomdrive.caches.dir` is `/Users/alice/Library/Caches/boomdrive`

#### Scenario: The folder on NixOS

- **WHEN** a NixOS system whose `services.boomdrive.user` is `alice`, at home in `/home/alice`, turns on `services.boomdrive`
- **THEN** `services.boomdrive.caches.dir` is `/home/alice/.cache/boomdrive`

#### Scenario: A folder too deep for a socket

- **WHEN** a system turns the caches on with a `dir` whose places' socket path is 104 bytes or longer, or with the `dir` `caches/boomdrive`
- **THEN** evaluation fails, naming `services.boomdrive.caches.dir`, on nix-darwin and on NixOS

### Requirement: The service manager runs the queue's compiler cache server

With the caches on, the modules SHALL run the sccache of `services.boomdrive.caches.sccache.package`, the system's `pkgs.sccache` by default, as a server in the foreground of a job kept alive by the service manager, as the set's user: the launchd user agent `boomdrive-sccache-queue` on nix-darwin and the systemd user service `boomdrive-sccache-queue` on NixOS. The server SHALL read and write the compiler cache, on the queue's socket, and never stop for idling.

#### Scenario: The queue's server on nix-darwin

- **WHEN** a nix-darwin system turns the caches on
- **THEN** it declares the launchd user agent `boomdrive-sccache-queue`, kept alive and run at load, whose program runs the package's `sccache` with `SCCACHE_START_SERVER` and `SCCACHE_NO_DAEMON` `1`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the queue's socket, `SCCACHE_LOCAL_RW_MODE` `READ_WRITE`, `SCCACHE_CACHE_SIZE` `services.boomdrive.caches.sccache.size`, `20G` by default, and `SCCACHE_IDLE_TIMEOUT` `0`

#### Scenario: The queue's server on NixOS

- **WHEN** a NixOS system turns the caches on, its `services.boomdrive.user` `alice`
- **THEN** it declares the systemd user service `boomdrive-sccache-queue`, wanted by `default.target`, for `alice` alone, restarted always, with the same program and environment

### Requirement: The service manager runs the places' read-only compiler cache server

With the caches on, the modules SHALL run a second sccache server the same way, `boomdrive-sccache-places`, over the same compiler cache on the places' socket, which only reads the cache and writes nothing to it. Its size SHALL be twice `services.boomdrive.caches.sccache.size`, so its listing of the compiler cache removes no entry that the queue's server keeps.

#### Scenario: The places' server

- **WHEN** a system turns the caches on
- **THEN** it declares the launchd user agent `boomdrive-sccache-places` on nix-darwin and the systemd user service `boomdrive-sccache-places` on NixOS, each running the package's `sccache` with `SCCACHE_START_SERVER` and `SCCACHE_NO_DAEMON` `1`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the places' socket, `SCCACHE_LOCAL_RW_MODE` `READ_ONLY`, `SCCACHE_IDLE_TIMEOUT` `0` and `SCCACHE_CACHE_SIZE` `40G`, twice the default size

### Requirement: Every run of sluice writes the host's check caches

With the caches on, `services.sluice.settings.caches` SHALL hold the set's compiler cache entry, its moon cache entry and its Nix entry beside each entry the host gives, so every run of sluice, a candidate's or a session's, reads and writes the three caches, and a run's nix reaches the nix daemon.

#### Scenario: The compiler cache's entry

- **WHEN** a system turns the caches on
- **THEN** sluice's caches hold an entry whose `dir` is the compiler cache, whose `socket` is the queue's socket, and whose `env` is `RUSTC_WRAPPER`, the package's `sccache`, `SCCACHE_DIR`, the compiler cache, `SCCACHE_SERVER_UDS`, the queue's socket, and `SCCACHE_LOCAL_RW_MODE`, `READ_WRITE`, and no other key, on nix-darwin and on NixOS

#### Scenario: moon's cache's entry

- **WHEN** a system turns the caches on, the set's user's home `/home/alice`
- **THEN** sluice's caches hold an entry whose `dir` is `/home/alice/.moon/cache/shared`, with no `socket`, and whose `env` is `MOON_CACHE_SHARED_WORKTREE_CACHE`, `true`, and `MOON_CACHE`, `read-write`, and no other key

#### Scenario: Nix's cache's entry

- **WHEN** a system turns the caches on, the set's user's home `/home/alice` on NixOS and `/Users/alice` on nix-darwin
- **THEN** sluice's caches hold an entry whose `dir` is `<home>/.cache/nix`, whose `socket` is the nix daemon's, `/nix/var/nix/daemon-socket/socket`, and which has no `env`, on nix-darwin and on NixOS

#### Scenario: A host's other caches beside the set's

- **WHEN** a system turns the caches on and gives sluice's caches an entry whose `dir` is `/home/alice/.cargo` and whose `env` is empty
- **THEN** sluice's caches hold that entry and the set's three, on nix-darwin and on NixOS

### Requirement: A host's own entry for the set's caches fails evaluation

With the caches on, an entry of `services.sluice.settings.caches` other than the set's whose `env` names `RUSTC_WRAPPER`, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS`, `SCCACHE_LOCAL_RW_MODE`, `MOON_CACHE` or `MOON_CACHE_SHARED_WORKTREE_CACHE` SHALL fail evaluation, naming the variable and `services.boomdrive.caches.enable`.

#### Scenario: A host's own compiler cache

- **WHEN** a system turns the caches on and gives sluice's caches an entry whose `env` sets `RUSTC_WRAPPER`
- **THEN** evaluation fails, naming `RUSTC_WRAPPER` and `services.boomdrive.caches.enable`, on nix-darwin and on NixOS

#### Scenario: A host's own moon cache

- **WHEN** a system turns the caches on and gives sluice's caches an entry whose `env` sets `MOON_CACHE_SHARED_WORKTREE_CACHE`
- **THEN** evaluation fails, naming `MOON_CACHE_SHARED_WORKTREE_CACHE` and `services.boomdrive.caches.enable`

#### Scenario: The host's own caches with the switch off

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.caches.enable = false`, and gives sluice's caches an entry whose `env` sets `RUSTC_WRAPPER`
- **THEN** the system evaluates, and sluice's caches hold that entry alone

### Requirement: Every login of the set's user reads the check caches and writes none

With the caches on, the modules SHALL put lines in `environment.extraInit` that, in a login shell whose `HOME` is the set's user's home, export `MOON_CACHE_SHARED_WORKTREE_CACHE=true` and `MOON_CACHE=read`, and, where the places' socket is a socket, `RUSTC_WRAPPER` the places' wrapper of the package's `sccache`, `SCCACHE_DIR` the compiler cache, `SCCACHE_SERVER_UDS` the places' socket and `SCCACHE_LOCAL_RW_MODE=READ_ONLY`. A shell of another `HOME` SHALL keep its environment.

#### Scenario: The lines in every login

- **WHEN** a system turns the caches on
- **THEN** its `environment.extraInit` holds the lines, with the set's user's home, rustc's wrapper `boomdrive-sccache-places`, the compiler cache and the places' socket, and the wrapper is a `/bin/sh` script that ends `exec <flock> -s -o <dir>/sccache-places.lock <the package's sccache> "$@"`, so it runs `sccache` holding the places' lock shared and closes the lock's descriptor in `sccache`, on nix-darwin and on NixOS

#### Scenario: The set's user, its places' server answering

- **WHEN** the lines run under `sh` with `HOME` the set's user's home and a socket at the places' socket's path
- **THEN** they export `MOON_CACHE_SHARED_WORKTREE_CACHE` `true`, `MOON_CACHE` `read`, `RUSTC_WRAPPER` rustc's wrapper, `SCCACHE_DIR`, `SCCACHE_SERVER_UDS` the places' socket and `SCCACHE_LOCAL_RW_MODE` `READ_ONLY`

#### Scenario: The set's user, no places' server

- **WHEN** the lines run under `sh` with `HOME` the set's user's home and nothing at the places' socket's path
- **THEN** they export `MOON_CACHE_SHARED_WORKTREE_CACHE` and `MOON_CACHE` alone, and leave `RUSTC_WRAPPER` and every `SCCACHE_` variable as they were

#### Scenario: Another user

- **WHEN** the lines run under `sh` with another `HOME`
- **THEN** they leave every variable as it was

### Requirement: With the caches off, the set keeps none of them

With `services.boomdrive.caches.enable` off, the modules SHALL declare no job of a compiler cache server or of the places' server's refresh, give sluice's caches no entry of their own, and put no line of the caches in `environment.extraInit`.

#### Scenario: The caches off

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.caches.enable = false`
- **THEN** it declares no launchd user agent and no systemd user service named `boomdrive-sccache-queue`, `boomdrive-sccache-places` or `boomdrive-sccache-places-refresh`, and no systemd user timer named `boomdrive-sccache-places-refresh`, sluice's caches hold no entry of the set's, and its `environment.extraInit` names no `SCCACHE_` or `MOON_CACHE` variable, on nix-darwin and on NixOS

### Requirement: Each tool of the set has an entry of its folders

`nix/tool-folders.nix` SHALL hold one entry for each tool of `nix/tool-requirements.nix`: each folder in which the tool keeps its stores, its keys and its sockets, on nix-darwin and on NixOS, and each folder left out with its reason. An entry SHALL give the words by which the tool's source says so, where the flake has that source.

#### Scenario: A new tool with no entry

- **WHEN** `nix/tool-requirements.nix` names a tool of which `nix/tool-folders.nix` has no entry
- **THEN** the nix project's test fails, naming the tool

#### Scenario: A pin whose tool moved a folder

- **WHEN** a tool's source at the set's pin no longer says the words of its entry
- **THEN** the nix project's test fails, naming the tool, the file and the words

### Requirement: The modules name the tools' folders to sluice

Wherever sluice's module is on, with the set's switch or without, the modules SHALL put each folder of `nix/tool-folders.nix` in `services.sluice.settings.credentials.deny`, a tool that is off among them, beside each entry the host gives, so that no check reaches one (Boom: `a-check-never-reaches-a-credential-of-its-host`).

#### Scenario: The set's folders

- **WHEN** a system turns sluice's module on, whose settings declare `credentials.deny`
- **THEN** `deny` holds each folder of each tool, on nix-darwin and on NixOS

#### Scenario: A tool that is off

- **WHEN** a system turns off each tool of the set but sluice
- **THEN** `deny` holds each folder of each tool all the same, on nix-darwin and on NixOS

#### Scenario: A host's own places

- **WHEN** a system gives `deny` the entry `~/.config/acme/deploy-key`
- **THEN** `deny` holds it and each folder of the set's, on nix-darwin and on NixOS

### Requirement: The modules name the keys of the tools' settings to sluice

`services.sluice.settings.credentials.deny` SHALL also hold each path that the host's settings of a tool give a key by: `services.boomdrive.millpond.settings.secrets`, `services.timber.settings.signing.key` and each of `services.timber.settings.credentials`.

#### Scenario: Keys in folders of the host's own

- **WHEN** a system names millpond's secrets, timber's signing key and a credential of timber's, each by a path
- **THEN** `deny` holds the three paths, on nix-darwin and on NixOS

### Requirement: Only a sluice that knows the list is given it

The modules SHALL give `credentials.deny` only where the module of sluice at the set's pin declares it, since sluice refuses a file with a key it does not know. Without sluice's module, they SHALL give none.

#### Scenario: A pin before the list

- **WHEN** the module of sluice at the set's pin declares no `credentials.deny`
- **THEN** sluice's settings hold no `credentials`, on nix-darwin and on NixOS

### Requirement: Flume's socket is named by the user's id

The modules SHALL name Flume's socket's folder, `/tmp/flume-<id>`, by `users.users.<name>.uid` of the user who runs sluice. Where the host gives no id, they SHALL use 501 on nix-darwin and 1000 on NixOS, and a warning SHALL name the option to set.

#### Scenario: The host gives the id

- **WHEN** a system gives `alice` the id 1234
- **THEN** `deny` holds `/tmp/flume-1234`, and no warning asks for the id, on nix-darwin and on NixOS

#### Scenario: The host gives no id

- **WHEN** a system gives `alice` no id
- **THEN** `deny` holds `/tmp/flume-501` on nix-darwin and `/tmp/flume-1000` on NixOS, and a warning names `users.users.alice.uid`

### Requirement: A folder that a check needs stays open to it

`services.sluice.settings.credentials.deny` SHALL hold no folder that a check reads or writes: Flume's data folder, which holds the places, the host's clones, timber's layout of published files, sluice's own state folder, nor any `dir` or `socket` of sluice's caches.

#### Scenario: The folders of a check

- **WHEN** a system turns the set's switch on
- **THEN** no entry of `deny` is one of those folders or holds one, on nix-darwin and on NixOS

### Requirement: The README's example of the caches is a file a case evaluates

The README's **Installing with nix** SHALL show the caches' options by its own copy of `nix/tests/examples/caches.nix`, a host's configuration that keeps the set's caches with a larger compiler cache and keeps one cache of its own beside them, and a case SHALL evaluate that file on each platform.

#### Scenario: The example evaluates

- **WHEN** a system imports `nix/tests/examples/caches.nix` beside the set's modules, on nix-darwin and on NixOS
- **THEN** it evaluates with the caches on, the queue's server's `SCCACHE_CACHE_SIZE` the example's size, the places' server's twice it, and sluice's caches holding the example's own entry and the set's three

### Requirement: The places' server starts again when no compile runs through it

With the caches on, the modules SHALL run the places' server's refresh, `boomdrive-sccache-places-refresh`, every 300 seconds, never twice at once, with a bound of 240 seconds and a grace of 90. It SHALL wait 120 seconds at most for no compile to hold the places' lock, then hold it exclusive, ignoring TERM, while it stops the places' server with `--stop-server`, until a server answers on the places' socket again or a minute has passed. It SHALL stop no other server.

#### Scenario: The places' server's refresh

- **WHEN** a system turns the caches on
- **THEN** it declares, on nix-darwin, the launchd user agent `boomdrive-sccache-places-refresh`, started every 300 seconds, neither kept alive nor run at load, whose line, run by the bound's lines with its name, `240` and `90`, waits for `/nix/store` and runs `nix/modules/caches-refresh.sh` by `/bin/sh` with flock, the package's `sccache`, socat, the places' lock, the places' socket and `120`; and, on NixOS, the systemd user service `boomdrive-sccache-places-refresh` of type `oneshot`, for the set's user alone, wanted by nothing, with `TimeoutStartSec` `240s` and `TimeoutStopSec` `90s`, running the same, with the systemd user timer `boomdrive-sccache-places-refresh`, wanted by `timers.target`, for the set's user alone, every `300s`

#### Scenario: The refresh waits for each compile through the places' server

- **WHEN** the refresh runs while a compile holds the places' lock shared
- **THEN** it stops no server while the compile holds it, and once the compile lets it go, stops the server on the places' socket and tries the socket, holding the lock exclusive each time, and ends with the lock free

#### Scenario: The refresh holds the lock until a server answers again

- **WHEN** the refresh runs and a server answers on the places' socket only at its third try
- **THEN** it stops the server on the places' socket and tries the socket three times, holding the lock exclusive each time, and ends with the lock free

#### Scenario: The refresh with no places' server

- **WHEN** the refresh runs and no server answers its stop
- **THEN** it says that no server answers on the places' socket, tries no socket, and ends with the lock free

#### Scenario: The refresh gives up its wait for the places' lock

- **WHEN** the refresh runs, waiting 1 second at most, while a compile holds the places' lock shared
- **THEN** it stops no server, says that it gives up its wait and stops nothing, and exits 0

#### Scenario: The bound ends a refresh that waits for the lock, which stops nothing

- **WHEN** the refresh runs under its bound's lines with a bound of 1 second while a compile holds the places' lock shared
- **THEN** it stops no server, its log holds the one line of an ending, and its job exits 143

#### Scenario: The bound never cuts the stop and the start again short

- **WHEN** the refresh runs under its bound's lines with a bound of 1 second, and a server answers on the places' socket only at its third try
- **THEN** it stops the server and tries the socket three times, holding the lock exclusive each time, says that the server started again, its log holds the one line of an ending, its job exits 0, and the lock is free

### Requirement: The modules run no runner

The modules SHALL install no runner and declare no service, file or option of the runner's: no `services.boomdrive.package`, `accounts`, `settings`, `logFile`, `dataDir` or `cloneDirs`, no launchd agent or systemd user unit `boomdrive`, and no link at the runner's own path (a-host-has-no-runner). A host that sets one of those options SHALL fail evaluation, since the option does not exist.

#### Scenario: The set's switch alone

- **WHEN** a system turns on `services.boomdrive` and sets no other option
- **THEN** its system profile holds no `boomdrive`, it declares no launchd user agent and no systemd user service `boomdrive`, and no activation step links `~/.config/boomdrive/config.toml`, on nix-darwin and on NixOS

#### Scenario: An option of the runner's

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.accounts`, and again `services.boomdrive.settings`
- **THEN** evaluation fails, naming that option, on nix-darwin and on NixOS

### Requirement: The modules install nothing of crew's

The modules SHALL import no module of crew's, install no crew, Pending You, Plannotator, plannotator-tui or portless, and declare no source of crew's to Flume (a-host-that-runs-crew-takes-the-boomdrive-crew-flake). Their own options SHALL hold no switch of crew's companions or of portless, so a host that sets one fails evaluation.

#### Scenario: Every switch on

- **WHEN** a system turns on `services.boomdrive` and every switch of the Boomdrive module's
- **THEN** it declares no `services.crew`, its system profile holds no `crew`, `pendingyou`, `pendingyou-signin`, `plannotator`, `plannotator-tui` or `portless`, and `services.flume.sources` names no `crew`, on nix-darwin and on NixOS

#### Scenario: A companion's switch

- **WHEN** a system sets `services.boomdrive.pendingyou.enable`, and again `services.boomdrive.portless.enable`
- **THEN** evaluation fails, naming that option, on nix-darwin and on NixOS

### Requirement: On NixOS the set's user lingers with the set's switch

With `services.boomdrive.enable`, the NixOS module SHALL make `services.boomdrive.user` linger, so that user's manager starts at boot and runs the user units of `flume host` and of sluice's daemon with no login. Without the set's switch, the Boomdrive module SHALL make no user linger.

#### Scenario: The set's user lingers

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice`
- **THEN** `users.users.alice.linger` is true, and the system declares the user services `flume-host` and `sluice`

#### Scenario: No lingering without the set's switch

- **WHEN** a NixOS system leaves `services.boomdrive` off, sets `services.boomdrive.user = "alice"`, and turns on Flume's module and `services.boomdrive.herdr.enable`
- **THEN** `users.users.alice.linger` is not true

### Requirement: The launcher is the set's own

With `services.boomdrive.launcher.enable` on and its package not given, the modules SHALL install the set's own `boomdrive-launcher`, with the one entry `Default stream`. They SHALL make no entry of their own. A host SHALL make its own entries by the launcher's override, given as `services.boomdrive.launcher.package`.

#### Scenario: The set's launcher

- **WHEN** a system turns on `services.boomdrive` and names no launcher
- **THEN** the installed launcher is the set's `boomdrive-launcher`'s store path, on nix-darwin and on NixOS

#### Scenario: A host's own entries

- **WHEN** `services.boomdrive.launcher.package` is the set's launcher made by its override for the entry `home`
- **THEN** the system profile holds that package as given, on nix-darwin and on NixOS

### Requirement: Each tool's package is the set's unless the host gives one of its own

The modules SHALL set `services.flume.package`, `services.sluice.package` and `services.timber.package` to the set's package of that tool for the host's system by default, whether or not the set's switch is on. A host's own value SHALL win, and SHALL change nothing of the tool's file.

#### Scenario: The set's packages

- **WHEN** a system turns on `services.boomdrive`, naming no tool's package
- **THEN** the system profile holds the set's `flume`, `sluice` and `timber`, and no `boomdrive`, on nix-darwin and on NixOS

#### Scenario: A host's own Flume

- **WHEN** `services.flume.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's Flume, and Flume's activation links the same file it links with the set's

#### Scenario: No sluice of the set's

- **WHEN** `services.sluice.package` is `null`
- **THEN** the system profile holds no sluice of the set's, and sluice's file is still linked

### Requirement: The modules link the set's herdr plugins by herdr's own command

Wherever `services.boomdrive.herdr.enable` is on, with the set's switch or without, each activation SHALL run, as the set's user, the installed herdr's own `herdr plugin link <plugin>` for each package of `services.boomdrive.herdr.plugins`, in order, with no `HERDR_*` variable of the caller's. The modules SHALL write no file of herdr's. With herdr off, no herdr package or no plugin, none SHALL be linked.

#### Scenario: The plugins linked on nix-darwin

- **WHEN** a nix-darwin system whose primary user is `alice` turns on `services.boomdrive`
- **THEN** its activation runs, as `alice`, the step that links the set's `flume-herdr-plugin`, `sluice-herdr-plugin` and `timber-herdr-plugin` with the set's herdr

#### Scenario: The plugins linked on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice`
- **THEN** `alice`'s user activation runs the step that links the set's `flume-herdr-plugin`, `sluice-herdr-plugin` and `timber-herdr-plugin` with the set's herdr, and another user's runs none

#### Scenario: Each plugin linked

- **WHEN** the activation's plugin step runs with herdr and two plugins, in a shell whose `HERDR_SOCKET_PATH` and `HERDR_ENV` are set
- **THEN** herdr is run as `herdr plugin link <plugin>` for each plugin, in order, with neither variable set, and the step exits 0

#### Scenario: No herdr of the set's

- **WHEN** `services.boomdrive.herdr.package` is `null`, or `services.boomdrive.herdr.plugins` is `[ ]`
- **THEN** the activation links no plugin, on nix-darwin and on NixOS

#### Scenario: herdr turned off

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.herdr.enable = false`
- **THEN** its activation links no plugin, and its system profile holds no herdr of the set's, on nix-darwin and on NixOS

### Requirement: No step signs without flume host's agent

Where a nix-darwin system imports the module and Flume's module declares no agent `flume-host`, with Flume off or its package `null`, its activation SHALL run no `activate.sh sign`.

#### Scenario: No signing without Flume

- **WHEN** a nix-darwin system imports the module and leaves Flume off, and again turns on `services.boomdrive` with `services.flume.package = null`
- **THEN** neither `extraActivation.text` nor `postActivation.text` runs `activate.sh sign`

### Requirement: The README says flume host's grant is asked once

The README's install with nix SHALL say that on nix-darwin each switch signs a copy of flume at `/Library/Application Support/Boomdrive/flume` with an identity the host makes once, `Boomdrive runner`, kept in its System keychain, that `flume host`'s agent runs that copy, and that macOS asks once for what `flume host` reads, a later build asking nothing again. It SHALL say that where the copy cannot be signed the agent runs the package's own flume and the switch says why.

#### Scenario: The README's signed flume

- **WHEN** the README's install with nix is read
- **THEN** its words name `/Library/Application Support/Boomdrive/flume`, `Boomdrive runner` and the System keychain, and say that macOS asks once and a later build asks nothing again, and that an unsigned copy leaves the agent running the package's own flume

### Requirement: The plugins installed are those of the tools the set installs

The step SHALL be given to install each plugin whose tool the host installs with a package: `flume` by Flume's module, `sluice` and `sluice-board` by sluice's, `timber` by timber's, and `worktrunk` by `services.boomdrive.worktrunk.enable`. It SHALL be given to remove every other plugin the set's marketplace lists.

#### Scenario: Every plugin with the set's switch

- **WHEN** a system turns on `services.boomdrive` and sets no package `null`
- **THEN** the step installs `flume`, `sluice`, `sluice-board`, `timber` and `worktrunk`, and removes none, on nix-darwin and on NixOS

#### Scenario: A tool turned off

- **WHEN** a system with the set's switch sets `services.timber.enable` to `false`
- **THEN** the step removes `timber` and installs the other four

### Requirement: The Claude Code step never names boom's plugin

Where the set's switch and Flume are on, the activation's Claude Code step SHALL be given no plugin of boom's to install or to remove, whether `services.boom.enable` is on or off. boom's own module alone SHALL load boom's plugin, so Claude Code loads it once in each session.

#### Scenario: boom turned on with the set's switch

- **WHEN** a system turns on `services.boomdrive` and `services.boom`, and sets no package `null`
- **THEN** the step installs `flume`, `sluice`, `sluice-board`, `timber` and `worktrunk`, removes none, and names no plugin of boom's, on nix-darwin and on NixOS

### Requirement: Each interval job of the set ends a run at its bound

Each job of the set's that the service manager starts on a timer SHALL end a run once it passes its bound, writing one line with the time in its log, so the next interval starts a fresh run. On NixOS, systemd's own limit SHALL end it. On nix-darwin, interval-bound.sh's lines, held in its plist and run by `/bin/sh`, SHALL end it, running no program from the Nix store. A run's processes SHALL have the job's grace after TERM before KILL.

#### Scenario: Each interval job of the set ends a run at its bound

- **WHEN** a system turns on `services.boomdrive`, its check caches and a drive millpond ticks
- **THEN** on nix-darwin each launchd job named `boomdrive-*` that launchd starts on a timer, the refresh and the tick among them, runs `/bin/sh -c` with interval-bound.sh's lines, its name, its bound, its grace and its line; and on NixOS each service that a timer named `boomdrive-*` starts sets `TimeoutStartSec` and `TimeoutStopSec` in seconds

#### Scenario: A run that hangs is ended at its bound, and the next interval runs

- **WHEN** the bound's lines run, by macOS's `/bin/sh`, a job whose first run starts a child and hangs, with a bound of 1 second, and then run it again
- **THEN** the first run and its child are ended, the job's log holds one line, the time, then that the job ran past its bound of 1 seconds, so it is ended, the first run exits 143, and the second run runs to its end and exits 0

#### Scenario: A run that ignores TERM is killed after its grace

- **WHEN** the bound's lines run a job that ignores TERM, with a bound of 1 second and a grace of 1
- **THEN** the job is killed, its log holds the one line of an ending, and the run exits 137

#### Scenario: A run within its bound ends with its own exit

- **WHEN** the bound's lines run a job that says a word and exits 3, well within its bound
- **THEN** the run exits 3, the job's log holds only its word, and no timer of the bound is left

#### Scenario: launchd's stop ends the run

- **WHEN** the bound's lines run a job, and take TERM, as launchd stops a job
- **THEN** the job takes TERM and ends, the lines exit 143, and the job's log holds no line of an ending

### Requirement: The modules install headwater by its own switch, replaceable or dropped

Wherever `services.boomdrive.headwater.enable` is on, by default where `services.boomdrive.enable` is, with the set's switch or without, the modules SHALL install `services.boomdrive.headwater.package`, the set's headwater by default, in the system profile. A host's own package SHALL replace it, and `null`, or the switch off, SHALL install none and give millpond and Flume nothing of headwater's (each-tool-of-the-set-has-a-switch-of-its-own).

#### Scenario: The set's headwater

- **WHEN** a system turns on `services.boomdrive` and names no headwater
- **THEN** the set's `headwater` is in its system packages, failing no assertion, on nix-darwin and on NixOS

#### Scenario: headwater without the set's switch

- **WHEN** a system leaves `services.boomdrive` off and names a drive with millpond's switch on, first leaving `services.boomdrive.headwater.enable` as it is, then turning it on, with `services.boomdrive.user = "alice"` on NixOS
- **THEN** the first installs no headwater and gives millpond and Flume nothing of headwater's; the second installs the set's `headwater`, failing no assertion, on nix-darwin and on NixOS

#### Scenario: headwater's switch off with the set's

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.headwater.enable = false` and names a drive
- **THEN** no headwater is installed, millpond's configuration declares no adapter of headwater's, and Flume's sources name no `headwater`, on nix-darwin and on NixOS

#### Scenario: No headwater

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.headwater.package = null` and names a drive
- **THEN** no headwater is installed, millpond's configuration declares no adapter of headwater's, and Flume's sources name no `headwater`, on nix-darwin and on NixOS

### Requirement: headwater's plugin is the set's only beside the set's headwater

`services.boomdrive.headwater.plugin` SHALL be the set's `headwater-boomdrive-plugin` by default where `services.boomdrive.headwater.package` is the set's headwater, and none where it is not. A host's own plugin SHALL replace the default, and `null` SHALL give none (each-tool-of-the-set-has-a-switch-of-its-own; plugins-come-from-the-tools-flake).

#### Scenario: The set's plugin beside the set's headwater

- **WHEN** a system turns on `services.boomdrive` and names no headwater and no plugin
- **THEN** `services.boomdrive.headwater.plugin` is the set's `headwater-boomdrive-plugin`, on nix-darwin and on NixOS

#### Scenario: A host's own headwater

- **WHEN** a system turns on `services.boomdrive` and names a headwater of its own and no plugin
- **THEN** its system profile holds that headwater and not the set's, and `services.boomdrive.headwater.plugin` is none, on nix-darwin and on NixOS

#### Scenario: A host's own plugin

- **WHEN** a system turns on `services.boomdrive`, names a headwater of its own and a plugin of its own, and names a drive
- **THEN** millpond's configuration declares the host's plugin's `adapter.toml`, and Flume's source `headwater` names the host's plugin's kinds folder, on nix-darwin and on NixOS

### Requirement: millpond's declarations name headwater's adapter by default

Where headwater's switch is on with a plugin, `services.boomdrive.millpond.settings.declarations` SHALL hold the plugin's `adapter.toml` by default, so millpond's host configuration declares headwater's adapter. A host's own list SHALL replace the default whole. With headwater's switch off, or no plugin, the default SHALL be empty (headwaters-plugin-carries-the-whole-update-path-as-one-package).

#### Scenario: The set's adapter declared

- **WHEN** a system turns on `services.boomdrive` and names the drive `home`
- **THEN** millpond's configuration renders `declarations` holding the set's plugin's `adapter.toml` alone, a file that declares the adapter `headwater`, on nix-darwin and on NixOS

#### Scenario: A host's own declarations

- **WHEN** a system turns on `services.boomdrive`, names the drive `home` and sets `services.boomdrive.millpond.settings.declarations = [ "/srv/adapters/acme.toml" ]`
- **THEN** millpond's configuration renders `declarations` holding `/srv/adapters/acme.toml` alone, on nix-darwin and on NixOS

### Requirement: Flume reads headwater's kinds from the plugin

Where headwater's switch is on with a plugin, the modules SHALL give Flume's module the source `headwater`, its `kinds_dir` the plugin's kinds folder and no roles file, a host's own value of each key winning, so Flume resolves `headwater/bump@<version>` from the plugin. With headwater's switch off, or no plugin, they SHALL give no source `headwater` (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing; the-module-gives-each-tool-the-settings-the-set-knows).

#### Scenario: The set's source of headwater's kinds

- **WHEN** a system turns on `services.boomdrive`
- **THEN** `services.flume.sources.headwater.kinds_dir` is the set's plugin's kinds folder, which holds the kind `bump`, and the source names no roles file, on nix-darwin and on NixOS

#### Scenario: A host's own kinds folder

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.sources.headwater.kinds_dir = "/srv/kinds/headwater"`
- **THEN** the source `headwater` names `/srv/kinds/headwater`, failing no assertion, on nix-darwin and on NixOS

### Requirement: The set locks no kind of headwater's

The modules SHALL write no lock of Flume's and run no `flume kinds lock`. A kind of headwater's runs only once a repository's lock or the host's records it, which a repository's chore or a person makes as the act of trust (nothing-from-outside-runs-unlocked; a-repository-turns-a-plugin-on-in-one-chore).

#### Scenario: No lock at activation

- **WHEN** a system turns on `services.boomdrive`
- **THEN** no activation step of the set's names `flume kinds lock` or `flume.lock`, on nix-darwin and on NixOS

### Requirement: The tick runs with the system profile's programs on its PATH

The job `boomdrive-millpond-tick` SHALL run with the system profile's programs, `/run/current-system/sw/bin`, first on its `PATH`, ahead of the service manager's own, so an adapter whose declaration names a bare command, as headwater's names `headwater`, starts the program the host installs (the-service-manager-ticks-millpond).

#### Scenario: The tick's PATH on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names the drive `home`
- **THEN** the launchd user agent `boomdrive-millpond-tick` sets `PATH` to `/run/current-system/sw/bin:/usr/bin:/bin:/usr/sbin:/sbin`

#### Scenario: The tick's PATH on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice` and names the drive `home`
- **THEN** the systemd user service `boomdrive-millpond-tick` sets a `PATH` whose first folder is `/run/current-system/sw/bin`

### Requirement: Where boom is turned on, Flume's agents take BOOM_DRIVE as a drive variable

Where `services.boom.enable` is on, with the set's switch or without, the modules SHALL set `services.flume.settings.agents.drive_variables` to `[ "BOOM_DRIVE" ]` at the modules' default priority, so that Flume sets `BOOM_DRIVE` to the place's drive for each agent it starts on the host. The modules SHALL give no other key of Flume's `agents`.

#### Scenario: boom's drive with the set's switch

- **WHEN** a system turns on `services.boomdrive` and `services.boom` and sets no key of Flume's `agents`
- **THEN** Flume's `settings.agents`, less its `null` keys, is `{ drive_variables = [ "BOOM_DRIVE" ]; }`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: boom's drive without the set's switch

- **WHEN** a system leaves `services.boomdrive` off, turns on `services.flume` and `services.boom`, and sets no key of Flume's `agents`
- **THEN** Flume's `settings.agents`, less its `null` keys, is `{ drive_variables = [ "BOOM_DRIVE" ]; }`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: Without boom, the modules give Flume's agents no drive variable

Where `services.boom.enable` is off, the modules SHALL give no key of `services.flume.settings.agents`, with the set's switch or without.

#### Scenario: No drive variable with the set's switch alone

- **WHEN** a system turns on `services.boomdrive`, leaves `services.boom` off, and sets no key of Flume's `agents`
- **THEN** Flume's `settings.agents` is `null`, on nix-darwin and on NixOS

### Requirement: A host's own drive variables win whole

A host's own `services.flume.settings.agents.drive_variables` SHALL replace the modules' list whole, whatever it holds, `[ ]` among them. A key that a host sets in Flume's `agents` SHALL be kept beside the modules' `drive_variables`.

#### Scenario: A host's own drive variables

- **WHEN** a system turns on `services.boomdrive` and `services.boom` and sets `services.flume.settings.agents.drive_variables = [ "TIMBER_DRIVE" ]`
- **THEN** Flume's `settings.agents.drive_variables` is `[ "TIMBER_DRIVE" ]`, on nix-darwin and on NixOS

#### Scenario: A host that gives no drive variable

- **WHEN** a system turns on `services.boomdrive` and `services.boom` and sets `services.flume.settings.agents.drive_variables = [ ]`
- **THEN** Flume's `settings.agents.drive_variables` is `[ ]`, on nix-darwin and on NixOS

#### Scenario: A host's other key of the agents table

- **WHEN** a system turns on `services.boomdrive` and `services.boom` and sets `services.flume.settings.agents.keep_open = "2h"`
- **THEN** Flume's `settings.agents`, less its `null` keys, is `{ drive_variables = [ "BOOM_DRIVE" ]; keep_open = "2h"; }`, on nix-darwin and on NixOS

### Requirement: The README names the agents' drive variable

The README's install with nix SHALL say that where boom is on, the set names `BOOM_DRIVE` in `services.flume.settings.agents.drive_variables`, so that each agent Flume starts reads and writes boom's records of its place's drive. It SHALL say that a host's own list replaces the set's whole, and that Flume refuses a stage whose account's `env` gives a drive variable.

#### Scenario: The README's drive variable

- **WHEN** the README's install with nix is read
- **THEN** its words name `services.flume.settings.agents.drive_variables` and `BOOM_DRIVE`, say that a host's own list replaces the set's whole, and say that an account whose `env` gives `BOOM_DRIVE` has its stages refused

### Requirement: The modules write millpond's host configuration where a drive is named

With millpond's switch on and its package, and `services.boomdrive.millpond.drives` naming any drive, the modules SHALL render millpond's host configuration from `services.boomdrive.millpond.settings` at evaluation, each key as millpond names it, and link it at each activation at `~/.config/millpond/config.toml`. The configuration SHALL name no inbox. With no drive named, they SHALL render and link nothing of millpond's (record 0033).

#### Scenario: Two drives

- **WHEN** a system names the drives `home` and `work`, with the host `deneb` and a secrets folder
- **THEN** millpond's configuration renders the host, the secrets folder and the declarations, and no inbox, and the activation links it at millpond's own path, on nix-darwin and on NixOS

#### Scenario: No drive

- **WHEN** a system turns on `services.boomdrive` and names no drive
- **THEN** no configuration of millpond's is rendered or linked

### Requirement: A drive named twice, an inbox, or secrets in the store fail evaluation

A drive `services.boomdrive.millpond.drives` names more than once, a `services.boomdrive.millpond.settings.inbox`, or a `secrets` folder in the Nix store, SHALL fail evaluation, naming it (record 0033; core.4). The failure of an inbox SHALL name `services.boomdrive.millpond.drives` as the place of each drive the host ticks, since millpond refuses a host configuration that names an inbox.

#### Scenario: A drive named twice

- **WHEN** a system names the drive `home` twice
- **THEN** its evaluation fails, saying a drive is named more than once

#### Scenario: An inbox in millpond's settings

- **WHEN** a system names the drives `home` and `work` and sets `services.boomdrive.millpond.settings.inbox` to one inbox
- **THEN** its evaluation fails, naming `services.boomdrive.millpond.settings.inbox` and `services.boomdrive.millpond.drives`

### Requirement: The service manager ticks each drive the host names

With millpond's switch on, a package with no `millpond host`, and a drive named, the modules SHALL declare one job of the set's user, `boomdrive-millpond-tick`, which the service manager starts every 60 seconds and never twice at once, with a bound of 600 seconds and a grace of 10: a launchd user agent on nix-darwin, a oneshot user service with a user timer on NixOS. Each start SHALL run `millpond tick --drive <drive>` for each drive named, in order (the-service-manager-ticks-millpond).

#### Scenario: The tick on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names the drives `home` and `work`
- **THEN** it declares the launchd user agent `boomdrive-millpond-tick`, started every 60 seconds, neither kept alive nor run at load, whose line, run by the bound's lines with its name, `600` and `10`, waits for `/nix/store` and ticks `home`, then `work`, with the installed millpond

#### Scenario: The tick on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` for `alice` and names the drives `home` and `work`
- **THEN** it declares the systemd user service `boomdrive-millpond-tick` of type `oneshot`, for `alice` alone, with `TimeoutStartSec` `600s` and `TimeoutStopSec` `10s`, ticking `home`, then `work`, and the user timer `boomdrive-millpond-tick`, wanted by `timers.target`, for `alice` alone, every `60s`

#### Scenario: No drive, no tick

- **WHEN** a system turns on `services.boomdrive` and names no drive, or sets `services.boomdrive.millpond.enable = false` and names drives
- **THEN** it declares no job `boomdrive-millpond-tick`, on nix-darwin and on NixOS

### Requirement: millpond host runs in the place of the tick's timer

From millpond 0.6.0 on, the modules SHALL keep `millpond host` running as `millpond-host`, as each other server, with the set's switch or where a drive is named, and SHALL declare no `boomdrive-millpond-tick`, also where a host turns the server off. An older millpond, or one that names no version, SHALL have the timer and no `millpond-host`. No system SHALL have both (Boom: `the-service-manager-ticks-millpond`).

#### Scenario: millpond's server in the place of its timer

- **WHEN** a system names the drive `home`, and its millpond is of 0.6.0, of 0.5.0 or of no version
- **THEN** the first declares `millpond-host` and no timer of the tick, and the others the timer and no `millpond-host`, on nix-darwin and on NixOS

#### Scenario: millpond's server turned off

- **WHEN** a system with the millpond 0.6.0 sets `services.boomdrive.servers.millpond.enable = false`
- **THEN** it declares neither `millpond-host` nor the timer

### Requirement: A switch ends the tick's timer before millpond host starts

A switch to a system with `millpond-host` SHALL end `boomdrive-millpond-tick` first: on nix-darwin by a step of the activation before any agent loads, which waits up to 20 seconds for a tick that runs, and on NixOS by the unit, which conflicts with the timer and its service and starts after them.

#### Scenario: The timer of the tick ends first

- **WHEN** a system's millpond is of 0.6.0
- **THEN** nix-darwin's `extraActivation` unloads the timer's file of the primary user's `LaunchAgents`, and NixOS's `millpond-host` names the timer and its service in `Conflicts` and `After`

### Requirement: A refused tick of a drive stops no other tick

Each tick that millpond refuses, or that gives no answer, SHALL be said in one line naming the drive and millpond's words, and SHALL stop no tick after it. The job SHALL exit 0. It SHALL read nothing of a tick's answer but its exit.

#### Scenario: The first drive's tick refused

- **WHEN** the job runs for the drives `home` and `work`, and millpond exits 1 for `home`, saying `no such drive`
- **THEN** one line names `home` and `no such drive`, `work` is ticked after it, and the job exits 0

#### Scenario: Every tick held

- **WHEN** millpond exits 0 for each drive
- **THEN** the job says nothing and exits 0

### Requirement: Wherever the set installs Flume, the modules give Flume's configuration the set's versions

Where `services.flume.enable` is on, with the set's switch or without, and `services.boomdrive.version` holds a release tag, the modules SHALL set `services.flume.settings.set`, which Flume's own module writes as `[set]` for flume host to tell the cloud, to two keys: `version`, the set's version, and `tools`, each tool the set carries with its version. They SHALL give the set's versions in no other key of Flume's settings.

#### Scenario: The set's versions with the set's switch

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.version = "v0.56.0"` and sets no key of Flume's `set`
- **THEN** Flume's `settings.set` is `{ version = "0.56.0"; tools = <each tool's version>; }`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: The set's versions without the set's switch

- **WHEN** a system leaves `services.boomdrive` off, turns on `services.flume`, sets `services.boomdrive.version = "v0.56.0"` and sets no key of Flume's `set`
- **THEN** Flume's `settings.set` is `{ version = "0.56.0"; tools = <each tool's version>; }`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: The set's versions take Flume's forms

Each version that the modules give SHALL be 1 to 64 characters, a digit first, then letters, digits, `.`, `+`, `_` and `-`. Each tool's name SHALL be 1 to 64 lowercase letters, digits and `-`, a letter or a digit first, and the tools SHALL name at most 63 tools other than `flume`. These are the forms that Flume's `[set]` takes, so Flume never refuses the set's `[set]`.

#### Scenario: The set's versions in Flume's forms

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.version = "v0.56.0"`
- **THEN** Flume's `settings.set.version` and each version of its `tools` take Flume's form of a version, each tool's name takes Flume's form of a name, and its `tools` name at most 63 tools other than `flume`, on nix-darwin and on NixOS

### Requirement: Without Flume, the modules give no set's versions

Where `services.flume.enable` is off, the modules SHALL give no `services.flume.settings.set`, with the set's switch or without.

#### Scenario: No set's versions without Flume

- **WHEN** a system turns on `services.boomdrive`, sets `services.flume.enable = false`, and sets no key of Flume's `set`
- **THEN** Flume's `settings` hold no `set`, on nix-darwin and on NixOS

### Requirement: A host does not restate the set's versions

The modules SHALL give `set` at the modules' normal priority. A host's own `services.flume.settings.set.version` that differs from the set's SHALL fail evaluation. A host's value given by `lib.mkForce` SHALL win.

#### Scenario: A host's own set version

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.version = "v0.56.0"` and sets `services.flume.settings.set.version = "9.9.9"`
- **THEN** the system does not evaluate, on nix-darwin and on NixOS

#### Scenario: A host's forced set version

- **WHEN** a system turns on `services.boomdrive`, sets `services.boomdrive.version = "v0.56.0"` and sets `services.flume.settings.set.version = lib.mkForce "9.9.9"`
- **THEN** Flume's `settings.set.version` is `9.9.9`, and its `tools` are the set's, on nix-darwin and on NixOS

### Requirement: The README names the set's versions

The README's install with nix SHALL say that wherever the set installs Flume, the set gives Flume's configuration `[set]`: the set's version and each tool's version that the set carries, which flume host tells the cloud. It SHALL say that the flake that pins the set fills `services.boomdrive.version` with `lib.pinnedTag` of its own lock, that without it no `[set]` is given, and that a Mac set up by the install alone gives none.

#### Scenario: The README's set's versions

- **WHEN** the README's install with nix is read
- **THEN** its words name `services.flume.settings.set`, `[set]`, `services.boomdrive.version` and `lib.pinnedTag`, say that it holds the set's version and each tool's version, say that flume host tells them to the cloud, and say that a flake that gives no tag, and a Mac set up by the install alone, give none

### Requirement: services.boomdrive.version takes the set's release tag

The modules SHALL declare `services.boomdrive.version`: the set's version tag, `v<major>.<minor>.<patch>`, or a beta's with its prerelease, `v<major>.<minor>.<patch>-<pre>`, or `null`, its default. The flake that pins the set SHALL fill it with `lib.pinnedTag` of its own lock, and no one types it (`the-set-gives-flume-its-versions-in-host-set@2411e4e21d19`). A value that is not such a tag SHALL fail evaluation, naming the option.

#### Scenario: The option's default

- **WHEN** a system turns on `services.boomdrive` and sets no `services.boomdrive.version`
- **THEN** `services.boomdrive.version` is `null`, on nix-darwin and on NixOS

#### Scenario: A value that is no release tag

- **WHEN** a system sets `services.boomdrive.version = "0.56.0"`, then `"main"`
- **THEN** the system does not evaluate, naming `services.boomdrive.version`, on nix-darwin and on NixOS

#### Scenario: The tag of a pinning flake's lock

- **WHEN** a system sets `services.boomdrive.version` to `lib.pinnedTag` of a lock that pins the set at `v0.56.0`
- **THEN** `services.boomdrive.version` is `v0.56.0`, on nix-darwin and on NixOS

#### Scenario: The tag of a beta's pinning flake's lock

- **WHEN** a system sets `services.boomdrive.version` to `lib.pinnedTag` of a lock that pins the set at `v0.65.3-pre.5`
- **THEN** `services.boomdrive.version` is `v0.65.3-pre.5`, on nix-darwin and on NixOS

### Requirement: The set's version is the tag that the flake pinning the set gives

The `version` that the modules give Flume's `set` SHALL be `services.boomdrive.version` without the `v`, since Flume's `[set]` takes a version that starts with a digit. A host on the tag `v0.56.0` gives `0.56.0`. No file of the tree gives it.

#### Scenario: The set's version is its pin's

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.version = "v0.56.0"`
- **THEN** Flume's `settings.set.version` is `0.56.0`, on nix-darwin and on NixOS

### Requirement: Without the set's tag, the modules give no set's versions

Where `services.boomdrive.version` is `null`, such as for a set that a flake pins by a revision, the modules SHALL give no `services.flume.settings.set`, with the set's switch or without, and flume host tells Flume's version alone (`the-set-gives-flume-its-versions-in-host-set@2411e4e21d19`).

#### Scenario: No tag, no set's versions

- **WHEN** a system turns on `services.boomdrive`, sets no `services.boomdrive.version` and sets no key of Flume's `set`
- **THEN** Flume's `settings` hold no `set`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: Each tool's version is its version in lib.versions

The `tools` that the modules give SHALL name each tool of the flake's `lib.versions` for the host's system whose `version` is not `null`, and no other. Each value SHALL be that tool's `version` there, the tag that the set's lock pins the tool at, such as `boom = "0.45.2"`. A tool whose input moved has none there, so `tools` SHALL leave it out. The modules and `lib.versions` SHALL read the versions from one expression, so the two never differ.

#### Scenario: Each tool's version is the set's

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.version = "v0.56.0"`
- **THEN** Flume's `settings.set.tools` names each tool of `lib.versions.<system>` whose `version` is not `null`, and no other, each with that `version`, on nix-darwin and on NixOS

### Requirement: The modules install Rollway by its own switch, replaceable or dropped

`services.boomdrive.rollway.enable` SHALL be `services.boomdrive.enable` by default, a host's own value winning. Where it is on, with the set's switch or without, the modules SHALL put `services.boomdrive.rollway.package` in the system profile: the set's `rollway` for the host's system by default, a host's own replacing it, and none for `null`. Where it is off, they SHALL install no Rollway (each-tool-of-the-set-has-a-switch-of-its-own).

#### Scenario: Rollway with the set's switch

- **WHEN** a system turns on `services.boomdrive` and names no Rollway
- **THEN** it evaluates, failing no assertion, and the system profile holds the set's `rollway`, on nix-darwin and on NixOS

#### Scenario: A host's own Rollway

- **WHEN** a system turns on `services.boomdrive`, and `services.boomdrive.rollway.package` is a package of the host's own
- **THEN** the system profile holds it and not the set's `rollway`, on nix-darwin and on NixOS

#### Scenario: No Rollway of the set's

- **WHEN** a system turns on `services.boomdrive`, and `services.boomdrive.rollway.package` is `null`
- **THEN** the system evaluates and its profile holds no `rollway` of the set's, on nix-darwin and on NixOS

#### Scenario: Rollway's switch off with the set's

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.rollway.enable = false`
- **THEN** its system profile holds no `rollway` of the set's, on nix-darwin and on NixOS

#### Scenario: No Rollway without the set's switch

- **WHEN** a system imports the platform's module, leaves `services.boomdrive` off and does not turn Rollway on
- **THEN** its system profile holds no `rollway` of the set's, on nix-darwin and on NixOS

#### Scenario: Rollway without the set's switch

- **WHEN** a system leaves `services.boomdrive` off and turns on `services.boomdrive.rollway.enable` alone, with no primary user on nix-darwin and no `services.boomdrive.user` on NixOS
- **THEN** it evaluates, failing no assertion, and its system profile holds the set's `rollway` and no other package of the set's, on nix-darwin and on NixOS

### Requirement: The modules run nothing of Rollway's but its server

The modules SHALL run no step of Rollway's and, while the set's Rollway has no `rollway host`, start no service of it: no launchd daemon or agent, no systemd unit and no activation step SHALL then name the set's `rollway`. They SHALL write no file of Rollway's, and give no tool a setting of Rollway's but Flume's source `rollway`.

#### Scenario: No step of Rollway's

- **WHEN** a system turns on `services.boomdrive`, names no Rollway, and the set's has no `rollway host`
- **THEN** no launchd daemon or agent, no systemd unit and no activation step of the system names the set's `rollway`, on nix-darwin and on NixOS

#### Scenario: Flume's source alone

- **WHEN** a system turns on `services.boomdrive` and names no Rollway
- **THEN** `services.flume.sources.rollway` names the set's plugin's kinds folder, and none of `services.flume.settings`, `services.sluice.settings` and `services.boomdrive.millpond.settings` names the set's `rollway` or `rollway-boomdrive-plugin`, on nix-darwin and on NixOS

### Requirement: Rollway's plugin is the set's only beside the set's Rollway

`services.boomdrive.rollway.plugin` SHALL be the set's `rollway-boomdrive-plugin` by default where `services.boomdrive.rollway.package` is the set's Rollway, and none where it is not. A host's own plugin SHALL replace the default, and `null` SHALL give none (each-tool-of-the-set-has-a-switch-of-its-own; plugins-come-from-the-tools-flake).

#### Scenario: The set's plugin beside the set's Rollway

- **WHEN** a system turns on `services.boomdrive` and names no Rollway and no plugin
- **THEN** `services.boomdrive.rollway.plugin` is the set's `rollway-boomdrive-plugin`, on nix-darwin and on NixOS

#### Scenario: A host's own Rollway with no plugin

- **WHEN** a system turns on `services.boomdrive` and names a Rollway of its own and no plugin
- **THEN** its system profile holds that Rollway and not the set's, `services.boomdrive.rollway.plugin` is none, and Flume's sources name no `rollway`, on nix-darwin and on NixOS

#### Scenario: A host's own Rollway plugin

- **WHEN** a system turns on `services.boomdrive`, names a Rollway of its own and a plugin of its own
- **THEN** Flume's source `rollway` names the host's plugin's kinds folder, on nix-darwin and on NixOS

### Requirement: Flume reads Rollway's kinds from the plugin

Where Rollway's switch is on with a package and a plugin, the modules SHALL give Flume's module the source `rollway`, its `kinds_dir` the plugin's kinds folder and no roles file, a host's own value of each key winning, so Flume resolves `rollway/plan@<version>` from the plugin. With Rollway's switch off, no package or no plugin, they SHALL give no source `rollway` (the-module-gives-each-tool-the-settings-the-set-knows).

#### Scenario: The set's source of Rollway's kinds

- **WHEN** a system turns on `services.boomdrive`
- **THEN** `services.flume.sources.rollway.kinds_dir` is the set's plugin's kinds folder, which holds the kind `plan`, and the source names no roles file, on nix-darwin and on NixOS

#### Scenario: A host's own kinds folder for Rollway

- **WHEN** a system turns on `services.boomdrive` and sets `services.flume.sources.rollway.kinds_dir = "/srv/kinds/rollway"`
- **THEN** the source `rollway` names `/srv/kinds/rollway`, failing no assertion, on nix-darwin and on NixOS

#### Scenario: Rollway's switch off gives no source

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.rollway.enable = false`
- **THEN** Flume's sources name no `rollway`, on nix-darwin and on NixOS

#### Scenario: No Rollway gives no source

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.rollway.package = null`
- **THEN** no `rollway` is installed and Flume's sources name no `rollway`, on nix-darwin and on NixOS

#### Scenario: No plugin gives no source

- **WHEN** a system turns on `services.boomdrive` and sets `services.boomdrive.rollway.plugin = null`
- **THEN** the system profile holds the set's `rollway`, and Flume's sources name no `rollway`, on nix-darwin and on NixOS

### Requirement: The set locks no kind of Rollway's

The modules SHALL write no lock of Flume's and run no `flume kinds lock` for a kind of Rollway's. A host takes a launch of `rollway/plan` only once a person records the kind in the host's lock, or a repository's lock records it, as the act of trust (nothing-from-outside-runs-unlocked; a-launch-is-offered-only-to-hosts-that-can-take-it).

#### Scenario: No lock of Rollway's kind at activation

- **WHEN** a system turns on `services.boomdrive`
- **THEN** no activation step of the system names `flume kinds lock`, `flume.lock` or `rollway/plan`, on nix-darwin and on NixOS

### Requirement: The plan kind's commands find the set's Rollway

Where Flume's module and Rollway's switch are on with the set's Rollway, `flume host`'s service SHALL run with the system profile's programs on its `PATH`, and the system profile SHALL hold the set's `rollway`, so each command stage of `rollway/plan` that names `rollway` runs the set's (rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci).

#### Scenario: flume host's PATH on nix-darwin

- **WHEN** a nix-darwin system turns on `services.boomdrive` and names no Rollway
- **THEN** the launchd user agent `flume-host` sets a `PATH` that holds `/run/current-system/sw/bin`, and the system profile holds the set's `rollway`

#### Scenario: flume host's PATH on NixOS

- **WHEN** a NixOS system turns on `services.boomdrive` with `services.boomdrive.user = "alice"` and names no Rollway
- **THEN** the systemd user service `flume-host` sets a `PATH` that holds `/run/current-system/sw/bin`, and the system profile holds the set's `rollway`

### Requirement: Where the modules tick a drive's millpond, Flume's configuration names the inbox and those drives

Where `services.flume.enable` is on, with the set's switch or without, and the modules write millpond's host configuration, they SHALL give `services.flume.settings.host.inbox = "millpond"` and `services.flume.settings.host.sources`, the drives `services.boomdrive.millpond.drives` names, in order, for Flume's module to write, so flume host records each standing follow of those drives as a source of the drive's settings (`a-drive-follows-releases-by-one-choice-and-one-yes@46f567924b04`).

#### Scenario: The inbox and sources with the set's switch

- **WHEN** a system turns on `services.boomdrive` and names the drives `home` and `work`
- **THEN** Flume's `settings.host.inbox` is `millpond` and its `settings.host.sources` is `[ "home" "work" ]`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: The inbox and sources without the set's switch

- **WHEN** a system leaves `services.boomdrive` off, turns on `services.flume` and `services.boomdrive.millpond`, and names the drive `home`
- **THEN** Flume's `settings.host.inbox` is `millpond` and its `settings.host.sources` is `[ "home" ]`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: flume host finds the set's millpond

- **WHEN** a system turns on `services.boomdrive` and names the drive `home`
- **THEN** the system profile holds the set's `millpond`, and the `PATH` of flume host's service names `/run/current-system/sw/bin`: the `EnvironmentVariables` of the launchd agent `flume-host` on nix-darwin, and the environment of the systemd user service `flume-host` on NixOS

### Requirement: A host that ticks no drive's millpond gets neither key

Where the modules write no host configuration of millpond's, with no drive named, millpond's switch off or its package `null`, or where Flume is off, they SHALL give neither `services.flume.settings.host.inbox` nor `services.flume.settings.host.sources`.

#### Scenario: No drive, no inbox

- **WHEN** a system turns on `services.boomdrive` and names no drive
- **THEN** Flume's `settings.host` holds neither `inbox` nor `sources`, on nix-darwin and on NixOS

#### Scenario: No millpond, no inbox

- **WHEN** a system turns on `services.boomdrive`, names the drive `home` and sets `services.boomdrive.millpond.enable = false`, and again with `services.boomdrive.millpond.package = null`
- **THEN** Flume's `settings.host` holds neither `inbox` nor `sources`, on nix-darwin and on NixOS

#### Scenario: No Flume, no inbox

- **WHEN** a system turns on `services.boomdrive`, names the drive `home` and sets `services.flume.enable = false`
- **THEN** Flume's `settings.host` holds neither `inbox` nor `sources`, on nix-darwin and on NixOS

### Requirement: A host's own inbox or sources wins whole

The modules SHALL give `inbox` and `sources` each as a default, so a host's own `services.flume.settings.host.inbox` or `services.flume.settings.host.sources` wins whole. A host that ticks a drive whose sources another host of the drive runs names its own `sources` without that drive.

#### Scenario: A host's own sources

- **WHEN** a system turns on `services.boomdrive`, names the drives `home` and `work`, and sets `services.flume.settings.host.sources = [ "work" ]`
- **THEN** Flume's `settings.host.sources` is `[ "work" ]` and its `settings.host.inbox` is `millpond`, and the system fails no assertion, on nix-darwin and on NixOS

#### Scenario: A host that runs no drive's sources

- **WHEN** a system turns on `services.boomdrive`, names the drive `home`, and sets `services.flume.settings.host.sources = [ ]`
- **THEN** Flume's `settings.host.sources` is `[ ]`, and the system fails no assertion, on nix-darwin and on NixOS

### Requirement: The signed copy gives the version its package installed

Each activation that keeps the signed copy SHALL keep `flume.version` beside it, the same bytes as `<package>/bin/flume.version`, put in place before `flume.source` is written, so the copy that flume host's agent runs gives the version its package installed (`a-tool-reads-its-version-from-the-package-that-installed-it@d44b4debc5ef`). Where the package holds no `bin/flume.version`, the step SHALL leave no `flume.version` in the folder.

#### Scenario: A new build with its version

- **WHEN** the step runs for a program other than the one `flume.source` names, and `bin/flume.version` beside the program says `0.62.1`
- **THEN** `flume.version` beside the copy says `0.62.1`, and it is in place before `flume.source` is written

#### Scenario: The same build with another version beside it

- **WHEN** the step runs for the program `flume.source` names, the copy is signed with the identity, and `flume.version` beside it is missing or says `0.55.0` while the package's says `0.62.1`
- **THEN** it signs nothing, writes `flume.version` as the package's, `0.62.1`, changes no other file, and says one line naming it

#### Scenario: A package that names no version

- **WHEN** the step runs for a program with no `flume.version` beside it, and `flume.version` from an earlier build is beside the copy
- **THEN** no `flume.version` is in the folder once the step ends

#### Scenario: A version not put in place

- **WHEN** the step runs for a new build and `flume.version` cannot be put in place
- **THEN** `flume.source` is not written, no other file is left in the folder, and the step says one line with the words of what failed and exits 1, so the agent runs the package's own flume

### Requirement: The flake gives a user's part of the set as one path

The flake SHALL give, for each Linux system it gives, `lib.userPart.<system>`, a function of `user`, `home`, `/home/<user>` by default, and `settings`, a module of the options of `nixosModules.default`. Its value SHALL be one derivation, which holds each program of the set in `bin`, the user units in `systemd/user`, the activation in `activate`, and the programs `switch` and `check`.

#### Scenario: Each Linux system

- **WHEN** the flake's `lib.userPart` is evaluated
- **THEN** it gives `aarch64-linux` and `x86_64-linux` alone, and each makes a derivation

### Requirement: A user's part says what the module says

A user's part SHALL be made by evaluating `nixosModules.default` with no system around it. Each unit SHALL say what the module's says in a system for the same settings, but that it names the user's Nix profile, `~/.local/state/nix/profiles/boomdrive`, where the module's names the system's, and that it says to `sd-switch` too when it is restarted.

#### Scenario: The module's units

- **WHEN** the same settings, with the set's switch, boom and the drive `family`, are given to `lib.userPart.x86_64-linux` and to a NixOS system of `nixosModules.default`
- **THEN** both declare the same units for the set's user, with the same texts but for the profile, and no unit, activation or login line of the part names a file of the system's profile

#### Scenario: The module imported beside it

- **WHEN** the settings of a user's part import `nixosModules.default`
- **THEN** the part evaluates, taking the module once

### Requirement: A user's part says when a changed service is restarted

A unit that the module never restarts SHALL say so to `sd-switch`. The unit `flume-host` SHALL hold a hash of Flume's `telemetry` settings, which `flume host` reads at its start alone, so that `switch` restarts it where they changed.

#### Scenario: Another collector

- **WHEN** two parts differ in the collector of `services.flume.settings.telemetry` alone, and two others in `services.flume.settings.host.max_settles` alone
- **THEN** the first two have different units `flume-host`, and the others have the same

### Requirement: A user's part refuses what needs the system

The evaluation of a user's part SHALL fail where its settings turn on `services.boomdrive.agentUsers.enable`, or set an entry of `environment.etc`, a rule of sudo's, a group, another user or any option of NixOS's that the part has none of. Where the settings name a collector for Claude Code's sessions or a span of its transcripts, it SHALL warn, naming the document under `/etc` that the machine's owner puts there.

#### Scenario: The agents' two users

- **WHEN** a user's part turns on `services.boomdrive.agentUsers.enable`
- **THEN** its evaluation fails, naming the option and the module that makes the users

#### Scenario: A collector named

- **WHEN** a user's part names `services.boomdrive.claude-code.telemetry.collector`
- **THEN** it evaluates, and warns that the machine's owner puts `10-boomdrive-telemetry.json`

### Requirement: A user puts their part in place with no root

A user's part's `switch` SHALL run as its user alone and use no root. It SHALL make its path the current generation of the profile, link each of its units by way of the profile, remove its own link of each unit that is gone, end, restart and start the services that differ from the path before, and then run the activation, saying each change in a line.

#### Scenario: The same version twice

- **WHEN** the user runs `switch` of the path that is in place
- **THEN** it says so, makes no generation, changes no link, restarts nothing, and the home is as it was

#### Scenario: A second version

- **WHEN** the user runs `switch` of a path that has lost one unit, changed one and gained one
- **THEN** the first is ended and its link removed, the second is restarted, the third is linked and started, and a service whose unit is the same goes on

### Requirement: A switch says what it would change, and leaves off where it was cut short

`check` SHALL say what `switch` would change, and change nothing. A switch that ends short SHALL leave the next one each path that a service may still run from, so that the next one, of whichever path, compares with each and finishes it. Where there is no such path, or it is gone from the store, `switch` SHALL compare with an empty folder of units of its own path, `empty/systemd/user`.

#### Scenario: The check

- **WHEN** the user runs `check` of a path that is not in place
- **THEN** it names the generation, each link and each service that `switch` would change, and the home is as it was

#### Scenario: A switch cut short

- **WHEN** the services fail to change in a switch to the second version, and the user runs that `switch` again
- **THEN** it compares the services with the first version's

#### Scenario: The first switch

- **WHEN** the user runs `switch` with no profile there
- **THEN** it compares with the path's own empty folder, and every service that a target wants is started

#### Scenario: A first switch that ended short

- **WHEN** the profile and the links are in place, no service runs, and the record of the switch names a folder that is not there
- **THEN** the next `switch` starts the services and removes the record

#### Scenario: Another path after a switch cut short

- **WHEN** a switch from the first version to the third ended short, and the user runs the second's `switch`
- **THEN** it compares the services with the first version's and with the third's

### Requirement: An earlier version is taken back by its own switch

`switch` of a path that a generation of the profile holds already SHALL make that generation the current one and make no new one. Neither way SHALL read or write a tool's data.

#### Scenario: Back to the first

- **WHEN** two versions were put in place and the user runs the first generation's `switch`
- **THEN** generation 1 is current, the units and the services are the first version's, and a file in a tool's data folder is as it was

### Requirement: A switch that cannot hold is refused whole

`switch` SHALL change nothing, exit 1 and say why where the machine's own configuration sets up the set for the user by the NixOS module, where a unit's path holds a file of the user's own, where the user is another or their home is, where no systemd manager of theirs answers, where that manager is stopping or in maintenance, or where another switch of theirs runs.

#### Scenario: A user who has the module too

- **WHEN** the machine's user activation links a file of the set for the user, and they run `switch`
- **THEN** it names the module, and the home is as it was

### Requirement: A switch goes by what the user's manager answers

`switch` SHALL go by what `systemctl --user is-system-running` prints and not by its status, and take `initializing`, `starting`, `running` and `degraded` for a manager that answers.

#### Scenario: A degraded manager

- **WHEN** the user's manager says `degraded`, and they run `switch`
- **THEN** the part is put in place

### Requirement: A switch waits for no lock without an end

`switch` SHALL hold a lock of its own, `<profile>.switch-lock`, and never `<profile>.lock`, which `nix-env` takes. Where `nix-env` has not ended within two minutes, it SHALL end it, exit 1, name `<profile>.lock`, and leave the services as they were.

#### Scenario: Another program holds the profile

- **WHEN** another program holds `<profile>.lock`, and the user runs the `switch` of an earlier generation
- **THEN** it ends after two minutes, naming the lock, and the services and the profile are as they were

### Requirement: A login finds a user's part

A user's part SHALL hold `etc/profile.d/boomdrive.sh`, which puts the profile's programs first on a login's `PATH` and holds the module's login lines.

#### Scenario: A login of bash and of zsh

- **WHEN** the part is in place and the line is in the startup files
- **THEN** a login of each shell finds the profile's `flume`

### Requirement: A switch writes the login line for bash and zsh

`switch` SHALL see to the line that reads `etc/profile.d/boomdrive.sh` for zsh, in `~/.zprofile`, and for bash, in the first there is of `~/.bash_profile`, `~/.bash_login` and `~/.profile`, whichever shell is the user's. For each, it SHALL write the file, `~/.profile` for bash, only where no such file is there, and SHALL otherwise name the line to add and leave the file as it is.

#### Scenario: No startup file

- **WHEN** the user has no startup file of zsh's or bash's, and runs `switch`
- **THEN** a login of each shell finds the profile's `flume`

#### Scenario: A startup file of the user's own

- **WHEN** the user has a `~/.bash_profile` that does not name the line, and runs `switch`
- **THEN** it says the line and the file, and the file is as it was
