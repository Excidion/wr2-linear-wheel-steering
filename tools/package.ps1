# Builds the DLL and packs the release zip into dist\.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent

if (Select-String -Path "$root\LICENSE" -SimpleMatch '<COPYRIGHT HOLDER>' -Quiet) {
    throw 'Fill in the copyright holder in LICENSE first.'
}

Push-Location $root
try {
    cargo test --release
    if ($LASTEXITCODE -ne 0) { throw 'tests failed' }
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'build failed' }
} finally { Pop-Location }

$version = (Select-String -Path "$root\Cargo.toml" -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Force $dist | Out-Null
$zip = Join-Path $dist "wr2-linear-wheel-steering-$version.zip"

Compress-Archive -Force -DestinationPath $zip -Path `
    "$root\target\release\dinput8.dll", "$root\dist-files\wr2wheel.ini", "$root\README.md", "$root\LICENSE"
Write-Output "written: $zip"
