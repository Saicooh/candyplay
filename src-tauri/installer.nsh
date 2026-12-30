; Invitations to a room open Candyplay. The flag tells them apart from the videos opened with it.
; Must match APPLICATION_ID in src/player/discord/mod.rs. Discord delivers the secret by RPC.
!define CANDYPLAY_DISCORD "Software\Classes\discord-1586995545975685284"
!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr SHCTX "${CANDYPLAY_DISCORD}" "" "URL:Candyplay Discord"
  WriteRegStr SHCTX "${CANDYPLAY_DISCORD}" "URL Protocol" ""
  WriteRegStr SHCTX "${CANDYPLAY_DISCORD}\DefaultIcon" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0"
  WriteRegStr SHCTX "${CANDYPLAY_DISCORD}\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" --invite discord"
  WriteRegStr SHCTX "Software\Classes\candyplay" "" "URL:Candyplay"
  WriteRegStr SHCTX "Software\Classes\candyplay" "URL Protocol" ""
  WriteRegStr SHCTX "Software\Classes\candyplay\DefaultIcon" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0"
  WriteRegStr SHCTX "Software\Classes\candyplay\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" --invite $\"%1$\""
!macroend

; Sessions are kept in Windows Credential Manager, outside the folders that the uninstaller deletes.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    ReadRegStr $R7 SHCTX "${CANDYPLAY_DISCORD}\shell\open\command" ""
    ${If} $R7 == "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" --invite discord"
      DeleteRegKey SHCTX "${CANDYPLAY_DISCORD}"
    ${EndIf}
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
