# Design

## Context

See proposal.md for why. A pool has two halves, built apart. This change is the template. The other half is in sluice, which starts the run and the sign machine and is the program inside them, and in timber, the same for the release machine. What passes between the halves is fixed: the names, the folders, the variables and the commands that the spec `aws-codebuild-pool` gives. Both read them as the spec has them, so a change to one of them is a change to three repositories.

The design rests on these claims:

- `one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project@a3e3b420ec17`: the three machines, and what each may do.
- `a-codebuild-pool-runs-with-nothing-of-github@fea9d7239645`: a computer hands the source to a run machine, which gets no credential of a forge.
- `a-confined-executor-is-started-with-names-alone@64f5ab7b5ac8`: a start gives names, and the machine reads the rest for itself.
- `no-build-of-a-codebuild-pool-reaches-a-drives-store@d617226aa51a`: what a build made comes back by the bucket, and the last move of each installation stays there.
- `a-pool-is-set-up-once-for-the-account@f444b49d8760`, `a-pool-names-the-setup-of-its-machines@6f5c735edc51` and `a-pools-type-decides-its-signers-type@37b660681d7e`.
- `a-check-never-reaches-a-credential-of-its-host@9a19d6c34b60`.

In this tree, `.config/timber.toml` declares two components, `flake` and `site`. `nix/tests/publish.nix` refuses a third, `check-component.sh` holds each file to the flake's paths or to `cliff.toml`'s `exclude_paths`, and `crates/boomdrive/tests/rules.rs` holds the gate's list word for word. sluice's older template (`c2fb3f6d2^` in its repository, `crates/sluice/src/profiles/codebuild/templates/stack.yml`) gives the shape of the bucket, the key and the roles. Its fleet, its rights to start a build and its read token have no place here.

## Goals / Non-Goals

**Goals:**

- Each limit of the pool is in the template's text, and a test here reads that text and asks it the question that AWS would ask.
- A team changes parameters and never a policy.
- The same file, by its digest, is checked here and deployed there.

**Non-Goals:**

- **The images' build, their publishing, and defaults for `RunImage` and `ToolsImage`** (`one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project`, point 6). See D9. This is a unit of its own, to stand in the plan before this change lands (`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`).
- **The run of the proof in a real account.** Operations runs each of the twelve points once in an account before a pool's first use there. It waits for an account that a person names, and is planned work. This change starts nothing in AWS.
- sluice's and timber's commands inside the builds, and `sluice pool check`: their own changes.
- A pool on another cloud, and a narrower split of rights between repositories of one pool. Repositories that don't trust one another take two pools.

## Decisions

### D1. The files

| File in `templates/aws-codebuild/` | What it is |
|---|---|
| `pool.yaml`, `run-machine.yaml` | the templates, the component's two outputs |
| `images/Dockerfile` | the recipe of the two images |
| `prove.ts` | the twelve points in a real account |
| `README.md` | how a team sets a pool up, changes it and takes it down |
| `moon.yml`, `package.json`, `bun.lock`, `tsconfig.json`, `biome.json`, `scripts/install.sh`, `test/` | the project |

Everything but the outputs is read at the version's tag. The templates write each intrinsic in its long form (`Fn::Sub`), so any reader of YAML reads them.

The project is in TypeScript on bun, as `site-address` is, with its packages from a cache that the shell fetches. bun reads YAML itself, so a test needs no parser from a registry.

- Not taken: the CDK or an Alchemy program that writes the template. A team includes a CloudFormation file, and a file that a program wrote is harder to judge than one that a person can read.
- Not taken: tests in shell with jq, as `examples` has. The tests are a reader of IAM policies, which needs types and functions.

### D2. The tests ask the policies' text

`test/pool.ts` fills in a template: it takes parameters, works out conditions and intrinsics, and gives the resources as AWS would make them, for the account `111122223333` in `us-west-2`. It fails on an intrinsic that it does not know, so a new one can't be passed over. `test/policy.ts` answers one question of the policies: may this role do this act on this thing with these values? It holds IAM's order: a denial anywhere wins, then an allowance is needed in the role's own policies or in the policy of the key, and a boundary narrows both. A condition operator that it does not know fails the test.

Each test names a role, an act and a thing, and expects allowed or refused. A test for each limit also breaks it in a copy of the template, and expects the change to be seen, so no test passes because the reader is blind.

This reader is ours, so it can be wrong where AWS is right. The twelve points of D8 close that gap, in a real account.

