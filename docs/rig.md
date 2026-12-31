# The build rig

The rig is a Nix shell that builds and runs chora on a machine
without network. It replaces the old conda environments `chora`,
`lint` and `media`. The rig lives in `tools/rig`.

## Entry points

- `tools/rig/run CMD` starts a command in the rig shell.
  Example: `tools/rig/run cargo test --workspace --locked --offline`.
- `tools/rig/offline CMD` starts a command in the rig shell and in a
  network namespace with no route out. Use it for tests and for the
  demo. Example: `tools/rig/offline python3 demo/playbook.py --check`.
- Both scripts read `tools/rig/flake.nix`. The flake lists every tool
  the project needs: rustc, cargo, foot, python3, and the demo
  packages.

## Rules for tools

- Add a tool to `tools/rig/flake.nix`. Do not install tools with
  micromamba, dnf or RPM extraction.
- Run `nix flake update` only after the owner agreed. The update needs
  network.
- The build works offline because `vendor/` holds every crate and
  `.cargo/config.toml` replaces crates-io with it. Both paths are not
  in git. A worktree needs a copy of `vendor/` and `.cargo/config.toml`.
- After a pull that changes `Cargo.lock`, refresh the folder with the
  network once: `cargo vendor --locked vendor`. A stale folder stops the
  build with "failed to select a version for the requirement".

## Build and test commands

- Always build with `--locked --offline`.
- Put the binaries of the rig in a separate target directory:
  `CARGO_TARGET_DIR=$PWD/target/rig`. Never replace
  `target/debug/chora`.
- The acts harness reads the binaries from a directory in `BIN`.
  Build `chora-construct` before you run the acts, or you test an old
  binary: `tools/rig/offline sh -c 'export BIN=$PWD/target/rig/debug;
  cargo build -p chora-construct --locked --offline; python3
  tests/acts/run.py --no-selftest construct'`.
- The demo needs Pillow and numpy for its captures. They are not in
  the flake. They live in a venv at `$HOME/.venvs/chora-demo` and you
  put its `bin` in front of `PATH`. This is a stopgap until the
  packages join the flake.

## Checks that pass in the rig

- `pre-commit run --all-files` passes with the hooks from the flake.
- `mkdocs build --strict` passes.
- `tests/gate-0.9-x11.sh` passes. The screencast gate skips without a
  working encoder.
