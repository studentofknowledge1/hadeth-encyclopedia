#!/usr/bin/env bash
# Android's emulator, to try the app scripts/build-android.sh builds: in the container of packaging/android (its stage
# "emulator"), without a window, on /dev/kvm. Nothing of it is on this machine but the image; the phone in it is new at each
# start, and gone at stop. It never touches a device that is connected here.
#   scripts/android-emulator.sh start [api] [WxH] [dpi]   # the API level (one of the image's), the screen's pixels and density
#   scripts/android-emulator.sh adb <args…>               # adb to it (the folder of the APKs is /apk in it)
#   scripts/android-emulator.sh shot <file.png>           # its screen
#   scripts/android-emulator.sh stop
set -euo pipefail
cd "$(dirname "$0")/.."
name=talib-android-emulator
case "${1:-}" in
  start)
    api="${2:-37.0}" size="${3:-1080x2400}" dpi="${4:-420}"
    image="$(scripts/build-android.sh --image emulator)"
    mkdir -p "${TALIB_APK_DIR:=$PWD/target/docker/android/apk}"
    docker run --detach --rm --init --name "$name" --device /dev/kvm --cpus 6 --memory 8g --user "$(id -u):$(id -g)" \
      --volume "$TALIB_APK_DIR:/apk:ro" --env HOME=/tmp/home --env API="$api" --env SIZE="$size" --env DPI="$dpi" "$image" bash -ec '
        avd=$HOME/.android/avd
        mkdir -p $avd/phone.avd
        printf "path=%s\ntarget=android-%s\n" $avd/phone.avd $API > $avd/phone.ini
        cat > $avd/phone.avd/config.ini <<END
AvdId=phone
abi.type=x86_64
disk.dataPartition.size=${DISK:-8G}
hw.cpu.arch=x86_64
hw.cpu.ncore=4
hw.gpu.enabled=yes
hw.keyboard=no
hw.lcd.density=$DPI
hw.lcd.height=${SIZE#*x}
hw.lcd.width=${SIZE%x*}
hw.mainKeys=no
hw.ramSize=3072
image.sysdir.1=system-images/android-$API/default/x86_64/
tag.id=default
END
        exec emulator -avd phone -no-window -no-audio -no-boot-anim -no-snapshot -no-metrics -gpu swiftshader_indirect' > /dev/null
    docker exec "$name" timeout 240 adb wait-for-device shell 'while [ "$(getprop sys.boot_completed)" != 1 ]; do sleep 1; done' \
      || { docker logs --tail 20 "$name" >&2; exit 1; }
    echo "started: Android $api, $size at $dpi dpi"
    ;;
  adb) shift; exec docker exec --interactive "$name" adb "$@" ;;
  shot) docker exec "$name" adb exec-out screencap -p > "${2:?the file to write}" ;;
  stop) docker rm --force "$name" > /dev/null 2>&1 || true ;;
  *) sed -n '2,9s/^# \{0,1\}//p' "$0" >&2; exit 2 ;;
esac
