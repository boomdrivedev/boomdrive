# README's **Installing with nix**: a Mac's flake with the set's switch on,
# which runs `flume host` and sluice's daemon as services and no runner.
# README shows its own copy, in a shorter layout, which its writers keep
# to this file (record 0049). tools.nix calls its outputs and reads the
# configuration's module.
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    nix-darwin = {
      url = "github:nix-darwin/nix-darwin";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    boomdrive.url = "github:boomdrivedev/boomdrive";
  };

  outputs =
    { nix-darwin, boomdrive, ... }:
    {
      darwinConfigurations.host-a = nix-darwin.lib.darwinSystem {
        modules = [
          boomdrive.darwinModules.default
          {
            # The rest of the host's configuration, system.primaryUser among it.
            services.boomdrive.enable = true;
          }
        ];
      };
    };
}
