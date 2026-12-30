param([string]$PgoProfdata, [string]$Toolchain)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$extra = @{}
if ($PgoProfdata) { $extra.PgoProfdata = $PgoProfdata }
if ($Toolchain) { $extra.Toolchain = $Toolchain }
function Save-Commit {
    if (-not (Test-Path .git)) { cmd /c "git init -q" }
    cmd /c "git add -A 2>nul"
    cmd /c "git -c user.name=ALIRAHIMI -c user.email=ali@localhost commit -q -m ALUNA 2>nul"
}
Save-Commit
try { & .\scripts\build-release.ps1 -SkipInstaller @extra }
catch {
    $new = [regex]::Match($_.Exception.Message, 'shader-replace\s*\(([0-9a-f]{64})\)').Groups[1].Value
    if (-not $new) { throw }
    $f = 'launcher\src-tauri\src\pcsetup.rs'
    (Get-Content $f -Raw -Encoding UTF8) -replace '(const SHADER_PACK_SHA256: &str = ")[0-9a-f]{64}', "`${1}$new" | Set-Content $f -NoNewline -Encoding UTF8
    Save-Commit
    & .\scripts\build-release.ps1 -SkipInstaller @extra
}
$out = 'dist\ALUNA'
if (Test-Path $out) { Remove-Item $out -Recurse -Force }
Copy-Item 'dist\vodka-win64' $out -Recurse
Rename-Item "$out\vodka.exe" 'ALUNA-Engine.exe'
Rename-Item "$out\vodka-launcher.exe" 'ALUNA.exe'
# Legacy GPU engines (not part of this source): legacy-engines\nort and legacy-engines\legacy
foreach ($name in 'nort', 'legacy') {
    if (Test-Path "legacy-engines\$name") {
        New-Item -ItemType Directory -Force "$out\engine" | Out-Null
        Copy-Item "legacy-engines\$name" "$out\engine\$name" -Recurse
    } else { Write-Host "Legacy engine '$name' not found in legacy-engines\; skipped." -ForegroundColor Yellow }
}
# Your own MFG Unlocker (1.8.0, up to 6x): put it in mfg-custom\ and it survives every rebuild.
if (Test-Path 'mfg-custom\MFGUnlocker.dll') {
    New-Item -ItemType Directory -Force "$out\mfg" | Out-Null
    Copy-Item 'mfg-custom\MFGUnlocker.dll' "$out\mfg\MFGUnlocker.dll" -Force
}
& .\BUILD-NATIVE.ps1 -Out $out
Write-Host "Done: $((Resolve-Path $out).Path)\ALUNA.exe" -ForegroundColor Green
