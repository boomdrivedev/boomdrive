## ADDED Requirements

### Requirement: The runner's status names each folder it leaves at a kept repository's container

The status SHALL hold `folders_left` where the last pass that kept a kept repository left the folder at its container: for each, in the order of the kept repositories, an object with `address`, `folder`, the container's path, and `clone_of`, the address the folder's clone records, where it records another. An entry SHALL leave once the clone is found or made, or cannot be made, or the repository is no longer kept. A status that names none SHALL hold no `folders_left`.

#### Scenario: A folder left

- **WHEN** a pass keeps `agentplot/flume`, and `<data>/repositories/agentplot/flume` holds a folder the runner did not make
- **THEN** after the pass `<data>/status.json` holds `{"left":[],"folders_left":[{"address":"agentplot/flume","folder":"<data>/repositories/agentplot/flume"}]}`

#### Scenario: A clone of a repository that moved, left

- **WHEN** a pass keeps `example/app`, and `<data>/repositories/example/app` holds a bare repository whose own git config records `boomdrive.address` as `elsewhere/app`
- **THEN** after the pass `<data>/status.json` holds `{"left":[],"folders_left":[{"address":"example/app","folder":"<data>/repositories/example/app","clone_of":"elsewhere/app"}]}`

#### Scenario: The folder taken away

- **WHEN** the status names `agentplot/flume`'s folder left, the folder is removed, and the next pass makes its clone
- **THEN** after that pass the status holds no `folders_left`

#### Scenario: A folder no longer kept

- **WHEN** the status names `agentplot/flume`'s folder left, and the repository leaves the configuration
- **THEN** after the next pass the status holds no `folders_left`

#### Scenario: A folder left, as JSON

- **WHEN** the status holds `{"left":[],"folders_left":[{"address":"example/app","folder":"/d/repositories/example/app","clone_of":"elsewhere/app"}]}`
- **THEN** `boomdrive status --json` prints it as it holds it, on one line, and exits 0

## MODIFIED Requirements

### Requirement: boomdrive status prints the runner's status

`boomdrive status` SHALL read the runner's status and print on standard output one line for each view it names, in its order, in the words the pass names it with and the count the status holds, then one line for each repository it names not cloned, `<owner>/<name>: not cloned: <why>`, then one line for each folder it names left, in the words the pass names it with, then exit 0, having printed nothing where the status names none of them. It SHALL read neither git nor the forge.

#### Scenario: One view left, printed

- **WHEN** the status names flume's view left at commit `c1`, one commit behind `origin/main`
- **THEN** `boomdrive status` prints exactly `agentplot/flume: view left at /h/Code/agentplot/flume, at <c1's first seven characters>, 1 commit behind origin/main` and exits 0

#### Scenario: No view left, printed

- **WHEN** the status holds `{"left":[]}`
- **THEN** `boomdrive status` prints nothing and exits 0

#### Scenario: A repository not cloned, printed

- **WHEN** the status holds `{"left":[],"not_cloned":[{"address":"example/crew","why":"w"}]}`
- **THEN** `boomdrive status` prints exactly `example/crew: not cloned: w` and exits 0

#### Scenario: A folder left, printed

- **WHEN** the status holds `{"left":[],"folders_left":[{"address":"example/app","folder":"/d/repositories/example/app","clone_of":"elsewhere/app"}]}`
- **THEN** `boomdrive status` prints exactly `example/app: left: /d/repositories/example/app is a clone the runner made of elsewhere/app, so none is made` and exits 0
