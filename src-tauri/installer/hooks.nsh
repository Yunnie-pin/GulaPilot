!define STARTUPKEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define KEPTSTARTUP "Startup"

; An upgrade first runs the old uninstaller in its own folder, which would turn starting with Windows off.
; Any other uninstall runs from a temporary copy.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $EXEDIR == $INSTDIR
    ReadRegStr $0 HKCU "${STARTUPKEY}" "${PRODUCTNAME}"
    ${If} $0 != ""
      WriteRegStr HKCU "${MANUPRODUCTKEY}" "${KEPTSTARTUP}" $0
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ReadRegStr $0 HKCU "${MANUPRODUCTKEY}" "${KEPTSTARTUP}"
  ${If} $0 != ""
    WriteRegStr HKCU "${STARTUPKEY}" "${PRODUCTNAME}" $0
    DeleteRegValue HKCU "${MANUPRODUCTKEY}" "${KEPTSTARTUP}"
  ${EndIf}
!macroend

; The app registers its name for notifications here.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegKey HKCU "Software\Classes\AppUserModelId\${BUNDLEID}"
  ${EndIf}
!macroend
