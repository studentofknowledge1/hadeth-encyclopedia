#!/usr/bin/env bash
# Tries the packages of scripts/build.sh on clean systems, each in a container that has never seen the app: installs it with
# the system's own tool (which has to find every package it depends on), starts it as an ordinary user, waits until the
# first start has built the content, and takes a picture of the window. It fails when a package does not install, the app
# ends by itself, or the content is not built in 5 minutes. One system after the other, each with half of the processors and at
# most 4 GB of memory; stopping the script stops its container. Needs docker and the net.
#   e2e/packages/clean-systems.sh <folder of the packages> <folder for the logs and pictures> [system…]
# The systems: debian12 ubuntu2204 ubuntu2404 fedora (.deb, .rpm), appimage (Debian 12 with a small LXQt and libgles2), arch.
set -euo pipefail
packages="$(realpath "$1")"; mkdir -p "$2"; shots="$(realpath "$2")"; shift 2
chmod 777 "$shots"
[ $# -gt 0 ] || set -- debian12 ubuntu2204 ubuntu2404 fedora appimage arch
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$(dirname "$0")/../../Cargo.toml" | head -1)"

apt='export DEBIAN_FRONTEND=noninteractive; apt-get update -q && apt-get install -y -q --no-install-recommends xvfb x11-apps imagemagick dbus procps'
# shellcheck disable=SC2016  # the container expands it
start='
useradd -m person
cat > /tmp/try.sh <<"T"
cd ~
Xvfb :9 -screen 0 1280x820x24 > /dev/null 2>&1 & sleep 2
export DISPLAY=:9 LANG=C.UTF-8
dbus-run-session -- $APP > /tmp/app.log 2>&1 & app=$!
for i in $(seq 300); do
  [ -f ~/.local/share/org.talib.hadith/content/built.json ] && break
  kill -0 $app 2> /dev/null || { echo "THE APP ENDED"; cat /tmp/app.log; exit 1; }
  sleep 1
done
[ -f ~/.local/share/org.talib.hadith/content/built.json ] || { echo "NOT BUILT"; cat /tmp/app.log; exit 1; }
echo "built after $i s"
sleep 8
kill -0 $app 2> /dev/null || { echo "THE APP ENDED AFTER THE BUILD"; cat /tmp/app.log; exit 1; }
xwd -root -silent | convert xwd:- /shots/$SYSTEM.png
cat /tmp/app.log
T
chmod +x /tmp/try.sh; su person -s /bin/bash -c "APP=\"$APP\" SYSTEM=$SYSTEM bash /tmp/try.sh"'

container="talib-clean-$$"
cpus=$(($(nproc) / 2)); [ $cpus -gt 0 ] || cpus=1
trap 'docker rm --force "$container" > /dev/null 2>&1 || true' EXIT
trap 'exit 130' INT TERM

try() {
  local system="$1" image app install
  case "$system" in
    debian12) image=debian:12 ;; ubuntu2204) image=ubuntu:22.04 ;; ubuntu2404) image=ubuntu:24.04 ;;
    fedora) image=fedora:latest ;; appimage) image=debian:12 ;; arch) image=archlinux:base ;;
    *) echo "unknown system $system" >&2; return 2 ;;
  esac
  app=talib-app
  case "$system" in
    fedora) install="dnf install -y -q xorg-x11-server-Xvfb xwd ImageMagick dbus-daemon procps-ng /packages/talib-$version-1.x86_64.rpm" ;;
    arch)
      install="pacman -Syu --noconfirm --needed xorg-server-xvfb xorg-xwd imagemagick dbus procps-ng && pacman -U --noconfirm /packages/talib-hadith-bin-$version-1-x86_64.pkg.tar.zst" ;;
    appimage) app="/packages/talib_${version}_amd64.AppImage --appimage-extract-and-run"
      # a small desktop, without the libfribidi that tauri.bundle.json puts in: a system that has it proves nothing of that.
      # libgles2 the AppImage cannot bring: it belongs to the graphics driver of the system
      install="$apt && apt-get install -y -q --no-install-recommends lxqt-core xserver-xorg libgles2
        ! dpkg -s libfribidi0 > /dev/null 2>&1 || { echo 'libfribidi0 is installed'; exit 1; }" ;;
    *) install="$apt && apt-get install -y -q /packages/talib_${version}_amd64.deb" ;;
  esac
  docker run --rm --init --name "$container" --cpus "$cpus" --cpu-shares 256 --memory 4g --memory-swap 4g --shm-size=1g \
    --volume "$packages:/packages:ro" --volume "$shots:/shots" \
    --env APP="$app" --env SYSTEM="$system" "$image" bash -c "set -e; $install; $start" > "$shots/$system.log" 2>&1
}

failed=0
for system in "$@"; do
  # in the background, and waited for: a signal is heard at once
  try "$system" & code=0; wait $! || code=$?
  if [ $code = 0 ]; then echo "$system: passed, $(grep '^built after' "$shots/$system.log")"
  else echo "$system: FAILED"; tail -15 "$shots/$system.log"; failed=1; fi
done
exit $failed
