; Invitations to a room open Candyplay. The flag tells them apart from the videos opened with it.
!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr SHCTX "Software\Classes\candyplay" "" "URL:Candyplay"
  WriteRegStr SHCTX "Software\Classes\candyplay" "URL Protocol" ""
  WriteRegStr SHCTX "Software\Classes\candyplay\DefaultIcon" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0"
  WriteRegStr SHCTX "Software\Classes\candyplay\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" --invite $\"%1$\""
!macroend

; Sessions are kept in Windows Credential Manager, outside the folders that the uninstaller deletes.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    ReadRegStr $R7 SHCTX "Software\Classes\candyplay\shell\open\command" ""
    ${If} $R7 == "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" --invite $\"%1$\""
      DeleteRegKey SHCTX "Software\Classes\candyplay"
    ${EndIf}
  ${EndIf}
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    System::Call 'advapi32::CredDeleteW(w "Candyplay/AniList", i 1, i 0)'
    System::Call 'advapi32::CredDeleteW(w "Candyplay/MyAnimeList", i 1, i 0)'
    System::Call 'advapi32::CredDeleteW(w "Candyplay/TMDB", i 1, i 0)'
  ${EndIf}
!macroend
