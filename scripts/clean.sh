#!/usr/bin/env bash
# Frees the room the builds take: Rust never deletes what its older builds left. It lists what would go, with its size, and
# asks before deleting. Everything it deletes is made again by the next build; the data, the packed data (target/packed) and
# the packages in ~/Projects are never touched.
#   scripts/clean.sh          # the test builds (target/debug, by far the largest), leftovers of the packages, old images,
#                             # and what was built of our own crates before their last builds (cargo keeps every one)
#   scripts/clean.sh --all    # also the app built (target/release) and what the containers keep: the next build of all the
#                             # packages starts from nothing
#   … --yes                   # without asking
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/talib-docker"
all='' yes=''
for option in "$@"; do
  case "$option" in
    --all) all=1 ;;
    --yes) yes=1 ;;
    *) sed -n '2,/^set /{/^#/s/^# \{0,1\}//p}' "$0" >&2; exit 2 ;;
  esac
done

shopt -s nullglob
folders=(target/debug target/release/incremental target/release/bundle target/docker/*/release/bundle
  target/docker/*/*/release/bundle "$cache/out")
[ -z "$all" ] || folders=(target/debug target/release target/docker "$cache")
there=()
for folder in "${folders[@]}"; do
  [ -d "$folder" ] || continue
  # a link to another place is not of the builds: it stays, and what it leads to
  case "$(realpath "$folder")" in
    "$(realpath target)"/* | "$(realpath -m "$cache")" | "$(realpath -m "$cache")"/*) there+=("$(realpath "$folder")") ;;
    *) echo "left alone, it leads out of the builds' folders: $folder" >&2 ;;
  esac
done

# the older builds of our crates and their tests in the folders that stay: the three newest of each kind of file are kept (the
# app, the command line and the tests may each want another); of a crate cleared by mistake the next build makes that one again
old=()
if [ -z "$all" ]; then
  ours="$(for file in crates/*/tests/*.rs; do basename "$file" .rs; done | paste -sd ' ')"
  for deps in target/release/deps target/docker/*/release/deps target/docker/*/*/release/deps; do
    [ -d "$deps" ] || continue
    mapfile -t -O "${#old[@]}" old < <(find "$PWD/$deps" -maxdepth 1 -type f -printf '%T@ %p\n' | sort -rn | cut -d' ' -f2- \
      | awk -v ours="$ours" 'BEGIN { n = split(ours, names, " "); for (i = 1; i <= n; i++) test[names[i]] = 1 }
          { kind = $0; sub(/.*\//, "", kind); name = kind; sub(/-[0-9a-f]+(\..*)?$/, "", name); sub(/-[0-9a-f]+/, "", kind) }
          (name ~ /^(lib)?talib_/ || name in test) && ++seen[kind] > 3')
  done
fi

# the images of the builds: without --all the newest of each system stays (docker lists the newest first)
images=() docker=''
if docker info > /dev/null 2>&1; then
  docker=1
  for system in linux windows; do
    mapfile -t made < <(docker images --format '{{.Repository}}:{{.Tag}}' "talib-build-$system")
    if [ -n "$all" ]; then images+=("${made[@]}"); else images+=("${made[@]:1}"); fi
  done
fi

# busy: a build of this tree is running, or a program from one of the folders that would go
busy() {
  if [ -n "$docker" ] && docker ps --format '{{.Image}}' | grep '^talib-build-'; then return 0; fi
  local process exe folder
  for process in /proc/[0-9]*; do
    exe="$(readlink "$process/exe" 2> /dev/null)" || continue
    if [[ "${exe##*/}" == cargo && "$(readlink "$process/cwd" 2> /dev/null)/" == "$root/"* ]]; then echo "$exe"; return 0; fi
    for folder in "${there[@]}"; do
      if [[ "$exe" == "$folder/"* ]]; then echo "$exe"; return 0; fi
    done
  done
  return 1
}

[ $((${#there[@]} + ${#images[@]} + ${#old[@]})) -gt 0 ] || { echo "nothing to clean"; exit 0; }
[ ${#there[@]} = 0 ] || du -shc "${there[@]}"
[ ${#old[@]} = 0 ] || printf '%s\0' "${old[@]}" | du -ch --files0-from=- | awk -v n=${#old[@]} 'END { print $1 "\t" n " files of older builds of our crates" }'
for image in "${images[@]}"; do echo "image $image ($(docker images --format '{{.Size}}' "$image"))"; done
if running="$(busy)"; then echo "in use now, nothing deleted: $running" >&2; exit 1; fi
if [ -z "$yes" ]; then
  read -r -p "delete these? [y/N] " answer || answer=''
  [[ "$answer" == [yY] ]] || { echo "nothing deleted"; exit 0; }
  # a build may have begun while the question stood
  if running="$(busy)"; then echo "in use now, nothing deleted: $running" >&2; exit 1; fi
fi
room() { df --output=avail -k "$root" | tail -1; }
before="$(room)"
[ ${#there[@]} = 0 ] || rm -r "${there[@]}"
[ ${#old[@]} = 0 ] || printf '%s\0' "${old[@]}" | xargs -0 rm -f --
[ ${#images[@]} = 0 ] || docker rmi "${images[@]}" > /dev/null
after="$(room)"
awk -v b="$before" -v a="$after" 'BEGIN { printf "freed: %.1f GB; free on the disk now: %.1f GB\n", (a - b) / 1048576, a / 1048576 }'
