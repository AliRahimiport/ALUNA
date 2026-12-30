@echo off
cd /d "%~dp0"
echo Close ALUNA and the game, then press a key.
pause >nul
powershell -NoProfile -Command "(Get-Item 'engine-native\native\crates\aluna-pc\src\panels\waiting.rs').LastWriteTime = Get-Date"
set "PROF=%LOCALAPPDATA%\ALUNA-PGO\merged.profdata"
if exist "%PROF%" (
  powershell -NoProfile -ExecutionPolicy Bypass -File BUILD-ALUNA.ps1 -Toolchain stable -PgoProfdata "%PROF%" || goto fail
) else (
  powershell -NoProfile -ExecutionPolicy Bypass -File BUILD-ALUNA.ps1 || goto fail
)
echo DONE: dist\ALUNA\ALUNA.exe
pause
exit /b 0
:fail
echo FAILED. Send a screenshot of this window.
pause
exit /b 1
