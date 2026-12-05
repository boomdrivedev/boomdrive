# The booted-system spec over the boot's definition (design Decision 10 of
# the change a-booted-nixos-system-proves-the-set): checks.aarch64-linux.boot
# read as the flake gives it, its `config`, its machine `nodes.box`, what
# it passes through (its `answers`, and, by the change
# the-boot-starts-a-place-with-the-sets-flume, the stand-in, its wrapper
# and acts, alice's own claude, the kinds and their folder, and the making
# of the box's repository), and its script's text, without building it.
# GitHub's arm runner boots it; the gate holds what it is. typecheck's
# "The boot" holds that its derivation evaluates.
t:
let
  inherit (t) lib;
  checks = t.outputs.checks or { };
  boot = checks.aarch64-linux.boot;
  box = boot.nodes.box;
  inherit (boot.config.node) pkgs;
  set = t.outputs.packages.aarch64-linux;
  inherit (import ./settings.nix) crewModule;

  # The runner's unit runs the set's runner with the module's file holding
  # `text`, byte for byte, as nixos.nix reads it.
  exec = box.systemd.user.services.boomdrive.serviceConfig.ExecStart;
  runs =
    text:
    exec == lib.concatMapStringsSep " " builtins.toJSON [
      "${set.boomdrive}/bin/boomdrive"
      "run"
      "--config"
      (pkgs.writeText "boomdrive-config.toml" text).outPath
    ];
  profile = map (p: p.outPath) box.environment.systemPackages;
  failures = map (a: a.message) (builtins.filter (a: !a.assertion) box.assertions);

  # The script's text, its string's context discarded, and its lines.
  script = builtins.unsafeDiscardStringContext boot.config.testScriptString;
  lines = lib.splitString "\n" script;

  # The arguments of a call whose text, after its opening parenthesis, is
  # `text`: what comes before the parenthesis that closes it.
  argumentsOf =
    text:
    let
      take =
        state: c:
        let
          depth =
            state.depth
            + (
              if c == "(" then
                1
              else if c == ")" then
                -1
              else
                0
            );
        in
        if state.done || depth < 0 then
          state // { done = true; }
        else
          {
            inherit depth;
            done = false;
            taken = state.taken + c;
          };
    in
    (builtins.foldl' take {
      depth = 0;
      done = false;
      taken = "";
    } (lib.stringToCharacters text)).taken;
  # The arguments of each call of `name` in the script.
  callsOf = name: map argumentsOf (lib.drop 1 (lib.splitString "${name}(" script));
  waits = callsOf "wait_for_unit" ++ callsOf "wait_until_succeeds";
  # Where `needle` first and last begins in the script, or null where it
  # is not there.
  firstAt =
    needle:
    let
      parts = lib.splitString needle script;
    in
    if lib.length parts < 2 then null else lib.stringLength (lib.head parts);
  lastAt =
    needle:
    let
      parts = lib.splitString needle script;
    in
    if lib.length parts < 2 then
      null
    else
      lib.stringLength script - lib.stringLength (lib.last parts) - lib.stringLength needle;
  # Each of `positions` is there, and each is before the next.
  inOrder =
    positions:
    !lib.elem null positions
    && lib.all (i: lib.elemAt positions i < lib.elemAt positions (i + 1)) (
      lib.range 0 (lib.length positions - 2)
    );
  # Where the first call of `name` whose arguments hold every one of
  # `held` begins, or null.
  callAt =
    name: held:
    let
      calls = lib.drop 1 (lib.splitString "${name}(" script);
      i = lib.lists.findFirstIndex (text: lib.all (h: lib.hasInfix h (argumentsOf text)) held) null calls;
    in
    if i == null then
      null
    else
      lib.stringLength (
        lib.concatStringsSep "${name}(" (lib.take (i + 1) (lib.splitString "${name}(" script))
      );

  # The runner's unit in alice's manager, read as root (design Decision 5).
  isActive = "systemctl --user --machine=alice@.host is-active boomdrive.service";
  restarts = "systemctl --user --machine=alice@.host show boomdrive.service --property=NRestarts";
  steps = {
    "multi-user.target" = callAt "wait_for_unit" [ "\"multi-user.target\"" ];
    "alice's Linger=yes" = callAt "wait_until_succeeds" [
      "loginctl show-user alice --property=Linger"
      "Linger=yes"
    ];
    "alice's uid" = firstAt "box.succeed(\"id -u alice\")";
    "alice's user@<uid>.service" = callAt "wait_for_unit" [ "f\"user@{uid}.service\"" ];
    "boomdrive.service in alice's manager" = callAt "wait_until_succeeds" [ isActive ];
  };
  order = [
    "multi-user.target"
    "alice's Linger=yes"
    "alice's uid"
    "alice's user@<uid>.service"
    "boomdrive.service in alice's manager"
  ];
  login = "su -l alice";
  lastLogin = lastAt login;

  # Each tool's answer, as the booted-system spec names it: its program's
  # `--version`, wt's for worktrunk, crew's `_release` and Rex's
  # `version`, each holding the set's version of that tool (design
  # Decision 6; record 0023 as amended on 2026-11-18).
  tools = [
    "boomdrive"
    "flume"
    "sluice"
    "crew"
    "timber"
    "millpond"
    "herdr"
    "rex"
    "worktrunk"
    "ghostty"
    "portless"
    "pendingyou"
    "plannotator"
    "plannotator-tui"
  ];
  programOf = name: if name == "worktrunk" then "wt" else name;
  expected = map (name: {
    command =
      {
        crew = "crew _release";
        rex = "rex version";
      }
      .${name} or "${programOf name} --version";
    version = heldOf name;
  }) tools;
  # The version a tool's answer holds: its package's, but millpond's,
  # whose `--version` names the revision it was built from (record 0033).
  heldOf = name: if name == "millpond" then set.millpond.src.rev else set.${name}.version;
  answers = boot.answers or [ ];
  answersLine = "answers = json.loads(${builtins.toJSON (builtins.toJSON answers)})";

  # The set's packages the machine's system profile holds, but those that
  # are no tool: `default`, the runner again, and the Boomdrive launcher,
  # an entry that runs `flume open`, which the boot leaves to the gate's
  # evaluated cases (design Non-Goals).
  installed = builtins.filter (
    name:
    !lib.elem name [
      "default"
      "boomdrive-launcher"
    ]
    && builtins.elem set.${name}.outPath profile
  ) (builtins.attrNames set);
  # A package's answer: its own program's `--version`, crew's `_release`
  # or Rex's `version`, holding its version.
  answerOf = name: {
    command =
      {
        crew = "crew _release";
        rex = "rex version";
      }
      .${name} or "${set.${name}.meta.mainProgram or name} --version";
    version = heldOf name;
  };

  required = builtins.attrNames (lib.filterAttrs (_: on: on) boot.config.requiredFeatures);

  # The stand-in, its wrapper and its acts, as the boot passes them
  # through (the change the-boot-starts-a-place-with-the-sets-flume, design
  # Decisions 1, 2 and 10), and the acts' file as nix/boot-stand-in.nix
  # renders it.
  standIn = boot.standIn or null;
  wrapper = boot.wrapper or null;
  acts = boot.acts or null;
  actsFile = pkgs.writeText "boot-stand-in-acts.json" (builtins.toJSON acts);
  wraps = [
    "mkdir -p $out/bin"
    "cp ${standIn}/bin/flume-stand-in $out/bin/claude"
    "wrapProgram $out/bin/claude --set STAND_IN_SCRIPT ${actsFile}"
  ];
  wrapping = lib.filter (line: line != "") (lib.splitString "\n" (wrapper.buildCommand or ""));
  # Every derivation of every system the flake's packages give.
  packaged = lib.concatMap (packages: map (p: p.drvPath) (builtins.attrValues packages)) (
    builtins.attrValues t.outputs.packages
  );
  # The variables each makeWrapper call of the wrapper's names, by its
  # --set, --set-default, --prefix or --suffix, and whether a name is one
  # of a token, a key or a credential.
  wrapped =
    lib.concatMap
      (
        line:
        let
          words = lib.filter (word: word != "") (lib.splitString " " line);
        in
        lib.concatMap (
          i:
          lib.optional (lib.elem (lib.elemAt words i) [
            "--set"
            "--set-default"
            "--prefix"
            "--suffix"
          ]) (lib.elemAt words (i + 1))
        ) (lib.range 0 (lib.length words - 2))
      )
      (
        lib.filter (line: lib.hasPrefix "wrapProgram " line || lib.hasPrefix "makeWrapper " line) wrapping
      );
  credential =
    name: builtins.match ".*(TOKEN|KEY|CREDENTIAL|SECRET|PASSWORD|AUTH).*" (lib.toUpper name) != null;
  # alice's own claude, as the boot passes it through (design Decision 4).
  otherClaude = boot.otherClaude or null;
  # The boot's kinds and the folder that carries them, as the boot passes
  # them through, and the kinds' file as the folder renders it (design
  # Decision 7).
  kinds = boot.kinds or null;
  kindsFolder = boot.kindsFolder or null;
  kindsFile = (pkgs.formats.toml { }).generate "kinds.toml" kinds;
  carries = [
    "mkdir -p $out/prompts"
    "cp ${kindsFile} $out/kinds.toml"
    "cp \"$promptPath\" $out/prompts/boot.md"
  ];
  carried = lib.filter (line: line != "") (
    lib.splitString "\n" (bare (kindsFolder.buildCommand or ""))
  );
  # The making of the box's repository, as the boot passes it through, the
  # lines it runs, and the call of the script that runs it as alice
  # (design Decision 6).
  repository = boot.repository or null;
  makes = [
    "git config --global user.name \"The boot\""
    "git config --global user.email boot@example.invalid"
    "git init --quiet --bare --initial-branch=main ~/boot/origin.git"
    "git init --quiet --initial-branch=main ~/boot/repo"
    "mkdir ~/boot/repo/.config"
    "cp ${
      (pkgs.formats.toml { }).generate "flume.toml" { profiles.place = "git-worktree"; }
    } ~/boot/repo/.config/flume.toml"
    "git -C ~/boot/repo add .config/flume.toml"
    "git -C ~/boot/repo commit --quiet -m \"the boot's repository\""
    "git -C ~/boot/repo remote add origin ~/boot/origin.git"
    "git -C ~/boot/repo push --quiet --set-upstream origin main"
  ];
  making = lib.splitString "\n" (bare (repository.text or ""));
  makingLine = "box.succeed(\"su -l alice -c \" + shlex.quote(\"${bare (lib.getExe repository)}\"))";
  # Where the last tool's answer is: the answers' raise, the last line of
  # their loop.
  lastAnswer = firstAt "raise Exception(\n            f\"{answer['command']} answers";
  # The script's finding of alice's own claude, by her login shell, and its
  # failure where her shell finds another (design Decision 4).
  finds = [
    "found = box.succeed(\"su -l alice -c \" + shlex.quote(\"command -v claude\")).strip()"
    "real = box.succeed(\"readlink -f \" + shlex.quote(found)).strip()"
    "if found != \"/etc/profiles/per-user/alice/bin/claude\" or real != \"${bare "${otherClaude}"}/bin/claude\":"
    "raise Exception("
  ];
  # Each line of the script's own, at its first column, and the raise
  # within the `if` that fails.
  findsAt = map (line: firstAt "\n${line}\n") (lib.init finds) ++ [
    (firstAt "\n    ${lib.last finds}\n        f\"alice's login shell finds claude")
  ];
  # The wait for Flume's resident in alice's manager, and the launch of the
  # place as alice in the box's repository (design Decisions 7 and 8).
  flumeHost = "systemctl --user --machine=alice@.host is-active flume-host.service";
  launchLine = "launch = \"cd ~/boot/repo && flume launch --kind boot --name first --base main --kinds ${bare "${kindsFolder}"}/kinds.toml --recipient boot\"";
  launchAt = firstAt "\nbox.succeed(\"su -l alice -c \" + shlex.quote(launch))\n";
  # The script's reading of the place's stage from Flume's status, each
  # line as the script holds it, and its two failures (design Decision 8).
  polls = [
    "ends = [\"delivered\", \"refused\", \"never_begun\", \"stuck\", \"lost\", \"stopped\", \"ended_short\"]"
    "def work():"
    "    answer = json.loads(box.succeed(\"su -l alice -c \" + shlex.quote(\"flume --json status\")))"
    "    for place in answer.get(\"status\", {}).get(\"places\", []):"
    "        if place.get(\"place\") == \"boot--first\":"
    "            for stage in place.get(\"stages\", []):"
    "                if stage.get(\"name\") == \"work\":"
    "                    return stage, stage"
    "            return {}, place"
    "    return {}, answer"
    "deadline = time.monotonic() + wait.total_seconds()"
    "stage, shown = work()"
    "while stage.get(\"state\") not in ends:"
    "    if time.monotonic() > deadline:"
    "        raise Exception(f\"boot--first's stage work did not end within {wait}: {json.dumps(shown)}\")"
    "    time.sleep(10)"
    "    stage, shown = work()"
    "if stage.get(\"state\") != \"delivered\" or stage.get(\"starts\") != 1:"
    "    raise Exception(f\"boot--first's stage work did not end delivered at its first start: {json.dumps(stage)}\")"
  ];
  pollsAt = map (line: firstAt "\n${line}\n") polls;
  # Where the boot's place has ended: the failure of a stage not delivered
  # at its first start, the last line of the place's wait.
  placeEnded = lib.last pollsAt;
  # The lines that fail the boot, naming the stage, the place or the answer.
  failsBy = [
    "                    return stage, stage"
    "            return {}, place"
    "    return {}, answer"
    "        raise Exception(f\"boot--first's stage work did not end within {wait}: {json.dumps(shown)}\")"
    "    raise Exception(f\"boot--first's stage work did not end delivered at its first start: {json.dumps(stage)}\")"
  ];
  # zsh's init options, each of which the boot's machine leaves at
  # nixpkgs' default (design Decision 5).
  zshInits = [
    "shellInit"
    "loginShellInit"
    "interactiveShellInit"
    "promptInit"
  ];
  zshDefaults = (t.nixosOf [ ]).options.programs.zsh;
  bare = builtins.unsafeDiscardStringContext;
  # An act that writes a file in the place, adds it and commits it.
  committing = builtins.match "printf '[^']*' > ([a-z.]+) && git add ([a-z.]+) && git commit --quiet -m '[^']+'";
