#!/usr/bin/env bash
# scripts/build.sh with no option: the packages of every system, each system's in a container (packaging/linux,
# packaging/windows); Arch's is the .deb repacked (packaging/aur/PKGBUILD), in Arch's own image. The images are made at
# the first run and when their file or the Rust version changes; what the builds keep for the next one is in target/docker and
# ~/.cache/talib-docker. The first run takes long (two builds from nothing).
# Each package is in the folder asked for as soon as it is done; what failed is said at the end, and the exit code is 1.
# When all are made and whole, what the builds left is deleted (scripts/clean.sh), but not with --keep after the folder.
# A step that has not ended after TALIB_STEP_LIMIT (30m) is stopped and has failed. Stopping this script stops them all.
# With --only <step> after the folder, one step, for machines that divide them (.github/workflows/release.yml): "shared" makes
# what the others share, and needs data/; linux and windows make their packages of it, without data/; arch makes its own of the
# .deb in that folder. Nothing is deleted then, and no sums are written.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
mkdir -p "$1"
out="$(realpath "$1")"
case "$out/" in "$root"/*) echo "the packages go outside the repo, not in $out" >&2; exit 2 ;; esac
only=''
[ "${2:-}" != --only ] || only="${3:?which step}"
case "$only" in
  '' | linux | windows | arch) ;;
  shared) exec scripts/build.sh --shared ;;
  *) echo "no such step: $only (shared, linux, windows, arch)" >&2; exit 2 ;;
esac
if { [ "$only" = linux ] || [ "$only" = windows ]; } && { [ ! -f target/packed/manifest.json ] || [ ! -f app/ui/dist/index.html ]; }; then
  echo "what the packages share is missing: scripts/build.sh --only shared" >&2
  exit 1
fi
docker info > /dev/null 2>&1 || { echo "docker is missing or not running; the app alone needs none: scripts/build.sh --app" >&2; exit 1; }
[ -z "$(git status --porcelain --untracked-files=no)" ] || echo "NOTE: there are uncommitted changes: the packages will bear the last commit's name" >&2

rust="$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
grep -q "^_ver=$version " packaging/aur/PKGBUILD || { echo "packaging/aur/PKGBUILD: _ver is not the app's version ($version)" >&2; exit 1; }
cache="${XDG_CACHE_HOME:-$HOME/.cache}/talib-docker"
logs=target/docker/logs
made="$cache/out"   # where the steps write; a whole package goes on to $out at once
limit="${TALIB_STEP_LIMIT:-30m}"
mkdir -p "$cache/cargo" "$cache/tauri" "$logs"
[ ! -d "$made" ] || rm -r "$made"
mkdir -p "$made"
rm -f "$logs"/*.log

# the machine stays usable: the two containers together have at most three quarters of the processors and half of the memory,
# and give way to other work; one alone may have as much as the two, and all of a machine that is there for it (CI)
cpus=$(($(nproc) * 3 / 8)) memory="$(awk '/^MemTotal/ { print int($2 / 4) }' /proc/meminfo)"
if [ -n "$only" ]; then
  cpus=$((cpus * 2)) memory=$((memory * 2))
  [ -z "${CI:-}" ] || { cpus="$(nproc)"; memory=$((memory * 2)); }
fi
[ "$cpus" -gt 0 ] || cpus=1

image() { echo "talib-build-$1:$( (cat "packaging/$1/Dockerfile"; echo "$rust") | sha256sum | cut -c1-12)"; }

# start <step> <command…>: in the background, with its time limit; the output goes to a log
declare -A pid=() began=()
start() {
  local name="$1"; shift
  timeout --kill-after=20 "$limit" "$@" > "$logs/$name.log" 2>&1 &
  pid[$name]=$!
  began[$name]=$SECONDS
  echo "== $name: started ($logs/$name.log)"
}

# start_inside <system> <command…>: the same in the system's container, on this tree as /src, as this user. The paths of this
# machine are in neither of their packages.
start_inside() {
  local system="$1"; shift
  mkdir -p "target/docker/$system"
  start "$system" docker run --rm --init --name "talib-build-$system-$$" --cpus "$cpus" --cpu-shares 256 \
    --memory "${memory}k" --memory-swap "${memory}k" \
    --user "$(id -u):$(id -g)" --volume "$root:/src" --volume "$cache:/cache" --volume "$made:/out" --workdir /src \
    --env HOME=/tmp --env XDG_CACHE_HOME=/cache --env CARGO_HOME=/cache/cargo \
    --env CARGO_TARGET_DIR="/src/target/docker/$system" --env CARGO_BUILD_JOBS="$cpus" \
    --env TALIB_UI_BUILT=1 --env TALIB_BUILDER_HOME="$HOME" --env USER=talib "$(image "$system")" "$@"
}

# a container goes on when the command that started it is stopped: it is ended by its name
remove_container() { docker rm --force "talib-build-$1-$$" > /dev/null 2>&1 || true; }

stop_all() {
  trap '' INT TERM
  local name
  for name in "${!pid[@]}"; do kill "${pid[$name]}" 2> /dev/null || true; done
  remove_container linux
  remove_container windows
  remove_container arch
  wait
}
trap stop_all EXIT
trap 'echo "stopped: what was running is ended" >&2; exit 130' INT TERM

# deliver: the whole packages of $made go to the folder asked for (those still being written end in .part)
done_files=()
deliver() {
  local file name
  for file in "$made"/*; do
    name="${file##*/}"
    [ -f "$file" ] && [[ "$name" != *.part ]] || continue
    mv "$file" "$out/.$name.part" && mv "$out/.$name.part" "$out/$name"
    done_files+=("$name")
    echo "   $out/$name ($(du -h "$out/$name" | cut -f1))"
  done
}

