## MODIFIED Requirements

### Requirement: boomdrive run refuses to start rather than run blind

`boomdrive run` SHALL exit 2, naming the reason, before it touches anything when its configuration cannot be read or `HOME` is unset. It SHALL exit 2, naming the reason, having made no more than its data directory, its lock and the folder of its children's records, when git cannot be run or git is older than 2.48, the first release whose fetch keeps origin's HEAD current.

#### Scenario: An old git

- **WHEN** `git --version` on the host says `git version 2.47.1`
- **THEN** `boomdrive run` exits 2 naming the version found and 2.48 as the least it runs with

#### Scenario: A bad configuration at start

- **WHEN** `boomdrive run` starts with a configuration that names `flume` as a repository
- **THEN** it exits 2 naming the file and the entry, and clones nothing

#### Scenario: An old git leaves no repository and no record

- **WHEN** `git --version` on the host says `git version 2.47.1`, and `boomdrive run` starts with no data directory
- **THEN** it exits 2, its data directory holds no `repositories/` and no `control/`, and `children/` of its data directory holds no record
