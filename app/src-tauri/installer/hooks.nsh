; Burnrate NSIS installer hooks (included by Tauri's installer.nsi template).

!define LEGACY_UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Token Tasarruf"

; Before installing: remove the app's pre-rename build ("Token Tasarruf") if it is
; installed, so the two never run side by side. Its uninstaller runs silently, which
; keeps the user's data in ~/.token-saver; Burnrate copies it to ~/.burnrate on first launch.
!macro NSIS_HOOK_PREINSTALL
  Push $R0
  Push $R1
  ReadRegStr $R0 HKCU "${LEGACY_UNINSTKEY}" "InstallLocation"
  ${If} $R0 != ""
    ; InstallLocation is stored with surrounding quotes.
    StrCpy $R1 $R0 1
    ${If} $R1 == '"'
      StrCpy $R0 $R0 "" 1
      StrCpy $R0 $R0 -1
    ${EndIf}
    ${If} ${FileExists} "$R0\uninstall.exe"
      DetailPrint "Removing Token Tasarruf (previous version)..."
      nsExec::Exec 'taskkill /F /IM token-saver.exe'
      Pop $R1
      ; _?= makes the uninstaller run in place so ExecWait really waits for it.
      ExecWait '"$R0\uninstall.exe" /S _?=$R0'
      Delete "$R0\uninstall.exe"
      RMDir "$R0"
    ${EndIf}
  ${EndIf}
  ; Leftovers in case the old uninstaller was missing or failed.
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Token Tasarruf"
  Pop $R1
  Pop $R0
!macroend

; After uninstalling: when the user ticked "delete app data", also remove ~/.burnrate
; (settings and quota caches), which lives outside the folders Tauri cleans up.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    RMDir /r "$PROFILE\.burnrate"
  ${EndIf}
!macroend
