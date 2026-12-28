"""A Windows machine reached by ssh (WIN_HOST=user@host, a key, the user logged in at the desktop): commands, files, and
programs started in the user's session, which an ssh session is not in (a scheduled task starts them)."""
import base64
import contextlib
import csv
import functools
import json
import os
import pathlib
import subprocess
import time
from types import SimpleNamespace

from robot.api import logger

OPTIONS = ["-o", "BatchMode=yes", "-o", "LogLevel=ERROR"]
TASK = "talib-e2e"
# the columns of `schtasks /query /v /fo csv`
STATUS, RESULT = 3, 6
# the program's name on Windows (app/src-tauri/tauri.windows.conf.json); its folder's is Latin (windows/hooks.nsh)
NAME = "موسوعة طالب الحديث"
# and its icon's on the desktop (windows/hooks.nsh)
ICON = "طالب الحديث"
UNINSTALL = f"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{NAME}"
# started on the desktop: walks the installer to the folder's page, writes the texts of each page into a file, ends it
PAGES = r"""
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$all = [Windows.Automation.Condition]::TrueCondition
$setup = Start-Process -PassThru '@SETUP@'
function Window { [Windows.Automation.AutomationElement]::RootElement.FindFirst('Children', (New-Object Windows.Automation.PropertyCondition(
  [Windows.Automation.AutomationElement]::ProcessIdProperty, $setup.Id))) }
$lines = @()
for ($i = 0; $i -lt 100; $i++) {
  Start-Sleep -Milliseconds 700
  $window = Window
  if (-not $window) { continue }
  $parts = @($window.FindAll('Descendants', $all))
  $lines += $window.Current.Name
  $lines += $parts | ForEach-Object { $_.Current.Name } | Where-Object { $_ }
  $folder = $parts | Where-Object { $_.Current.ClassName -eq 'Edit' }
  if ($folder) { $lines += $folder.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).Current.Value; break }
  $over = $parts | Where-Object { $_.Current.Name -eq 'التثبيت فوقها' }
  $chosen = $parts | Where-Object { $_.Current.ClassName -eq 'Button' -and $_.Current.ControlType.ProgrammaticName -like '*RadioButton' } |
    Where-Object { $_.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Current.IsSelected }
  if ($chosen) { $lines += "offered: $($chosen.Current.Name)" }
  if ($over) { $over.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Select(); Start-Sleep -Milliseconds 300 }
  $next = $parts | Where-Object { $_.Current.ClassName -eq 'Button' -and $_.Current.AutomationId -eq '1' }
  if ($next) { $next.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke() }
}
Stop-Process -Id $setup.Id
[IO.File]::WriteAllLines('@OUT@', $lines)
"""
# started on the desktop: goes through the installer as a person does, to its end. On the last page it sets the box of the
# icon as asked and clears that of starting the program
THROUGH = r"""
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$all = [Windows.Automation.Condition]::TrueCondition
$setup = Start-Process -PassThru '@SETUP@'
for ($i = 0; $i -lt 200 -and -not $setup.HasExited; $i++) {
  Start-Sleep -Milliseconds 700
  $window = [Windows.Automation.AutomationElement]::RootElement.FindFirst('Children', (New-Object Windows.Automation.PropertyCondition(
    [Windows.Automation.AutomationElement]::ProcessIdProperty, $setup.Id)))
  if (-not $window) { continue }
  $parts = @($window.FindAll('Descendants', $all))
  $parts | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.CheckBox' } | ForEach-Object {
    $wanted = if ($_.Current.Name -eq 'أضف اختصارًا على سطح المكتب') { '@ICON@' } else { 'Off' }
    $box = $_.GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern)
    if ($box.Current.ToggleState -ne $wanted) { $box.Toggle() }
  }
  $next = $parts | Where-Object { $_.Current.ClassName -eq 'Button' -and $_.Current.AutomationId -eq '1' -and $_.Current.IsEnabled }
  if ($next) { $next.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke() }
}
if (-not $setup.HasExited) { Stop-Process -Id $setup.Id; exit 1 }
"""
_ours: list[bool] = []


