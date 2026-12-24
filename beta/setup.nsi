Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
Name "Rainy Lens 0.5.1 Beta"
OutFile "..\dist\Rainy-Lens-Beta-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\RainyLensBeta"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "RAINY STUDIO   •   business@rainy.studio   •   90220101"
VIProductVersion "0.5.1.0"
VIAddVersionKey "CompanyName" "RAINY STUDIO"
VIAddVersionKey "ProductName" "RAINY LENS"
VIAddVersionKey "FileDescription" "Rainy Lens Installer"
VIAddVersionKey "FileVersion" "0.5.1"
VIAddVersionKey "LegalCopyright" "© 2026 RAINY STUDIO"
!define MUI_ICON "..\dist\rainy.ico"
!define MUI_UNICON "..\dist\rainy.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "..\dist\welcome.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "..\dist\welcome.bmp"
!define MUI_WELCOMEPAGE_TITLE "RAINY LENS  /  0.5.1 Beta"
!define MUI_WELCOMEPAGE_TEXT "Цэс, товчийг монголоор хараарай.$\r$\n$\r$\nҮндсэн толь интернэтгүй ажиллана. Өмнөх хувилбарыг Ctrl + Alt + Q дарж хаана уу.$\r$\n$\r$\nRAINY STUDIO$\r$\nbusiness@rainy.studio$\r$\n90220101"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\rainy-lens.exe"
!define MUI_FINISHPAGE_TITLE "RAINY LENS бэлэн боллоо"
!define MUI_FINISHPAGE_TEXT "Auto горимд асаах товчийг дарж орчуулах цонх руугаа шилжинэ үү.$\r$\n$\r$\nRAINY STUDIO$\r$\nbusiness@rainy.studio$\r$\n90220101"
!define MUI_FINISHPAGE_RUN_TEXT "RAINY LENS нээх"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Mongolian"
Section "RAINY LENS болон офлайн толь" Core
 SectionIn RO
 SetOutPath "$INSTDIR"
 File /r /x rainy-lens.exe /x runtime "..\dist\stage\*"
 ${If} ${RunningX64}
   File "..\dist\stage\rainy-lens.exe"
   SetOutPath "$INSTDIR\runtime"
   File /r "..\dist\stage\runtime\*"
   SetOutPath "$INSTDIR"
 ${Else}
   !if /FileExists "..\dist\lens32.exe"
    File "/oname=rainy-lens.exe" "..\dist\lens32.exe"
   !else
    Abort
   !endif
 ${EndIf}
 File "worker.py"
 File "install_ai.py"
 File "assets.json"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLensBeta" "Publisher" "RAINY STUDIO"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLensBeta" "DisplayIcon" "$INSTDIR\rainy-lens.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLensBeta" "DisplayVersion" "0.5.1"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateDirectory "$SMPROGRAMS\Rainy Lens Beta"
 CreateShortcut "$SMPROGRAMS\Rainy Lens Beta\Rainy Lens.lnk" "$INSTDIR\rainy-lens.exe"
 ${If} ${RunningX64}
 CreateShortcut "$SMPROGRAMS\Rainy Lens Beta\Install or check AI.lnk" "$INSTDIR\runtime\python.exe" '-I -u "$INSTDIR\install_ai.py"'
 ${EndIf}
 CreateShortcut "$SMPROGRAMS\Rainy Lens Beta\Instructions.lnk" "$INSTDIR\START.txt"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLensBeta" "DisplayName" "Rainy Lens 0.5.1 Beta"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLensBeta" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section /o "Desktop дээр дүрс үүсгэх" Shortcut
 CreateShortcut "$DESKTOP\Rainy Lens.lnk" "$INSTDIR\rainy-lens.exe"
SectionEnd
Section /o "Англи–Монгол AI багц (x64, 175 MB)" AI
 IfSilent skip
 MessageBox MB_YESNO "Tsengel-mn/argos-mongolian FP16 (GPL-3.0) загвар болон PyPI багцуудыг татах уу? Өмнө татсан бол шалгана." IDNO skip
 ExecWait '"$INSTDIR\runtime\python.exe" -I -u "$INSTDIR\install_ai.py"' $0
 StrCmp $0 0 skip
 MessageBox MB_OK "AI багцыг суулгаж чадсангүй. Start цэсний Install or check AI хэсгээс дахин оролдоно уу."
 skip:
SectionEnd
Function .onInit
 ${IfNot} ${RunningX64}
   SectionSetFlags ${AI} 16
   !if /FileExists "..\dist\lens32.exe"
   !else
    Abort
   !endif
 ${EndIf}
FunctionEnd
Section "Uninstall"
 Delete "$INSTDIR\rainy-lens.exe"
 IfFileExists "$INSTDIR\rainy-lens.exe" 0 closed
 MessageBox MB_OK "Close Rainy Lens with Ctrl+Alt+Q first."
 Abort
 closed:
 RMDir /r "$INSTDIR\ai"
 RMDir /r "$INSTDIR\runtime"
 RMDir /r "$INSTDIR\licenses"
 Delete "$DESKTOP\Rainy Lens.lnk"
 Delete "$INSTDIR\worker.py"
 Delete "$INSTDIR\install_ai.py"
 Delete "$INSTDIR\assets.json"
 Delete "$INSTDIR\START.txt"
 Delete "$INSTDIR\components.json"
 Delete "$INSTDIR\Cargo.lock"
 Delete "$INSTDIR\lexicon.sqlite3"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
 Delete "$SMPROGRAMS\Rainy Lens Beta\Rainy Lens.lnk"
 Delete "$SMPROGRAMS\Rainy Lens Beta\Install or check AI.lnk"
 Delete "$SMPROGRAMS\Rainy Lens Beta\Instructions.lnk"
 RMDir "$SMPROGRAMS\Rainy Lens Beta"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLensBeta"
SectionEnd
