; TakeoffDesk installer hooks.
; Tauri registers .tdjob files under the class "TakeoffDesk.Job" with the app icon;
; here we point that class at the dedicated job-file icon and refresh Explorer.
!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr SHCTX "Software\Classes\TakeoffDesk.Job\DefaultIcon" "" "$INSTDIR\tdjob.ico,0"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend
