# The cases on the flake's timber policy, .config/timber.toml, read as
# TOML: what the spec flake-channels holds of the flake's channels and
# installations (`the-persons-machines-take-beta-and-other-peoples-take-stable`):
# the flake's GitHub release follows the flake's stable and attaches both
# outputs of the flake, install.sh and versions.json
# (`the-flakes-github-release-follows-its-stable`;
# `each-release-names-each-tools-version-range`), no host key moves
# stable, and the policy names none of the person's machines. The site's
# installation, `live`, the one that follows beta, is held to the spec site
# (`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber`). One function,
# `findings`, gives a line for each break of the spec, each naming its
# table; the cases run it on the tree's policy and on copies that each
# case changes. timber reads the policy only at a landed revision
# (`the-policy-is-read-from-a-landed-revision`), so a case reads the
# worktree's file itself.
t:
let
  inherit (t) lib;

  policy = builtins.fromTOML (builtins.readFile ../../.config/timber.toml);

  # Whether `line` names `word`, standing on its own: a word's letters,
  # digits, `_` and `-` never run on into it.
  names =
    word: line:
    builtins.match ".*(^|[^A-Za-z0-9_-])${lib.escapeRegex word}([^A-Za-z0-9_-]|$).*" line != null;

  # Each installation of `policy`, as { name; table; }: each table under
  # `installations` that holds `channel` or `target`, and each such table
  # one level below the others, since a file that declares components
  # nests them under their component. Its name is its path under
  # `installations`.
  isInstallation = table: builtins.isAttrs table && (table ? channel || table ? target);
  installations =
    policy:
    lib.concatLists (
      lib.mapAttrsToList (
        name: table:
        if isInstallation table then
          [ { inherit name table; } ]
        else if builtins.isAttrs table then
          lib.concatLists (
            lib.mapAttrsToList (
              inner: table':
              lib.optional (isInstallation table') {
                name = "${name}.${inner}";
                table = table';
              }
            ) table
          )
        else
          [ ]
      ) (policy.installations or { })
    );

  # The flake's GitHub release, as the-flakes-github-release-follows-its-stable
  # gives it, attaching install.sh and versions.json
  # (each-release-names-each-tools-version-range).
  github = {
    channel = "stable";
    runs = {
      ci = "github-actions";
    };
    target = {
      github_release = {
        credential = "boomdrive-releases";
        assets = [
          "install.sh"
          "versions.json"
        ];
      };
    };
  };

  # The site's one installation, its Worker.
  site.live = {
    channel = "beta";
    runs.ci = "github-actions";
    setup = "proto";
    target.cloudflare_workers = {
      folder = "site";
      archive = "boomdrive-site.tar.gz";
      credentials.CLOUDFLARE_API_TOKEN = "cloudflare-sites";
    };
  };

  # A line for each break of flake-channels, and of the spec site's `Each
  # version of the site goes live as it lands`, in `policy`.
  findings =
    policy:
    let
      given = policy.installations.flake.github or null;
    in
    (
      if given == null then
        [ "the policy declares no installations.flake.github, the flake's github_release" ]
      else
        t.expect ((given.channel or null) == github.channel)
          "installations.flake.github, the github_release, follows ${
            toString (given.channel or "no channel")
          }, not stable"
        ++
          t.expect ((given.runs or null) == github.runs)
            "installations.flake.github, the github_release, runs ${
              builtins.toJSON (given.runs or null)
            }, not { ci = \"github-actions\" }"
        ++
          t.expect ((given.target or null) == github.target)
            "installations.flake.github gives the target ${
              builtins.toJSON (given.target or null)
            }, not github_release with credential boomdrive-releases and the assets install.sh and versions.json"
    )
    ++ lib.concatMap (
      installation:
      t.expect (
        installation.name == "flake.github" || !(installation.table.target or { } ? github_release)
      ) "installations.${installation.name} gives a second target github_release"
    ) (installations policy)
    # Every agent on a host signs with the host's key
    # (`every-agent-on-a-host-runs-as-its-persons-user`), so a signer that
    # may claim a promotion is main's workflow or a member's passkey alone.
    ++ lib.concatLists (
      lib.mapAttrsToList (
        name: signer:
        t.expect (
          !(builtins.elem "promotion" (signer.kinds or [ ])) || signer ? workflow || signer ? passkey
        ) "signers.${name} may claim a promotion, and is named by neither workflow nor passkey"
      ) (policy.signers or { })
    )
    # The flake's stable stays timber's given: bound to beta, and moved by
    # a promotion alone.
    ++
      lib.concatMap
        (
          { path, table }:
          t.expect (!(table ? on_each_publish)) "${path} moves on each publish"
          ++ t.expect (
            (table.bound_to or "beta") == "beta"
          ) "${path} is bound to ${toString table.bound_to}, not beta"
        )
        (
          lib.optional (policy.channels.stable or null != null) {
            path = "channels.stable";
            table = policy.channels.stable;
          }
          ++ lib.optional (policy.channels.flake.stable or null != null) {
            path = "channels.flake.stable";
            table = policy.channels.flake.stable;
          }
        )
    # The person's machines take the flake's beta through crew and the
    # repository that keeps them, which orders them, so the flake's policy
    # names none of them
    # (`no-private-text-or-real-host-name-in-the-repository`).
    ++ lib.concatMap (
      { name, table }:
      t.expect (
        name == "site.live" || (table.channel or null) != "beta"
      ) "installations.${name} follows beta, as a machine's installation would"
      ++
        t.expect (!(table ? after))
          "installations.${name} comes after ${toString (table.after or [ ])}, as a machine's installation would"
    ) (installations policy)
    ++
      t.expect ((policy.installations.site or null) == site)
        "installations.site.live is not the site's Worker, which follows beta: installations.site is ${
          builtins.toJSON (policy.installations.site or null)
        }, not ${builtins.toJSON site}";

  # A copy of the tree's policy with `changed` laid over it.
  copy = changed: lib.recursiveUpdate policy changed;
  # The lines of `found` that name `word`.
  naming = word: found: builtins.filter (names word) found;