# finish: waits for the steps started, gives what they made, and once a minute says where each is. The steps that failed are
# added to $failed
failed=''
finish() {
  local name code took said=$SECONDS
  while [ ${#pid[@]} -gt 0 ]; do
    sleep 2 & wait $!
    for name in "${!pid[@]}"; do
      if kill -0 "${pid[$name]}" 2> /dev/null; then
        [ $((SECONDS - said)) -lt 60 ] || echo "   $name, $((SECONDS - began[$name])) s: $(tail -c 300 "$logs/$name.log" | tr '\r' '\n' | grep . | tail -1 | cut -c1-120 || true)"
        continue
      fi
      code=0
      wait "${pid[$name]}" || code=$?
      took="$((SECONDS - began[$name])) s"
      unset "pid[$name]"
      if [ $code = 0 ]; then
        echo "== $name: done in $took"
        continue
      fi
      failed+=" $name"
      remove_container "$name"
      echo "== $name: FAILED after $took$([ $code != 124 ] && [ $code != 137 ] || echo ", stopped at its limit of $limit") ($logs/$name.log)" >&2
      tail -25 "$logs/$name.log" >&2
    done
    [ $((SECONDS - said)) -lt 60 ] || said=$SECONDS
    deliver
  done
}

systems=(linux windows)
case "$only" in linux | windows) systems=("$only") ;; arch) systems=() ;; esac
for system in "${systems[@]}"; do
  docker image inspect "$(image "$system")" > /dev/null 2>&1 && continue
  start "image-$system" docker build --build-arg RUST="$rust" --tag "$(image "$system")" --file "packaging/$system/Dockerfile" "$made"   # an empty folder: it needs nothing of the tree
done
finish
[ -z "$failed" ] || { echo "not made:$failed; nothing was built" >&2; exit 1; }

