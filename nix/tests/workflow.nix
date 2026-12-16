# The cases over the workflow that fills the family's cache
# (the-set-reaches-a-host-from-the-familys-cache):
# .github/workflows/cache.yml read line by line, as yamlfmt lays it out,
# beside the flake's packages and nixConfig, each job by its own lines
# and steps, the one secret its callers pass, and the boot's job
# (the-boot-starts-a-place-before-a-set-reaches-a-box). GitHub runs it;
# the gate holds what it says.
t:
let
  inherit (t) lib;
  inherit (lib)
    concatMap
    elemAt
    head
    length
    ;
  inherit (lib.lists) findFirstIndex;

  text = builtins.readFile ../../.github/workflows/cache.yml;
  lines = lib.splitString "\n" text;

  # The first capture of `re` on each line that matches it.
  captures =
    re: from:
    concatMap (l: lib.optional (builtins.match re l != null) (head (builtins.match re l))) from;
  has = re: from: lib.any (l: builtins.match re l != null) from;

  # The lines of the top-level block `key`, after its own line, less the
  # empty ones.
  blockOf =
    key:
    let
      at = findFirstIndex (l: l == "${key}:") null lines;
      after = lib.drop (at + 1) lines;
      end = findFirstIndex (l: l != "" && builtins.match " .*" l == null) (length after) after;
    in
    if at == null then [ ] else builtins.filter (l: l != "") (lib.take end after);
  # The items of the list under `key`, at `indent`, in `from`.
  itemsOf =
    indent: key: from:
    let
      at = findFirstIndex (l: l == "${indent}${key}:") null from;
      after = lib.drop (at + 1) from;
      end = findFirstIndex (l: builtins.match "${indent}  - .*" l == null) (length after) after;
    in
    if at == null then
      [ ]
    else
      map (l: lib.removeSuffix "'" (lib.removePrefix "'" (lib.removePrefix "${indent}  - " l))) (
        lib.take end after
      );

  on = blockOf "on";
  jobs = blockOf "jobs";

  # The lines under the line `<indent><key>:` of `from`, each
  # indented deeper than it.
  underIn =
    indent: key: from:
    let
      at = findFirstIndex (l: l == "${indent}${key}:") null from;
      after = lib.drop (at + 1) from;
      end = findFirstIndex (l: builtins.match "${indent}  .*" l == null) (length after) after;
    in
    if at == null then [ ] else lib.take end after;
  # workflow_call's lines, and those of its inputs and its secrets.
  called = underIn "  " "workflow_call" on;
  calledInputs = underIn "    " "inputs" called;
  calledSecrets = underIn "    " "secrets" called;

  # The lines of the job `name`, after its own line, up to the next line
  # of the jobs' indent, a job's or a comment's.
  jobOf =
    name:
    let
      at = findFirstIndex (l: l == "  ${name}:") null jobs;
      after = lib.drop (at + 1) jobs;
      end = findFirstIndex (l: builtins.match "  [^ ].*" l != null) (length after) after;
    in
    if at == null then [ ] else lib.take end after;
  buildJob = jobOf "build";
  bootJob = jobOf "boot";

  # The steps of the job whose lines are `job`, each its lines, in order.
  stepsOf =
    job:
    let
      at = findFirstIndex (l: l == "    steps:") null job;
      split =
        acc: l:
        if lib.hasPrefix "      - " l then
          acc ++ [ [ l ] ]
        else if acc == [ ] then
          acc
        else
          lib.init acc ++ [ (lib.last acc ++ [ l ]) ];
    in
    if at == null then [ ] else builtins.foldl' split [ ] (lib.drop (at + 1) job);
  # The index of the first of `steps` with a line matching `re`, or null.
  stepAtIn = steps: re: findFirstIndex (has re) null steps;
  # The lines of the step of `steps` at `i`, none where there is no such
  # step.
  stepOfIn = steps: i: if i == null then [ ] else elemAt steps i;
  # The indices of every one of `steps` with a line matching `re`.
  stepsAtIn =
    steps: re: builtins.filter (i: has re (stepOfIn steps i)) (lib.range 0 (length steps - 1));

  # The build's steps, which its cases read.
  steps = stepsOf buildJob;
  stepAt = stepAtIn steps;
  stepOf = stepOfIn steps;
  stepsAt = stepsAtIn steps;
  before =
    a: b: what:
    t.expect (a != null && b != null && a < b) what;

  # The family's cache, by nixConfig's one substituter.
  cache = head (
    builtins.match "https://([a-z0-9-]+)\\.cachix\\.org" (head t.flake.nixConfig.extra-substituters)
  );

  # Each system's hosted runner, and the matrix's systems, each with the
  # runner on the line after it.
  runners = {
    x86_64-linux = "ubuntu-24.04";
    aarch64-linux = "ubuntu-24.04-arm";
    aarch64-darwin = "macos-15";
  };
  given = builtins.attrNames t.outputs.packages;

  # The packages each system's job builds and pushes.
  pushed = [
    "boomdrive"
    "boomdrive-launcher"
    "boomdrive-claude-plugins"
    "flume"
    "sluice"
    "herdr"
    "rex"
    "ghostty"
    "worktrunk"
    "timber"
    "millpond"
    "boom"
    "boom-claude-plugin"
    "headwater"
    "headwater-boomdrive-plugin"
    "rollway"
    "rollway-boomdrive-plugin"
    "secretspec"
    "herdr-plugins"
    "flume-herdr-plugin"
    "sluice-herdr-plugin"
    "timber-herdr-plugin"
  ];
  systemLine = " *- system: ([^ ]+)";
  matrix = builtins.listToAttrs (
    concatMap (
      i:
      let
        system = builtins.match systemLine (elemAt buildJob i);
        runner = builtins.match " *runner: ([^ ]+)" (elemAt buildJob (i + 1));
      in
      lib.optional (system != null) {
        name = head system;
        value = if runner == null then null else head runner;
      }
    ) (lib.range 0 (length buildJob - 2))
  );
  systemsNamed = captures systemLine buildJob;

  # The x64 image's trees that no package's build uses, each a line of
  # the step's `rm -rf`, so the build has room.
  freed = [
    "/usr/local/lib/android"
    "/usr/share/dotnet"
    "/opt/ghc"
    "/usr/local/.ghcup"
    "/usr/share/swift"
    "\"$HOME/.cargo\""
    "\"$HOME/.rustup\""
    "/opt/hostedtoolcache"
  ];
  free = stepAt " *sudo rm -rf .*";
  # The step's script, its lines after `run: |`.
  freeScript =
    let
      lines' = stepOf free;
      at = findFirstIndex (l: builtins.match " *run: \\|" l != null) null lines';
    in
    if at == null then [ ] else lib.drop (at + 1) lines';
  nixInstall = stepAt " *(- )?uses: cachix/install-nix-action@.*";

  build = stepAt " *nix build .*";
  push = stepAt " *run: cachix push .*";
  serviceAccountCheck = stepAt ".*::error::OP_SERVICE_ACCOUNT_TOKEN .*";
  load = stepAt " *(- )?uses: 1password/load-secrets-action@.*";
  tokenCheck = stepAt ".*::error::CACHIX_AUTH_TOKEN .*";
  cachix = stepAt " *(- )?uses: cachix/cachix-action@.*";

  serviceAccountToken = ".*\\$\\{\\{ secrets\\.OP_SERVICE_ACCOUNT_TOKEN }}.*";
  cacheToken = ".*\\$\\{\\{ steps\\.cachix-token\\.outputs\\.CACHIX_AUTH_TOKEN }}.*";

  # The boot's steps.
  bootSteps = stepsOf bootJob;
  bootStepAt = stepAtIn bootSteps;
  bootStepOf = stepOfIn bootSteps;
  bootInstall = bootStepAt " *(- )?uses: cachix/install-nix-action@.*";
  bootCachix = bootStepAt " *(- )?uses: cachix/cachix-action@.*";
  boots = bootStepAt " *run: nix build --no-link --print-build-logs \\.#checks\\.aarch64-linux\\.boot";
  # Every secret the boot's lines name, and every system, each where it
  # stands in its line.
  bootSecrets = captures ".*\\$\\{\\{ secrets\\.([A-Za-z_]+) }}.*" bootJob;
  bootSystems = concatMap (
    l: map head (builtins.filter builtins.isList (builtins.split "([a-z0-9_]+-(linux|darwin))" l))
  ) bootJob;
