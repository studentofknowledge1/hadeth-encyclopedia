#!/usr/bin/env bash
# Signs an APK of scripts/build-android.sh with the release key, which is in a KeePassXC database and nowhere else: the entry
# «Talib Android key», the key itself its attachment talib-android.p12, and the key's password the entry's.
#   scripts/sign-android.sh <database.kdbx> <unsigned.apk> <SHA256SUMS>   # writes the APK without «-unsigned» beside it
# KeePassXC asks for the database's password by itself, twice: for the key's file, then for its password. This script never has
# it. The file is only in a folder of memory ($XDG_RUNTIME_DIR) that nobody else may open, gone at the end however it ends; the
# password goes from KeePassXC straight to apksigner, which runs in the container of packaging/android without a network. The
# APK is given only when its sum was right and it bears the certificate below (another for a trial: TALIB_CERTIFICATE).
set -euo pipefail
[ $# = 3 ] || { sed -n '2,8s/^# \{0,1\}//p' "$0" >&2; exit 2; }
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
: "${XDG_RUNTIME_DIR:?no folder of memory to hold the key in}"
[ "$(stat --file-system --format=%T "$XDG_RUNTIME_DIR")" = tmpfs ] || { echo "$XDG_RUNTIME_DIR is not in memory" >&2; exit 1; }

sum="$(sha256sum "$apk" | cut -c1-64)"
grep -qxF -- "$sum  $name" "$sums" || { echo "FAILED: $name has not the sum that ${sums##*/} says" >&2; exit 1; }
image="$(scripts/build-android.sh --image build)"

umask 077
room="$(mktemp -d "$XDG_RUNTIME_DIR/talib-sign.XXXXXX")"
box="talib-sign-$$"
# shellcheck disable=SC2329  # the trap calls it
clear() {
  trap '' INT TERM HUP
  docker rm --force "$box" > /dev/null 2>&1 || true
  rm -f -- "$room/key/$attachment" "$room/out/signed.apk"
  rmdir -- "$room/key" "$room/out" "$room"
}
trap clear EXIT
trap 'exit 130' INT TERM HUP
mkdir "$room/key" "$room/out"

# in <command…>: in the container, which sees the APK, the key and the folder of what it writes, and no network
in_box() {
  docker run --rm --interactive --init --name "$box" --network none --cap-drop ALL --security-opt no-new-privileges --user "$(id -u):$(id -g)" \
    --volume "$apk:/unsigned.apk:ro" --volume "$room/key:/key:ro" --volume "$room/out:/out" --env HOME=/tmp "$image" "$@"
}

echo "== the key's file, from $entry" >&2
keepassxc-cli attachment-export "$database" "$entry" "$attachment" "$room/key/$attachment"
echo "== its password" >&2
keepassxc-cli show --show-protected --attributes Password "$database" "$entry" \
  | in_box apksigner sign --ks "/key/$attachment" --ks-type PKCS12 --ks-pass stdin --out /out/signed.apk --v4-signing-enabled false /unsigned.apk \
  > /dev/null   # it asks aloud for the password that it is given
rm -f -- "$room/key/$attachment"

found="$(in_box apksigner verify --print-certs /out/signed.apk < /dev/null | sed -n 's/^.*certificate SHA-256 digest: \([0-9a-f]\{64\}\)$/\1/p' | sort -u)"
[ "$found" = "$expected" ] || { echo "FAILED: signed with another key: ${found:-none}, not $expected; nothing is given" >&2; exit 1; }
install -m 644 "$room/out/signed.apk" "$signed.part"
mv "$signed.part" "$signed"
echo "signed: $signed"
sha256sum "$signed"