- Not taken: AWS's policy simulator. It is a call to AWS, which no check of the gate makes.
- Not taken: a stand-in of AWS in a container, such as LocalStack. It answers by its own reading of IAM, needs a daemon, and would make the gate slow.

### D3. Two checkers of templates

cfn-lint holds each template to CloudFormation's own schemas, and is the templates' type check. cfn-nag reads them for what is unsafe, such as a policy that is too wide. Each is a task of its own, `templates` and `security`, and each comes from the pinned nixpkgs, where both are in the public cache for each system of the shell. cfn-lint runs with no network, from the schemas in its package.

A rule of cfn-nag that does not fit stands at its resource in `Metadata`, with a reason. These are left out: names given by hand, which the contract asks for; `*` for `ecr:GetAuthorizationToken` and for the rights to a network interface, which AWS takes no narrower; the bucket's missing access log; the rotation of the two keys, which AWS does not do for a key that signs; a key of the team's own for each log group, for the secret and for the projects, which leave no artifact; and the length of three roles' policies, where each statement is one right.

- Not taken: checkov. It holds more rules, most of them of other clouds and tools, and its package pulls in far more.
- Not taken: cfn-guard. Its rules would be ours to write, and the tests of D2 already say them better.

### D4. The door

A door is one state, `arn:aws:states:::codebuild:startBuild`. Its parameters are `ProjectName` and `EnvironmentVariablesOverride`, each variable's `Value.$` the path of its key. A path that finds nothing fails the state before it calls CodeBuild. The state has no `Retry` and no `Catch`: a computer that sees a failed start decides what comes next, and sluice's half already reads a pool with no room as a run that could not start. The state does not wait for the build, since the computer asks CodeBuild itself. The build's ARN is in the output, at `Build.Arn`.

`LoggingConfiguration` is `OFF`, and no tracing is on.

- Not taken: a Lambda function as the door. It is code to keep, and it could be changed to pass more.
- Not taken: `StartBuild` for computers with conditions on each field, as sluice's older template had. AWS gives no condition for some fields.

### D5. The roles

Each role is taken by one service or by `StarterPrincipals`, and a service only for the thing of the pool that it serves (`aws:SourceArn`, `aws:SourceAccount`). The table says where a right comes from that is not plain.

| Right | How it is written |
|---|---|
| a build's own folder | `s3:PutObject` on `runs/${!codebuild:buildArn}/*`. A variable with no value matches nothing |
| the parts of a large file | `s3:PutObject` covers them. `s3:AbortMultipartUpload` stands on the same folder |
| a key | the key's own policy names the role. The role's policy allows the same on that key, so a boundary can narrow it |
| `kms:DescribeKey`, `kms:GetPublicKey` | the sign and the release role, on their own key, since each program checks what it signed; the starter role on both, since a computer checks each record with the public half and asks whether the key is enabled |
| the registry | the acts that push and pull need, on `repository/<RegistryRoot>/*` of the pool's own account and region, the slash in the pattern, so `acme` never reaches `acme-other` |
| the starter's executions | `states:StartExecution` on `<pool>-run-*`, `<pool>-sign` and `<pool>-release`, and `states:DescribeExecution` on their executions |
| the release role's limits | explicit denials, since `DeployPolicies` can allow anything: starts of the pool's builds and doors, changes of its projects, roles, keys, secret and bucket policy, and writes under `runs/` but its own, the last in the bucket's policy |

`<pool>-run-*` covers a run machine that comes later, so `run-machine.yaml` changes nothing of the pool. For the same reason a pool can't be named `acme-run` or `acme-run-b`: `acme`'s starter would reach its doors. `PoolName`'s pattern refuses the word `run` between dashes and at the end. This is narrower than the page that the two halves share, and neither half has to know it.

A role's name has 64 characters at most. `Runner` has 24 at most, so `<pool>-run-<runner>-door` fits.

- Not taken: the managed policies of AWS for CodeBuild and ECR. They allow far more than a machine needs.

### D6. The bucket, and what outlives the stack

The bucket's policy holds two denials for everyone: no TLS, and a write under `in/` or `runs/` where `s3:if-none-match` is absent and `s3:ObjectCreationOperation` is `true`. A write under `applied/` is held to nothing by the bucket, since the release program sends `If-Match` or `If-None-Match` itself.

A third denial is for the release role alone: it writes under `applied/` and its own folder of `runs/`, and nowhere else in the bucket. It stands here because the same denial in the role's own policy would refuse the role every other bucket, also one that a team deploys to.