start_linux() { start_inside linux scripts/package-linux.sh /out; }
start_windows() {
  # shellcheck disable=SC2016  # the container expands it
  start_inside windows bash -c 'scripts/build-windows.sh && setup="talib_$1_x64-setup.exe" \
    && cp "$CARGO_TARGET_DIR/x86_64-pc-windows-gnu/release/bundle/nsis/$setup" "/out/$setup.part" && mv "/out/$setup.part" "/out/$setup"' - "$version"
}
# start_arch: Arch's package of the .deb in $out. In a container too: makepkg writes what is installed on its machine into the
# package. It wants no root, and its fakeroot is slow where very many files may be open
start_arch() {
  # shellcheck disable=SC2016  # the container expands it
  start arch docker run --rm --init --name "talib-build-arch-$$" --cpus "$cpus" --cpu-shares 256 --ulimit nofile=1024:524288 \
    --user "$(id -u):$(id -g)" --volume "$root/packaging/aur/PKGBUILD:/aur/PKGBUILD:ro" --volume "$out:/deb:ro" --volume "$made:/out" \
    --env HOME=/tmp archlinux:base-devel bash -ec 'mkdir /tmp/talib && cd /tmp/talib && cp /aur/PKGBUILD "/deb/$1" .
      PKGDEST=/tmp makepkg --nodeps --noconfirm
      cd /tmp
      for file in *.pkg.tar.zst; do cp "$file" "/out/$file.part"; mv "/out/$file.part" "/out/$file"; done' - "talib_${version}_amd64.deb"
}

case "$only" in
  linux) start_linux; finish ;;
  windows) start_windows; finish ;;
  arch)
    [ -f "$out/talib_${version}_amd64.deb" ] || { echo "$out has no talib_${version}_amd64.deb: scripts/build.sh --only linux" >&2; exit 1; }
    start_arch
    finish
    ;;
  *)
    start shared env CARGO_BUILD_JOBS="$((cpus * 2))" nice -n 10 scripts/build.sh --shared
    finish
    if [ -z "$failed" ]; then
      start_linux
      start_windows
      finish
      if [[ "$failed" != *linux* ]]; then
        start_arch
        finish
      else
        failed+=" arch (not tried: it is made of the .deb)"
      fi
    else
      failed+=" linux windows arch (not tried: they need what is shared)"
    fi
    ;;
esac

if [ ${#done_files[@]} -gt 0 ] && [ -z "$only" ]; then
  (cd "$out" && sha256sum -- "${done_files[@]}" > "talib_${version}_SHA256SUMS")
  echo "built, in $out:"
  (cd "$out" && du -h -- "${done_files[@]}" "talib_${version}_SHA256SUMS")
fi
grep -h '^ROOM' "$logs/windows.log" 2> /dev/null || true
[ -z "$failed" ] || { echo "FAILED:$failed" >&2; exit 1; }

# whole: the list of what is in it can be read to its end (Arch's, .deb, .rpm); the two programs begin as such
for file in "${done_files[@]}"; do
  case "$file" in
    *.AppImage) [ "$(head -c 4 "$out/$file" | tail -c 3)" = ELF ] ;;
    *.exe) [ "$(head -c 2 "$out/$file")" = MZ ] ;;
    *.deb) bsdtar -xOf "$out/$file" 'data.tar*' | bsdtar -tf - > /dev/null ;;
    *) bsdtar -tf "$out/$file" > /dev/null ;;
  esac || { echo "FAILED: $out/$file is not whole" >&2; exit 1; }
done
expected=5
case "$only" in linux) expected=3 ;; windows | arch) expected=1 ;; esac
[ ${#done_files[@]} = $expected ] || { echo "FAILED: ${#done_files[@]} packages, not $expected" >&2; exit 1; }
[ -z "$only" ] || exit 0

[ "${2:-}" != --keep ] || exit 0
echo "== deleting what the builds left (scripts/clean.sh; --keep leaves it)"
# the packages are made: a cleaning refused, because another build is running, is no failure of theirs
scripts/clean.sh --yes || echo "not cleaned; later: scripts/clean.sh" >&2
