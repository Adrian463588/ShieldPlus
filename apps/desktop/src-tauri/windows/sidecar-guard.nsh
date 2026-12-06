!macro ShieldPlusRequireStoppedSidecar directory stopInstruction
  ${If} ${FileExists} "${directory}\shieldplus-service.exe"
    Push $0
    Push $1
    Push $2
    Push $3
    Push $4
    StrCpy $4 "Setup could not check the ShieldPlus background service. Close ShieldPlus and try again."
    !insertmacro RestartManager_StartSession $3
    ${If} $3 != ""
      !insertmacro RestartManager_RegisterFile $3 "${directory}\shieldplus-service.exe"
      ${If} $0 = 0
        System::Call 'RSTRTMGR::RmGetList(i r3, *i0 .r1, *i0 .r2, p 0, *i0 .r0) i .r0'
        ${If} $0 = 234 ; ERROR_MORE_DATA means the file is in use.
          StrCpy $4 "ShieldPlus is still running in the background. Let active tasks finish, stop the local ShieldPlus service, and try again."
        ${ElseIf} $0 = 0
          StrCpy $4 ""
        ${EndIf}
      ${EndIf}
      !insertmacro RestartManager_EndSession $3
    ${EndIf}
    ${If} $4 != ""
      DetailPrint $4
      IfSilent +2
      MessageBox MB_ICONEXCLAMATION|MB_OK $4
      SetErrorLevel 3
      ${stopInstruction}
    ${EndIf}
    Pop $4
    Pop $3
    Pop $2
    Pop $1
    Pop $0
  ${EndIf}
!macroend

; Tauri's interactive maintenance page can launch a legacy uninstaller before PREINSTALL.
!define MUI_CUSTOMFUNCTION_GUIINIT ShieldPlusCheckInstalledSidecar
Function ShieldPlusCheckInstalledSidecar
  Push $R0
  ReadRegStr $R0 HKCU "Software\shieldplus\ShieldPlus" ""
  ${If} $R0 != ""
    !insertmacro ShieldPlusRequireStoppedSidecar "$R0" Quit
  ${EndIf}
  Pop $R0
FunctionEnd

!macro NSIS_HOOK_PREINSTALL
  !insertmacro ShieldPlusRequireStoppedSidecar "$INSTDIR" Abort
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro ShieldPlusRequireStoppedSidecar "$INSTDIR" Abort
!macroend
