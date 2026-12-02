@echo off
if not exist "%~dp0rust\dist\FinalNinjaVsToxic2.exe" (
  echo Build the games first: powershell -File "%~dp0tools\build-windows.ps1"
  pause
  exit /b 1
)
start "" "%~dp0rust\dist\FinalNinjaVsToxic2.exe" %*
