# ALUNA PGO build: same code and same graphics, CPU code optimized from your own play session.
#   Step 1:  .\BUILD-ALUNA.ps1            (normal build, once)
#   Step 2:  .\BUILD-ALUNA-PGO.ps1 Train  (play 20-30 minutes, then close the game and ALUNA)
#   Step 3:  .\BUILD-ALUNA-PGO.ps1 Build  (final optimized build)
param([Parameter(Mandatory)][ValidateSet('Train', 'Build')][string]$Step)

$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$work = Join-Path $env:LOCALAPPDATA 'ALUNA-PGO'   # outside the repo, so git never commits it
$raw = Join-Path $work 'raw'
$merged = Join-Path $work 'merged.profdata'
$triple = 'x86_64-pc-windows-msvc'

function Assert-Ok($what) { if ($LASTEXITCODE -ne 0) { throw "$what failed." } }

# rustc 1.98.x (pinned by this repo) can stall on Fat LTO + PGO, so use 'stable'.
rustup toolchain install stable --profile minimal --component llvm-tools
Assert-Ok 'Installing the stable toolchain'
if ((rustc +stable --version) -match ' 1\.98\.') { throw 'Run: rustup update stable' }

if (Get-Process ALUNA, ALUNA-Engine -ErrorAction SilentlyContinue) { throw 'Close ALUNA and the game first.' }

if ($Step -eq 'Train') {
    $engine = 'dist\ALUNA\ALUNA-Engine.exe'
    if (-not (Test-Path $engine)) { throw 'Run .\BUILD-ALUNA.ps1 first.' }
    # The launcher expects the engine to carry its own build ID.
    $text = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes((Resolve-Path $engine).Path))
    $id = [regex]::Match($text, 'VODKA-BUILD-ID:([0-9a-f]{12}-[0-9]{14});').Groups[1].Value
    if (-not $id) { throw 'Build ID not found in the engine.' }

    if (Test-Path $raw) { Remove-Item $raw -Recurse -Force }
    New-Item -ItemType Directory -Force $raw | Out-Null

    $names = 'CARGO_ENCODED_RUSTFLAGS', 'CARGO_TARGET_DIR', 'CARGO_PROFILE_RELEASE_LTO',
             'CARGO_PROFILE_RELEASE_CODEGEN_UNITS', 'VODKA_BUILD_ID'
    $old = @{}
    foreach ($n in $names) { $old[$n] = [Environment]::GetEnvironmentVariable($n) }
    try {
        $env:CARGO_ENCODED_RUSTFLAGS = @('-C', 'target-cpu=x86-64-v3', '-C', "profile-generate=$raw") -join [char]31
        $env:CARGO_TARGET_DIR = Join-Path $work 'target'
        $env:CARGO_PROFILE_RELEASE_LTO = 'fat'
        $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '1'
        $env:VODKA_BUILD_ID = $id
        cargo +stable build --release --locked -p larp --features pgo-flush --target $triple
        Assert-Ok 'Training build'
    } finally {
        foreach ($n in $names) { [Environment]::SetEnvironmentVariable($n, $old[$n]) }
    }

    Copy-Item (Join-Path $work "target\$triple\release\vodka.exe") $engine -Force
    $env:LLVM_PROFILE_FILE = Join-Path $raw 'aluna-%p.profraw'
    Start-Process (Resolve-Path 'dist\ALUNA\ALUNA.exe').Path
    Write-Host 'Play 20-30 minutes (city, fast driving, night, rain). FPS is LOWER during training, that is normal.' -ForegroundColor Yellow
    Write-Host 'Then close the game and ALUNA and run: .\BUILD-ALUNA-PGO.ps1 Build' -ForegroundColor Green
    return
}

$files = @(Get-ChildItem $raw -Filter *.profraw -ErrorAction SilentlyContinue | Where-Object Length -gt 0)
if (-not $files) { throw 'No profile data. Run the Train step and play first.' }
$sysroot = rustc +stable --print sysroot
$profdata = Join-Path $sysroot "lib\rustlib\$triple\bin\llvm-profdata.exe"
& $profdata merge -o $merged $files.FullName
Assert-Ok 'Merging the profile'
.\BUILD-ALUNA.ps1 -Toolchain stable -PgoProfdata $merged
