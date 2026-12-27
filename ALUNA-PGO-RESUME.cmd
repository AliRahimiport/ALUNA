@echo off
cd /d "%~dp0"
set "RAW=%LOCALAPPDATA%\ALUNA-PGO\raw"

call :hasdata && goto build

if exist dist\ALUNA\ALUNA-Engine.exe goto train
echo ===== STEP 1: Normal build =====
powershell -NoProfile -ExecutionPolicy Bypass -File BUILD-ALUNA.ps1 || goto fail

:train
echo ===== STEP 2: Training build =====
powershell -NoProfile -ExecutionPolicy Bypass -File BUILD-ALUNA-PGO.ps1 Train || goto fail
echo.
echo PLAY inside the game 20-30 minutes. After 2 minutes, check this folder for .profraw files:
echo %RAW%
echo Then close the game AND ALUNA, and press a key here.
pause
call :hasdata || goto nodata

:build
echo ===== STEP 3: Final PGO build. It can take very long. Do not close. =====
powershell -NoProfile -ExecutionPolicy Bypass -File BUILD-ALUNA-PGO.ps1 Build || goto fail
echo DONE. Run dist\ALUNA\ALUNA.exe
pause
exit /b 0

:hasdata
powershell -NoProfile -Command "if (Get-ChildItem (Join-Path $env:LOCALAPPDATA 'ALUNA-PGO\raw') -Filter *.profraw -ErrorAction SilentlyContinue | Where-Object Length -gt 0) { exit 0 } else { exit 1 }"
exit /b %errorlevel%

:nodata
echo No profile data was saved. Final build was NOT started. Send a screenshot.
pause
exit /b 1

:fail
echo FAILED. Send a screenshot of this window.
pause
exit /b 1
