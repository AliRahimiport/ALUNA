@echo off
cd /d "%~dp0"
set "RAW=%LOCALAPPDATA%\ALUNA-PGO\raw"
echo Close ALUNA and the game, then press a key.
pause >nul
powershell -NoProfile -Command "foreach($f in @('engine-native\native\crates\aluna-pc\src\panels\waiting.rs','launcher\src\native-settings.ts','launcher\src\nova.css','launcher\src\shell.ts','launcher\public\boot-splash.css')){ (Get-Item $f).LastWriteTime = Get-Date }"
rem A play profile from an earlier build belongs to old code.
if exist "%RAW%" rmdir /s /q "%RAW%"
echo ===== 1/3 Normal build =====
powershell -NoProfile -ExecutionPolicy Bypass -File BUILD-ALUNA.ps1 || goto fail
echo ===== 2/3 Training build =====
powershell -NoProfile -ExecutionPolicy Bypass -File BUILD-ALUNA-PGO.ps1 Train || goto fail
echo.
echo Play with the CLASSIC engine for 20-30 minutes.
echo Then close the game AND ALUNA, and press a key here.
pause
echo ===== 3/3 Final PGO build. It takes long. =====
powershell -NoProfile -ExecutionPolicy Bypass -File BUILD-ALUNA-PGO.ps1 Build || goto fail
echo DONE: dist\ALUNA\ALUNA.exe
pause
exit /b 0
:fail
echo FAILED. Send a screenshot of this window.
pause
exit /b 1
