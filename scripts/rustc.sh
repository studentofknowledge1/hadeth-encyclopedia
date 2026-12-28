#!/usr/bin/env bash
# The compiler as cargo calls it (.cargo/config.toml): the folders of this machine, which the compiler writes into a program
# for its error messages, get names that say nothing of it. Here and not in RUSTFLAGS: a build that lacked the same flags
# would compile everything again. scripts/no-home-path.sh checks what was built.
set -euo pipefail
root="$(dirname "$(dirname "$(realpath "$0")")")"
names=()
# the last one that fits counts, so the folders inside the home come after it
[ "${#HOME}" -le 1 ] || names+=("--remap-path-prefix=$HOME=home")
names+=("--remap-path-prefix=${RUSTUP_HOME:-$HOME/.rustup}=rustup" "--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo"
  "--remap-path-prefix=$root=talib")
exec "$@" "${names[@]}"
