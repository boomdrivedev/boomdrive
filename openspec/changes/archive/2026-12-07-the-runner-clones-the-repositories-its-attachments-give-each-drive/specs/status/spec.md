# Spec Delta

## ADDED Requirements

### Requirement: The runner's status names each repository whose clone it could not make

The status SHALL hold `not_cloned` where the clone of a kept repository could not be made at the last pass that tried it: for each, in the order of the kept repositories, an object with `address`, its `<owner>/<name>`, and `why`, the words the pass names the failure with. An entry SHALL leave once the clone is made or the repository is no longer kept. A status that names none SHALL hold no `not_cloned` (`a-connected-host-clones-each-repository-registered-to-its-drives`).

#### Scenario: A clone the forge refuses

- **WHEN** a pass keeps `agentplot/flume`, and origin refuses its clone
- **THEN** after the pass `<data>/status.json` holds `{"left":[],"not_cloned":[{"address":"agentplot/flume","why":"<git's words>"}]}`, and every other kept repository is kept in that pass

#### Scenario: Made at a later pass

- **WHEN** the status names `agentplot/flume` as not cloned, and the next pass makes its clone
- **THEN** after that pass the status holds no `not_cloned`

#### Scenario: No longer kept

- **WHEN** the status names `agentplot/flume` as not cloned, and the repository leaves the configuration
- **THEN** after the next pass the status holds no `not_cloned`

#### Scenario: As JSON

- **WHEN** the status names `agentplot/flume` as not cloned with the words `w`
- **THEN** `boomdrive status --json` prints `{"left":[],"not_cloned":[{"address":"agentplot/flume","why":"w"}]}` and exits 0

## MODIFIED Requirements

### Requirement: boomdrive status prints the runner's status

`boomdrive status` SHALL read the runner's status and print on standard output one line for each view it names, in its order, in the words the pass names it with and the count the status holds, then one line for each repository it names not cloned, `<owner>/<name>: not cloned: <why>`, then exit 0, having printed nothing where the status names neither. It SHALL read neither git nor the forge.

#### Scenario: One view left, printed

- **WHEN** the status names flume's view left at commit `c1`, one commit behind `origin/main`
- **THEN** `boomdrive status` prints exactly `agentplot/flume: view left at /h/Code/agentplot/flume, at <c1's first seven characters>, 1 commit behind origin/main` and exits 0

#### Scenario: No view left, printed

- **WHEN** the status holds `{"left":[]}`
- **THEN** `boomdrive status` prints nothing and exits 0

#### Scenario: A repository not cloned, printed

- **WHEN** the status holds `{"left":[],"not_cloned":[{"address":"example/crew","why":"w"}]}`
- **THEN** `boomdrive status` prints exactly `example/crew: not cloned: w` and exits 0
