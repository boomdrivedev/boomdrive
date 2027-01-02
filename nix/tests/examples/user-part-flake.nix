{
  inputs.boomdrive.url = "github:boomdrivedev/boomdrive";
  outputs =
    { boomdrive, ... }:
    {
      packages.aarch64-linux.default = boomdrive.lib.userPart.aarch64-linux {
        user = "alice";
        settings.services.boomdrive.enable = true;
      };
    };
}
