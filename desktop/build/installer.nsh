; Mini Gestor — passos extras do instalador NSIS
!macro customInstall
  CreateShortCut "$DESKTOP\Mini Gestor.lnk" "$INSTDIR\Mini Gestor.exe" "" "$INSTDIR\resources\icon.ico"
!macroend

!macro customUnInstall
  Delete "$DESKTOP\Mini Gestor.lnk"
  Delete "$SMPROGRAMS\Mini Gestor.lnk"
  RMDir /r "$LOCALAPPDATA\mini-gestor"
!macroend