def _host() -> str:
    host = os.environ.get("WIN_HOST", "")
    if not host:
        raise AssertionError("WIN_HOST=user@host names the Windows machine")
    return host


def on_windows_machine(command: str, timeout: float = 600) -> str:
    """Runs a cmd command there; returns what it printed. Fails when the command fails."""
    done = subprocess.run(["ssh", *OPTIONS, _host(), command], capture_output=True, timeout=float(timeout), check=False)
    out = (done.stdout + done.stderr).decode("utf-8", "replace").replace("\r", "").strip()
    if done.returncode != 0:
        raise AssertionError(f"{command}: {done.returncode}: {out}")
    return out


def folder_of_windows(name: str) -> str:
    """The value of a variable there, as APPDATA."""
    return on_windows_machine(f"echo %{name}%")


@functools.lru_cache
def places_of_the_app() -> SimpleNamespace:
    """Where the installer and the app keep things there: the program, its entry in the start menu, the built content's
    folder (local), the person's (roaming)."""
    local, roaming = folder_of_windows("LOCALAPPDATA"), folder_of_windows("APPDATA")
    return SimpleNamespace(
        program=f"{local}\\talib", menu=f"{roaming}\\Microsoft\\Windows\\Start Menu\\Programs\\{NAME}.lnk",
        named=f"{local}\\{NAME}", local=f"{local}\\org.talib.hadith", roaming=f"{roaming}\\org.talib.hadith")


def powershell_there(script: str) -> str:
    """Runs a PowerShell script there; returns what it printed, in UTF-8 whatever the machine's code page."""
    script = "$ProgressPreference = 'SilentlyContinue'; [Console]::OutputEncoding = [Text.Encoding]::UTF8; " + script
    return on_windows_machine(f"powershell -NoProfile -EncodedCommand {base64.b64encode(script.encode('utf-16-le')).decode('ascii')}")


def names_of_the_app() -> SimpleNamespace:
    """What the machine calls the app: in the list of installed programs, and in the properties of its file."""
    listed = powershell_there(f"(Get-ItemProperty 'Registry::{UNINSTALL.replace('HKCU', 'HKEY_CURRENT_USER')}').DisplayName")
    described = powershell_there(f"(Get-Item '{places_of_the_app().program}\\talib-app.exe').VersionInfo.FileDescription")
    return SimpleNamespace(listed=listed, described=described)


def texts_of_the_installer(setup: str) -> list[str]:
    """The texts of the installer's pages up to that of the folder, where it is ended: nothing is installed.
    Over another version its page's choice is written («offered: …»), then «التثبيت فوقها» chosen: over a newer one it offers to
    remove that first."""
    folder = setup.rpartition("\\")[0]
    out, script = f"{folder}.pages.txt", f"{folder}.pages.ps1"
    powershell_there(f"if (Test-Path '{out}') {{ Remove-Item '{out}' }}")
    _run_script_on_the_desktop(script, PAGES.replace("@SETUP@", setup).replace("@OUT@", out))
    return powershell_there(f"Get-Content -Encoding UTF8 '{out}'").splitlines()


def go_through_the_installer(setup: str, icon: bool) -> None:
    """Installs by the installer's windows, the last page's box of the icon on the desktop ticked or not."""
    folder = setup.rpartition("\\")[0]
    _run_script_on_the_desktop(f"{folder}.through.ps1", THROUGH.replace("@SETUP@", setup).replace("@ICON@", "On" if icon else "Off"))


