Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
Name "Rainy Lens 0.2 Beta"
OutFile "..\dist\Rainy-Lens-Beta-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\RainyLensBeta"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\rainy-lens.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Function .onInit
 ${IfNot} ${RunningX64}
  MessageBox MB_OK "Windows x64 required"
  Abort
 ${EndIf}
FunctionEnd
Section "Rainy Lens and offline dictionary" Core
 SectionIn RO
 SetOutPath "$INSTDIR"
 File /r "..\dist\stage\*"
 File "worker.py"
 File "install_ai.py"
 File "assets.json"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateDirectory "$SMPROGRAMS\Rainy Lens Beta"
 CreateShortcut "$SMPROGRAMS\Rainy Lens Beta\Rainy Lens.lnk" "$INSTDIR\rainy-lens.exe"
 CreateShortcut "$SMPROGRAMS\Rainy Lens Beta\Install or check AI.lnk" "$INSTDIR\runtime\python.exe" '-I -u "$INSTDIR\install_ai.py"'
 CreateShortcut "$SMPROGRAMS\Rainy Lens Beta\Instructions.lnk" "$INSTDIR\START.txt"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLensBeta" "DisplayName" "Rainy Lens 0.2 Beta"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\RainyLensBeta" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Download EN-MN AI (GPL-3.0 model, 175 MB)" AI
 IfSilent skip
 MessageBox MB_YESNO "Download Tsengel-mn/argos-mongolian FP16 (GPL-3.0) from Hugging Face and runtime packages from PyPI? See START.txt for attribution. Only the download needs internet." IDNO skip
 ExecWait '"$INSTDIR\runtime\python.exe" -I -u "$INSTDIR\install_ai.py"' $0
 StrCmp $0 0 skip
 MessageBox MB_OK "AI setup did not complete. Use Install or check AI from the Start menu to retry."
 skip:
SectionEnd
Section "Uninstall"
 Delete "$INSTDIR\rainy-lens.exe"
 IfFileExists "$INSTDIR\rainy-lens.exe" 0 closed
 MessageBox MB_OK "Close Rainy Lens with Ctrl+Alt+Q first."
 Abort
 closed:
 RMDir /r "$INSTDIR\ai"
 RMDir /r "$INSTDIR\runtime"
 RMDir /r "$INSTDIR\licenses"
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
