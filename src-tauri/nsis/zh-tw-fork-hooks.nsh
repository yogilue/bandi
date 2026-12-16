; Installer hooks for the Traditional Chinese fork (see FORK-CHANGES.md).
;
; This edition is installed under its own product name, but into the same
; folder and with the same app identifier and main binary name as the
; upstream build, so accounts and settings carry over. When the upstream
; build is already installed in that folder, clean up the registrations
; made under the upstream product name; otherwise the app would be
; listed twice in the installed-apps list.
;
; The upstream name is spelled with code points so that this file stays
; plain ASCII.
;
; Shortcuts: a legacy shortcut is touched only if it targets this
; install folder and main binary, so an unrelated shortcut that happens
; to share the legacy name is left alone. If a shortcut with the new
; product name already exists at the same location, the legacy shortcut
; is deleted. Otherwise the legacy shortcut is renamed to the new
; product name, keeping the shortcut the user already had. Renaming
; instead of deleting matters for update and silent installs, where
; the template creates no shortcut, and for the desktop, where the
; finish page creates the new shortcut only after this hook and only
; if its check box stays ticked; if it is ticked, creating the new
; shortcut simply overwrites the renamed file.
;
; No unpin step is done here. The template uninstaller unpins because
; the program file is gone after uninstalling. Here the program stays
; at the same path with the same file name, so a taskbar pin made by
; the user for the legacy build keeps working; removing it would only
; take something away from the user.
;
; Registry: the legacy uninstall entry and the legacy product key are
; removed under SHCTX. The Installer Language value always lives
; under HKCU, so it is removed there as well, mirroring the template
; uninstaller; when SHCTX is HKCU the extra lines are harmless.
!define FORK_LEGACY_PRODUCTNAME "${U+53E0}${U+53F7}"

!macro FORK_HandleLegacyShortcut legacyShortcut newShortcut
  !insertmacro IsShortcutTarget "${legacyShortcut}" "$INSTDIR\${MAINBINARYNAME}.exe"
  Pop $0
  ${If} $0 = 1
    ${If} ${FileExists} "${newShortcut}"
      Delete "${legacyShortcut}"
    ${Else}
      Rename "${legacyShortcut}" "${newShortcut}"
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  Push $0
  Push $1
  Push $2
  Push $3
  Push $R8
  ${If} "${PRODUCTNAME}" != "${FORK_LEGACY_PRODUCTNAME}"
    ReadRegStr $R8 SHCTX "Software\${MANUFACTURER}\${FORK_LEGACY_PRODUCTNAME}" ""
    ${If} $R8 == $INSTDIR
      !insertmacro FORK_HandleLegacyShortcut "$SMPROGRAMS\${FORK_LEGACY_PRODUCTNAME}.lnk" "$SMPROGRAMS\${PRODUCTNAME}.lnk"
      !insertmacro FORK_HandleLegacyShortcut "$DESKTOP\${FORK_LEGACY_PRODUCTNAME}.lnk" "$DESKTOP\${PRODUCTNAME}.lnk"
      DeleteRegKey SHCTX "Software\Microsoft\Windows\CurrentVersion\Uninstall\${FORK_LEGACY_PRODUCTNAME}"
      DeleteRegKey SHCTX "Software\${MANUFACTURER}\${FORK_LEGACY_PRODUCTNAME}"
      DeleteRegValue HKCU "Software\${MANUFACTURER}\${FORK_LEGACY_PRODUCTNAME}" "Installer Language"
      DeleteRegKey /ifempty HKCU "Software\${MANUFACTURER}\${FORK_LEGACY_PRODUCTNAME}"
    ${EndIf}
  ${EndIf}
  Pop $R8
  Pop $3
  Pop $2
  Pop $1
  Pop $0
!macroend

; After the installer has asked the running program to close, Windows can keep the program
; file locked for a moment (the process is still exiting, or a virus scanner is reading the
; file). Writing the new program file at that moment fails with "cannot open file for
; writing". Wait until the file can be opened for writing, for at most about 15 seconds;
; after that the installer carries on and reports the problem in its usual way.
!macro FORK_WaitForProgramFile
  Push $R8
  Push $R9
  StrCpy $R9 0
  fork_wait_program_file_loop:
    IfFileExists "$INSTDIR\${MAINBINARYNAME}.exe" 0 fork_wait_program_file_done
    ClearErrors
    FileOpen $R8 "$INSTDIR\${MAINBINARYNAME}.exe" a
    IfErrors fork_wait_program_file_locked
    FileClose $R8
    Goto fork_wait_program_file_done
  fork_wait_program_file_locked:
    IntOp $R9 $R9 + 1
    IntCmp $R9 30 fork_wait_program_file_done 0 fork_wait_program_file_done
    Sleep 500
    Goto fork_wait_program_file_loop
  fork_wait_program_file_done:
  ClearErrors
  Pop $R9
  Pop $R8
!macroend