def _run_script_on_the_desktop(script: str, text: str) -> None:
    """Writes a PowerShell script there, longer than a command may be, and runs it in the user's session."""
    text = base64.b64encode(("\ufeff" + text).encode()).decode("ascii")
    for start in range(0, len(text), 2000):
        powershell_there(f"Add-Content -Encoding Ascii '{script}.b64' '{text[start:start + 2000]}'")
    powershell_there(f"[IO.File]::WriteAllBytes('{script}', [Convert]::FromBase64String((Get-Content '{script}.b64') -join '')); "
                     f"Remove-Item '{script}.b64'")
    run_on_the_desktop(f'"powershell.exe" -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File {script}')


def icons_on_the_desktop() -> list[str]:
    """The names of the icons on the desktop that have the program's short name in theirs: the full name has it too."""
    return powershell_there(f"Get-ChildItem ([Environment]::GetFolderPath('Desktop')) -Filter '*{ICON}*.lnk' | "
                            "Sort-Object Name | ForEach-Object BaseName").splitlines()


def put_an_icon_on_the_desktop(name: str, target: str) -> None:
    """Puts there a shortcut to the program, over one of the same name. It is made under a Latin name, then moved: the
    object that makes it takes no letters outside the machine's code page."""
    powershell_there("$desktop = [Environment]::GetFolderPath('Desktop'); $made = \"$env:TEMP\\talib-e2e.lnk\"; "
                     f"$icon = (New-Object -ComObject WScript.Shell).CreateShortcut($made); $icon.TargetPath = '{target}'; $icon.Save(); "
                     f"Move-Item -Force $made \"$desktop\\{name}.lnk\"")


def remove_the_icons() -> None:
    """Deletes the icons `icons_on_the_desktop` names; only after `the_app_should_not_be_there`, which fails if there is one."""
    if _ours:
        powershell_there(f"Get-ChildItem ([Environment]::GetFolderPath('Desktop')) -Filter '*{ICON}*.lnk' | Remove-Item")


def room_should_be(texts: list[str], *parts: int) -> None:
    """The space the folder's page asks for is the sum of the parts (bytes), to the tenth it is written with."""
    line = next(t for t in texts if t.startswith("المساحة المطلوبة"))
    number, unit = line.split(":")[1].split()
    step = {"كيلوبايت": 1 << 10, "ميغابايت": 1 << 20, "جيغابايت": 1 << 30}[unit] / 10
    expected = sum(int(p) for p in parts)
    logger.info(f"{line}; expected {expected} bytes", also_console=True)
    if abs(float(number) * step * 10 - expected) > step * 1.5:
        raise AssertionError(f"«{line}», not {expected} bytes ({expected / (1 << 30):.2f} GiB)")


def room_for_the_content(packed: str) -> int:
    """The bytes the first start needs for the packed data of the folder, by its manifest (`talib-cli room`)."""
    cli = os.environ.get("TALIB_CLI", str(pathlib.Path(__file__).resolve().parents[3] / "target/release/talib-cli"))
    return int(subprocess.run([cli, "room", "--packed", packed], check=True, capture_output=True, text=True).stdout)


def built_size(packed: str) -> int:
    """The bytes of the data built from the packed data of the folder, by its manifest."""
    return sum(f["bytes"] for f in json.loads((pathlib.Path(packed) / "manifest.json").read_text(encoding="utf-8"))["built"])


def files_of_the_installed_app() -> int:
    """The bytes of the program's folder there: what its installer copied."""
    return int(powershell_there(f"(Get-ChildItem -Recurse -File '{places_of_the_app().program}' | "
                                "Where-Object Name -ne 'uninstall.exe' | Measure-Object -Sum Length).Sum"))


def there_is(path: str) -> bool:
    """Whether the file or folder is there."""
    return on_windows_machine(f'if exist "{path}" (echo yes) else (echo no)') == "yes"


def the_app_should_not_be_there() -> None:
    """Fails when the machine has a copy of the app or its data: it is somebody's. Only after this does
    remove_the_app_and remove anything."""
    at = places_of_the_app()
    for path in (at.program, at.local, at.roaming):
        if there_is(path):
            raise AssertionError(f"there is a copy of the app on the machine, not this suite's: {path}")
    if icons := icons_on_the_desktop():
        raise AssertionError(f"there is an icon of the app on the desktop, not this suite's: {icons}")
    _ours.append(True)


