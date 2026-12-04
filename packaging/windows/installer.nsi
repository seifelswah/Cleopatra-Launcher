; Cleopatra Launcher installer (NSIS 3).
;
; Built by the release workflow:
;   makensis -DAPP_VERSION=0.1.0 -DBINARY=target\release\cleopatra-launcher.exe \
;            -DOUT_FILE=Cleopatra-Launcher-0.1.0-windows-x86_64-setup.exe \
;            packaging\windows\installer.nsi
;
; Per-user install, no administrator prompt. Uninstall removes only the files
; the installer created; instances, settings and accounts live in the user's
; config/data folders and are left alone.

!include "MUI2.nsh"

!ifndef APP_VERSION
  !define APP_VERSION "0.1.0"
!endif
!ifndef BINARY
  !define BINARY "target\release\cleopatra-launcher.exe"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "Cleopatra-Launcher-windows-x86_64-setup.exe"
!endif

!define APP_NAME "Cleopatra Launcher"
!define APP_PUBLISHER "Cleopatra Launcher contributors"
!define APP_EXE "cleopatra-launcher.exe"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\CleopatraLauncher"

Name "${APP_NAME}"
OutFile "${OUT_FILE}"
Unicode true
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Cleopatra Launcher"
SetCompressor /SOLID lzma

!define MUI_ICON "assets\platform\windows\cleopatra.ico"
!define MUI_UNICON "assets\platform\windows\cleopatra.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Cleopatra Launcher" SecMain
  SetOutPath "$INSTDIR"
  File "${BINARY}"
  File "LICENSE"

  CreateShortcut "$SMPROGRAMS\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"
  CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"

  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" "$INSTDIR\uninstall.exe"
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}.lnk"
  Delete "$INSTDIR\uninstall.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\${APP_EXE}"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINST_KEY}"
SectionEnd
