#!/usr/bin/env bash
# Builds the app for Android in a container (docker) that has Google's SDK and NDK: nothing of them is on this machine. The image
# (packaging/android) is made at the first run and when its file or the Rust version changes: some minutes.
#   talib_<version>_android-arm64-unsigned.apk     phones and tablets
#   talib_<version>_android-x86_64-unsigned.apk    Android's emulator
# The data is not in them: the app fetches it at its first start (talib-core's data::ARCHIVE). They are not signed, and
# Android installs none so: scripts/sign-android.sh signs them for people, and --test for the emulator.
#   scripts/build-android.sh [out-dir]          # both, into ~/Projects or the folder given, with their sums
#   scripts/build-android.sh --test [target]    # one (x86_64, or aarch64), signed with a throwaway key: target/docker/android/apk/test.apk
#   scripts/build-android.sh --image <build|emulator>    # makes the image when it is missing, and says its name
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
file=packaging/android/Dockerfile
rust="$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/talib-docker"

# image <stage>: its name, by what it is made of
image() {
  local name
  name="talib-build-android-$1:$( (cat "$file"; echo "$rust") | sha256sum | cut -c1-12)"
  if ! docker image inspect "$name" > /dev/null 2>&1; then
    echo "== making the image $name" >&2
    docker build --build-arg RUST="$rust" --target "$1" --tag "$name" - < "$file" >&2
  fi
  echo "$name"
}

# inside <command…>: in the container, on this tree as /src, as this user, with a part of the machine
inside() {
  local cpus=$(($(nproc) * 3 / 4)) memory
  memory="$(awk '/^MemTotal/ { print int($2 / 2) }' /proc/meminfo)"
  [ -z "${CI:-}" ] || cpus="$(nproc)"
  mkdir -p "$cache/cargo" "$cache/gradle" "$cache/android" target/docker/android
  docker run --rm --init --cpus "$cpus" --cpu-shares 256 --memory "${memory}k" --memory-swap "${memory}k" \
    --user "$(id -u):$(id -g)" --volume "$root:/src" --volume "$cache:/cache" --workdir /src/app \
    --env HOME=/tmp --env USER=talib --env XDG_CACHE_HOME=/cache --env CARGO_HOME=/cache/cargo --env CARGO_BUILD_JOBS="$cpus" \
    --env CARGO_TARGET_DIR=/src/target/docker/android --env GRADLE_USER_HOME=/cache/gradle --env ANDROID_USER_HOME=/cache/android \
    --env TALIB_BUILDER_HOME="$HOME" --env TALIB_BUILD "$(image build)" "$@"
}

# build <target…>: the APKs, one for each kind of processor
build() {
  local targets=()
  for target in "$@"; do targets+=(--target "$target"); done
  if [ ! -f app/ui/node_modules/.package-lock.json ] || [ app/ui/package-lock.json -nt app/ui/node_modules/.package-lock.json ]; then
    (cd app/ui && npm ci)
  fi
  # as scripts/build.sh does it
  TALIB_BUILD="r$(git rev-list --count HEAD).g$(git rev-parse --short HEAD)"
  export TALIB_BUILD
  # tauri writes the list of the plugins again without the computer's own; the one in git stays as it is
  local plugins="$root/app/src-tauri/gen/schemas/acl-manifests.json" kept
  kept="$(mktemp)"
  cp "$plugins" "$kept"
  # shellcheck disable=SC2064  # both are known now, and gone at the end
  trap "mv '$kept' '$plugins'" EXIT
  inside ui/node_modules/.bin/tauri android build --ci --apk --split-per-abi "${targets[@]}"
}

outputs=app/src-tauri/gen/android/app/build/outputs/apk
case "${1:-}" in
  --image) image "${2:?build or emulator}" ;;
  --test)
    target="${2:-x86_64}"
    build "$target"
    made=target/docker/android/apk
    mkdir -p "$made"
    cp "$outputs/${target/aarch64/arm64}/release/"*-unsigned.apk "$made/unsigned.apk"
    # shellcheck disable=SC2016  # the container expands it
    inside bash -ec '
      key=$ANDROID_USER_HOME/test.p12 made=/src/target/docker/android/apk
      [ -f "$key" ] || keytool -genkeypair -keystore "$key" -storetype PKCS12 -storepass android -alias test -keyalg EC -groupname secp256r1 \
        -validity 10000 -dname CN=test
      zipalign -f -P 16 4 $made/unsigned.apk $made/aligned.apk
      apksigner sign --ks "$key" --ks-pass pass:android --out $made/test.apk $made/aligned.apk
      rm $made/aligned.apk $made/unsigned.apk'
    du -h "$made/test.apk"
    ;;
  -*) sed -n '2,11s/^# \{0,1\}//p' "$0" >&2; exit 2 ;;
  *)
    mkdir -p "${1:-$HOME/Projects}"
    out="$(realpath "${1:-$HOME/Projects}")"
    build aarch64 x86_64
    names=()
    for kind in arm64 x86_64; do
      name="talib_${version}_android-$kind-unsigned.apk"
      scripts/no-home-path.sh "$outputs/$kind/release/"*-unsigned.apk
      cp "$outputs/$kind/release/"*-unsigned.apk "$out/$name"
      names+=("$name")
    done
    cd "$out"
    sha256sum -- "${names[@]}" | tee "talib_${version}_android_SHA256SUMS"
    du -h -- "${names[@]}"
    ;;
esac