def remove_the_app_and(folder: str) -> None:
    """Closes and removes the app, its data and the suite's folder; nothing at all when the suite did not begin on a
    machine without the app (the copy there is somebody's)."""
    if not _ours:
        return
    at = places_of_the_app()
    for command in ('"taskkill.exe" /im talib-app.exe', f'"{at.program}\\uninstall.exe" /S _?={at.program}'):
        with contextlib.suppress(AssertionError):
            run_on_the_desktop(command)
    remove_the_icons()
    for path in (at.program, at.local, at.roaming, folder):
        on_windows_machine(f'if exist "{path}" rmdir /s /q "{path}"')


def copy_to_windows(source: str, folder: str) -> str:
    """Copies a file into a folder there, made if missing; returns its path."""
    on_windows_machine(f'if not exist "{folder}" mkdir "{folder}"')
    subprocess.run(["scp", "-q", *OPTIONS, str(source), f"{_host()}:{folder.replace(chr(92), '/')}/"], check=True, timeout=600)
    return f"{folder}\\{os.path.basename(str(source))}"


def _start(task: str, command: str) -> None:
    """Runs the command as a task of the user logged in, at the normal priority: a task's own is low, for the processor and
    the disk, and the first start's build took 137 s with it, 53 s as a person starts it."""
    program, _, arguments = command.strip('"').partition('"')
    script = (f"$a = New-ScheduledTaskAction -Execute '{program}'" + (f" -Argument '{arguments.strip()}'" if arguments.strip() else "") + "; "
              "$p = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive; "
              "$s = New-ScheduledTaskSettingsSet -Priority 4 -AllowStartIfOnBatteries; "
              f"Register-ScheduledTask -Force -TaskName '{task}' -Action $a -Principal $p -Settings $s | Out-Null; "
              f"Start-ScheduledTask -TaskName '{task}'")
    encoded = base64.b64encode(script.encode("utf-16-le")).decode("ascii")
    on_windows_machine(f"powershell -NoProfile -EncodedCommand {encoded}")


def start_on_the_desktop(command: str) -> None:
    """Starts a command (a program between quotes, then its arguments) in the session of the user logged in."""
    _start(f"{TASK}-start", command)
    on_windows_machine(f"schtasks /delete /f /tn {TASK}-start >nul")


def run_on_the_desktop(command: str, seconds: float = 300) -> None:
    """Runs a command in the session of the user logged in, to its end, and fails with it. An installer has to run there:
    it can close a program of its own session only."""
    _start(TASK, command)
    end = time.monotonic() + float(seconds)
    try:
        while time.monotonic() < end:
            time.sleep(1)
            row = next(csv.reader([on_windows_machine(f"schtasks /query /tn {TASK} /v /fo csv /nh")]))
            if row[STATUS] != "Running":
                if row[RESULT] != "0":
                    raise AssertionError(f"{command}: ended with {row[RESULT]}")
                return
        raise AssertionError(f"{command}: not over after {seconds} s")
    finally:
        on_windows_machine(f"schtasks /delete /f /tn {TASK} >nul")


def wait_for_there(path: str, seconds: float, gone: bool = False) -> float:
    """Waits until the file or folder is there (or `gone`); returns the seconds it took."""
    begun = time.monotonic()
    while there_is(path) == bool(gone):
        if time.monotonic() - begun > float(seconds):
            raise AssertionError(f"{path}: {'still there' if gone else 'not there'} after {seconds} s")
        time.sleep(0.5)
    return round(time.monotonic() - begun, 1)


def time_and_size_there(path: str) -> str:
    """When the file was last written, and its size."""
    return on_windows_machine(f'for %f in ("{path}") do @echo %~tf %~zf')
