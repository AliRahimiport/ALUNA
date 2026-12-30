param([string]$Out = 'dist\ALUNA')
$ErrorActionPreference = 'Stop'
$Out = (Resolve-Path $Out).Path
$root = "$PSScriptRoot\engine-native"
$zip = "$env:TEMP\agility-1.620.2.zip"
Invoke-WebRequest 'https://www.nuget.org/api/v2/package/Microsoft.Direct3D.D3D12/1.620.2' -OutFile $zip -UseBasicParsing
Expand-Archive $zip "$env:TEMP\agility-1.620.2" -Force
$d3d = "$env:TEMP\agility-1.620.2\build\native\bin\x64\D3D12Core.dll"
$env:ALUNA_BUILD_ID = 'aluna-' + (Get-Date -Format yyyyMMddHHmm)
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
# The window's shader carries the ALUNA colour presets: compile it from source.
$dxc = (Get-Command dxc.exe -ErrorAction SilentlyContinue).Source
if (-not $dxc) { $dxc = (Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\dxc.exe" -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1).FullName }
if (-not $dxc) { throw 'dxc.exe not found: install the Windows SDK' }
$shaders = "$root\native\crates\aluna-pc\shaders"
& $dxc -T ps_6_6 -E texel -Fo "$shaders\screen_texel.dxil" "$shaders\screen.hlsl"; if ($LASTEXITCODE) { throw 'Screen shader build failed' }
try {
    Push-Location "$root\native"
    try {
        cargo build --release -p aluna-game --lib; if ($LASTEXITCODE) { throw 'Native library build failed' }
        cargo build --release -p aluna-game --bin aluna-native; if ($LASTEXITCODE) { throw 'Native maker build failed' }
    } finally { Pop-Location }
    $env:ALUNA_NATIVE_DIR = "$root\native\target\release"
    $env:ALUNA_NATIVE_D3D12 = $d3d
    $list = "$env:TEMP\aluna-render.pipelines"
    $in = [IO.File]::OpenRead("$root\native-pipelines.gz")
    $gz = New-Object IO.Compression.GZipStream($in, [IO.Compression.CompressionMode]::Decompress)
    $to = [IO.File]::Create($list)
    try { $gz.CopyTo($to) } finally { $to.Dispose(); $gz.Dispose(); $in.Dispose() }
    $env:ALUNA_NATIVE_LIST = $list
    Push-Location $root
    try { cargo build --release -p larp --features native-pack; if ($LASTEXITCODE) { throw 'Native engine build failed' } } finally { Pop-Location }
} finally { Remove-Item Env:ALUNA_BUILD_ID, Env:RUSTFLAGS, Env:ALUNA_NATIVE_DIR, Env:ALUNA_NATIVE_D3D12, Env:ALUNA_NATIVE_LIST -ErrorAction SilentlyContinue }
$dest = "$Out\native-engine"
if (Test-Path $dest) { Remove-Item $dest -Recurse -Force }
New-Item -ItemType Directory -Force "$dest\D3D12" | Out-Null
Copy-Item "$root\target\release\aluna.exe" "$dest\aluna-native.exe"
Copy-Item "$root\LICENSE", "$root\ATTRIBUTION.md" $dest
Copy-Item $d3d "$dest\D3D12"
foreach ($f in "dlss", "streamline", "xess", "fsr") { if (Test-Path "$Out\$f") { Copy-Item "$Out\$f" $dest -Recurse } }
