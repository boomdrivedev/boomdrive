# The cases on how timber's publish versions the flake
# (`boomdrives-version-is-git-cliffs-from-its-conventional-commits`).
# First, the flake's timber policy, .config/timber.toml, read as TOML,
# holds what the spec releases says of the component `flake` and of
# `aws-codebuild`, the pool's template, their outputs, the bump and the signer
# whose provenance a version counts on
# (`timber-signs-in-a-ci-job-by-its-workflow-identity`),
# and that it declares no component beside them but the site's, `site`, which
# it holds to the spec site (`a-site-is-a-component-that-timber-publishes-and-applies`),
# the policy library among those it does not
# (`the-policy-library-is-the-core-plugin-boomdrive-in-a-repository-of-its-own`).
# One function,
# `findings`, gives a line for each break of those requirements, each
# naming its table or key, as channels.nix's does; the cases run it on the
# tree's policy and on copies that each case changes. timber reads the
# policy only at a landed revision
# (`the-policy-is-read-from-a-landed-revision`), so a case reads the
# worktree's file itself. Then the workflow `timber`,
# .github/workflows/timber.yml, read line by line as it is laid out: its one
# job is one step, timber's own action, at each push of main and at each
# dispatch of the cloud
# (`every-merge-and-each-deploy-runs-one-timber-workflow`). Then the run job
# of .github/workflows/sluice.yml, which pushes the files that the gate's
# output tasks built to timber's store; where each task runs is the boomdrive
# crate's rules test's (crates/boomdrive/tests/rules.rs). GitHub runs
# both workflows; the gate holds what they say. Last, moon.yml,
# nix/moon.yml, templates/aws-codebuild/moon.yml and .gitignore, read line by line as they are laid out: the
# moon task that makes each output, and dist/, where each writes, which git
# ignores.
t:
let
  inherit (t) lib;

  policy = builtins.fromTOML (builtins.readFile ../../.config/timber.toml);

  # Whether `line` names `word`, standing on its own: a word's letters,
  # digits, `_` and `-` never run on into it.
  names =
    word: line:
    builtins.match ".*(^|[^A-Za-z0-9_-])${lib.escapeRegex word}([^A-Za-z0-9_-]|$).*" line != null;

  # The signer `main`, the workflow identity of timber.yml on main, the
  # signer `forge`, the pool's, and what a version counts on: a provenance
  # that main signed, and a verdict of each output's task that forge signed.
  main = {
    workflow = "https://github.com/boomdrivedev/boomdrive/.github/workflows/timber.yml@refs/heads/main";
    kinds = [
      "promotion"
      "provenance"
    ];
  };
  forge = {
    workflow = "https://github.com/boomdrivedev/boomdrive/.github/workflows/sluice.yml@refs/heads/main";
    kinds = [ "verdict" ];
    checks = lib.concatMap (component: lib.attrValues component.tasks) [
      components.flake
      components.aws-codebuild
      components.site
    ];
  };
  acceptance = [
    {
      kind = "provenance";
      signers = [ "main" ];
    }
  ]
  ++ map (check: {
    kind = "verdict";
    inherit check;
    signers = [ "forge" ];
  }) forge.checks;

  # The three components: the tag's prefix of each, its outputs, each a file of
  # its own bytes, with the moon task that makes it, and the paths of the
  # template and the site. check-component.sh holds the flake's.
  components = {
    flake = {
      prefix = "v";
      tasks = {
        "install.sh" = "root:release-install";
        "versions.json" = "nix:release-versions";
      };
    };
    aws-codebuild = {
      prefix = "aws-codebuild-v";
      paths = [ "templates/aws-codebuild/**" ];
      tasks = {
        "pool.yaml" = "aws-codebuild:release-pool";
        "run-machine.yaml" = "aws-codebuild:release-run-machine";
      };
    };
    site = {
      prefix = "site-v";
      paths = [
        "site/**"
        ".prototools"
        "devenv.lock"
      ];
      tasks."boomdrive-site.tar.gz" = "site:archive";
    };
  };
  tasks = lib.concatMapAttrs (_: component: component.tasks) components;

  # A line for each break of the component `name` of `policy`: its keys, its
  # outputs, its prefix, its paths, and each output's projection and task.
  componentFindings =
    policy: name:
    let
      json = builtins.toJSON;
      wanted = components.${name};
      outputs = lib.attrNames wanted.tasks;
      declared = builtins.filter (component: (component.name or null) == name) (policy.component or [ ]);
      component = builtins.head declared;
      projections = component.projections or { };
      built = policy.build.outputs or { };
    in
    if declared == [ ] then
      [ "[[component]] ${name} is not declared: the policy names no component ${name}" ]
    else
      t.expect (
        builtins.length declared == 1
      ) "[[component]] ${name} is declared ${toString (builtins.length declared)} times, not once"
      ++ lib.concatMap (
        key:
        t.expect (builtins.elem key [
          "name"
          "outputs"
          "paths"
          "prefix"
          "projections"
        ]) "[[component]] ${name} gives the key ${key}, which no component here has"
      ) (lib.attrNames component)
      ++
        t.expect ((component.outputs or null) == outputs)
          "[[component]] ${name} gives outputs ${
            json (component.outputs or null)
          }, not ${lib.concatStringsSep " and " outputs}"
      ++
        t.expect ((component.prefix or null) == wanted.prefix)
          "[[component]] ${name} gives the prefix ${json (component.prefix or null)}, not ${wanted.prefix}"
      ++
        t.expect (!(wanted ? paths) || (component.paths or null) == wanted.paths)
          "[[component]] ${name} gives the paths ${json (component.paths or null)}, not ${json (wanted.paths or null)}"
      ++ lib.concatMap (
        output:
        t.expect ((projections.${output} or null) == "file")
          "[[component]] ${name} packs ${output} by the projection ${
            json (projections.${output} or null)
          }, not file"
        ++ (
          if built ? ${output} then
            t.expect (built.${output} == { task = wanted.tasks.${output}; })
              "build.outputs.\"${output}\" is ${json built.${output}}, not the task ${wanted.tasks.${output}} alone"
          else
            [
              "build.outputs.\"${output}\" is not declared: no task makes ${output}, which ${wanted.tasks.${output}} makes"
            ]
        )
      ) outputs
      ++ lib.concatMap (
        output:
        t.expect (builtins.elem output outputs) "[[component]] ${name} packs by a projection ${output}, which is no output of it"
      ) (builtins.attrNames projections);

  # A line for each break of the releases requirements `The flake is one
  # component of timber's policy`, `The pool's template is a component of its
  # own`, `Each output of the flake is a file that its moon task makes`,
  # `timber's policy keeps the flake's bump` and `A version of the flake counts
  # on main's provenance and the pool's verdicts` in `policy`.
  findings =
    policy:
    let
      version = policy.version or { };
      signer = policy.signers.main or null;
      json = builtins.toJSON;
    in
    # The flake, the pool's template and the site, and no other.
    lib.concatMap (componentFindings policy) (lib.attrNames components)
    ++ lib.concatMap (
      component:
      let
        name = toString (component.name or "with no name");
      in
      t.expect (
        components ? ${name}
      ) "[[component]] ${name} is a component beside flake, aws-codebuild and site"
    ) (policy.component or [ ])
    ++ lib.concatMap (
      name:
      t.expect (
        tasks ? ${name}
      ) "build.outputs.\"${name}\" names a task for ${name}, which is no output of a component"
    ) (builtins.attrNames (policy.build.outputs or { }))
    # Its bump, the one cliff.toml's [bump] gave.
    ++
      t.expect ((version.features_always_bump_minor or null) == true)
        "version.features_always_bump_minor is ${
          json (version.features_always_bump_minor or null)
        }, not true: a feature does not bump the minor version"
    ++
      t.expect ((version.breaking_always_bump_major or null) == false)
        "version.breaking_always_bump_major is ${
          json (version.breaking_always_bump_major or null)
        }, not false: a breaking change makes 1.0.0"
    # main's provenance.
    ++ (
      if signer == null then
        [ "signers.main is not declared: no workflow signs the flake's provenance" ]
      else
        t.expect (
          (signer.workflow or null) == main.workflow
        ) "signers.main is the workflow ${json (signer.workflow or null)}, not ${main.workflow}"
        ++ t.expect (
          lib.sort lib.lessThan (signer.kinds or [ ]) == main.kinds
        ) "signers.main may sign ${json (signer.kinds or null)}, not provenance and promotion alone"
        ++
          t.expect
            (
              lib.attrNames (
                removeAttrs signer [
                  "workflow"
                  "kinds"
                ]
              ) == [ ]
            )
            "signers.main is also named by ${
              json (
                lib.attrNames (
                  removeAttrs signer [
                    "workflow"
                    "kinds"
                  ]
                )
              )
            }"
    )
    ++
      t.expect ((policy.signers.forge or null) == forge)
        "signers.forge is ${json (policy.signers.forge or null)}, not ${json forge}"
    ++
      t.expect ((policy.acceptance or { }) == { require = acceptance; })
        "acceptance is ${
          json (policy.acceptance or null)
        }, not a provenance that main signed and forge's verdict of each output's task";

  # A copy of the tree's policy with `changed` laid over it.
  copy = changed: lib.recursiveUpdate policy changed;
  # A copy of the tree's policy with `changed` laid over its component
  # `name`.
  copyComponent =
    name: changed:
    policy
    // {
      component = map (
        component:
        if (component.name or null) == name then lib.recursiveUpdate component changed else component
      ) policy.component;
    };
  copyFlake = copyComponent "flake";
  # The lines of `found` that name `word`.
  naming = word: found: builtins.filter (names word) found;
  # The lines of `found` that open with one of `tables`.
  of = tables: builtins.filter (line: lib.any (table: lib.hasPrefix table line) tables);

  # The first capture of `re` on each line that matches it.
  captures =
    re: from:
    lib.concatMap (
      l: lib.optional (builtins.match re l != null) (builtins.head (builtins.match re l))
    ) from;
  has = re: from: lib.any (l: builtins.match re l != null) from;
  # Whether a line of `from` is `text`, after its indent.
  holds = text: has " *${lib.escapeRegex text}";

  # The lines under the line `<indent><key>:` of `from`, each indented
  # deeper than it, less the empty ones and the comments.
  underIn =
    indent: key: from:
    let
      code = builtins.filter (l: builtins.match " *(#.*)?" l == null) from;
      start = lib.lists.findFirstIndex (l: l == "${indent}${key}:") null code;
      after = lib.drop (start + 1) code;
      end = lib.lists.findFirstIndex (
        l: builtins.match "${indent} .*" l == null
      ) (builtins.length after) after;
    in
    if start == null then [ ] else lib.take end after;

  # The workflows timber and sluice, a line each, and the lines of the one's
  # job and of the other's run job.
  workflowOf = file: lib.splitString "\n" (builtins.readFile file);
  lines = workflowOf ../../.github/workflows/timber.yml;
  timberJob = underIn "  " "timber" (underIn "" "jobs" lines);
  runJob = underIn "  " "checks" (underIn "" "jobs" (workflowOf ../../.github/workflows/sluice.yml));

  # timber's one step, as `timber init actions` writes it, with the one line
  # of its own that the action requires, the registry.
  step = [
    "      - uses: boomdrivedev/timber-action@v1"
    "        with:"
    "          registry: \${{ vars.TIMBER_REGISTRY }}"
    "          drive: \${{ vars.TIMBER_DRIVE }}"
    "          credentials: |"
    "            \${{ secrets.TIMBER_CREDENTIALS }}"
    "            boomdrive-releases=\${{ github.token }}"
  ];
  stepFindings =
    job:
    t.expect (underIn "    " "steps" job == step)
      "the job timber's steps are not timber's action alone: ${
        lib.concatStringsSep " / " (underIn "    " "steps" job)
      }";

  # A moon.yml, a line each, and the lines of its task `name`, after its
  # own line, up to the next line of the tasks' indent or less, a task's
  # or a comment's.
  moonOf = file: lib.splitString "\n" (builtins.readFile file);
  taskOf =
    from: name:
    let
      start = lib.lists.findFirstIndex (l: l == "  ${name}:") null from;
      after = lib.drop (start + 1) from;
      end = lib.lists.findFirstIndex (
        l: builtins.match " {0,2}[^ ].*" l != null
      ) (builtins.length after) after;
    in
    if start == null then [ ] else lib.take end after;
  rootMoon = moonOf ../../moon.yml;
  releaseInstall = taskOf rootMoon "release-install";
  releaseVersions = taskOf (moonOf ../moon.yml) "release-versions";
  poolMoon = moonOf ../../templates/aws-codebuild/moon.yml;
  format = taskOf rootMoon "format";
  ignored = lib.splitString "\n" (builtins.readFile ../../.gitignore);

  # An output task's breaks: it is declared, carries no layer's tag, and
  # runs from the workspace root by moon's system toolchain alone.
  outputTask =
    name: task:
    if task == [ ] then
      [ "moon declares no task ${name}" ]
    else
      t.expect (!(has " *tags:.*" task)) "the task ${name} carries a layer's tag"
      ++ t.expect (holds "toolchains: ['system']" task) "the task ${name} does not run by moon's system toolchain alone"
      ++ t.expect (holds "options: {runFromWorkspaceRoot: true}" task) "the task ${name} does not run from the workspace root";