in
{
  "The flake's GitHub release follows stable" =
    let
      found = naming "github_release" (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A second GitHub release, of beta, is named" =
    let
      found = findings (copy {
        installations.flake.preview = {
          channel = "beta";
          runs = {
            ci = "github-actions";
          };
          target.github_release = {
            credential = "boomdrive-releases";
            assets = [
              "install.sh"
              "versions.json"
            ];
          };
        };
      });
    in
    t.expect (
      naming "preview" found != [ ]
    ) "no finding names installations.flake.preview, a second github_release";

  "A GitHub release that follows beta is named" =
    let
      found = findings (copy {
        installations.flake.github.channel = "beta";
      });
    in
    t.expect (
      naming "stable" (naming "github" found) != [ ]
    ) "no finding names installations.flake.github and stable where it follows beta";

  "A GitHub release with no versions.json is named" =
    let
      found = findings (copy {
        installations.flake.github.target.github_release.assets = [ "install.sh" ];
      });
    in
    t.expect (naming "versions.json" (naming "github" found) != [ ])
      "no finding names installations.flake.github and versions.json where it attaches install.sh alone";

  "No host key moves the flake's stable" =
    let
      found = builtins.filter (line: lib.hasPrefix "signers." line || lib.hasPrefix "channels." line) (
        findings policy
      );
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A host key that may promote is named" =
    let
      found = findings (copy {
        signers.host-a = {
          ssh = "ssh-ed25519 AAAA host-a";
          kinds = [ "promotion" ];
        };
      });
    in
    t.expect (
      naming "signers.host-a" found != [ ]
    ) "no finding names signers.host-a, a host's key that may claim a promotion";

  "A stable that moves on each publish is named" =
    let
      found = findings (copy {
        channels.flake.stable.on_each_publish = true;
      });
    in
    t.expect (
      naming "channels.flake.stable" found != [ ]
    ) "no finding names channels.flake.stable where it moves on each publish";

  "A member's passkey may promote" =
    let
      found = findings (copy {
        signers.alice = {
          passkey = "mbr_7Q2@acme";
          kinds = [ "promotion" ];
        };
      });
    in
    t.expect (naming "alice" found == [ ]) (lib.concatStringsSep "; " (naming "alice" found));

  "The flake's policy names none of the person's machines" =
    let
      found = builtins.filter (lib.hasInfix "as a machine's installation would") (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A host's installation is named" =
    let
      found = findings (copy {
        installations.flake.host-b = {
          channel = "beta";
          after = [ "host-a" ];
        };
      });
    in
    t.expect (
      naming "installations.flake.host-b" found != [ ]
    ) "no finding names installations.flake.host-b, which follows beta after host-a";

  "The site goes live from beta" =
    let
      found = naming "installations.site" (findings policy);
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);

  "A site that waits for stable is named" =
    let
      found = findings (copy {
        installations.site.live.channel = "stable";
      });
    in
    t.expect (
      naming "beta" (naming "site.live" found) != [ ]
    ) "no finding names site.live and beta where the site follows stable";

  "The flake's policy has no finding" =
    let
      found = findings policy;
    in
    t.expect (found == [ ]) (lib.concatStringsSep "; " found);
}