What each machine may do alike, its own folder, its images and its network, stands in one policy beside the roles. So the template stays below the 51,200 bytes that CloudFormation takes in one call, and a test holds it there.

The bucket and both keys have `DeletionPolicy` and `UpdateReplacePolicy` `Retain`. Whoever makes the pool again under its name finds the bucket there, and AWS refuses to make it twice. `README.md` says what to do: import the bucket and the keys into the new stack, or take another name. The same holds for the secret's name, which AWS keeps for its recovery time.

- Not taken: a bucket for `applied/` apart from the other. The bucket's name is part of the contract, and one rule for each folder does the same.

### D7. Parameters beside those of the shared page

| Parameter | Why it is needed |
|---|---|
| `Vpc` | CodeBuild takes subnets and security groups only with the network that they are in |
| `ImageRepositoryArns` | a team's own image lies in its registry, and a role needs a right to fetch it. A right for the whole registry would let a check read every image and file there. None of the repositories may lie under `RegistryRoot`, for the same reason. CloudFormation has no way to compare the two, so the parameter's description says it, and `prove.ts` refuses such an image |
| `Runner`, in `run-machine.yaml` | the last part of the machine's name |

The sizes are `small`, `medium`, `large` and `2xlarge`, those that CodeBuild has for both processors. The sign machine is small and ends after 30 minutes. The release machine is medium.

### D8. The twelve points

`prove.ts` calls the `aws` program with a profile that the person names, which administers the account. It makes a pool of a name of its own, shows the points and takes the pool down. Operations runs it, each point once in an account before a pool's first use there, and it costs a few builds.

| Point | How it is shown |
|---|---|
| 1. each door starts its own project | starts each door; reads the build's project and variables. Then leaves each name out in turn, and finds no build |
| 2. more in the input changes nothing | adds an image, a command, a role and a variable; compares the build with the project |
| 3. a computer's `StartBuild` is refused | asks for it as the starter role |
| 4. a build writes under its own ARN alone | a build with the run project's role writes to its folder and to another's |
| 5. a second write is refused | the same build writes one name twice, and the computer one name under `in/` twice |
| 6. odd characters stay text | names with a quote, a semicolon, a `$( )` and a leading dash; reads the build's variables back |
| 7. a file of more than one part | uploads one in parts under the condition, then a second time |
| 8. a run reads by the signed address alone | the build reads its source by the address, then asks for the same file and a list with its role |
| 9. keys and the secret | each role asks for each key and the secret |
| 10. a run of 200 checks with names of 128 characters | hands over such a run, starts both doors, and reads the signed result |
| 11. two deploys at once, and an old chain | starts two for one installation, then an older chain, also with the address spelled another way |
| 12. up, update, down | makes the stack, updates it to `--next-image`, removes it, and finds `applied/` and both keys there |

Points 4, 5 and 7 to 9 need a build that tries what the pool's programs never do. The script starts it as an administrator, with the project's own role and with other commands on AWS's own image. That is the right that no starter has, and the point is what the role may do. Point 6 shows the text as far as the build's variables. That the program takes it as text is for sluice's and timber's own tests, which each hold to it.

Points 10 and 11 need images with sluice and timber in them and a repository that lets the pool in, by `--run-image`, `--tools-image`, `--repository`, `--installation` and `--branch`. The branch is the one whose policy declares the installation, `main` where none is given, and an apply's start names both. With no repository or installation, they read `not shown` with what they lack. `--only` runs some points alone, such as those that an earlier run left not shown.

The two points also need `--registry-root`, `--app-id` and `--app-key`, since the sign machine reads the repository as the App and pushes to the registry. Point 11 needs `--records` and `--older-records`: the records of the channel's chain, and the same without its last move. Only timber's store has them. `--pool` fixes the pool's name, so a repository can name it before the run. The new keys are known only once the pool stands, so the script says what the repository's policy has to name, and waits up to `--wait` minutes for the default branch to name it. A policy that never does reads `not shown`. `--system` takes the other processor.

Point 11 also applies the newest move once more after the older chain was refused. So the refusal is of the chain's age, and not of a fault of the pool. Where the two deploys did not run at one time, the point reads `not shown`.

A refusal counts only by AWS's own code for it: `AccessDenied` for a right and `PreconditionFailed` for the file's condition. The script's exits are 0 for all shown, 1 for a point that failed, 2 for a wrong command line or another account, and 3 for a point not shown.

