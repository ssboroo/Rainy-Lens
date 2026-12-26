# -*- coding: utf-8 -*-
Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
Name "Rainy Lens 1.2.0"
OutFile "..\dist\Rainy-Lens-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\RainyLens"
RequestExecutionLevel user
SetFont "Segoe UI" 9
SetCompressor /SOLID lzma
BrandingText "RAINY STUDIO   •   business@rainy.studio   •   90220101"
VIProductVersion "1.2.0.0"
VIAddVersionKey "CompanyName" "RAINY STUDIO"
VIAddVersionKey "ProductName" "RAINY LENS"
VIAddVersionKey "FileDescription" "Rainy Lens Installer"
VIAddVersionKey "FileVersion" "1.2.0"
VIAddVersionKey "LegalCopyright" "Copyright 2026 Boroo Boldkhuu / ssboroo. Apache-2.0"
!define MUI_ICON "..\dist\rainy.ico"
!define MUI_UNICON "..\dist\rainy.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "..\dist\welcome.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "..\dist\welcome.bmp"
!define MUI_WELCOMEPAGE_TITLE "RAINY LENS  /  1.2.0"
!define MUI_WELCOMEPAGE_TEXT "Цэс, товчийг монголоор хараарай.$\r$\n$\r$\nАнх нээхэд 3 өдрийн үнэгүй туршилт эхэлнэ.$\r$\nӨмнөх хувилбар ажиллаж байвал Ctrl + Alt + Q дарж хаана уу.$\r$\n$\r$\nRAINY STUDIO$\r$\nbusiness@rainy.studio$\r$\n90220101"
!insertmacro MUI_PAGE_WELCOME
!define MUI_LICENSEPAGE_TEXT_TOP "Apache License 2.0"
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\rainy-lens.exe"
!define MUI_FINISHPAGE_TITLE "RAINY LENS бэлэн боллоо"
!define MUI_FINISHPAGE_TEXT "Auto горимд асаах товчийг дараад орчуулах цонх руугаа шилжинэ үү.$\r$\n$\r$\nRAINY STUDIO$\r$\nbusiness@rainy.studio$\r$\n90220101"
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
 File "safezip.py"
 File "assets.json"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLens" "Publisher" "RAINY STUDIO"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLens" "DisplayIcon" "$INSTDIR\rainy-lens.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLens" "DisplayVersion" "1.2.0"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateDirectory "$SMPROGRAMS\Rainy Lens"
 CreateShortcut "$SMPROGRAMS\Rainy Lens\Rainy Lens.lnk" "$INSTDIR\rainy-lens.exe" "" "$INSTDIR\rainy-lens.exe" 0 SW_SHOWNORMAL "" "" "$INSTDIR"
 ${If} ${RunningX64}
 CreateShortcut "$SMPROGRAMS\Rainy Lens\Install or check AI.lnk" "$INSTDIR\runtime\python.exe" '-I -u "$INSTDIR\install_ai.py"' "$INSTDIR\runtime\python.exe" 0 SW_SHOWNORMAL "" "" "$INSTDIR"
 ${EndIf}
 CreateShortcut "$SMPROGRAMS\Rainy Lens\Instructions.lnk" "$INSTDIR\START.txt"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLens" "DisplayName" "Rainy Lens 1.2.0"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLens" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Ажлын дэлгэцэд товчлол үүсгэх" Shortcut
 CreateShortcut "$DESKTOP\Rainy Lens.lnk" "$INSTDIR\rainy-lens.exe" "" "$INSTDIR\rainy-lens.exe" 0 SW_SHOWNORMAL "" "" "$INSTDIR"
SectionEnd
Section /o "Англи–Монгол AI багц (x64, 175 MB)" AI
 IfSilent skip
 IfFileExists "$INSTDIR\runtime\python.exe" 0 missing
 ExecWait '"$INSTDIR\runtime\python.exe" -I -u "$INSTDIR\install_ai.py"' $0
 StrCmp $0 0 skip
 IfFileExists "$INSTDIR\ai-install.log" 0 generic
 DetailPrint "AI pack installation failed. See $INSTDIR\ai-install.log"
 MessageBox MB_OK "AI багцыг суулгаж чадсангүй. Шалтгаан: $INSTDIR\ai-install.log$\r$\nStart цэсний Install or check AI хэсгээс дахин оролдоно уу."
 Goto skip
 missing:
 MessageBox MB_OK "AI багцад хэрэгтэй Python runtime олдсонгүй. Rainy Lens-ээ дахин суулгана уу."
 Goto skip
 generic:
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
 MessageBox MB_OK "Эхлээд Rainy Lens-ийг Ctrl+Alt+Q дарж хаана уу."
 Abort
 closed:
 Delete "$DESKTOP\Rainy Lens.lnk"
 RMDir /r "$INSTDIR"
 Delete "$SMPROGRAMS\Rainy Lens\Rainy Lens.lnk"
 Delete "$SMPROGRAMS\Rainy Lens\Install or check AI.lnk"
 Delete "$SMPROGRAMS\Rainy Lens\Instructions.lnk"
 RMDir "$SMPROGRAMS\Rainy Lens"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLens"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLensBeta"
SectionEnd
