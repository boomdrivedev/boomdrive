# The boot: a NixOS test of one machine, `box`, made with the flake's own
# nixpkgs for aarch64-linux, the system the boxes run, with the flake's
# NixOS module `module` and the set `set` of that system. The flake gives
# it as checks.aarch64-linux.boot, which the workflow `cache`'s job
# `boot (aarch64-linux)` builds, and the nix project's test evaluates
# without building (nix/tests/boot.nix). `flume` is Flume's flake's own
# aarch64-linux package, which names no version and compiles Flume, from
# which the stand-in is built (design Decision 6 of the change
# the-set-writes-flumes-inbox-and-sources-for-each-drive). `revisions`
# gives, for each tool whose `--version` names its tag's revision, that
# revision, which the set's lock pins. The runner is not
# among them: the box runs no runner (a-host-has-no-runner), and the runner
# is built from this tree and is no input of the lock, so it has no pin to
# compare. The task nix:tree compares its `--version` with git's tree.
#
# The boot also starts one place with the set's Flume
# (the-boot-starts-a-place-before-a-set-reaches-a-box): its agent is
# Flume's stand-in for Claude Code, under an account that names it as a
# host's account names Claude Code, a Nix wrapper first on the account's
# PATH, with another `claude` first on alice's own; alice logs in by zsh
# under NixOS's own startup files; and the boot passes only once the
# place's one stage ends delivered at its first start.
{
  pkgs,
  module,
  set,
  flume,
  revisions,
}:
let
  # Each tool of the set the modules install, its command and the set's
  # version of it, which its answer holds: its program's `--version`, and
  # Rex's `version`, since Rex takes no `--version`. millpond's
  # `--version` names the revision it was built from and no
  # release, and flume's, headwater's and Rollway's name the
  # revision each was built from and its build, and no release
  # (rollway-is-released-as-millpond-is;
  # a-tool-reads-its-version-from-the-package-that-installed-it), so each
  # one's answer holds the revision of the set's tag, as `revisions` gives
  # it. sluice and timber are each the file of its release, whose
  # `--version` names the revision its merge checks ran on, which is not the
  # tag's, and no release: so each runs, and then its answer ends with the
  # <tool>.version beside its program, which says the set's version.
  tools = [
    "flume"
    "sluice"
    "timber"
    "millpond"
    "headwater"
    "rollway"
    "herdr"
    "rex"
    "worktrunk"
    "ghostty"
    "secretspec"
  ];
  answerOf =
    name:
    let
      package = set.${name};
      program = package.meta.mainProgram;
    in
    {
      command =
        if name == "rex" then
          "rex version"
        else if package ? file then
          ''${program} --version && cat "$(dirname "$(readlink -f "$(command -v ${program})")")/${program}.version"''
        else
          "${program} --version";
      version = revisions.${name} or package.version;
    };
  answers = map answerOf tools;

  # The stand-in's acts: one run of one Bash act that writes a file in
  # the place, adds it and commits it, which the stand-in acts at the
  # stage's first prompt.
  acts = [
    {
      bash = "printf 'booted\\n' > booted.txt && git add booted.txt && git commit --quiet -m 'the boot'";
    }
  ];
  # Flume's stand-in for Claude Code, built from Flume's own package, of
  # the set's Flume's source, and the wrapper the box's account names.
  inherit
    (import ./boot-stand-in.nix {
      inherit pkgs acts flume;
    })
    standIn
    wrapper
    ;
  # alice's own `claude`, found first on her login PATH, as the account
  # shim is on a host: no wrapper of the stand-in and none of the set, so
  # Flume reads it as another program.
  otherClaude = pkgs.writeShellScriptBin "claude" ''
    echo "claude: this is alice's own claude, not the account's" >&2
    exit 1
  '';

  # The boot's kind, declared as a Nix value: one stage, `work`, of one
  # agent, delivering commits, in a kind that does not land. The launch
  # carries it from a store folder that holds it, rendered by nixpkgs'
  # TOML format, and its prompt beside it, which asks for no brief.
  kinds = {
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
  };
  kindsFolder =
    pkgs.runCommand "boot-kinds"
      {
        prompt = ''
          Write a file in this place and commit it.
        '';
        passAsFile = [ "prompt" ];
      }
      ''
        mkdir -p $out/prompts
        cp ${(pkgs.formats.toml { }).generate "kinds.toml" kinds} $out/kinds.toml
        cp "$promptPath" $out/prompts/boot.md
      '';

  # The box's repository, made as alice by the boot's script: a git
  # identity of the boot's own, no person's; the bare ~/boot/origin.git,
  # a path on the box, no forge and no cloud, holding main, its one
  # commit binding the place profile git-worktree alone, pushed from a
  # copy the script then removes; and ~/boot/repo, alice's clone of it,
  # as a host's copy is a clone. git's clone names origin's default
  # branch in the copy, refs/remotes/origin/HEAD, which Flume reads
  # from the copy alone and never asks origin for.
  binding = (pkgs.formats.toml { }).generate "flume.toml" { profiles.place = "git-worktree"; };
  repository = pkgs.writeShellApplication {
    name = "boot-repository";
    runtimeInputs = [ pkgs.git ];
    text = ''
      git config --global user.name "The boot"
      git config --global user.email boot@example.invalid
      git init --quiet --bare --initial-branch=main ~/boot/origin.git
      seed="$(mktemp -d)"
      git init --quiet --initial-branch=main "$seed"
      mkdir "$seed/.config"
      cp ${binding} "$seed/.config/flume.toml"
      git -C "$seed" add .config/flume.toml
      git -C "$seed" commit --quiet -m "the boot's repository"
      git -C "$seed" push --quiet ~/boot/origin.git main
      rm -rf "$seed"
      git clone --quiet ~/boot/origin.git ~/boot/repo
    '';
  };
