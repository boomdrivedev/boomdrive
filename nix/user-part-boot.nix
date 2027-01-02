# The user's part of the set in a guest: a NixOS test of two machines of
# aarch64-linux, which the flake gives as checks.aarch64-linux.user-part.
# On `box`, whose system holds nothing of the set, alice, who lingers and
# has no root, puts a first version in place, puts it in place again,
# moves to a second and goes back, each by the path's own `switch`. On
# `both`, whose system sets up the set for alice by the module, `switch`
# is refused. The two versions differ in their settings alone: the second
# turns timber's server off, gives the compiler cache another size and
# names a drive that millpond ticks, so a unit ends, one restarts and one
# starts, and Flume's resident goes on.
{
  pkgs,
  module,
  userPart,
}:
let
  partOf =
    settings:
    userPart {
      user = "alice";
      settings = {
        imports = [ settings ];
        services.boomdrive = {
          enable = true;
          ghostty.enable = false;
          rex.enable = false;
        };
      };
    };
  first = partOf { };
  second = partOf {
    services.boomdrive = {
      servers.timber.enable = false;
      caches.sccache.size = "10G";
      millpond.drives = [ "family" ];
    };
  };

  alice = {
    isNormalUser = true;
    linger = true;
  };
  machine = {
    users.users = { inherit alice; };
    virtualisation = {
      additionalPaths = [
        first
        second
      ];
      cores = 4;
      memorySize = 4096;
      writableStore = true;
    };
  };
in
pkgs.testers.runNixOSTest {
  name = "boomdrive-user-part";

  # No KVM on GitHub's arm runner, as the boot's (boot.nix).
  requiredFeatures.kvm = false;
  globalTimeout = 90 * 60;

  passthru = { inherit first second; };

  nodes = {
    box = machine;
    both = {
      imports = [
        machine
        module
      ];
      services.boomdrive = {
        enable = true;
        user = "alice";
        ghostty.enable = false;
        rex.enable = false;
      };
    };
  };

  testScript = ''
    import datetime, shlex

    wait = datetime.timedelta(minutes=30)
    first = "${first}"
    second = "${second}"
    profile = "/home/alice/.local/state/nix/profiles/boomdrive"
    units = "/home/alice/.config/systemd/user"


    def alice(command):
        return "su -l alice -c " + shlex.quote(command + " 2>&1")


    def user(machine, command):
        return machine.succeed(f"systemctl --user --machine=alice@.host {command}").strip()


    def up(unit):
        box.wait_until_succeeds(
            f"systemctl --user --machine=alice@.host is-active {unit}", timeout=wait
        )


    def pid(unit):
        return user(box, f"show {unit} --property=MainPID --value")


    def holds(said, *words):
        for word in words:
            if word not in said:
                raise Exception(f"{said!r} holds no {word!r}")


    def started(machine):
        machine.start()
        machine.wait_for_unit("multi-user.target", timeout=wait)
        uid = machine.succeed("id -u alice").strip()
        machine.wait_for_unit(f"user@{uid}.service", timeout=wait)


    started(box)
    box.fail(alice("sudo -n true"))

    with subtest("the check changes nothing"):
        holds(box.succeed(alice(f"{first}/check")), "would make", "flume-host.service")
        box.fail(f"test -e {profile}")
        box.fail(f"test -e {units}/flume-host.service")

    with subtest("the first version, by alice alone"):
        holds(box.succeed(alice(f"{first}/switch")), first, "flume-host.service")
        for unit in [
            "flume-host.service",
            "sluice.service",
            "timber-serve.service",
            "boomdrive-sccache-queue.service",
            "boomdrive-sccache-places.service",
            "boomdrive-sccache-places-refresh.timer",
        ]:
            up(unit)
        found = box.succeed(alice("command -v flume")).strip()
        if found != f"{profile}/bin/flume":
            raise Exception(f"alice's login finds flume at {found!r}")
        box.succeed("test -L /home/alice/.config/flume/config.toml")

    flume = pid("flume-host.service")
    queue = pid("boomdrive-sccache-queue.service")
    sluice = pid("sluice.service")

    with subtest("the same version again changes nothing"):
        said = box.succeed(alice(f"{first}/switch"))
        holds(said, "in place already")
        for word in ["boomdrive: link", "boomdrive: remove", "Starting", "Stopping", "Restarting"]:
            if word in said:
                raise Exception(f"the second switch says {said!r}")
        if [pid("flume-host.service"), pid("boomdrive-sccache-queue.service")] != [flume, queue]:
            raise Exception("the second switch restarted a service")
        box.fail(f"test -e {profile}-2-link")

    box.succeed(alice("mkdir -p ~/.local/share/boom && echo kept > ~/.local/share/boom/kept"))

    with subtest("the second version"):
        holds(
            box.succeed(alice(f"{second}/check")),
            "would make",
            "timber-serve.service",
            "boomdrive-sccache-queue.service",
            "boomdrive-millpond-tick.timer",
        )
        box.succeed(alice(f"{second}/switch"))
        up("boomdrive-millpond-tick.timer")
        up("boomdrive-sccache-queue.service")
        box.fail("systemctl --user --machine=alice@.host is-active timber-serve.service")
        box.fail(f"test -L {units}/timber-serve.service")
        if pid("boomdrive-sccache-queue.service") == queue:
            raise Exception("the queue's compiler cache server was not restarted")
        if pid("flume-host.service") != flume or pid("sluice.service") != sluice:
            raise Exception("a service that did not change was restarted")

    with subtest("back to the first"):
        box.succeed(alice(f"{profile}-1-link/switch"))
        up("timber-serve.service")
        box.fail("systemctl --user --machine=alice@.host is-active boomdrive-millpond-tick.timer")
        box.fail(f"test -L {units}/boomdrive-millpond-tick.timer")
        box.succeed(f"test $(readlink -f {profile}) = {first}")
        box.fail(f"test -e {profile}-3-link")
        box.succeed("grep -qx kept /home/alice/.local/share/boom/kept")

    with subtest("the services come up with the machine"):
        box.shutdown()
        started(box)
        up("flume-host.service")
        up("timber-serve.service")

    with subtest("a user who has the module is refused"):
        started(both)
        holds(both.fail(alice(f"{first}/switch")), "NixOS module", "changed nothing")
        both.fail(f"test -e {profile}")
  '';
}
