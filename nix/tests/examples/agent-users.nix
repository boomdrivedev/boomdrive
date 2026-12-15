# README's **Installing with nix**: the agents' two users, which the
# cloud's setup turns on for a host that nobody sits at, and the provider
# SecretSpec reads each key from. README shows its own copy, which its
# writers keep to this file (an-example-a-test-checks-is-a-file-of-its-own).
# agent-users.nix evaluates it on each platform.
{
  services.boomdrive = {
    agentUsers.enable = true;
    secretspec.provider = "onepassword+token://drive-keys";
  };
}