in
pkgs.testers.runNixOSTest {
  name = "boomdrive-boot";

  # No KVM on GitHub's arm runner: QEMU emulates the guest, so the test
  # requires `nixos-test` alone, and waits as long as an emulated boot
  # takes, its whole run 90 minutes.
  requiredFeatures.kvm = false;
  globalTimeout = 90 * 60;

  passthru = {
    inherit
      answers
      acts
      standIn
      wrapper
      otherClaude
      kinds
      kindsFolder
      repository
      ;
  };

  # A box with the set's switch on for alice, which runs no runner and no
  # crew (a-host-has-no-runner,
  # a-host-that-runs-crew-takes-the-boomdrive-crew-flake), and git, the
  # host's own. Its Flume
  # has the host's pool alone, of one account whose program is `claude`,
  # as a host's account names Claude Code: the stand-in's wrapper first on
  # the account's PATH, and its own configuration home. Its multiplexer is
  # the module's herdr.
  nodes.box =
    { pkgs, ... }:
    {
      imports = [ module ];
      services = {
        boomdrive = {
          enable = true;
          user = "alice";
        };
        flume.settings = {
          host.pool = "boot";
          pools.boot = {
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
        };
      };
      users.users.alice = {
        isNormalUser = true;
        # alice logs in by zsh under NixOS's own startup files, its
        # /etc/zshenv setting the system's environment, PATH among it:
        # the boot sets none of zsh's init options.
        shell = pkgs.zsh;
        packages = [ otherClaude ];
      };
      programs.zsh.enable = true;
      environment.systemPackages = [ pkgs.git ];
      virtualisation = {
        cores = 4;
        memorySize = 4096;
      };
    };

  # alice lingers, her manager starts with no login, and the set's units,
  # Flume's resident and sluice's daemon, are active in it, each read as
  # root before anything logs her in; then each tool answers as alice.
  # Then the place: alice's login shell finds her own claude, her
  # repository is made, the place is launched, and its one stage must end
  # delivered at its first start, as Flume's status gives it. Last, the
  # set's units are still active, never restarted. Every command as alice
  # runs by `su -l alice -c`, her login shell.
  testScript = ''
    import datetime, json, shlex, time

    wait = datetime.timedelta(minutes=30)
    answers = json.loads(${builtins.toJSON (builtins.toJSON answers)})

    box.start()
    box.wait_for_unit("multi-user.target", timeout=wait)
    box.wait_until_succeeds(
        "loginctl show-user alice --property=Linger | grep -qx Linger=yes",
        timeout=wait,
    )
    uid = box.succeed("id -u alice").strip()
    box.wait_for_unit(f"user@{uid}.service", timeout=wait)
    box.wait_until_succeeds(
        "systemctl --user --machine=alice@.host is-active flume-host.service",
        timeout=wait,
    )
    box.wait_until_succeeds(
        "systemctl --user --machine=alice@.host is-active sluice.service",
        timeout=wait,
    )

    for answer in answers:
        said = box.succeed("su -l alice -c " + shlex.quote(answer["command"]))
        if answer["version"] not in said:
            raise Exception(
                f"{answer['command']} answers {said!r}, which holds no {answer['version']}"
            )

    # alice's login shell finds her own claude first, as an account shim
    # is found on a host, so the place proves the account's PATH wins.
    found = box.succeed("su -l alice -c " + shlex.quote("command -v claude")).strip()
    real = box.succeed("readlink -f " + shlex.quote(found)).strip()
    if found != "/etc/profiles/per-user/alice/bin/claude" or real != "${otherClaude}/bin/claude":
        raise Exception(
            f"alice's login shell finds claude at {found!r}, {real!r}, not her own in /etc/profiles/per-user/alice/bin"
        )

    # The box's repository, made as alice.
    box.succeed("su -l alice -c " + shlex.quote("${pkgs.lib.getExe repository}"))

    # The place, launched as alice in the box's repository, its kind
    # carried from the store and its recipient a session no pane holds;
    # Flume's resident, whose socket Flume's commands ask, is active since
    # boot.
    launch = "cd ~/boot/repo && flume launch --kind boot --name first --base main --kinds ${kindsFolder}/kinds.toml --recipient boot"
    box.succeed("su -l alice -c " + shlex.quote(launch))

    # The place's one stage, read from Flume's status every ten seconds
    # until it ends or `wait` passes. The boot goes on only where the stage
    # is delivered at its first start, and otherwise fails holding the stage
    # as status gives it, or the place's whole status, or the whole answer,
    # where status holds no such stage or place.
    ends = ["delivered", "refused", "never_begun", "stuck", "lost", "stopped", "ended_short"]


    def work():
        answer = json.loads(box.succeed("su -l alice -c " + shlex.quote("flume --json status")))
        for place in answer.get("status", {}).get("places", []):
            if place.get("line", {}).get("name") == "boot--first":
                for stage in place.get("stages", []):
                    if stage.get("name") == "work":
                        return stage, stage
                return {}, place
        return {}, answer


    deadline = time.monotonic() + wait.total_seconds()
    stage, shown = work()
    while stage.get("state") not in ends:
        if time.monotonic() > deadline:
            raise Exception(f"boot--first's stage work did not end within {wait}: {json.dumps(shown)}")
        time.sleep(10)
        stage, shown = work()
    if stage.get("state") != "delivered" or stage.get("starts") != 1:
        raise Exception(f"boot--first's stage work did not end delivered at its first start: {json.dumps(stage)}")

    box.succeed("systemctl --user --machine=alice@.host is-active flume-host.service")
    restarts = box.succeed(
        "systemctl --user --machine=alice@.host show flume-host.service --property=NRestarts"
    ).strip()
    if restarts != "NRestarts=0":
        raise Exception(f"flume-host.service has {restarts}, not NRestarts=0")
    box.succeed("systemctl --user --machine=alice@.host is-active sluice.service")
    restarts = box.succeed(
        "systemctl --user --machine=alice@.host show sluice.service --property=NRestarts"
    ).strip()
    if restarts != "NRestarts=0":
        raise Exception(f"sluice.service has {restarts}, not NRestarts=0")
  '';
}
