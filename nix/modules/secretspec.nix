# SecretSpec, by a switch of its own, `services.boomdrive.secretspec.enable`,
# which the set's switch turns on by default, a host's own value winning,
# with the set's switch or without
# (each-tool-of-the-set-has-a-switch-of-its-own). Where it is on, the
# module installs `package`, the set's SecretSpec by default, in the
# system profile; a host's own replaces it, and `null` installs none. The
# package is the set's for the host's system by default, so it is the path
# the family's cache holds (the-set-reaches-a-host-from-the-familys-cache).
# SecretSpec reads each key that a host holds for a reader or an MCP
# server, by name, from where the host names
# (secretspec-reads-each-key-a-host-holds-for-a-reader-or-an-mcp-server):
# `provider`, null by default, since no default of the tree can name a
# drive's vault (design Decision 6 of the change
# a-host-the-cloud-serves-runs-agents-as-two-users). Where SecretSpec is
# on with a package and a provider is named, the module renders
# SecretSpec's user-global file at evaluation (toml.nix), `[defaults]`
# with `provider` alone, and darwin.nix and nixos.nix write it for the
# set's user, and agent-users.nix for each agent user, by activate.sh's
# `secretspec`, only where that user has no file of their own
# (the-set-writes-secretspecs-provider-only-where-a-user-has-none). A
# provider is written into the store and into a file, so an empty one, or
# one whose part before its `@` holds a `:`, as a password or a token does,
# fails evaluation, naming the option and never its value
# (no-credential-in-the-repository; design Decision 7). The module writes
# no token: the service account's token is the host's, kept in each
# user's credential store.
{ packages }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.services.boomdrive.secretspec;

  set = import ./set.nix {
    inherit lib packages;
    inherit (pkgs.stdenv.hostPlatform) system;
  };

  render = import ./toml.nix {
    inherit lib;
    root = "services.boomdrive.secretspec";
    header = "# Written by the boomdrive flake's module from services.boomdrive.secretspec.provider, where no file was here; a change goes there, and is written here once this file is removed.";
  };

  # Whether SecretSpec's file is written: SecretSpec on with a package and
  # a provider named.
  writing = cfg.enable && cfg.package != null && cfg.provider != null;

  # The part of a provider's address before its last `@`, past its scheme,
  # or null where it has no `@`: the account, which holds a secret where it
  # holds a `:`.
  accountOf =
    provider:
    let
      past = builtins.match "[A-Za-z][A-Za-z0-9+.-]*:(//)?(.*)" provider;
      rest = if past == null then provider else builtins.elemAt past 1;
      parts = lib.splitString "@" rest;
    in
    if builtins.length parts < 2 then null else lib.concatStringsSep "@" (lib.init parts);
  holdsSecret =
    provider:
    let
      account = accountOf provider;
    in
    account != null && lib.hasInfix ":" account;
in
{
  options.services.boomdrive.secretspec = {
    enable = mkOption {
      type = types.bool;
      default = config.services.boomdrive.enable;
      defaultText = lib.literalExpression "config.services.boomdrive.enable";
      description = "Whether to install SecretSpec, its `package`, and write its user-global file where `provider` names one, with the set's switch or without: on by default where `services.boomdrive.enable` is, so a host without the set's switch turns it on here, and off installs none of it.";
    };

    package = mkOption {
      type = types.nullOr types.package;
      default = set.secretspec;
      defaultText = lib.literalExpression "boomdrive.packages.\${pkgs.stdenv.hostPlatform.system}.secretspec";
      description = "SecretSpec, installed where `services.boomdrive.secretspec.enable` is on; a host's own replaces it, and `null` installs none and writes no file of SecretSpec's.";
    };

    provider = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "onepassword+token://drive-keys";
      description = "Where SecretSpec reads each key, its provider's address, as SecretSpec names it: written to SecretSpec's user-global file, `~/.config/secretspec/config.toml`, under `[defaults]` alone, for the set's user and, with `services.boomdrive.agentUsers.enable`, for each agent user, only where that user has no file there or at SecretSpec's earlier path on macOS. A changed provider is written once the file is removed. None by default, so no file is written. It holds no secret: an empty one, or one whose part before its `@` holds a `:`, fails evaluation, and the service account's token is the host's, kept in each user's credential store.";
    };

    text = mkOption {
      type = types.nullOr types.str;
      readOnly = true;
      internal = true;
      default = if writing then render { defaults.provider = cfg.provider; } else null;
      description = "SecretSpec's user-global file's text as the module renders it at evaluation; none where SecretSpec is not installed or no provider is named.";
    };

    file = mkOption {
      type = types.nullOr types.path;
      readOnly = true;
      internal = true;
      default = if cfg.text == null then null else pkgs.writeText "secretspec-config.toml" cfg.text;
      description = "SecretSpec's user-global file as the module renders it, which each activation writes for each user that has none; none where SecretSpec is not installed or no provider is named.";
    };
  };

  config = lib.mkMerge [
    (lib.mkIf cfg.enable {
      environment.systemPackages = lib.optional (cfg.package != null) cfg.package;
    })

    # A provider that holds a credential fails, whether or not SecretSpec is
    # on, naming the option and never its value.
    (lib.mkIf (cfg.provider != null) {
      assertions = [
        {
          assertion = cfg.provider != "";
          message = "services.boomdrive.secretspec.provider is empty: name SecretSpec's provider, as onepassword+token://<vault>, or leave it null for no file.";
        }
        {
          assertion = !holdsSecret cfg.provider;
          message = "services.boomdrive.secretspec.provider holds a `:` before its `@`, as a password or a token does: name the provider with no secret, as onepassword+token://<vault>, and keep the token in each user's credential store.";
        }
      ];
    })
  ];
}