in
{
  "The component" =
    let
      found = of [ "[[component]]" ] (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A component with no versions.json" =
    let
      found = findings (copyFlake {
        outputs = [ "install.sh" ];
      });
    in
    t.expect (
      naming "versions.json" (naming "outputs" found) != [ ]
    ) "no finding names outputs and versions.json where the flake's outputs are install.sh alone";

  "The outputs' projections and tasks" =
    let
      found = of [
        "[[component]] flake packs"
        "[[component]] aws-codebuild packs"
        "build."
      ] (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "An output with no task" =
    let
      found = findings (
        policy
        // {
          build = policy.build // {
            outputs = removeAttrs policy.build.outputs [ "versions.json" ];
          };
        }
      );
    in
    t.expect (
      naming "nix:release-versions" (naming "versions.json" found) != [ ]
    ) "no finding names versions.json and nix:release-versions where no task makes versions.json";

  "An output of another projection" =
    let
      found = findings (copyFlake {
        projections."install.sh" = "npm";
      });
    in
    t.expect (
      naming "npm" (naming "install.sh" found) != [ ]
    ) "no finding names install.sh and npm where install.sh is packed by npm";

  # root:release-install copies the tree's install.sh, unchanged, to
  # dist/install.sh, reading install.sh alone.
  "The release's install.sh is the tree's" =
    outputTask "release-install" releaseInstall
    ++ t.expect (holds "script: 'mkdir -p dist && cp install.sh dist/install.sh'" releaseInstall) "the task release-install does not copy install.sh to dist/install.sh"
    ++ t.expect (holds "inputs: ['/install.sh']" releaseInstall) "the task release-install does not read install.sh alone"
    ++ t.expect (holds "outputs: ['/dist/install.sh']" releaseInstall) "the task release-install does not declare dist/install.sh as its one output";

  # nix:release-versions writes the flake's lib.versionsJson, unchanged, to
  # dist/versions.json, reading the flake's files.
  "The release's versions.json is the flake's" =
    outputTask "release-versions" releaseVersions
    ++ t.expect (has " *script: 'mkdir -p dist && .*nix --extra-experimental-features ''nix-command flakes'' eval --raw \\.#lib\\.versionsJson > dist/versions\\.json'" releaseVersions) "the task release-versions does not write the flake's lib.versionsJson to dist/versions.json"
    ++ t.expect (holds "inputs: ['/flake.nix', '/flake.lock', '/nix/**/*']" releaseVersions) "the task release-versions does not read the flake's files"
    ++ t.expect (holds "outputs: ['/dist/versions.json']" releaseVersions) "the task release-versions does not declare dist/versions.json as its one output";

  # aws-codebuild:release-pool and aws-codebuild:release-run-machine copy the
  # tree's templates, unchanged, to dist/, each reading its template alone.
  "The tasks" =
    lib.concatMap
      (
        { name, file }:
        let
          task = taskOf poolMoon name;
        in
        outputTask name task
        ++ t.expect (holds "script: 'mkdir -p dist && cp templates/aws-codebuild/${file} dist/${file}'" task) "the task ${name} does not copy ${file} to dist/${file}"
        ++ t.expect (holds "inputs: ['${file}']" task) "the task ${name} does not read ${file} alone"
        ++ t.expect (holds "outputs: ['/dist/${file}']" task) "the task ${name} does not declare dist/${file} as its one output"
      )
      [
        {
          name = "release-pool";
          file = "pool.yaml";
        }
        {
          name = "release-run-machine";
          file = "run-machine.yaml";
        }
      ];

  "The template under the flake's prefix" =
    let
      found = findings (copyComponent "aws-codebuild" { prefix = "v"; });
    in
    t.expect (
      naming "prefix" (naming "aws-codebuild" found) != [ ]
    ) "no finding names aws-codebuild and prefix where the template's prefix is v";

  "git ignores what the output tasks write" =
    t.expect (builtins.elem "/dist" ignored) ".gitignore does not hold the line /dist"
    ++ t.expect (holds "- '!/dist/**/*'" format) "the task format does not give !/dist/**/* among its inputs";

  "A second component" =
    let
      found = findings (copy {
        component = policy.component ++ [
          {
            name = "runner";
            outputs = [ ];
            paths = [ "crates/**" ];
            prefix = "runner-v";
          }
        ];
      });
    in
    t.expect (
      naming "runner" found != [ ]
    ) "no finding names runner, a [[component]] beside flake, aws-codebuild and site";

  "The site's component" =
    let
      found = componentFindings policy "site";
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A component that misses a file the archive is built from" =
    let
      found = findings (
        copyComponent "site" {
          paths = [
            "site/**"
            ".prototools"
          ];
        }
      );
    in
    t.expect (
      naming "devenv.lock" (naming "site" found) != [ ]
    ) "no finding names site and devenv.lock where the site's paths leave it out";

  "The bump" =
    let
      found = of [ "version." ] (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A breaking change that makes 1.0.0" =
    let
      found = findings (copy {
        version.breaking_always_bump_major = true;
      });
    in
    t.expect (
      naming "breaking_always_bump_major" found != [ ]
    ) "no finding names breaking_always_bump_major where it is true";

  "The signer and the acceptance" =
    let
      found = of [
        "signers."
        "acceptance"
      ] (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A signer of another workflow" =
    let
      found = findings (copy {
        signers.main.workflow = "https://github.com/boomdrivedev/boomdrive/.github/workflows/cache.yml@refs/heads/main";
      });
    in
    t.expect (
      naming "signers.main" found != [ ]
    ) "no finding names signers.main where it is cache.yml's identity";

  "A version with no verdict of its files" =
    let
      found = findings (copy {
        acceptance.require = [ (builtins.head acceptance) ];
      });
    in
    t.expect (
      naming "acceptance" found != [ ]
    ) "no finding names acceptance where it asks no verdict of forge's";

  # The workflow runs at each push of main and at each dispatch, and its one
  # job, the only one with the identity token, holds timber's one step. No
  # publish that runs is cancelled.
  "The timber workflow" =
    t.expect
      (
        captures "  ([a-z_]+):.*" (underIn "" "on" lines) == [
          "push"
          "workflow_dispatch"
        ]
      )
      "the workflow runs on ${
        toString (captures "  ([a-z_]+):.*" (underIn "" "on" lines))
      }, not push and workflow_dispatch"
    ++ t.expect (
      underIn "  " "push" (underIn "" "on" lines) == [ "    branches: [main]" ]
    ) "the push's branches are not main alone"
    ++ t.expect (
      captures "  ([a-z_-]+):.*" (underIn "" "jobs" lines) == [ "timber" ]
    ) "the workflow's jobs are not timber alone"
    ++ t.expect (holds "permissions: {}" lines) "the workflow grants its jobs a permission by default"
    ++ t.expect (
      underIn "    " "permissions" timberJob == [
        "      contents: write"
        "      deployments: write"
        "      id-token: write"
        "      packages: write"
      ]
    ) "the job timber is not granted contents, deployments, id-token and packages: write alone"
    ++ t.expect (holds "cancel-in-progress: false" (
      underIn "    " "concurrency" timberJob
    )) "the job timber cancels a run in progress"
    ++ stepFindings timberJob;

  "A step beside timber's" = t.expect (
    stepFindings (timberJob ++ [ "      - run: sh nix/publish.sh" ]) != [ ]
  ) "no finding names a step of the job timber beside timber's action";

  # The run job pushes what the checks built to timber's store, by its own
  # token, where a publish takes it, since timber.yml's job has no Nix.
  "The pool pushes the files" =
    t.expect (holds "- uses: boomdrivedev/timber-action/push@v1" runJob) "sluice.yml's run job has no push step of timber's action"
    ++ t.expect (holds "checkout: \${{ steps.sluice.outputs.checkout }}" runJob) "the push is not of the checkout the checks ran in"
    ++ t.expect (holds "registry: \${{ vars.TIMBER_REGISTRY }}" runJob) "the push names no registry of the repository's variable"
    ++ t.expect (holds "packages: write" (
      underIn "    " "permissions" runJob
    )) "the run job may not push to the registry";

  "The flake's publish policy has no finding" =
    let
      found = findings policy;
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);
}
