; Flashpoint: installer per l'utente corrente, senza permessi di amministratore.
; Uso: makensis -DVERSIONE=0.7.1 -DDA=cartella-con-Flashpoint.exe [-DDLL] installer/Flashpoint.nsi
; Con /S /AGGIORNA (usato dal programma) aspetta la chiusura, sostituisce i file e riapre.
Unicode true
; Non compresso: gli antivirus vedono i file così come sono, invece di insospettirsi
SetCompress off
ManifestDPIAware true
RequestExecutionLevel user

!include MUI2.nsh
!include FileFunc.nsh
!include x64.nsh
!include WinVer.nsh

!define NOME "Flashpoint"
!define CHIAVE "Software\Microsoft\Windows\CurrentVersion\Uninstall\Flashpoint"
!define EDGE "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

Name "${NOME}"
BrandingText "${NOME} ${VERSIONE}"
OutFile "..\Flashpoint-Setup-${VERSIONE}.exe"
InstallDir "$LOCALAPPDATA\Programs\${NOME}"
InstallDirRegKey HKCU "${CHIAVE}" "InstallLocation"

VIProductVersion "${VERSIONE}.0"
VIAddVersionKey /LANG=1040 "ProductName" "${NOME}"
VIAddVersionKey /LANG=1040 "CompanyName" "Stefano Alessandri"
VIAddVersionKey /LANG=1040 "FileDescription" "${NOME}: installazione"
VIAddVersionKey /LANG=1040 "FileVersion" "${VERSIONE}"
VIAddVersionKey /LANG=1040 "ProductVersion" "${VERSIONE}"
VIAddVersionKey /LANG=1040 "LegalCopyright" "© 2026 Stefano Alessandri, licenza MIT"

!define MUI_ICON "..\icons\icon.ico"
!define MUI_UNICON "..\icons\icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "lato.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "lato.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "testata.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "testata.bmp"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TEXT "Verrà installato ${NOME} ${VERSIONE}: le notizie dall'Italia e dal mondo, raccolte da fonti libere.$\r$\n$\r$\nNon servono permessi di amministratore. Se è già installato verrà aggiornato: scelte, notizie e riepiloghi restano."
!define MUI_FINISHPAGE_RUN "$INSTDIR\Flashpoint.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Apri ${NOME}"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_COMPONENTS
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Italian"

Var Aggiorna

; Aspetta che il programma sia chiuso. Il file si apre in scrittura solo se nessuno lo usa.
!macro AspettaChiusura un
Function ${un}AspettaChiusura
  StrCpy $1 0
  ciclo:
  IfFileExists "$INSTDIR\Flashpoint.exe" 0 libero
  ClearErrors
  FileOpen $0 "$INSTDIR\Flashpoint.exe" a
  IfErrors occupato
  FileClose $0
  Goto libero
  occupato:
  IntOp $1 $1 + 1
  Sleep 250
  IntCmp $1 80 0 ciclo 0
  StrCpy $1 60
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${NOME} è ancora aperto. Chiudilo e premi Riprova." /SD IDCANCEL IDRETRY ciclo
  SetErrorLevel 2
  Quit
  libero:
FunctionEnd
!macroend
!insertmacro AspettaChiusura ""
!insertmacro AspettaChiusura "un."

Function .onInit
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "${NOME} richiede Windows 10 o 11 a 64 bit." /SD IDOK
    SetErrorLevel 3
    Quit
  ${EndIf}
  StrCpy $Aggiorna 0
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/AGGIORNA" $R1
  ${IfNot} ${Errors}
    StrCpy $Aggiorna 1
  ${EndIf}
  ClearErrors
FunctionEnd