in
{
  "The boot's system" =
    t.expect (failures == [ ]) "the boot's machine fails: ${toString failures}"
    ++ t.expect (
      box.nixpkgs.hostPlatform.system == "aarch64-linux"
    ) "the boot's machine is of ${box.nixpkgs.hostPlatform.system}, not aarch64-linux"
    ++ t.expect box.services.boomdrive.enable "the boot's machine does not enable services.boomdrive"
    ++ t.expect (
      box.services.boomdrive.user == "alice"
    ) "services.boomdrive.user is ${box.services.boomdrive.user}, not alice"
    ++ t.expect box.users.users.alice.isNormalUser "alice is not a normal user"
    ++ t.expect (box.users.users.alice.linger == true) "alice does not linger"
    ++ t.expect box.services.crew.enable "the boot's machine does not enable services.crew"
    ++ t.expect (
      box.services.crew.host == "host-a"
    ) "services.crew.host is ${toString box.services.crew.host}, not host-a"
    ++ t.expect (
      lib.mapAttrs (_: d: { inherit (d) machine state; }) box.services.crew.settings.drives
      == lib.mapAttrs (_: d: { inherit (d) machine state; }) crewModule.drives
      && builtins.attrNames box.services.crew.settings.hosts == builtins.attrNames crewModule.hosts
    ) "services.crew.settings is not nix/tests/settings.nix's crewModule"
    ++ t.expect (
      box.services.boomdrive.accounts == { }
    ) "the boot's machine gives the runner accounts: ${builtins.toJSON box.services.boomdrive.accounts}"
    ++ t.expect (runs (builtins.readFile ./files/empty.toml)) "the runner's file is not nix/tests/files/empty.toml's, with no control plane: ${exec}"
    ++ t.expect (builtins.elem pkgs.git.outPath profile) "the system profile holds no git, the host's own";

  "Never on x86_64-linux" =
    t.expect (
      !(checks ? x86_64-linux) && !(checks ? aarch64-darwin)
    ) "checks gives ${toString (builtins.attrNames checks)}, a system other than aarch64-linux"
    ++ t.expect (
      boot.config.hostPkgs.stdenv.hostPlatform.system == "aarch64-linux"
    ) "the boot runs on ${boot.config.hostPkgs.stdenv.hostPlatform.system}, not aarch64-linux"
    ++
      t.expect (pkgs.stdenv.hostPlatform.system == "aarch64-linux")
        "the boot's machine is made with nixpkgs of ${pkgs.stdenv.hostPlatform.system}, not aarch64-linux";

  "Emulated where there is no KVM" =
    t.expect (boot.config.requiredFeatures.kvm == false) "the boot requires kvm"
    ++ t.expect (
      required == [ "nixos-test" ]
    ) "the boot requires ${toString required}, not nixos-test alone"
    ++ t.expect (
      box.virtualisation.cores == 4
    ) "the boot's machine has ${toString box.virtualisation.cores} cores, not 4"
    ++ t.expect (
      box.virtualisation.memorySize == 4096
    ) "the boot's machine has ${toString box.virtualisation.memorySize} MiB, not 4096";

  "Its waits" =
    t.expect (
      boot.config.globalTimeout == 5400
    ) "the boot's global timeout is ${toString boot.config.globalTimeout} seconds, not 5400"
    ++ t.expect (lib.elem "wait = datetime.timedelta(minutes=30)" lines) "the script defines no wait = datetime.timedelta(minutes=30)"
    ++ t.expect (waits != [ ]) "the script waits for nothing"
    ++ lib.concatMap (
      call:
      t.expect (
        builtins.match "(.*[^a-z_])?timeout=wait([^a-z_].*)?" (lib.replaceStrings [ "\n" ] [ " " ] call)
        != null
      ) "a wait of the script names no timeout=wait: (${call})"
    ) waits;

  "The runner's unit from boot" =
    lib.concatMap (step: t.expect (steps.${step} != null) "the script does not wait for ${step}") order
    ++ t.expect (inOrder (
      map (step: steps.${step}) order
    )) "the script does not wait for ${lib.concatStringsSep ", then " order}"
    ++ t.expect (firstAt login != null) "the script runs nothing as alice"
    ++ t.expect (inOrder [
      steps."boomdrive.service in alice's manager"
      (firstAt login)
    ]) "the script runs a command as alice before it has found boomdrive.service in alice's manager"
    ++ t.expect (
      firstAt "su " == firstAt login && firstAt "runuser" == null && firstAt "user=" == null
    ) "the script logs alice in other than by its answers' su -l alice";

  "The runner stays up" =
    t.expect
      (inOrder [
        lastLogin
        placeEnded
        (lastAt "box.succeed(\"${isActive}\")")
      ])
      "the script does not find boomdrive.service active after the last command it runs as alice, the boot's place ended"
    ++
      t.expect
        (inOrder [
          lastLogin
          placeEnded
          (lastAt restarts)
          (lastAt "!= \"NRestarts=0\"")
          (lastAt "raise Exception(f\"boomdrive.service has {restarts}")
        ])
        "the script does not fail where boomdrive.service has restarted after the last command it runs as alice, the boot's place ended";

  "Each tool's answer" =
    t.expect (
      answers == expected
    ) "the boot's answers are ${builtins.toJSON answers}, not ${builtins.toJSON expected}"
    ++ t.expect (lib.elem answersLine lines) "the script's answers are not the boot's: no line ${answersLine}"
    ++ t.expect (inOrder [
      (lastAt answersLine)
      (firstAt "for answer in answers:")
      (firstAt "box.succeed(\"su -l alice -c \" + shlex.quote(answer[\"command\"]))")
      (firstAt "if answer[\"version\"] not in said:")
      (firstAt "raise Exception(")
    ]) "the script does not run each answer as alice, failing where it holds no version";

  "Every tool installed answers" =
    t.expect (installed != [ ]) "the boot's system profile holds none of the set's tools"
    ++ lib.concatMap (
      name:
      t.expect (lib.elem (answerOf name) answers) "the set's ${name}, in the boot's system profile, has no answer"
    ) installed;

  "The wrapper" =
    t.expect (standIn != null && wrapper != null) "the boot passes no stand-in and no wrapper through"
    ++ t.expect (
      standIn.pname or null == "flume-stand-in"
      && toString (standIn.src or "") == toString set.flume.src
      && standIn.version or null == set.flume.version
    ) "the stand-in is not flume-stand-in of the source and version of the flake's aarch64-linux Flume"
    ++
      t.expect
        (
          standIn.cargoBuildFlags or null == [
            "-p"
            "flume"
            "--features"
            "tools"
            "--bin"
            "flume-stand-in"
          ]
        )
        "the stand-in is built with ${
          builtins.toJSON (standIn.cargoBuildFlags or null)
        }, not -p flume --features tools --bin flume-stand-in"
    ++ t.expect (
      standIn.meta.mainProgram or null == "flume-stand-in"
    ) "the stand-in's program is not flume-stand-in"
    ++ t.expect (
      map (p: p.outPath) (wrapper.nativeBuildInputs or [ ]) == [ pkgs.makeWrapper.outPath ]
    ) "the wrapper is not made by nixpkgs' makeWrapper alone"
    ++
      t.expect (wrapping == wraps)
        "the wrapper does not wrap the stand-in's binary, bin/claude, into bin/.claude-wrapped beside it: ${builtins.toJSON wrapping}"
    ++ t.expect (
      !lib.elem standIn.drvPath packaged && !lib.elem wrapper.drvPath packaged
    ) "the stand-in or its wrapper is among the flake's packages";

  "The stand-in's acts" =
    t.expect (
      builtins.isList acts && lib.all builtins.isAttrs acts
    ) "the stand-in's acts are not one run: ${builtins.toJSON acts}"
    ++
      t.expect
        (
          builtins.isList acts
          && lib.length acts == 1
          && builtins.attrNames (lib.head acts) == [ "bash" ]
          && (
            let
              files = committing (lib.head acts).bash;
            in
            files != null && lib.elemAt files 0 == lib.elemAt files 1
          )
        )
        "the stand-in's acts are not one Bash act that writes a file in the place, adds it and commits it: ${builtins.toJSON acts}"
    ++ t.expect (lib.elem "wrapProgram $out/bin/claude --set STAND_IN_SCRIPT ${actsFile}" wrapping) "the wrapper does not set STAND_IN_SCRIPT to the acts' file"
    ++ t.expect (
      wrapped == [ "STAND_IN_SCRIPT" ]
    ) "the wrapper sets ${builtins.toJSON wrapped}, not STAND_IN_SCRIPT alone"
    ++ lib.concatMap (
      name: t.expect (!credential name) "the wrapper sets ${name}, a variable named for a credential"
    ) wrapped;

  "alice's login shell" =
    t.expect ((box.users.users.alice.shell.outPath or null) == pkgs.zsh.outPath)
      "alice's shell is ${
        toString (box.users.users.alice.shell.outPath or box.users.users.alice.shell)
      }, not zsh"
    ++ t.expect box.programs.zsh.enable "programs.zsh.enable does not hold"
    ++ t.expect (lib.hasInfix ". ${bare box.system.build.setEnvironment}" (
      bare (box.environment.etc.zshenv.text or "")
    )) "/etc/zshenv does not source the system's environment, ${bare box.system.build.setEnvironment}"
    ++ lib.concatMap (
      option:
      t.expect (
        box.programs.zsh.${option} == zshDefaults.${option}.default
      ) "the boot's machine sets programs.zsh.${option}: ${builtins.toJSON box.programs.zsh.${option}}"
    ) zshInits;

  "The other claude" =
    t.expect (otherClaude != null) "the boot passes no other claude through"
    ++ t.expect (
      map (p: p.outPath) box.users.users.alice.packages == [ otherClaude.outPath ]
    ) "users.users.alice.packages is not alice's own claude alone"
    ++ t.expect (
      otherClaude.meta.mainProgram or null == "claude" && otherClaude.destination or null == "/bin/claude"
    ) "alice's own package has no bin/claude"
    ++ t.expect (
      lib.hasInfix ">&2" (otherClaude.text or "") && lib.hasInfix "exit 1" (otherClaude.text or "")
    ) "alice's own claude does not say on standard error that it is not the account's and exit 1"
    ++ t.expect (
      otherClaude.drvPath != wrapper.drvPath && !lib.elem otherClaude.drvPath packaged
    ) "alice's own claude is the stand-in's wrapper or one of the flake's packages";

  "The host's pool" =
    let
      flume = box.services.flume.settings;
      pools = if flume.pools or null == null then { } else flume.pools;
      # A value with every key Flume's module leaves unset, null, taken out.
      setOnly =
        value:
        if builtins.isAttrs value then
          lib.mapAttrs (_: setOnly) (lib.filterAttrs (_: v: v != null) value)
        else if builtins.isList value then
          map setOnly value
        else
          value;
      expectedPool = {
        strategy = "fill-first";
        accounts = [
          {
            name = "boot";
            program = "claude";
            env = {
              CLAUDE_CONFIG_DIR = "~/.claude-boot";
              PATH = "${wrapper}/bin:$PATH";
            };
          }
        ];
      };
    in
    t.expect (flume.host.pool or null == "boot")
      "Flume's host.pool is ${builtins.toJSON (flume.host.pool or null)}, not boot"
    ++
      t.expect (flume.host.multiplexer or null == "herdr")
        "Flume's host.multiplexer is ${builtins.toJSON (flume.host.multiplexer or null)}, not herdr"
    ++ t.expect (
      builtins.attrNames pools == [ "boot" ]
    ) "Flume's pools are ${builtins.toJSON (builtins.attrNames pools)}, not the host's pool alone"
    ++
      t.expect
        (bare (builtins.toJSON (setOnly (pools.boot or null))) == bare (builtins.toJSON expectedPool))
        "Flume's pool boot is ${
          bare (builtins.toJSON (setOnly (pools.boot or null)))
        }, not one account of the program claude whose env is CLAUDE_CONFIG_DIR under ~ and PATH led by the stand-in's wrapper";

  "The kind" =
    t.expect
      (
        kinds == {
          kinds.boot = {
            version = 1;
            lands = false;
            stages = [
              {
                name = "work";
                prompt = "prompts/boot.md";
                deliverables = [ "commits" ];
                agents = [ { } ];
              }
            ];
          };
        }
      )
      "the boot's kinds are ${builtins.toJSON kinds}, not the kind boot alone, of version 1, that does not land, with one stage work of one agent delivering commits alone, its prompt prompts/boot.md"
    ++
      t.expect (carried == map bare carries)
        "the kinds' folder does not hold kinds.toml rendered from the boot's kinds and prompts/boot.md beside it: ${builtins.toJSON carried}"
    ++ t.expect (
      lib.elem "prompt" (kindsFolder.passAsFile or [ ])
      && builtins.isString (kindsFolder.prompt or null)
      && kindsFolder.prompt != ""
    ) "the kinds' folder writes no prompt of its own"
    ++ t.expect (
      !lib.hasInfix "{{" (kindsFolder.prompt or "")
    ) "the boot's prompt asks for a value of the launch's: ${kindsFolder.prompt or ""}";

  "The boot's repository" =
    t.expect (repository != null) "the boot passes no making of its repository through"
    ++
      t.expect
        (
          lib.all (line: lib.elem line making) (map bare makes)
          && lib.length (lib.filter (lib.hasPrefix "git ") making) == 8
        )
        "the boot's making of its repository is not the identity under example.invalid, the bare ~/boot/origin.git as origin of ~/boot/repo on main, its upstream, and the binding of place = \"git-worktree\" alone: ${builtins.toJSON making}"
    ++ t.expect (lib.elem makingLine lines) "the script does not run the boot's making of its repository as alice: no line ${makingLine}"
    ++ t.expect (inOrder [
      lastAnswer
      (firstAt makingLine)
    ]) "the script makes the repository before the last tool's answer";

  "Found first by alice" =
    t.expect (inOrder ([ lastAnswer ] ++ findsAt ++ [ launchAt ]))
      "the script does not find, after the last tool's answer and before the launch, that alice's login shell resolves claude to her own claude, failing otherwise: no lines ${builtins.toJSON finds}";

  "The launch" =
    t.expect (
      callAt "wait_until_succeeds" [ flumeHost ] != null
    ) "the script does not wait for flume-host.service active in alice's manager"
    ++ t.expect (lib.elem launchLine lines) "the script does not launch the kind boot as first on main, carried by the boot's kinds file, in the box's repository: no line ${launchLine}"
    ++
      t.expect
        (inOrder [
          (firstAt makingLine)
          (callAt "wait_until_succeeds" [ flumeHost ])
          (firstAt "\n${launchLine}\n")
          launchAt
        ])
        "the script does not launch the place as alice once the repository is made and flume-host.service is active";

  "Delivered at its first start" =
    t.expect (lib.elem "import datetime, json, shlex, time" lines) "the script does not import time, by which it reads status every ten seconds"
    ++ lib.concatMap (line: t.expect (lib.elem line lines) "the script holds no line ${line}") polls
    ++
      t.expect (inOrder ([ launchAt ] ++ pollsAt))
        "the script does not read flume --json status as alice after the launch, every ten seconds within wait, until the stage work of boot--first ends, going on only where it is delivered with starts 1";

  "A boot that fails names the stage" = lib.concatMap (
    line:
    t.expect
      (
        lib.elem line lines
        && inOrder [
          launchAt
          (firstAt "\n${line}\n")
        ]
      )
      "the script does not fail naming the stage, the place's status or the whole answer: no line ${line}"
  ) failsBy;
}
