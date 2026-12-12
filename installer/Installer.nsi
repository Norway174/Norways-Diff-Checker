Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "nsDialogs.nsh"

!ifndef APP_COMMIT
  !error "APP_COMMIT is required"
!endif
!ifndef APP_VERSION
  !error "APP_VERSION is required"
!endif
!ifndef APP_EXE
  !error "APP_EXE is required"
!endif
!ifndef OUTPUT
  !define OUTPUT "Installer.exe"
!endif

!define INSTALL_KEY "Software\NorwaysDiffChecker"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\NorwaysDiffChecker"
!define APP_NAME "Norways Diff Checker"
!define APP_FILE "norways-diff-checker.exe"

Name "${APP_NAME}"
OutFile "${OUTPUT}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\NorwaysDiffChecker"
ShowInstDetails show
!define MUI_ABORTWARNING
!define MUI_ICON "..\assets\app-icon.ico"
!define MUI_UNICON "..\assets\app-icon.ico"

Var RegisteredPath
Var NoLaunch
Var RemoveOption
Var SetupMutex

!macro AcquireSetupMutex
  System::Call 'kernel32::CreateMutexW(p 0, i 0, w "Local\${APP_NAME} Setup") p .s ?e'
  Pop $0
  Pop $SetupMutex
  ${If} $SetupMutex == 0
  ${OrIf} $0 == 183
    MessageBox MB_ICONSTOP "Close the other ${APP_NAME} installer or uninstaller and try again." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
!macroend

!insertmacro MUI_PAGE_WELCOME
Page custom MaintenancePage MaintenanceLeave
!define MUI_PAGE_CUSTOMFUNCTION_PRE DirectoryPre
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_FILE}"
!define MUI_FINISHPAGE_RUN_TEXT "Open ${APP_NAME}"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Create desktop shortcut"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION CreateDesktopShortcut
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  !insertmacro AcquireSetupMutex
  SetShellVarContext current
  StrCpy $NoLaunch "0"
  ReadRegStr $RegisteredPath HKCU "${INSTALL_KEY}" "AppPath"
  ${If} $RegisteredPath != ""
    StrCpy $INSTDIR $RegisteredPath
  ${EndIf}
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/NOLAUNCH" $1
  ${IfNot} ${Errors}
    StrCpy $NoLaunch "1"
  ${EndIf}
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $1
  ${IfNot} ${Errors}
    ${If} $RegisteredPath == ""
    ${OrIfNot} ${FileExists} "$RegisteredPath\${APP_FILE}"
      MessageBox MB_ICONSTOP "An installed copy is required for /UPDATE." /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
  ${EndIf}
FunctionEnd

Function MaintenancePage
  ${If} $RegisteredPath == ""
    Abort
  ${EndIf}
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  ${NSD_CreateLabel} 0 0 100% 36u "Version ${APP_VERSION} will be installed in:$\r$\n$RegisteredPath"
  Pop $0
  ${NSD_CreateRadioButton} 0 45u 100% 18u "Update or repair"
  Pop $1
  ${NSD_Check} $1
  ${NSD_CreateRadioButton} 0 69u 100% 18u "Uninstall"
  Pop $RemoveOption
  nsDialogs::Show
FunctionEnd

Function MaintenanceLeave
  ${NSD_GetState} $RemoveOption $0
  ${If} $0 == ${BST_CHECKED}
    System::Call 'kernel32::CloseHandle(p $SetupMutex)'
    ClearErrors
    Exec '"$RegisteredPath\Uninstall.exe"'
    ${If} ${Errors}
      MessageBox MB_ICONSTOP "Unable to start the uninstaller. Run this installer to repair the installation first."
      SetErrorLevel 2
    ${EndIf}
    Quit
  ${EndIf}
FunctionEnd

Function DirectoryPre
  ${If} $RegisteredPath != ""
    Abort
  ${EndIf}
FunctionEnd

Section "Install"
  ${If} $RegisteredPath == ""
    ${If} ${FileExists} "$INSTDIR\${APP_FILE}"
    ${OrIf} ${FileExists} "$INSTDIR\Installer.exe"
    ${OrIf} ${FileExists} "$INSTDIR\Uninstall.exe"
      MessageBox MB_ICONSTOP "Choose a folder without an existing application or installer." /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
  ${EndIf}

  InitPluginsDir
  SetOutPath "$PLUGINSDIR"
  File "install.ps1"
  File /oname=norways-diff-checker.exe "${APP_EXE}"
  nsExec::ExecToLog '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "$PLUGINSDIR\install.ps1" -InstallDir "$INSTDIR\." -SourceExe "$PLUGINSDIR\${APP_FILE}" -SelfInstaller "$EXEPATH"'
  Pop $0
  ${If} $0 != 0
    MessageBox MB_ICONSTOP "Installation failed. See the installer details for the file error." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}

  ClearErrors
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${INSTALL_KEY}" "AppPath" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  ${IfNot} ${Errors}
    WriteRegStr HKCU "${INSTALL_KEY}" "InstalledCommit" "${APP_COMMIT}"
  ${EndIf}
  ${If} ${Errors}
    MessageBox MB_ICONSTOP "The installation could not be registered." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_FILE}"
  ${If} ${Silent}
  ${AndIf} $RegisteredPath != ""
  ${AndIf} $NoLaunch != "1"
    Exec '"$INSTDIR\${APP_FILE}"'
  ${EndIf}
SectionEnd

Function CreateDesktopShortcut
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_FILE}"
FunctionEnd

Function un.onInit
  !insertmacro AcquireSetupMutex
FunctionEnd

Section "Uninstall"
  SetShellVarContext current
  ${If} ${FileExists} "$INSTDIR\${APP_FILE}"
    ClearErrors
    Delete "$INSTDIR\${APP_FILE}"
    ${If} ${Errors}
      MessageBox MB_ICONSTOP "Close ${APP_NAME} before uninstalling." /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
  ${EndIf}
  ReadRegStr $0 HKCU "${INSTALL_KEY}" "AppPath"
  ${If} $0 == $INSTDIR
    Delete "$DESKTOP\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
    RMDir "$SMPROGRAMS\${APP_NAME}"
    DeleteRegKey HKCU "${UNINSTALL_KEY}"
    DeleteRegKey HKCU "${INSTALL_KEY}"
  ${EndIf}
  ReadRegStr $0 HKCU "Software\Classes\*\shell\NorwaysDiffChecker\command" ""
  ${If} $0 == '"$INSTDIR\${APP_FILE}" "%1"'
    DeleteRegKey HKCU "Software\Classes\*\shell\NorwaysDiffChecker"
  ${EndIf}
  ReadRegStr $0 HKCU "Software\Classes\Directory\shell\NorwaysDiffChecker\command" ""
  ${If} $0 == '"$INSTDIR\${APP_FILE}" "%1"'
    DeleteRegKey HKCU "Software\Classes\Directory\shell\NorwaysDiffChecker"
  ${EndIf}
  Delete "$INSTDIR\Installer.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
