# Builds the Windows x64 release and packages it into dist/windows.
# Usage: powershell -ExecutionPolicy Bypass -File scripts/build-windows.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

$version = (Select-String -Path 'Cargo.toml' -Pattern '^version\s*=\s*"(.+)"').Matches[0].Groups[1].Value
Write-Host "Building Gloamgrid $version (release, x86_64-pc-windows-msvc)..."
# Keep local user/home paths out of the shipped binaries (panic locations etc.).
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~ --remap-path-prefix=$((Get-Location).Path)=src"
cargo build --release -p gloam_game --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

$out = Join-Path $root 'dist/windows'
$pkg = Join-Path $out 'Gloamgrid'
if (Test-Path $pkg) { Remove-Item -Recurse -Force $pkg }
New-Item -ItemType Directory -Force $pkg | Out-Null

Copy-Item 'target/x86_64-pc-windows-msvc/release/gloamgrid.exe' (Join-Path $pkg 'Gloamgrid.exe')
New-Item -ItemType Directory -Force (Join-Path $pkg 'licenses') | Out-Null
Copy-Item 'assets/fonts/OFL-*.txt' (Join-Path $pkg 'licenses')
Copy-Item 'LICENSE-*' $pkg
Copy-Item 'docs/ASSET_PROVENANCE.md' (Join-Path $pkg 'licenses') -ErrorAction SilentlyContinue
python scripts/gen-third-party-notices.py (Join-Path $pkg 'THIRD_PARTY_NOTICES.txt')
if ($LASTEXITCODE -ne 0) { throw 'third-party notice generation failed' }
@"
GLOAMGRID $version

Run Gloamgrid.exe. No installation needed (requires a GPU with Vulkan or DirectX 12).
Saves and settings live in %APPDATA%\Gloamgrid.

Controls: mouse, or keyboard - arrows/WASD move, E interact, F search, I bag, L log,
Esc pause / back. In combat: 1/2 attack with weapon, Tab next target, M mighty blow, K arm luck,
X escape, Enter continue. In scenes: number keys pick a choice, 0 leaves.

Gloamgrid is an original game: code MIT OR Apache-2.0, creative content CC BY 4.0
(see the LICENSE-* files). Name and logo reserved. Fonts and software dependencies carry their own licences;
see THIRD_PARTY_NOTICES.txt and the licenses folder.
"@ | Set-Content -Encoding UTF8 (Join-Path $pkg 'README.txt')

$zip = Join-Path $out "Gloamgrid-$version-windows-x64.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path $pkg -DestinationPath $zip
$size = [math]::Round((Get-Item (Join-Path $pkg 'Gloamgrid.exe')).Length / 1MB, 1)
Write-Host "Done: $zip (exe $size MB)"
