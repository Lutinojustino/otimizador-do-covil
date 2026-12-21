; Instalador do Otimizador do Covil (Rust nativo)
Unicode True
RequestExecutionLevel admin
Name "Otimizador do Covil"
OutFile "dist\OtimizadorDoCovil-Instalador.exe"
InstallDir "$PROGRAMFILES64\OtimizadorDoCovil"
InstallDirRegKey HKLM "Software\OtimizadorDoCovil" "InstallDir"
SetCompressor /SOLID lzma
Icon "icon.ico"
UninstallIcon "icon.ico"

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Instalar"
  SetOutPath "$INSTDIR"
  File "dist\OtimizadorDoCovil.exe"
  File "README.md"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateDirectory "$SMPROGRAMS\Otimizador do Covil"
  CreateShortcut "$SMPROGRAMS\Otimizador do Covil\Otimizador do Covil.lnk" "$INSTDIR\OtimizadorDoCovil.exe"
  CreateShortcut "$DESKTOP\Otimizador do Covil.lnk" "$INSTDIR\OtimizadorDoCovil.exe"
  WriteRegStr HKLM "Software\OtimizadorDoCovil" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OtimizadorDoCovil" "DisplayName" "Otimizador do Covil"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OtimizadorDoCovil" "UninstallString" "$INSTDIR\Desinstalar.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OtimizadorDoCovil" "Publisher" "Covil do Lutino"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\OtimizadorDoCovil.exe"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Otimizador do Covil\Otimizador do Covil.lnk"
  RMDir "$SMPROGRAMS\Otimizador do Covil"
  Delete "$DESKTOP\Otimizador do Covil.lnk"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\OtimizadorDoCovil"
  DeleteRegKey HKLM "Software\OtimizadorDoCovil"
SectionEnd
