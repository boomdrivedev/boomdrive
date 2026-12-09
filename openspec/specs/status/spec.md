# status Specification

## Purpose
The runner's status, which the runner keeps in its data directory, and `boomdrive status`, which prints it to a person or an agent: each view the runner leaves away from GitHub's default branch, and how far behind each is, so no one reads an old view without knowing.

## Requirements

### Requirement: The runner keeps its status of the views it leaves

The runner SHALL keep its status at `<data>/status.json`: one JSON object, `{"left":[…]}`, holding for each kept repository whose view it leaves (views spec), in the configuration's order, an object with `address`, the repository's `<owner>/<name>`; `view`, the view's path; `at`, the whole commit of its HEAD; `behind`, the count of the view's line as a number; and `default`, origin's default branch.

#### Scenario: One view left of two

- **WHEN** a pass keeps `agentplot/flume` and `agentplot/sluice`, flume's view is left at commit `c1`, one commit behind `origin/main`, and sluice's view is where the runner put it
- **THEN** after the pass `<data>/status.json` holds `{"left":[{"address":"agentplot/flume","view":"/h/Code/agentplot/flume","at":"<c1, whole>","behind":1,"default":"main"}]}`

#### Scenario: How far behind it is now

- **WHEN** a pass named flume's view left `1 commit behind origin/main`, and a later pass fetched one more commit of origin's `main` and said nothing of the view
- **THEN** after the later pass the status names flume's view left at the same commit with `behind` 2

#### Scenario: No view left

- **WHEN** a pass finds every kept repository's view where the runner last put it, at `origin/<default>`
- **THEN** after the pass `<data>/status.json` holds `{"left":[]}`

### Requirement: The runner's status follows each repository it keeps

Each time the runner keeps a repository, its entry in the status SHALL be set to the view as the runner left it, or removed where the view is not left, the clone could not be made or origin names no default branch. A repository the configuration no longer keeps SHALL leave the status at the pass's end. A repository whose fetch fails SHALL keep its entry as it was.

#### Scenario: A view moved again

- **WHEN** the status names flume's view left, and the user moves the view back where the runner last put it
- **THEN** after the next pass the status holds no entry for `agentplot/flume`

#### Scenario: A repository dropped

- **WHEN** the status names flume's view left, and `agentplot/flume` is dropped from the configuration
- **THEN** after the next pass the status holds no entry for `agentplot/flume`, whether or not its view is removed

#### Scenario: A fetch that fails

- **WHEN** the status names flume's view left `1 commit behind origin/main`, and the next pass cannot fetch `agentplot/flume`
- **THEN** after that pass the status names flume's view as it did before

### Requirement: The runner writes its status whole, only where it differs

The runner SHALL write its status only where it differs from the file, as a whole file written beside it and renamed over it. A status that cannot be written SHALL be named, and the pass SHALL fail. A status the runner cannot read SHALL be named, taken as naming no view, and written again whole by the pass.

#### Scenario: A quiet pass leaves the status

- **WHEN** a pass finds every view as the status names it, each with the same count
- **THEN** the pass leaves `<data>/status.json` byte for byte as it was

#### Scenario: A status the runner cannot read

- **WHEN** `<data>/status.json` holds `{`, and flume's view is left
- **THEN** the next pass names the file as not read, says flume's view's left line, and writes the status whole, naming flume's view

#### Scenario: A status that cannot be written

- **WHEN** no file can be made in the data directory, and flume's view comes to be left
- **THEN** the pass names the status file as not written and fails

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

### Requirement: boomdrive status answers as JSON with --json

`boomdrive status --json` SHALL print on standard output the runner's status as one JSON object on one line, each member as the status holds it, and exit 0.

#### Scenario: One view left, as JSON

- **WHEN** the status names flume's view left at commit `c1`, one commit behind `origin/main`
- **THEN** `boomdrive status --json` prints `{"left":[{"address":"agentplot/flume","view":"/h/Code/agentplot/flume","at":"<c1, whole>","behind":1,"default":"main"}]}` and exits 0

### Requirement: boomdrive status reads alone

`boomdrive status` SHALL take no lock and write nothing, so it answers while `boomdrive run` holds the data directory.

#### Scenario: While the runner runs

- **WHEN** `boomdrive run` is running on the data directory, and its first pass named flume's view left
- **THEN** `boomdrive status` prints flume's view's line and exits 0, and the data directory is as it was before it ran

### Requirement: boomdrive status answers only from a status the runner wrote

Where the runner's status is missing, cannot be read, or is not the object the runner writes, `boomdrive status` SHALL print nothing on standard output, name the file and why on standard error, and exit 1.

#### Scenario: No status yet

- **WHEN** no runner has made a pass on the data directory
- **THEN** `boomdrive status` names `<data>/status.json` as missing on standard error and exits 1

#### Scenario: Not the runner's status

- **WHEN** `<data>/status.json` holds `{"left":[{"address":"agentplot/flume"}]}`
- **THEN** `boomdrive status` names the file and what it lacks on standard error, prints nothing on standard output, and exits 1

### Requirement: boomdrive status refuses to answer blind

`boomdrive status` SHALL exit 2, printing nothing on standard output and naming the reason on standard error, where `HOME` is unset. A flag it does not know, or a word after it, SHALL print its usage on standard error and exit 2.

#### Scenario: No home

- **WHEN** `boomdrive status` runs with `HOME` unset
- **THEN** it exits 2 naming `HOME`, and prints nothing on standard output

#### Scenario: A word it does not take

- **WHEN** `boomdrive status --every` or `boomdrive status agentplot/flume` runs
- **THEN** it prints its usage on standard error and exits 2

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
