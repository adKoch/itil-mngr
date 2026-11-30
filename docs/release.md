# Release binaries

The flake builds static Linux binaries of `itil` (musl, no `/nix/store` paths) that run on any Linux machine of
their architecture, without Nix (REQ-004).

| Package | Binary |
|---|---|
| `.#itil-static-x86_64-linux` | x86_64, statically linked |
| `.#itil-static-aarch64-linux` | aarch64, statically linked |

Both build on an x86_64-linux machine: the one for the machine's own architecture natively (its tests run), the
other cross-compiled (its tests are skipped, since the build machine can't run it).

```sh
nix build .#itil-static-x86_64-linux -o result-x86_64
nix build .#itil-static-aarch64-linux -o result-aarch64
file -L result-x86_64/bin/itil result-aarch64/bin/itil   # "statically linked" / "static-pie linked"
```

The first cross build fetches the musl cross C toolchain and builds the aarch64 Rust toolchain, which is not in
the binary cache (about 10 minutes on a 16-core machine); later builds reuse it from the Nix store.

## Trying a binary without Nix
```sh
cp -L result-x86_64/bin/itil ./itil-x86_64
podman run --rm -v "$PWD/itil-x86_64:/usr/local/bin/itil:ro" docker.io/library/debian:stable-slim \
  sh -c 'itil --version && itil --db /tmp/t.db db init && itil --db /tmp/t.db status'
```
`docker` works the same way. Run the aarch64 binary on an aarch64 machine, or under qemu-user
(`qemu-aarch64 ./itil-aarch64 --version`).
