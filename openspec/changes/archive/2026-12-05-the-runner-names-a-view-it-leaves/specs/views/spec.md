## MODIFIED Requirements

### Requirement: A view follows origin while it stands where the runner last put it

After each fetch, the runner SHALL move a view to `origin/<default>` only when all of these hold: the view's HEAD is detached; it is at the commit the runner last put it at; and it holds no uncommitted change to a tracked file. Otherwise the view SHALL be left where it is, since the user has moved it or is working in it. Untracked files SHALL not hold a view: they stay in it as they are. A move that git refuses SHALL be named with git's words.

#### Scenario: Origin moves on

- **WHEN** origin's `main` gains a commit and the view is clean and detached where the runner last put it
- **THEN** after the next pass the view is detached at the new `origin/main`

#### Scenario: The user moved it

- **WHEN** the user runs `git switch --detach HEAD~1` in the view and origin's `main` then gains a commit
- **THEN** after the next pass the view is still where the user put it, and the one line said of it names it left

#### Scenario: Back where the runner put it

- **WHEN** the user moves the view back to the commit the runner last put it at
- **THEN** the next pass moves it to `origin/main` again

#### Scenario: An uncommitted change

- **WHEN** the view holds an uncommitted change to a tracked file and origin's `main` gains a commit
- **THEN** after the next pass the view is where it was, with the change as it was

#### Scenario: On a branch

- **WHEN** the user switches the view onto a branch
- **THEN** the runner leaves it on that branch at every pass

#### Scenario: An untracked file

- **WHEN** the view, clean and where the runner last put it, holds an untracked file that the new `origin/main` does not add, and origin's `main` gains a commit
- **THEN** after the next pass the view is at the new `origin/main` and the untracked file is still there

## ADDED Requirements

### Requirement: The runner names each view it leaves away from origin

A view is left where it is a worktree of the clone, origin names a default branch, its HEAD is not at `origin/<default>`, and the runner does not move it: it is on a branch, is at a commit other than the one the runner last put it at, has no such commit recorded, or holds an uncommitted change to a tracked file. A pass that leaves a view SHALL name it in one line, and SHALL change nothing in the view.

#### Scenario: On a branch of the user's

- **WHEN** the user switches the view onto a new branch `mine` and commits there, and origin's `main` then gains two commits
- **THEN** the next pass says one line naming the view left at the user's commit, `2 commits behind origin/main`, and the view is on `mine` with that commit, as the user left it

#### Scenario: Never recorded as the runner's

- **WHEN** the clone holds no record of the commit the runner last put the view at, and origin's `main` gains a commit
- **THEN** the next pass leaves the view where it was and says one line naming it left at that commit, `1 commit behind origin/main`

#### Scenario: Left with an uncommitted change

- **WHEN** the view holds an uncommitted change to a tracked file where the runner last put it, and origin's `main` gains a commit
- **THEN** the next pass says one line naming the view left at that commit, `1 commit behind origin/main`, and the change is as it was

#### Scenario: A view at origin's tip is not left

- **WHEN** the user switches the view onto a new branch at origin's tip, and origin's `main` has not moved
- **THEN** the next pass says nothing of the view

### Requirement: A left view's line names its commit and how far behind origin it is

The line naming a left view SHALL be `<owner>/<name>: view left at <path>, at <commit>, <n> commits behind origin/<default>`, where `<commit>` is the first seven characters of the view's HEAD, and `<n>` is the count of commits that `origin/<default>` reaches and the view's HEAD does not, written `1 commit` where it is one and `0 commits` where the view's HEAD reaches all of them.

#### Scenario: Moved by the user

- **WHEN** the runner put the view of `agentplot/flume` at origin's tip `c2`, and the user runs `git switch --detach HEAD~1` there, to `c1`
- **THEN** the next pass says `agentplot/flume: view left at /h/Code/agentplot/flume, at <c1's first seven characters>, 1 commit behind origin/main`, and the view is detached at `c1`

#### Scenario: Ahead of origin

- **WHEN** the user switches the view onto a new branch `mine` at origin's tip and commits there, and origin's `main` has not moved
- **THEN** the next pass says `agentplot/flume: view left at /h/Code/agentplot/flume, at <the user's commit's first seven characters>, 0 commits behind origin/main`

### Requirement: A view left is named once while it stays at one commit

A pass SHALL say the line of a left view only where the runner's status (status spec) does not already name that view left at the commit its HEAD is at. While the view stays at that commit, no pass of this runner, or of one started since, SHALL say anything more of it, however far origin moves.

#### Scenario: Origin moves on past a left view

- **WHEN** a pass named the view of `agentplot/flume` left at `c1`, and origin's `main` then gains a commit before each of the next two passes
- **THEN** neither pass says anything of the view

#### Scenario: Moved again by the user

- **WHEN** a pass named the view left at `c1`, and the user then moves it, detached, to another commit `c0` that the runner did not put it at
- **THEN** the next pass says one line naming the view left at `c0`, and the pass after says nothing of it

### Requirement: A view no longer left is forgotten as left

Where a pass finds a view not left, the runner's status SHALL no longer name it, so a view left again later is named again. A view the runner moves again SHALL be said only with the move's line, and a view that comes to stand at `origin/<default>` by the user's hand SHALL be said nothing of.

#### Scenario: Moved again by the runner

- **WHEN** the runner put the view at `c1`, a pass named it left at `c0`, where the user moved it, origin's `main` then gained `c2`, and the user moves the view back to `c1`
- **THEN** the next pass moves it to `origin/main` and says only `agentplot/flume: view moved to origin/main at <c2's first seven characters>`; and once the user moves it to `c0` again, the pass after names it left at `c0`

#### Scenario: Put at origin's tip by the user

- **WHEN** a pass named the view left on the user's branch, and the user then runs `git switch --detach origin/main` in the view
- **THEN** the next pass says nothing of the view; and once origin's `main` gains a commit, the pass after names the view left at the commit the user put it at, `1 commit behind origin/main`
