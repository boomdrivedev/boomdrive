# The boot (record 0020 as amended on 2026-11-14; design Decision 2 of the
# change a-booted-nixos-system-proves-the-set): a NixOS test of one
# machine, `box`, made with the flake's own nixpkgs for aarch64-linux, the
# system the boxes run, with the flake's NixOS module `module` and the set
# `set` of that system. The flake gives it as checks.aarch64-linux.boot,
# which the workflow `cache`'s job `boot (aarch64-linux)` builds, and the
# nix project's test evaluates without building (nix/tests/boot.nix).
#
# The boot also starts one place with the set's Flume
# (the-boot-starts-a-place-before-a-set-reaches-a-box; the change
# the-boot-starts-a-place-with-the-sets-flume): its agent is Flume's
# stand-in for Claude Code, under an account that names it as a host's
# account names Claude Code, a Nix wrapper first on the account's PATH,
# with another `claude` first on alice's own; alice logs in by zsh under
# NixOS's own startup files; and the boot passes only once the place's one
# stage ends delivered at its first start.
{
  pkgs,
  module,
  set,
}:
let
  settings = import ./tests/settings.nix;

  # Each tool of the set the modules install, its command and the set's
  # version of it, which its answer holds (design Decision 6): its
  # program's `--version`, crew's `_release`, since crew's `--version`
  # prints its usage, and Rex's `version`, since Rex takes no `--version`
  # (record 0023 as amended on 2026-11-18). millpond's `--version` names
  # the revision it was built from and no release, so its answer holds the
  # revision of the set's tag (record 0033).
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
  answerOf =
    name:
    let
      package = set.${name};
    in
    {
      command =
        {
          crew = "crew _release";
          rex = "rex version";
        }
        .${name} or "${package.meta.mainProgram} --version";
      version = if name == "millpond" then package.src.rev else package.version;
    };
  answers = map answerOf tools;

  # The stand-in's acts (design Decision 2): one run of one Bash act that
  # writes a file in the place, adds it and commits it, which the
  # stand-in acts at the stage's first prompt.
  acts = [
    {
      bash = "printf 'booted\\n' > booted.txt && git add booted.txt && git commit --quiet -m 'the boot'";
    }
  ];
  # Flume's stand-in for Claude Code, built from the set's Flume, and the
  # wrapper the box's account names (design Decisions 1 and 2).
  inherit
    (import ./boot-stand-in.nix {
      inherit pkgs acts;
      inherit (set) flume;
    })
    standIn
    wrapper
    ;
  # alice's own `claude`, found first on her login PATH, as the account
  # shim is on a host: no wrapper of the stand-in and none of the set, so
  # Flume reads it as another program (design Decision 4).
  otherClaude = pkgs.writeShellScriptBin "claude" ''
    echo "claude: this is alice's own claude, not the account's" >&2
    exit 1
  '';

  # The boot's kind (design Decision 7), declared as a Nix value: one
  # stage, `work`, of one agent, delivering commits, in a kind that does
  # not land. The launch carries it from a store folder that holds it,
  # rendered by nixpkgs' TOML format, and its prompt beside it, which asks
  # for no brief.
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

  # The box's repository (design Decision 6), made as alice by the boot's
  # script: a git identity of the boot's own, no person's; the bare
  # ~/boot/origin.git; and ~/boot/repo on main, its one commit binding the
  # place profile git-worktree alone, its origin that bare repository, a
  # path on the box, no forge and no cloud.
  binding = (pkgs.formats.toml { }).generate "flume.toml" { profiles.place = "git-worktree"; };
  repository = pkgs.writeShellApplication {
    name = "boot-repository";
    runtimeInputs = [ pkgs.git ];
    text = ''
      git config --global user.name "The boot"
      git config --global user.email boot@example.invalid
      git init --quiet --bare --initial-branch=main ~/boot/origin.git
      git init --quiet --initial-branch=main ~/boot/repo
      mkdir ~/boot/repo/.config
      cp ${binding} ~/boot/repo/.config/flume.toml
      git -C ~/boot/repo add .config/flume.toml
      git -C ~/boot/repo commit --quiet -m "the boot's repository"
      git -C ~/boot/repo remote add origin ~/boot/origin.git
      git -C ~/boot/repo push --quiet --set-upstream origin main
    '';
  };
