#!/usr/bin/env bash
# Builds the installer for Windows from Linux, with the gnu target:
# target/x86_64-pc-windows-gnu/release/bundle/nsis/talib_<version>_x64-setup.exe, and prints its SHA-256 and the room it
# asks for, which are for the download page.
# scripts/build.sh does it in a container that has all it needs. Without the container: rustup target add
# x86_64-pc-windows-gnu, mingw-w64 (Arch: mingw-w64-gcc) and NSIS 3.11 (makensis) installed in /usr, where Tauri looks for it.
# The packed data is that of scripts/build.sh, run before, or another folder's (TALIB_PACKED).
#   scripts/build-windows.sh            # this version
#   scripts/build-windows.sh 0.7.7      # the same code as another version, to test an upgrade
set -euo pipefail
cd "$(dirname "$0")/.."
target=x86_64-pc-windows-gnu
packed="$(realpath "${TALIB_PACKED:-target/packed}")"
[ -f "$packed/manifest.json" ] || { echo "$packed is missing: run scripts/build.sh --app first" >&2; exit 1; }
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="${CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER:-x86_64-w64-mingw32-gcc}"
# as scripts/build.sh does it
TALIB_BUILD="r$(git rev-list --count HEAD).g$(git rev-parse --short HEAD)"
export TALIB_BUILD
version="${1:-$(sed -n 's/^ *"version": "\(.*\)",$/\1/p' app/src-tauri/tauri.conf.json)}"
release="${CARGO_TARGET_DIR:-$PWD/target}/$target/release"
# the room the first start needs, by the manifest: in KiB for the installer (app/src-tauri/windows/hooks.nsh). The file
# goes with this run, so that no later build takes the room of other data
room="$(cargo run --quiet --release -p talib-cli -- room --packed "$packed")"
room_kb=$(((room + 1023) / 1024))
define=target/windows-room.nsh
mkdir -p target
trap 'rm -f "$define"' EXIT
printf '!define ROOM_KB %s\n!define ROOM_MANIFEST "%s/manifest.json"\n' "$room_kb" "$packed" > "$define"
ui=()
[ -z "${TALIB_UI_BUILT:-}" ] || ui=(--config '{"build":{"beforeBuildCommand":""}}')
(cd app && ui/node_modules/.bin/tauri build "${ui[@]}" --target "$target" --bundles nsis \
  --config "{\"version\":\"$version\",\"bundle\":{\"resources\":{\"$packed/\":\"data/\"}}}")
scripts/no-home-path.sh "$release/talib-app.exe" app/ui/dist
# Tauri names the file by the program, whose name is Arabic: GitHub changes such letters in the name of a release's file
name="$(sed -n 's/^ *"productName": "\(.*\)",$/\1/p' app/src-tauri/tauri.windows.conf.json)"
setup="$release/bundle/nsis/talib_${version}_x64-setup.exe"
mv "$release/bundle/nsis/${name}_${version}_x64-setup.exe" "$setup"
files_kb="$(sed -n 's/^!define ESTIMATEDSIZE "\(.*\)"$/\1/p' "$release/nsis/x64/installer.nsi")"
sha256sum "$setup"
# the locale is named: the container has none, and sed then takes the letters for bytes
tenths=$((((files_kb + room_kb) * 10 + 1048575) / 1048576))
printf 'ROOM %s جيغابايت (%d KiB of files, %d KiB for the first start)\n' \
  "$(printf '%d.%d' $((tenths / 10)) $((tenths % 10)) | LC_ALL=C.UTF-8 sed 'y/0123456789./٠١٢٣٤٥٦٧٨٩٫/')" "$files_kb" "$room_kb"
