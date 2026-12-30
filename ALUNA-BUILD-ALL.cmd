@echo off
cd /d "%~dp0"
set "RAW=%LOCALAPPDATA%\ALUNA-PGO\raw"
echo Close ALUNA and the game, then press a key.
pause >nul
rem Mark the changed files as new, so a reused target folder cannot keep old code.
powershell -NoProfile -Command "foreach($f in @('engine-native\NOTICE.md','engine-native\apps\suspect\suspect.ico','engine-native\apps\suspect\victory-suspect.ico','engine-native\crates\suspect-hle\src\modules\gameinput\mouse.rs','engine-native\crates\suspect-hle\src\modules\gameinput.rs','engine-native\crates\suspect-hle\src\settings\studio.rs','engine-native\native\crates\suspect-formats\src\bcpack\avx2.rs','engine-native\native\crates\suspect-formats\src\bcpack\bc7_fast.rs','engine-native\native\crates\suspect-formats\src\bcpack\bcpack.rs','engine-native\native\crates\suspect-formats\src\bcpack\parity.rs','engine-native\native\crates\suspect-formats\src\bcpack\reference.rs','engine-native\native\crates\suspect-formats\src\bcpack\stream.rs','engine-native\native\crates\suspect-formats\src\bcpack\tests.rs','engine-native\native\crates\suspect-formats\src\bcpack.rs','engine-native\native\crates\suspect-formats\src\texture\bands.rs','engine-native\native\crates\suspect-formats\src\texture.rs','engine-native\native\crates\suspect-formats\src\xma.rs','engine-native\native\crates\suspect-opus\build.rs','engine-native\native\crates\suspect-opus\src\lib.rs','engine-native\native\crates\suspect-opus\src\silk_fir_avx2.h','engine-native\native\crates\suspect-pc\src\engine\mod.rs','engine-native\native\crates\suspect-pc\src\engine\object_room.rs','engine-native\native\crates\suspect-pc\src\panels\f1\studio.rs','engine-native\native\crates\suspect-pc\src\panels\mod.rs','engine-native\native\crates\suspect-pc\src\panels\words.rs','engine-native\native\crates\suspect-pc\src\render\space.rs','launcher\src\actionbar.ts','launcher\src\main.ts','launcher\src\native-screen.ts','launcher\src\noel-light.css','launcher\src\scene.ts','launcher\src-tauri\src\main.rs','launcher\src-tauri\src\native.rs','engine-native\apps\suspect\src\preload_ui.rs','engine-native\apps\suspect\src\aluna_logo.rgb')){ if(Test-Path $f){ (Get-Item $f).LastWriteTime = Get-Date } }"
rem An old play profile belongs to old code.
if exist "%RAW%" rmdir /s /q "%RAW%"
echo ===== 1/3 Normal build (launcher, Classic, Native) =====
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