in
pkgs.testers.runNixOSTest {
  name = "boomdrive-boot";

  # No KVM on GitHub's arm runner: QEMU emulates the guest, so the test
  # requires `nixos-test` alone, and waits as long as an emulated boot
  # takes, its whole run 90 minutes (design Decisions 1 and 4).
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

  # A box whose runner takes no work (design Decision 3 of the change
  # a-booted-nixos-system-proves-the-set): the module on for alice, crew's
  # module on for host-a with the gate's own crewModule, no control plane,
  # and no repository the runner keeps, and git, the host's own. Its Flume
  # has the host's pool alone, of one account whose program is `claude`,
  # as a host's account names Claude Code: the stand-in's wrapper first on
  # the account's PATH, and its own configuration home (the change
  # the-boot-starts-a-place-with-the-sets-flume, design Decision 3). Its
  # multiplexer is the module's herdr.
  nodes.box =
    { pkgs, ... }:
    {
      imports = [ module ];
      services = {
        boomdrive = {
          enable = true;
          user = "alice";
        };
        crew = {
          enable = true;
          host = "host-a";
          settings = settings.crewModule;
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
        # /etc/zshenv setting the system's environment, PATH among it
        # (design Decision 5): the boot sets none of zsh's init options.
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

  # alice lingers, her manager starts with no login and the runner's unit
  # is active in it, each read as root before anything logs her in; then
  # each tool answers as alice (design Decisions 5 and 6 of the change
  # a-booted-nixos-system-proves-the-set). Then the place: alice's login
  # shell finds her own claude, her repository is made, Flume's resident
  # is waited for, the place is launched, and its one stage must end
  # delivered at its first start, as Flume's status gives it (design
  # Decisions 4, 6, 8 and 9 of the change
  # the-boot-starts-a-place-with-the-sets-flume). Last, the runner's unit
  # is still active, never restarted. Every command as alice runs by
  # `su -l alice -c`, her login shell.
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
        "systemctl --user --machine=alice@.host is-active boomdrive.service",
        timeout=wait,
    )

    for answer in answers:
        said = box.succeed("su -l alice -c " + shlex.quote(answer["command"]))
        if answer["version"] not in said:
            raise Exception(
                f"{answer['command']} answers {said!r}, which holds no {answer['version']}"
            )

    # alice's login shell finds her own claude first, as an account shim
    # is found on a host, so the place proves the account's PATH wins
    # (design Decision 4).
    found = box.succeed("su -l alice -c " + shlex.quote("command -v claude")).strip()
    real = box.succeed("readlink -f " + shlex.quote(found)).strip()
    if found != "/etc/profiles/per-user/alice/bin/claude" or real != "${otherClaude}/bin/claude":
        raise Exception(
            f"alice's login shell finds claude at {found!r}, {real!r}, not her own in /etc/profiles/per-user/alice/bin"
        )

    # The box's repository, made as alice (design Decision 6).
    box.succeed("su -l alice -c " + shlex.quote("${pkgs.lib.getExe repository}"))

    # Flume's resident active in alice's manager, since Flume's commands ask
    # its socket; then the place, launched as alice in the box's repository,
    # its kind carried from the store and its recipient a session no pane
    # holds (design Decisions 7 and 8).
    box.wait_until_succeeds(
        "systemctl --user --machine=alice@.host is-active flume-host.service",
        timeout=wait,
    )
    launch = "cd ~/boot/repo && flume launch --kind boot --name first --base main --kinds ${kindsFolder}/kinds.toml --recipient boot"
    box.succeed("su -l alice -c " + shlex.quote(launch))

    # The place's one stage, read from Flume's status every ten seconds
    # until it ends or `wait` passes. The boot goes on only where the stage
    # is delivered at its first start, and otherwise fails holding the stage
    # as status gives it, or the place's whole status, or the whole answer,
    # where status holds no such stage or place (design Decision 8).
    ends = ["delivered", "refused", "never_begun", "stuck", "lost", "stopped", "ended_short"]


    def work():
        answer = json.loads(box.succeed("su -l alice -c " + shlex.quote("flume --json status")))
        for place in answer.get("status", {}).get("places", []):
            if place.get("place") == "boot--first":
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

    box.succeed("systemctl --user --machine=alice@.host is-active boomdrive.service")
    restarts = box.succeed(
        "systemctl --user --machine=alice@.host show boomdrive.service --property=NRestarts"
    ).strip()
    if restarts != "NRestarts=0":
        raise Exception(f"boomdrive.service has {restarts}, not NRestarts=0")
  '';
}