Section "${NOME}" SecBase
  SectionIn RO
  Call AspettaChiusura
  SetOutPath "$INSTDIR"
  SetOverwrite try
  ClearErrors
  File "${DA}/Flashpoint.exe"
  !ifdef DLL
    File "${DA}/WebView2Loader.dll"
  !else
    ; Compilato con gli strumenti Microsoft è già dentro il programma
    Delete "$INSTDIR\WebView2Loader.dll"
  !endif
  ${If} ${Errors}
    MessageBox MB_OK|MB_ICONSTOP "Non è stato possibile scrivere in $INSTDIR. Chiudi ${NOME} e ripeti l'installazione." /SD IDOK
    SetErrorLevel 2
    Quit
  ${EndIf}
  File "/oname=LEGGIMI.md" "..\README.md"
  File "..\LICENSE"
  WriteUninstaller "$INSTDIR\Disinstalla.exe"
  CreateShortCut "$SMPROGRAMS\${NOME}.lnk" "$INSTDIR\Flashpoint.exe"
  WriteRegStr HKCU "${CHIAVE}" "DisplayName" "${NOME}"
  WriteRegStr HKCU "${CHIAVE}" "DisplayVersion" "${VERSIONE}"
  WriteRegStr HKCU "${CHIAVE}" "Publisher" "Stefano Alessandri"
  WriteRegStr HKCU "${CHIAVE}" "DisplayIcon" "$INSTDIR\Flashpoint.exe"
  WriteRegStr HKCU "${CHIAVE}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${CHIAVE}" "UninstallString" '"$INSTDIR\Disinstalla.exe"'
  WriteRegStr HKCU "${CHIAVE}" "QuietUninstallString" '"$INSTDIR\Disinstalla.exe" /S'
  WriteRegDWORD HKCU "${CHIAVE}" "NoModify" 1
  WriteRegDWORD HKCU "${CHIAVE}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${CHIAVE}" "EstimatedSize" $0
SectionEnd

Section "Collegamento sul desktop" SecDesktop
  ; Un aggiornamento non rimette il collegamento a chi l'ha tolto
  ${If} $Aggiorna = 0
    CreateShortCut "$DESKTOP\${NOME}.lnk" "$INSTDIR\Flashpoint.exe"
  ${EndIf}
SectionEnd

Section "-WebView2"
  SetRegView 32
  ReadRegStr $0 HKLM "SOFTWARE\${EDGE}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\${EDGE}" "pv"
  ${EndIf}
  SetRegView lastused
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    MessageBox MB_YESNO|MB_ICONINFORMATION "Per la finestra di ${NOME} serve Microsoft WebView2, che su questo computer manca. Aprire la pagina di Microsoft per scaricarlo?" /SD IDNO IDNO fine
    ExecShell "open" "https://go.microsoft.com/fwlink/p/?LinkId=2124703"
    fine:
  ${EndIf}
SectionEnd

Function .onInstSuccess
  ${If} $Aggiorna = 1
    Exec '"$INSTDIR\Flashpoint.exe"'
  ${EndIf}
FunctionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecBase} "Il programma e il collegamento nel menu Start."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "Un'icona sul desktop."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "un.${NOME}" UnBase
  SectionIn RO
  Call un.AspettaChiusura
SectionEnd

Section /o "un.Cancella anche notizie, scelte e riepiloghi" UnDati
  ExecWait '"$INSTDIR\Flashpoint.exe" --cancella-dati'
  RMDir /r "$LOCALAPPDATA\it.steflix.flashpoint\EBWebView"
  RMDir "$LOCALAPPDATA\it.steflix.flashpoint"
SectionEnd

Section "-un.File"
  ; Solo i file installati: la cartella resta se contiene altro
  Delete "$INSTDIR\Flashpoint.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\LEGGIMI.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Disinstalla.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${NOME}.lnk"
  Delete "$DESKTOP\${NOME}.lnk"
  DeleteRegKey HKCU "${CHIAVE}"
SectionEnd

!insertmacro MUI_UNFUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${UnBase} "Il programma e i collegamenti."
  !insertmacro MUI_DESCRIPTION_TEXT ${UnDati} "Archivio delle notizie, scelte e riepiloghi. Non si può annullare."
!insertmacro MUI_UNFUNCTION_DESCRIPTION_END
