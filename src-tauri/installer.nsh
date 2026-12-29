; Sessions are kept in Windows Credential Manager, outside the folders that the uninstaller deletes.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    System::Call 'advapi32::CredDeleteW(w "Candyplay/AniList", i 1, i 0)'
    System::Call 'advapi32::CredDeleteW(w "Candyplay/MyAnimeList", i 1, i 0)'
    System::Call 'advapi32::CredDeleteW(w "Candyplay/TMDB", i 1, i 0)'
  ${EndIf}
!macroend
