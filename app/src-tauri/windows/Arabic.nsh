; The installer's messages in Arabic: Tauri's own (tauri-bundler, languages/Arabic.nsh) with their spelling corrected and
; the box of the uninstaller saying what it deletes. {{product_name}} is filled by the installer itself.
LangString addOrReinstall ${LANG_ARABIC} "إعادة التثبيت"
LangString alreadyInstalled ${LANG_ARABIC} "البرنامج مثبّت من قبل"
LangString alreadyInstalledLong ${LANG_ARABIC} "${PRODUCTNAME} ${VERSION} مثبّتة من قبل. اختر ما تريد ثم اضغط «التالي»."
LangString appRunning ${LANG_ARABIC} "{{product_name}} ما زالت تعمل. أغلقها ثم حاول مرة أخرى."
LangString appRunningOkKill ${LANG_ARABIC} "{{product_name}} ما زالت تعمل.$\nاضغط «موافق» (OK) لإغلاقها."
LangString chooseMaintenanceOption ${LANG_ARABIC} "اختر ما تريد."
LangString choowHowToInstall ${LANG_ARABIC} "اختر طريقة تثبيت ${PRODUCTNAME}."
LangString createDesktop ${LANG_ARABIC} "أضف اختصارًا على سطح المكتب"
LangString dontUninstall ${LANG_ARABIC} "التثبيت فوقها"
LangString dontUninstallDowngrade ${LANG_ARABIC} "التثبيت فوقها (غير متاح)"
LangString failedToKillApp ${LANG_ARABIC} "تعذّر إغلاق {{product_name}}. أغلقها ثم حاول مرة أخرى."
LangString installingWebview2 ${LANG_ARABIC} "تثبيت WebView2..."
LangString newerVersionInstalled ${LANG_ARABIC} "توجد نسخة أحدث من ${PRODUCTNAME} مثبّتة، ولا يُنصح بتثبيت نسخة أقدم منها. اختر ما تريد ثم اضغط «التالي»."
LangString older ${LANG_ARABIC} "أقدم"
LangString olderOrUnknownVersionInstalled ${LANG_ARABIC} "توجد نسخة $R4 من ${PRODUCTNAME} مثبّتة. اختر ما تريد ثم اضغط «التالي»."
LangString silentDowngrades ${LANG_ARABIC} "لا يمكن تثبيت نسخة أقدم في الوضع الصامت. استعمل المثبّت بنوافذه."
LangString unableToUninstall ${LANG_ARABIC} "تعذّرت الإزالة."
LangString uninstallApp ${LANG_ARABIC} "إزالة ${PRODUCTNAME}"
LangString uninstallBeforeInstalling ${LANG_ARABIC} "إزالة النسخة الحالية ثم التثبيت"
LangString unknown ${LANG_ARABIC} "غير معروفة"
LangString webview2AbortError ${LANG_ARABIC} "تعذّر تثبيت WebView2، ولا يعمل البرنامج بدونه. أعد تشغيل المثبّت."
LangString webview2DownloadError ${LANG_ARABIC} "خطأ: تعذّر تنزيل WebView2 - $0"
LangString webview2DownloadSuccess ${LANG_ARABIC} "نُزّل WebView2"
LangString webview2Downloading ${LANG_ARABIC} "جارٍ تنزيل WebView2..."
LangString webview2InstallError ${LANG_ARABIC} "خطأ: تعذّر تثبيت WebView2 (الرمز $1)"
LangString webview2InstallSuccess ${LANG_ARABIC} "ثُبّت WebView2"
LangString deleteAppData ${LANG_ARABIC} "احذف أيضًا تعليقاتي وتصنيفاتي ومجالات بحثي وإعداداتي"
LangString welcomeText ${LANG_ARABIC} "يُثبَّت البرنامج لك وحدك، بلا كلمة مرور.$\r$\n$\r$\nويجهّز محتواه في أول تشغيل، في دقيقة أو اثنتين.$\r$\n$\r$\nاضغط «التالي» للمتابعة."

; Not a message, but this file is read after Tauri's own InstallDir, and hooks.nsh before it: the name added to a folder
; the person picks («استعراض»), Latin as in hooks.nsh. .onInit, further on, compares with the same definition.
!undef PLACEHOLDER_INSTALL_DIR
!define PLACEHOLDER_INSTALL_DIR "placeholder\talib"
InstallDir "${PLACEHOLDER_INSTALL_DIR}"

; Called by hooks.nsh before the first page; here because Tauri's variable is not declared yet there. Over an older version
; the page offers first to install over it: the other choice goes through the windows of the uninstaller, whose box deletes
; the person's data.
Function OverAnOlderVersion
  Push $0
  ReadRegStr $0 HKCU "${UNINSTKEY}" "DisplayVersion"
  ${If} $0 != ""
    nsis_tauri_utils::SemverCompare "${VERSION}" $0
    Pop $0
    ${If} $0 = 1
      StrCpy $ReinstallPageCheck 2
    ${EndIf}
  ${EndIf}
  Pop $0
FunctionEnd
