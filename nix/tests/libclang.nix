# A package built from a Cargo.lock against bindgen's libclang: where the
# lock locks bindgen, whose build script needs libclang, the package's
# build takes nixpkgs' bindgen hook, which gives it libclang and its C
# headers. Without the hook the build fails only once it runs, on Linux
# for want of any libclang in the sandbox. The failure names the package
# and each bindgen the lock locks.
{ lib }:
name: cargoLock: package:
let
  bindgens = map (locked: locked.version) (
    builtins.filter (locked: locked.name == "bindgen") cargoLock.package
  );
  hooked = builtins.any (input: (input.name or "") == "rust-bindgen-hook") (
    package.nativeBuildInputs or [ ]
  );
in
lib.optional (bindgens != [ ] && !hooked)
  "${name} builds without bindgen's hook, and its Cargo.lock locks bindgen ${lib.concatStringsSep ", " bindgens}, whose build finds no libclang"
