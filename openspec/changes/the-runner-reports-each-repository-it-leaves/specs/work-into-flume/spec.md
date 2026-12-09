## ADDED Requirements

### Requirement: Every pull's hello names each drive's repositories the runner does not keep, and why

The hello SHALL name each drive of the configuration, by its name, with each repository it names whose clone is not made and that the runner's status, read at the pull, names not cloned or left at its folder, in the configuration's order, each with why: the words of the status's line after `<owner>/<name>: `. A drive that names none SHALL be named with none (`the-runner-reports-each-repository-it-leaves-and-why`).

#### Scenario: Each drive's unkept repositories

- **WHEN** the drive `home` names `agentplot/flume`, `example/app` and `example/crew`, the drive `work` names `example/kit`; the clones of `agentplot/flume` and `example/kit` are made; the status names `example/app`'s folder `/d/repositories/example/app` left as a clone the runner made of `elsewhere/app`, and `example/crew` not cloned with the words `w`; and a pass pulls
- **THEN** the hello names `home` with `example/app`, why `left: /d/repositories/example/app is a clone the runner made of elsewhere/app, so none is made`, then `example/crew`, why `not cloned: w`, and `work` with none

### Requirement: A repository whose clone is made is never named unkept

The hello SHALL name no repository unkept whose clone is made at the pull, and none that no drive of the configuration names, whatever the runner's status names of it. A status that is missing or cannot be read SHALL name no repository unkept (`the-runner-reports-each-repository-it-leaves-and-why`).

#### Scenario: A clone made since the status was written

- **WHEN** the status names `example/app`'s folder left and `example/kit` not cloned, `example/app`'s clone is made at the pull, and no drive names `example/kit`
- **THEN** the hello names neither `example/app` nor `example/kit` unkept

#### Scenario: A status that cannot be read

- **WHEN** the runner's status, read at the pull, holds `not json`
- **THEN** the hello names each drive of the configuration with no unkept repository
