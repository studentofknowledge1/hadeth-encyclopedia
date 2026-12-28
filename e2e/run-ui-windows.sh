#!/usr/bin/env bash
# Runs the UI suites (e2e/*/ui) from Linux against the app on a Windows machine reached by ssh: tauri-driver and
# msedgedriver run there, in the desktop session of the user logged in (an ssh session has no desktop, so by a scheduled
# task), and Robot Framework here drives them through an ssh tunnel. The answers compared come from talib-cli here, on
# the same data. The machine, once: OpenSSH's server with a key, and in WIN_DIR's drv/ tauri-driver.exe (cargo install
# tauri-driver --target x86_64-pc-windows-gnu --root <folder>, on Linux) and msedgedriver.exe of WebView2's version there
# (https://msedgedriver.microsoft.com/<version>/edgedriver_win64.zip; the first number has to be the same).
#   WIN_HOST=user@host e2e/run-ui-windows.sh [robot arguments...]
# WIN_HOST     the machine (ssh with a key), its user logged in at the desktop, the screen unlocked
# WIN_DIR      a folder of the tests' own there, with drv/tauri-driver.exe and drv/msedgedriver.exe (WebView2's version)
# WIN_APP      the app there (default: where the installer puts it)
# WIN_CONTENT  its built data there: content.db and index/ (default: where the app builds it)
# WIN_ENV      more variables of the app, "NAME=value;NAME=value"
# DRIVER_PORT  the tunnel's port here (default 4544)
# TALIB_CLI, TALIB_DATA  talib-cli and data/ here (default: target/release/talib-cli and data/ of this folder)
set -euo pipefail
cd "$(dirname "$0")"
: "${WIN_HOST:?user@host of the Windows machine}"
dir="${WIN_DIR:-C:\\Temp\\talib-win}"
port="${DRIVER_PORT:-4544}"
control="$(mktemp -u "${XDG_RUNTIME_DIR:-/tmp}/talib-win-XXXXXX")"
work="$dir\\run"
task="talib-e2e-driver"
on() { ssh -o BatchMode=yes -o LogLevel=ERROR -S "$control" "$WIN_HOST" "$@"; }
finish() {
  on "schtasks /end /tn $task & schtasks /delete /f /tn $task & taskkill /f /im tauri-driver.exe /im msedgedriver.exe & rmdir /s /q $work" >/dev/null 2>&1 || true
  ssh -S "$control" -O exit "$WIN_HOST" 2>/dev/null || true
}
trap finish EXIT
ssh -fNM -S "$control" -o BatchMode=yes -o LogLevel=ERROR -o ExitOnForwardFailure=yes -o ServerAliveInterval=30 \
  -L "$port:127.0.0.1:4444" "$WIN_HOST"
local_data="$(on 'echo %LOCALAPPDATA%' | tr -d '\r')"
app="${WIN_APP:-$local_data\\talib\\talib-app.exe}"
content="${WIN_CONTENT:-$local_data\\org.talib.hadith\\content}"
on "if exist $work rmdir /s /q $work" || true
{
  printf '@echo off\r\n'
  printf 'set "%s"\r\n' "TALIB_CONTENT_DB=$content\\content.db" "TALIB_INDEX_DIR=$content\\index" "TALIB_USER_DB=$work\\user.db"
  if [ -n "${WIN_ENV:-}" ]; then tr ';' '\n' <<< "$WIN_ENV" | while IFS= read -r v; do printf 'set "%s"\r\n' "$v"; done; fi
  printf '"%s\\drv\\tauri-driver.exe" --native-driver "%s\\drv\\msedgedriver.exe" > "%s\\driver.log" 2>&1\r\n' "$dir" "$dir" "$work"
} | on "mkdir $work & more > $work\\driver.cmd"
# at the normal priority: a task's own is low, for the processor and the disk, and the app would have it too
on "powershell -NoProfile -EncodedCommand $(iconv -t UTF-16LE <<P | base64 -w0
\$a = New-ScheduledTaskAction -Execute conhost.exe -Argument '--headless cmd /c $work\driver.cmd'
\$p = New-ScheduledTaskPrincipal -UserId \$env:USERNAME -LogonType Interactive
\$s = New-ScheduledTaskSettingsSet -Priority 4 -AllowStartIfOnBatteries -ExecutionTimeLimit 0
Register-ScheduledTask -Force -TaskName $task -Action \$a -Principal \$p -Settings \$s | Out-Null
Start-ScheduledTask -TaskName $task
P
)" >/dev/null 2>&1
for i in $(seq 60); do
  curl -s -o /dev/null --max-time 2 "http://127.0.0.1:$port/status" && break
  [ "$i" = 60 ] && { echo "no driver on $WIN_HOST:" >&2; on "type $work\\driver.log" >&2; exit 1; }
  sleep 0.5
done
args=("$@")
[ ${#args[@]} -eq 0 ] && args=(smoke/ui/app-start.robot shell/ui books/ui hadith/ui narrators/ui takhreej/ui services/ui search/ui reference/ui scholars/ui compare/ui user-data/ui)
data="${TALIB_DATA:-$PWD/../data}"
# the page's storage of this run alone, kept from one start of the app to the next
export TALIB_WEBVIEW_DIR="$work\\webview"
export TALIB_CONTENT_DB="$data/content.db" TALIB_INDEX_DIR="$data/index"
# not-windows: the suites that stand a shell script in for the browser or for the app
"${ROBOT:-../.venv/bin/robot}" --exclude not-windows --outputdir "${ROBOT_OUT:-results/windows}" -v "DRIVER_URL:http://127.0.0.1:$port" \
  -v "APP_BINARY:$app" -v "TALIB_CLI:${TALIB_CLI:-$PWD/../target/release/talib-cli}" "${args[@]}"
