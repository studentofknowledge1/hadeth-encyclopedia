#!/usr/bin/env bash
# Updates the AUR package to the app's version, once its release is published: copies packaging/aur/PKGBUILD into a clone of
# the AUR repo with the .deb's sha256 (from the release's sums), writes .SRCINFO and commits. Pushing is left to you.
# The commit's author is the one set in the clone itself, never this machine's. Needs makepkg and curl.
#   git clone ssh://aur@aur.archlinux.org/talib-hadith-bin.git ../talib-hadith-bin   # once, then in it:
#   git config user.name …; git config user.email …                                  # once
#   scripts/aur.sh ../talib-hadith-bin && git -C ../talib-hadith-bin push
#   scripts/aur.sh <clone> <sums file>   # the sums of a file here, not the release's: to try it
set -euo pipefail
[ $# = 1 ] || [ $# = 2 ] || { echo "usage: scripts/aur.sh <clone of the AUR repo> [sums file]" >&2; exit 2; }
repo="$(realpath "$1")"
sums=''
[ $# = 1 ] || sums="$(cat "$2")"
for key in user.name user.email; do
  git -C "$repo" config --local "$key" > /dev/null || { echo "set $key in $repo first: git -C $repo config $key …" >&2; exit 1; }
done
cd "$(dirname "$0")/.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
grep -q "^_ver=$version " packaging/aur/PKGBUILD || { echo "packaging/aur/PKGBUILD: _ver is not the app's version ($version)" >&2; exit 1; }
deb="talib_${version}_amd64.deb"
url="$(sed -n "s/^url='\(.*\)'/\1/p" packaging/aur/PKGBUILD)"
[ $# = 2 ] || sums="$(curl -fsSL "$url/releases/download/v$version/talib_${version}_SHA256SUMS")"
sum="$(awk -v f="$deb" '$2 == f { print $1 }' <<< "$sums")"
[[ "$sum" =~ ^[0-9a-f]{64}$ ]] || { echo "no sha256 for $deb in the sums of v$version" >&2; exit 1; }

sed "s/^sha256sums=('SKIP')$/sha256sums=('$sum')/" packaging/aur/PKGBUILD > "$repo/PKGBUILD"
grep -q "^sha256sums=('$sum')$" "$repo/PKGBUILD"
(cd "$repo" && makepkg --printsrcinfo > .SRCINFO)
git -C "$repo" add PKGBUILD .SRCINFO
git -C "$repo" diff --cached --quiet || git -C "$repo" commit -q -m "Talib al-Hadith $version"
git -C "$repo" --no-pager log -1 --format='%h %s'
