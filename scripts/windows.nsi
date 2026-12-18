Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"
Name "Backup Manager ${TAG}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\BackupManager"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 32
BrandingText "Backup Manager"
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\YemuBackupManager"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "$(WelcomeHeading)"
!define MUI_WELCOMEPAGE_TEXT "$(WelcomeBody)"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\BackupManager.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"

LangString WelcomeHeading ${LANG_ENGLISH} "Install Backup Manager ${TAG}"
LangString WelcomeHeading ${LANG_SIMPCHINESE} "安装 Backup Manager ${TAG}"
LangString WelcomeBody ${LANG_ENGLISH} "Close Backup Manager before continuing.$\r$\n$\r$\nSetup installs the x64 desktop app for your account and adds a Start menu shortcut. Microsoft Edge WebView2 is required.$\r$\n$\r$\nSetup leaves SSH and backup schedules unchanged."
LangString WelcomeBody ${LANG_SIMPCHINESE} "继续前请先退出备份管理器。$\r$\n$\r$\n安装程序将为当前用户安装 Windows x64 桌面软件，并添加开始菜单快捷方式。运行时需要 Microsoft Edge WebView2。$\r$\n$\r$\n安装不会更改 SSH 或备份计划。"
LangString Need64 ${LANG_ENGLISH} "64-bit Windows is required."
LangString Need64 ${LANG_SIMPCHINESE} "需要 64 位 Windows。"

Function .onInit
  !insertmacro MUI_LANGDLL_DISPLAY
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "$(Need64)" /SD IDOK
    Abort
  ${EndIf}
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\BackupManager"
FunctionEnd

Section "Backup Manager"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File /r "${SOURCE}\*"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Backup Manager.lnk" "$INSTDIR\BackupManager.exe"
  WriteRegStr HKCU "${APPKEY}" "DisplayName" "Backup Manager"
  WriteRegStr HKCU "${APPKEY}" "DisplayVersion" "${TAG}"
  WriteRegStr HKCU "${APPKEY}" "DisplayIcon" "$INSTDIR\BackupManager.exe"
  WriteRegStr HKCU "${APPKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\BackupManager"
  Delete "$SMPROGRAMS\Backup Manager.lnk"
  Delete "$INSTDIR\BackupManager.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\bin\engine.sh"
  Delete "$INSTDIR\bin\backup-transfer.exe"
  Delete "$INSTDIR\bin\restic.exe"
  Delete "$INSTDIR\bin\restic-linux"
  Delete "$INSTDIR\bin\RESTIC-LICENSE.txt"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR\bin"
  Delete "$INSTDIR\README.zh-CN.md"
  Delete "$INSTDIR\docs\network.md"
  Delete "$INSTDIR\docs\network.zh-CN.md"
  Delete "$INSTDIR\docs\examples.md"
  Delete "$INSTDIR\docs\examples.zh-CN.md"
  Delete "$INSTDIR\docs\recovery.md"
  Delete "$INSTDIR\docs\recovery.zh-CN.md"
  RMDir "$INSTDIR\docs"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${APPKEY}"
SectionEnd
