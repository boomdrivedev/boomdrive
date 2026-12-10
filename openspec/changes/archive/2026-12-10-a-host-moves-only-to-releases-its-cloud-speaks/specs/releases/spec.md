# Spec Delta

## ADDED Requirements

### Requirement: The notes name each release the set holds back

After the section `Tools`, `release.sh notes` SHALL print a section `Held back`. It holds one line for each tool of the versions file whose `held` is an object, in the order of the tools' names, giving the tool, the held release's `version` and its `why`. Where no tool's `held` is an object, the section SHALL hold one line that says the set holds back no release.

#### Scenario: A held release

- **WHEN** the versions file is `{"boom": {"version": "0.39.0", "least": "0.38.0", "held": {"version": "0.42.0", "why": "https://app.boomdrive.dev, at boomdrive-cloud 8454a0b, does not speak version 2 of boom's store"}}, "flume": {"version": "0.51.0", "least": "0.48.0", "held": null}}`, and `release.sh notes v0.2.0` runs with it
- **THEN** the section `Held back` follows `Tools`, and holds one line that gives boom, `0.42.0` and `https://app.boomdrive.dev, at boomdrive-cloud 8454a0b, does not speak version 2 of boom's store`, and no line of flume

#### Scenario: No held release

- **WHEN** the versions file is `{"flume": {"version": "0.51.0", "least": "0.48.0", "held": null}, "herdr": {"version": "0.9.5", "least": "0.9.5"}}`, and `release.sh notes v0.2.0` runs with it
- **THEN** the section `Held back` follows `Tools`, and holds one line that says the set holds back no release

## MODIFIED Requirements

### Requirement: release.sh notes refuses a versions file it cannot read

`release.sh notes` SHALL exit 2 with its usage where it is not given a tag and a versions file. It SHALL exit 1 where the versions file is missing, is not a JSON object, names no tool, has a tool whose `version` or `least` is not a string, or has a tool whose `held` is neither absent, null, nor an object whose `version` and `why` are strings. It SHALL name the file, and SHALL print no notes.

#### Scenario: No versions file

- **WHEN** `release.sh notes v0.2.0` runs with no second argument
- **THEN** it exits 2, prints its usage on standard error, and prints no notes

#### Scenario: What is not a versions file

- **WHEN** `release.sh notes v0.2.0` runs with a file that holds `[]`, then with a file that holds `{}`, then with a file that holds `{"crew": {"version": "0.68.1"}}`
- **THEN** each run exits 1, names the file on standard error, and prints no notes

#### Scenario: A hold it cannot read

- **WHEN** `release.sh notes v0.2.0` runs with a file that holds `{"boom": {"version": "0.39.0", "least": "0.38.0", "held": "0.42.0"}}`, then with a file that holds `{"boom": {"version": "0.39.0", "least": "0.38.0", "held": {"version": "0.42.0"}}}`
- **THEN** each run exits 1, names the file on standard error, and prints no notes
