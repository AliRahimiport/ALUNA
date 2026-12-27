@echo off
cd /d "%~dp0"
set "PROF=%LOCALAPPDATA%\ALUNA-PGO\merged.profdata"
if not exist "%PROF%" (echo PGO profile not found. Nothing was built.& pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File BUILD-ALUNA.ps1 -Toolchain stable -PgoProfdata "%PROF%" || (echo FAILED. Send a screenshot.& pause & exit /b 1)
echo DONE: dist\ALUNA\ALUNA.exe
pause