in
{
  "Each system has its job" =
    t.expect (
      captures "  ([a-z_-]+):.*" jobs == [
        "build"
        "boot"
      ]
    ) "the workflow's jobs are ${toString (captures "  ([a-z_-]+):.*" jobs)}, not build and boot"
    ++ t.expect (has "    runs-on: \\$\\{\\{ matrix\\.runner }}" buildJob) "the job build runs on no matrix.runner"
    ++ t.expect (
      systemsNamed == lib.unique systemsNamed
    ) "the workflow names a system twice: ${toString systemsNamed}"
    ++
      t.expect (builtins.attrNames matrix == given)
        "the workflow's systems are ${toString (builtins.attrNames matrix)}, not the flake's ${toString given}"
    ++ concatMap (
      system:
      t.expect ((matrix.${system} or null) == runners.${system})
        "${system} runs on ${toString (matrix.${system} or "no runner")}, not ${runners.${system}}"
    ) (builtins.filter (s: runners ? ${s}) given);

  # The x86_64-linux job's first step frees its runner's disk before Nix
  # is installed; no other system's job runs it.
  "The x86_64-linux job has room" =
    t.expect (free == 0) "the job's first step removes nothing"
    ++ before free nixInstall "the runner's disk is not freed before Nix is installed"
    ++ t.expect (has " *if: matrix\\.system == 'x86_64-linux'" (stepOf free)) "the step that frees the disk runs on a system other than x86_64-linux alone"
    ++ t.expect (
      stepsAt " *if: .*" == [ free ]
    ) "steps ${toString (stepsAt " *if: .*")} have a condition, not the step that frees the disk alone"
    ++ concatMap (
      tree:
      t.expect (has " *${lib.escapeRegex tree}( \\\\)?" (stepOf free)) "the step does not remove ${tree}"
    ) freed
    ++ t.expect (
      freeScript != [ ]
      && head freeScript == "          df -h /"
      && lib.last freeScript == "          df -h /"
    ) "the step does not say the free space of / before and after";

  # The cache is built once for each release, from its tag, called by the
  # workflow publish: no push runs it, a branch's, main's among them, or a
  # tag's, so a release never waits behind a second build of the same
  # commit.
  "A branch's push" =
    t.expect (!has "  push:.*" on) "the workflow runs on a push"
    ++
      t.expect
        (
          captures "  ([a-z_]+):.*" on == [
            "workflow_call"
            "workflow_dispatch"
          ]
        )
        "the workflow runs on ${toString (captures "  ([a-z_]+):.*" on)}, not workflow_call and workflow_dispatch";

  # The workflow publish calls it with the release's tag, its one input,
  # and each job checks out that tag, or the dispatched ref where none is
  # given; one run for each at a time.
  "A tag's push" =
    t.expect (captures "      ([A-Za-z_-]+):.*" calledInputs == [ "tag" ])
      "workflow_call's inputs are ${toString (captures "      ([A-Za-z_-]+):.*" calledInputs)}, not tag alone"
    ++ t.expect (
      captures "        (required|type): (.*)" calledInputs == [
        "required"
        "type"
      ]
      && has "        required: true" calledInputs
      && has "        type: string" calledInputs
    ) "the input tag is not a required string"
    ++ lib.concatMap (
      name:
      let
        job = jobOf name;
        checkout = findFirstIndex (has " *(- )?uses: actions/checkout@.*") null (stepsOf job);
      in
      t.expect (
        checkout != null
        && has " *ref: \\$\\{\\{ inputs\\.tag \\|\\| github\\.ref }}" (elemAt (stepsOf job) checkout)
      ) "the job ${name}'s checkout does not take ref: \${{ inputs.tag || github.ref }}"
    ) (captures "  ([a-z_-]+):.*" jobs)
    ++ t.expect (has "  group: cache-\\$\\{\\{ inputs\\.tag \\|\\| github\\.ref }}" (blockOf "concurrency")) "the workflow's concurrency group is not cache-\${{ inputs.tag || github.ref }}";

  # Each system's job builds every package the flake gives for it, the
  # runner's and its tools' among them.
  "The runner is pushed with its tools" =
    lib.concatMap (
      system:
      lib.concatMap (
        name:
        t.expect (
          t.outputs.packages.${system} ? ${name}
        ) "packages.${system} gives no ${name} for its job to build"
      ) pushed
    ) t.systems
    ++ t.expect (has " *names=\\$\\(nix eval --json \"\\.#packages\\.\\$SYSTEM\" --apply builtins\\.attrNames .*" (stepOf build)) "the build names no package of nix eval's packages.$SYSTEM"
    ++ t.expect (has " *nix build --no-link --print-out-paths .*>\"\\$RUNNER_TEMP/paths\"" (stepOf build)) "the build writes no store paths to $RUNNER_TEMP/paths"
    ++ t.expect (push == length steps - 1) "the push is not the job's last step"
    ++ t.expect (has " *run: cachix push ${cache} <\"\\$RUNNER_TEMP/paths\"" (stepOf push)) "the push is not of the built paths to ${cache}"
    ++ t.expect (
      captures ".*cachix push ([^ ]+).*" lines == [ cache ]
      && captures " *name: ([a-z0-9-]+)" (stepOf cachix) == [ cache ]
      && lib.all (c: c == cache) (captures ".*[^a-z0-9-]([a-z0-9-]+)\\.cachix\\.org.*" lines)
    ) "the workflow names a cache other than nixConfig's ${cache}";

  "A package that does not build" =
    t.expect (has "      fail-fast: false" buildJob) "the job's strategy names no fail-fast: false"
    ++ before build push "the push is not after the build"
    ++ t.expect (has " *skipPush: true" (stepOf cachix)) "cachix-action names no skipPush: true"
    ++ t.expect (!has " *continue-on-error:.*" lines) "a step continues on error"
    ++ t.expect (
      blockOf "defaults" == [
        "  run:"
        "    shell: bash"
      ]
    ) "the run steps' shell is not bash, which fails a pipe";

  # A called workflow gets no secret that its caller does not pass, the
  # environment cachix's among them: workflow_call declares the service
  # account's token, and no other secret, and requires it, so a caller that
  # does not pass it fails before any job runs. Called or run by hand, the
  # job build takes the token's value from the environment it names.
  "The token is the call's one secret" =
    t.expect
      (
        captures "    ([a-z_-]+):.*" called == [
          "inputs"
          "secrets"
        ]
      )
      "workflow_call's keys are ${toString (captures "    ([a-z_-]+):.*" called)}, not inputs and secrets"
    ++
      t.expect (captures "      ([A-Za-z_-]+):.*" calledSecrets == [ "OP_SERVICE_ACCOUNT_TOKEN" ])
        "workflow_call's secrets are ${toString (captures "      ([A-Za-z_-]+):.*" calledSecrets)}, not OP_SERVICE_ACCOUNT_TOKEN alone"
    ++ t.expect (
      captures "        (required|type): (.*)" calledSecrets == [ "required" ]
      && has "        required: true" calledSecrets
    ) "workflow_call does not require the secret OP_SERVICE_ACCOUNT_TOKEN"
    ++ t.expect (has "    environment: cachix" buildJob) "the job build names no environment: cachix";

  "No service account token" =
    t.expect (has "    environment: cachix" buildJob) "the job names no environment: cachix"
    ++ before serviceAccountCheck load "the service account's token is not checked before it is used"
    ++ before serviceAccountCheck build "the service account's token is not checked before the build"
    ++
      t.expect
        (
          stepsAt serviceAccountToken == [
            serviceAccountCheck
            load
          ]
        )
        "OP_SERVICE_ACCOUNT_TOKEN is given to steps ${toString (stepsAt serviceAccountToken)}, not the check and the load alone"
    ++ t.expect (has " *exit 1" (stepOf serviceAccountCheck)) "the service account's check does not exit 1"
    ++ t.expect (!has serviceAccountToken bootJob) "the boot is given OP_SERVICE_ACCOUNT_TOKEN";

  "No token" =
    t.expect (has " *id: cachix-token" (stepOf load)) "the load is not the step cachix-token"
    ++ t.expect (has " *CACHIX_AUTH_TOKEN: op://GitHub-Actions/CACHIX_AUTH_TOKEN/credential" (stepOf load)) "the load reads no op://GitHub-Actions/CACHIX_AUTH_TOKEN/credential"
    ++ t.expect (length (captures ".*(op://).*" lines) == 1) "the workflow names op:// more than once"
    ++ before load tokenCheck "the cache's token is not checked after it is loaded"
    ++ before tokenCheck cachix "the cache's token is not checked before cachix is set up"
    ++ before tokenCheck build "the cache's token is not checked before the build"
    ++
      t.expect
        (
          stepsAt cacheToken == [
            tokenCheck
            cachix
            push
          ]
        )
        "CACHIX_AUTH_TOKEN is given to steps ${toString (stepsAt cacheToken)}, not the check, cachix and the push alone"
    ++ t.expect (has " *exit 1" (stepOf tokenCheck)) "the cache token's check does not exit 1"
    ++ t.expect (
      !has ".*echo.*\\$\\{?(OP_SERVICE_ACCOUNT_TOKEN|CACHIX_AUTH_TOKEN).*" lines
    ) "a step echoes a token"
    ++ t.expect (!has ".*CACHIX_AUTH_TOKEN.*" bootJob) "the boot is given CACHIX_AUTH_TOKEN";

  # The boot's job: the boot at every run, on its own, setting up the
  # family's cache to read alone, and building the flake's boot with its
  # log.
  "The boot's job" =
    t.expect (bootJob != [ ]) "the workflow has no job boot"
    ++ t.expect (has "    name: boot \\(aarch64-linux\\)" bootJob) "the job boot is not named boot (aarch64-linux)"
    ++ t.expect (has "    runs-on: ubuntu-24.04-arm" bootJob) "the job boot does not run on ubuntu-24.04-arm"
    ++ t.expect (!has " *needs:.*" bootJob) "the job boot waits on another job"
    ++ t.expect (!has " *if:.*" bootJob) "the job boot, or a step of it, has a condition"
    ++ t.expect (!has " *(strategy|matrix):.*" bootJob) "the job boot has a matrix"
    ++
      before bootInstall bootCachix
        "the boot does not install Nix before it sets up the family's cache"
    ++ t.expect (
      captures " *name: ([a-z0-9-]+)" (bootStepOf bootCachix) == [ cache ]
    ) "the boot's cachix-action does not name nixConfig's ${cache}"
    ++ t.expect (has " *skipPush: true" (bootStepOf bootCachix)) "the boot's cachix-action names no skipPush: true"
    ++
      before bootCachix boots
        "the boot does not build .#checks.aarch64-linux.boot after it sets up the family's cache"
    ++ t.expect (
      boots == length bootSteps - 1
    ) "the boot's last step is not nix build --no-link --print-build-logs .#checks.aarch64-linux.boot";

  # No machine's deployer reads the boot's check, and no job waits on it:
  # each machine takes the version its channel names
  # (`the-persons-machines-take-beta-and-other-peoples-take-stable`).
  "Nothing waits on the boot" =
    let
      namesBoot = value: builtins.match ".*(^|[^A-Za-z0-9_-])boot([^A-Za-z0-9_-]|$).*" value != null;
      # Each job's `needs`, in its one-line form or as the items of its
      # list.
      needs = concatMap (
        name:
        let
          job = jobOf name;
        in
        captures " *needs: *(.+)" job ++ itemsOf "    " "needs" job
      ) (captures "  ([a-z_-]+):.*" jobs);
      waiting = builtins.filter namesBoot needs;
    in
    t.expect (waiting == [ ]) "a job waits on the boot: needs ${toString waiting}"
    ++ t.expect (!has " *outputs:.*" bootJob) "the job boot gives outputs";

  "No token for the boot" =
    t.expect (!has " *environment:.*" bootJob) "the job boot names an environment"
    ++ t.expect (
      bootSecrets == [ "GITHUB_TOKEN" ]
      && stepsAtIn bootSteps ".*\\$\\{\\{ secrets\\..*" == [ bootInstall ]
    ) "the job boot names secrets ${toString bootSecrets}, not install-nix-action's GITHUB_TOKEN alone"
    ++ t.expect (!has ".*CACHIX_AUTH_TOKEN.*" bootJob) "the job boot names CACHIX_AUTH_TOKEN"
    ++ t.expect (!has " *authToken:.*" bootJob) "the job boot gives cachix-action a token"
    ++ t.expect (!has ".*op://.*" bootJob) "the job boot names op://"
    ++ t.expect (!has ".*cachix push.*" bootJob) "the job boot pushes to the cache";

  "The boot never on x86_64-linux" =
    t.expect (
      bootSystems != [ ] && lib.all (system: system == "aarch64-linux") bootSystems
    ) "the job boot names the systems ${toString bootSystems}, not aarch64-linux alone"
    ++
      t.expect (captures " *runs-on: (.*)" bootJob == [ "ubuntu-24.04-arm" ])
        "the job boot runs on ${toString (captures " *runs-on: (.*)" bootJob)}, not ubuntu-24.04-arm alone";

  "Each action pinned by its commit" =
    let
      uses = captures " *-? *uses: (.*)" lines;
      pinned = builtins.filter (u: builtins.match "[^@]+@[0-9a-f]{40} # v[0-9.]+" u == null) uses;
    in
    t.expect (uses != [ ]) "the workflow uses no action"
    ++ t.expect (pinned == [ ]) "an action is not pinned by its commit with its tag: ${toString pinned}"
    ++ t.expect (has "  contents: read" (blockOf "permissions")) "the workflow's permissions are not contents: read"
    ++ t.expect (has "  cancel-in-progress: false" (blockOf "concurrency")) "the workflow cancels a run in flight";
}