The tests give the script a stand-in for `aws` that knows each call by its arguments. It answers each right by the readers of D2, on the template itself. They hold the order, the refusals, the cleaning up and the exits. They show nothing of AWS.

### D9. The images

`images/Dockerfile` has two targets on AWS's own CodeBuild base, named by digest for each processor: `run` with git and sluice, `tools` with timber too. The versions and the SHA-256 of sluice's and timber's archives are arguments with no default, checked before an archive is unpacked. A team adds its deploy tools in an image that starts from `tools`.

`RunImage` and `ToolsImage` have no default, so whoever makes a pool names both. Images that Boomdrive publishes become the defaults later. There is none to name now:

- the set pins sluice v0.146.3 and timber v0.24.4, which have no `--codebuild` command. Both changes are being built;
- no claim names the public registry that the images would lie in. That registry publishes in the person's name and holds a credential, so it is the person's to choose;
- an image's digest is known only once it is published, so a default comes in a later commit in any case.

A default that names an image without the commands would make a pool whose every build fails. A parameter that asks says so before anything is made. The later unit builds the images from this recipe, publishes them, and sets the defaults, and a pool made before keeps the images that it names.

No check here builds an image, since the gate has no container daemon. The tests read the recipe's text. That it builds is shown by the later unit.

- Not taken: an image built by Nix. sluice's setup `nix` installs into `/nix` of the machine, which such an image fills already, and an image on AWS's own base starts soonest.

### D10. A component of its own

The template is the component `aws-codebuild`, beside `flake` and `site`, tagged `aws-codebuild-v<version>`. Its paths are the project's folder, `cliff.toml` leaves `templates/` out, and `check-component.sh` needs no new rule. A version's notes hold git-cliff's groups alone: `cliff.toml`'s body gives `Moving a host` and `Tools` only where there is no version or it opens with `v`, the flake's prefix, so the site's notes end with their groups too, and the flake's notes keep their bytes.

A deploy tool takes the file at the version's tag, or from the drive's registry by its digest. Both are the same bytes, since the output tasks copy the tree's files. There is no GitHub release of it: GitHub marks one release of a repository as the latest, and that is the flake's.

`[acceptance]` is the policy's, one for every component. So a version of any counts on the verdicts of all five output tasks.

- Not taken: the template as two more outputs of the flake. Each release of the set would then be a new version of the pool, with nothing changed in it.

### D11. The gate while the flake's files are off

Each branch requires the site's file, `site:archive`, from the pool on GitHub. It does not require the flake's two, off since 28 December 2026 until a sluice that gives the plugins' new address runs in GitHub's jobs. The template's two output tasks stand beside the flake's two: in `[place]` and `systems_for` always, and in each branch's `require` where the flake's stand, in force or as comments. So this change asks GitHub for no build that the settings turned off, and one edit brings all four back.

The rules test follows the settings: each branch requires the layers, the flake's lists and the site's file, and all four output tasks of the flake and the template or none, and each branch the same. It passes before and after the four come back, and still refuses a branch that requires one file's task without the others.

While they are off, no version of any component is published, since `[acceptance]` wants verdicts that nobody makes. That holds for the flake and the site already.

- Not taken: the template's tasks on the hosts. Its version would then count on a signer that the flake's does not, for as long as the four are off.

## Risks / Trade-offs

- [AWS's documentation does not say that `codebuild:buildArn` is set on a call to S3] → A smaller stack showed it once, for arm64. With no value every write is refused, so the pool fails closed. Point 4, like each of the twelve, is shown in each account before a pool's first use there.
- [The tests' reader of policies differs from AWS] → It fails on what it does not know, and the twelve points ask AWS itself.
- [Nothing here ran in AWS] → The script says for each point whether it was shown. Until it ran, the template counts as unproven, and `README.md` says so.
- [An administrator of the account can start a build past the door, or change a key's policy] → No template can stop that. `README.md` says to keep the pool where the computers work by a role that administers nothing.
- [A policy in `DeployPolicies` reaches the pool by a way that the denials don't name, such as a new act of AWS] → The keys' policies still let one role sign, and the README asks for narrow deploy policies.
- [A name is taken after the stack is removed] → By design, D6.

## Migration Plan

No pool of this template stands, so nothing moves. The change lands on the bolt with the rest of the family's work. To go back, the component's table and its tasks are taken out, and a version that is published stays as it is.

