; Included by Tauri's installer before its own definitions: ${PRODUCTNAME} is not there yet, $(^Name) is the same name.

; The program's folder has a Latin name. Tauri gives it the program's own, which is Arabic (tauri.windows.conf.json), and
; an Arabic path is not tried under each of Windows' code pages. A folder the person picks gets the same name: InstallDir
; in Arabic.nsh.
!macro LATIN_FOLDER
  ${If} $INSTDIR == "$LOCALAPPDATA\$(^Name)"
    StrCpy $INSTDIR "$LOCALAPPDATA\talib"
  ${EndIf}
!macroend

; The room the first start needs, by the data packed into this installer: ROOM_KB, and that data's manifest, ROOM_MANIFEST.
; scripts/build-windows.sh writes the file from the manifest and removes it after the build: there is no number to fall
; back to.
!include /NONFATAL "${__FILEDIR__}/../../../target/windows-room.nsh"
!ifndef ROOM_KB | ROOM_MANIFEST
  !error "the room of the data is not known: build the installer with scripts/build-windows.sh"
!endif

; Runs first. Its size is what the first start builds besides the installer's files, so that the folder's page asks for
; all the room there has to be, and goes on only where there is.
Section "-Room" ROOM
  AddSize ${ROOM_KB}
  ; without windows (/S) the next function does not run
  !insertmacro LATIN_FOLDER
SectionEnd

; The first page in our words (Arabic.nsh): NSIS's own ask to close every program, and break a word at the end of a line.
!define MUI_WELCOMEPAGE_TEXT "$(welcomeText)"

; Before the files are copied. Over another version the search index there may have files of other names, which no later
; uninstaller would know: the folder is emptied, where it is the program's own. First the question about a running program,
; which Tauri asks only after this: a person who answers «Cancel» keeps the version there whole.
!macro NSIS_HOOK_PREINSTALL
  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  ${If} ${FileExists} "$INSTDIR\data\content.db.zst"
  ${AndIf} ${FileExists} "$INSTDIR\data\index\manifest.json.zst"
    RMDir /r "$INSTDIR\data\index"
  ${EndIf}
!macroend

; As the installer's window is made, before its first page.
!define MUI_CUSTOMFUNCTION_GUIINIT BeforeThePages
Function BeforeThePages
  !insertmacro LATIN_FOLDER
  Call OverAnOlderVersion
  Push $0
  Push $1
  Push $2
  Push $3
  Push $4
  ; the content there was built from this very data when its built.json is this manifest, as the program itself decides
  ; it (talib_core::data::is_built): $0 is 1
  StrCpy $0 0
  InitPluginsDir
  File "/oname=$PLUGINSDIR\manifest.json" "${ROOM_MANIFEST}"
  ${If} ${FileExists} "$LOCALAPPDATA\org.talib.hadith\content\built.json"
    FileOpen $1 "$LOCALAPPDATA\org.talib.hadith\content\built.json" r
    FileOpen $2 "$PLUGINSDIR\manifest.json" r
    ${Do}
      FileRead $1 $3
      FileRead $2 $4
      ${If} $3 S!= $4
        ${Break}
      ${EndIf}
      ${If} $3 == ""
        StrCpy $0 1
        ${Break}
      ${EndIf}
    ${Loop}
    FileClose $1
    FileClose $2
  ${EndIf}
  ${If} $0 = 1
    ; not built again: another version over it needs no more than its files
    SectionSetSize ${ROOM} 0
  ${Else}
    ; the build first removes what is there of other data: its room is counted as free
    ${GetSize} "$LOCALAPPDATA\org.talib.hadith\content" "/S=0K" $1 $2 $3
    IntOp $1 ${ROOM_KB} - $1
    ${If} $1 < 0
      StrCpy $1 0
    ${EndIf}
    SectionSetSize ${ROOM} $1
  ${EndIf}
  ClearErrors
  Pop $4
  Pop $3
  Pop $2
  Pop $1
  Pop $0
FunctionEnd

; The icon on the desktop has a short name: under it Windows breaks the full one inside a word. Tauri makes it by the
; program's name, and then it is renamed: after the files, and as the window closes, for the box of the last page makes it
; after everything else. A version before may have left it under the full name too. Everything else keeps the full name.
!define DESKTOP_NAME "طالب الحديث"

; this program's file, once it is installed: empty before that
Var InstalledProgram

; Only an icon of this program is renamed. Where there is none, none is made: the person did not want it, or deleted it.
Function ShortNameOnTheDesktop
  !insertmacro IsShortcutTarget "$DESKTOP\$(^Name).lnk" "$InstalledProgram"
  Pop $0
  ${If} $0 = 1
    !insertmacro IsShortcutTarget "$DESKTOP\${DESKTOP_NAME}.lnk" "$InstalledProgram"
    Pop $0
    ${If} $0 = 1
      ; the person's icon stays where they put it
      Delete "$DESKTOP\$(^Name).lnk"
    ${Else}
      ; one of a copy in another folder is replaced, as Tauri does it
      Delete "$DESKTOP\${DESKTOP_NAME}.lnk"
      Rename "$DESKTOP\$(^Name).lnk" "$DESKTOP\${DESKTOP_NAME}.lnk"
    ${EndIf}
  ${EndIf}
FunctionEnd

!macro NSIS_HOOK_POSTINSTALL
  StrCpy $InstalledProgram "$INSTDIR\${MAINBINARYNAME}.exe"
  Call ShortNameOnTheDesktop
!macroend

; NSIS runs it when the installer's window has closed; without windows (/S) there is no last page and it does not run
Function .onGUIEnd
  ${If} $InstalledProgram != ""
    Call ShortNameOnTheDesktop
  ${EndIf}
FunctionEnd

; What Tauri's uninstaller leaves: the content the first start built (1.4 GB), which the program makes again from its own
; files. It goes with the program. The person's own data (user.db) and settings stay, unless the box of the
; uninstaller's page is ticked.
!macro NSIS_HOOK_POSTUNINSTALL
  ; the icon, on the terms on which Tauri removes the one with the full name
  ${If} $UpdateMode <> 1
    !insertmacro IsShortcutTarget "$DESKTOP\${DESKTOP_NAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 = 1
      !insertmacro UnpinShortcut "$DESKTOP\${DESKTOP_NAME}.lnk"
      Delete "$DESKTOP\${DESKTOP_NAME}.lnk"
    ${EndIf}
  ${EndIf}
  ; run by the installer of another version, which goes on after it, the uninstaller works in the program's folder (its
  ; last argument is _?=), else in a copy of itself in the temporary folder: the next version then finds its content built
  ${If} $UpdateMode <> 1
  ${AndIf} $EXEDIR != $INSTDIR
    SetShellVarContext current
    RMDir /r "$LOCALAPPDATA\${BUNDLEID}\content"
    RMDir "$LOCALAPPDATA\${BUNDLEID}"
    ; the folder it was installed in, kept for a next version (nothing of the person's)
    DeleteRegKey HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"
  ${EndIf}
!macroend
