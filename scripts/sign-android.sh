#!/usr/bin/env bash
# Signs an APK of scripts/build-android.sh with the release key, which is in a KeePassXC database and nowhere else: the entry
# «Talib Android key», the key itself its attachment talib-android.p12, and the key's password the entry's.
#   scripts/sign-android.sh <database.kdbx> <unsigned.apk> <SHA256SUMS>   # writes the APK without «-unsigned» beside it
# KeePassXC asks for the database's password by itself, twice: for the key's file, then for its password. This script never has
# it. Both go from KeePassXC straight into the container of packaging/android, and neither is a file on this machine: the
# container has no network, writes nowhere but in its own memory, which is never swapped to a disk, and goes with all of it when it
# ends, at the latest after ten minutes, also when this script is killed. The APK is given only when its sum was right, it
# bears the certificate below (another for a trial: TALIB_CERTIFICATE), and it is the unsigned one and a signature, no byte
# more (scripts/apk-same.py).
set -euo pipefail
[ $# = 3 ] || { sed -n '2,11s/^# \{0,1\}//p' "$0" >&2; exit 2; }
database="$(realpath -e "$1")" apk="$(realpath -e "$2")" sums="$(realpath -e "$3")"
cd "$(dirname "$0")/.."
entry='Talib Android key' attachment=talib-android.p12
certificate="${TALIB_CERTIFICATE:-20:86:C9:0C:3C:EA:BA:80:3B:8A:23:36:64:34:F6:35:B8:24:3A:5D:59:E4:63:DC:F3:F7:EF:67:40:96:6E:A4}"
expected="$(tr -d ': ' <<< "$certificate" | tr A-F a-f)"
name="${apk##*/}"
[[ "$name" == *-unsigned.apk ]] || { echo "not an unsigned APK of scripts/build-android.sh: $name" >&2; exit 2; }
signed="${apk%-unsigned.apk}.apk"
[ ! -e "$signed" ] || { echo "$signed is there already" >&2; exit 1; }
command -v keepassxc-cli > /dev/null || { echo "keepassxc-cli is missing: it comes with KeePassXC" >&2; exit 1; }
image="$(scripts/build-android.sh --image build)"

room="$(mktemp -d)"
box="talib-sign-$$"
# shellcheck disable=SC2329  # the trap calls it
clear() {
  trap '' INT TERM HUP
  docker rm --force "$box" > /dev/null 2>&1 || true
  rm -f -- "$room/unsigned.apk" "$room/signed.apk" "$signed.part"
  rmdir -- "$room" || true
}
trap clear EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP

# the sum is of the copy that is signed: nothing can come in its place in between
cp -- "$apk" "$room/unsigned.apk"
sum="$(sha256sum "$room/unsigned.apk" | cut -c1-64)"
grep -qxF -- "$sum  $name" "$sums" || { echo "FAILED: $name has not the sum that ${sums##*/} says" >&2; exit 1; }

# in_box <APK> <command…>: in the container, which sees that APK alone and writes only in its memory
in_box() {
  local seen="$1"
  shift
  docker run --rm --interactive --init --name "$box" --network none --cap-drop ALL --security-opt no-new-privileges \
    --user "$(id -u):$(id -g)" --read-only --tmpfs /tmp:mode=1777,size=512m --env HOME=/tmp --memory 2g --memory-swap 2g \
    --ulimit core=0 --log-driver none --volume "$seen:/given.apk:ro" "$image" timeout 600 "$@"
}

swap="$(in_box "$room/unsigned.apk" cat /sys/fs/cgroup/memory.swap.max < /dev/null)" || true
[ "$swap" = 0 ] || { echo "docker cannot keep a container out of the swap here (it needs cgroup v2): the key could reach the disk" >&2; exit 1; }

# in the container, which expands it. The first scheme would put files in the package, and only Android 6 and before ask for it
# shellcheck disable=SC2016
sign='
  umask 077
  IFS= read -r key
  base64 --decode <<< "$key" > /tmp/key.p12
  unset key
  apksigner sign --ks /tmp/key.p12 --ks-type PKCS12 --ks-pass stdin --alignment-preserved true \
    --v1-signing-enabled false --v2-signing-enabled true --v3-signing-enabled true --v4-signing-enabled false \
    --out /tmp/signed.apk /given.apk > /dev/null   # it asks aloud for the password that it is given
  rm /tmp/key.p12
  cat /tmp/signed.apk'
# the key's file is the first line, in base64, and its password the second, which apksigner reads itself
{
  echo "== the key's file, from $entry" >&2
  # its own --stdout writes the bytes as text, and spoils them; what it says goes to the screen
  { keepassxc-cli attachment-export "$database" "$entry" "$attachment" /dev/fd/3 3>&1 >&2; } | base64 --wrap 0
  echo
  echo "== its password" >&2
  keepassxc-cli show --show-protected --attributes Password "$database" "$entry"
} | in_box "$room/unsigned.apk" bash -euo pipefail -c "$sign" > "$room/signed.apk"

python3 -I scripts/apk-same.py "$room/unsigned.apk" "$room/signed.apk"
found="$(in_box "$room/signed.apk" apksigner verify --print-certs /given.apk < /dev/null | sed -n 's/^.*certificate SHA-256 digest: \([0-9a-f]\{64\}\)$/\1/p' | sort -u)"
[ "$found" = "$expected" ] || { echo "FAILED: signed with another key: ${found:-none}, not $expected; nothing is given" >&2; exit 1; }
install -m 644 "$room/signed.apk" "$signed.part"
mv --no-clobber -- "$signed.part" "$signed"
[ ! -e "$signed.part" ] || { echo "$signed is there already" >&2; exit 1; }
echo "signed: $signed"
sha256sum "$signed"
