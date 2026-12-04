# README's **Installing with nix**: a host that keeps the set's check
# caches with a larger compiler cache, and keeps one cache of its own
# beside them. README shows its own copy, which its writers keep to this
# file (record 0049; an-example-a-test-checks-is-a-file-of-its-own).
# caches.nix evaluates it on each platform.
{
  services.boomdrive.caches.sccache.size = "50G";
  # cargo's registry, which every run of sluice may then write.
  services.sluice.settings.caches = [ { dir = "~/.cargo/registry"; } ];
}
