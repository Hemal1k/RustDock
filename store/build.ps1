# Builds the MSIX package of the Microsoft Store version into store\out. Unsigned: the Store signs it after the upload
# (Partner Center takes this file). -Layout keeps the unpacked folder for a local test (Developer Mode):
#   Add-AppxPackage -Register store\out\layout\AppxManifest.xml
param([switch]$Layout)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$target = (cargo metadata --no-deps --format-version 1 --manifest-path (Join-Path $root 'Cargo.toml') | ConvertFrom-Json).target_directory

$cargoToml = Get-Content (Join-Path $root 'Cargo.toml') -Raw
$version = [regex]::Match($cargoToml, '(?m)^version = "(\d+\.\d+\.\d+)"').Groups[1].Value + '.0'

$kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$sdk = Get-ChildItem $kits -Directory -Filter '10.*' | Where-Object { Test-Path "$($_.FullName)\x64\makeappx.exe" } |
    Sort-Object { [version]$_.Name } | Select-Object -Last 1
if (-not $sdk) { throw 'Windows SDK (makeappx.exe) not found' }
$bin = Join-Path $sdk.FullName 'x64'

Push-Location $root
try {
    cargo build --release --locked -p app --features store
    if ($LASTEXITCODE) { throw 'cargo build app' }
    cargo build --release --locked -p menu --features store
    if ($LASTEXITCODE) { throw 'cargo build menu' }
} finally { Pop-Location }

$out = Join-Path $PSScriptRoot 'out'
$dir = Join-Path $out 'layout'
if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
New-Item -ItemType Directory -Force $dir | Out-Null
$release = Join-Path $target 'release'
Copy-Item (Join-Path $release 'RustDock.exe'), (Join-Path $release 'RustDockMenu.dll') $dir
Copy-Item (Join-Path $PSScriptRoot 'Assets') $dir -Recurse
Copy-Item (Join-Path $root 'LICENSE'), (Join-Path $root 'assets\ThirdPartyNotices.txt'), (Join-Path $root 'assets\ManagedShell-LICENSE.txt') $dir
$manifest = (Get-Content (Join-Path $PSScriptRoot 'AppxManifest.xml') -Raw).Replace('{VERSION}', $version)
[IO.File]::WriteAllText((Join-Path $dir 'AppxManifest.xml'), $manifest)

# the index of the pictures (scales and target sizes)
$config = Join-Path $out 'priconfig.xml'
& "$bin\makepri.exe" createconfig /cf $config /dq en-US /pv 10.0.0 /o | Out-Null
if ($LASTEXITCODE) { throw 'makepri createconfig' }
# one resources.pri for all scales (no split packages)
[xml]$xml = Get-Content $config
$xml.resources.RemoveChild($xml.resources.packaging) | Out-Null
$xml.Save($config)
& "$bin\makepri.exe" new /pr $dir /cf $config /mn (Join-Path $dir 'AppxManifest.xml') /of (Join-Path $dir 'resources.pri') /o | Out-Null
if ($LASTEXITCODE) { throw 'makepri new' }

$msix = Join-Path $out "RustDock-$version-x64.msix"
& "$bin\makeappx.exe" pack /d $dir /p $msix /o | Out-Null
if ($LASTEXITCODE) { & "$bin\makeappx.exe" pack /d $dir /p $msix /o; throw 'makeappx pack' }
if (-not $Layout) { Remove-Item $dir -Recurse -Force }
Get-Item $msix | Select-Object Name, Length
