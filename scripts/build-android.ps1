<#
.SYNOPSIS  Builds the Gloamgrid Android ARM64 APK (debug-signed, for private sideloading).
.EXAMPLE   scripts/build-android.ps1            # release-profile Rust, APK -> dist/android/
.EXAMPLE   scripts/build-android.ps1 -Debug     # debug-profile Rust (large, slow at runtime)
#>
param([switch]$Debug)
$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

function Fail($m) { Write-Host "ERROR: $m" -ForegroundColor Red; exit 1 }
function Run($exe, [string[]]$a) { & $exe @a; if ($LASTEXITCODE -ne 0) { Fail "$exe failed (exit $LASTEXITCODE)" } }

# --- Toolchain locations (process-local only) ---
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$jdk = Get-ChildItem 'C:\Program Files\Eclipse Adoptium' -Directory -Filter 'jdk-21*' -ErrorAction SilentlyContinue | Sort-Object Name | Select-Object -Last 1
if (-not $jdk) { Fail 'JDK 21 not found (winget install EclipseAdoptium.Temurin.21.JDK)' }
$env:JAVA_HOME = $jdk.FullName
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_SDK_ROOT = $env:ANDROID_HOME
$ndk = Get-ChildItem "$env:ANDROID_HOME\ndk" -Directory -ErrorAction SilentlyContinue | Sort-Object Name | Select-Object -Last 1
if (-not $ndk) { Fail 'Android NDK not found (sdkmanager "ndk;27.2.12479018")' }
$env:ANDROID_NDK_HOME = $ndk.FullName
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = 'target' }
if (-not (Get-Command cargo-ndk -ErrorAction SilentlyContinue)) { Fail 'cargo-ndk missing (cargo install cargo-ndk --locked)' }

# --- Version from workspace Cargo.toml ---
$ver = (Select-String -Path 'Cargo.toml' -Pattern '^\s*version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
if (-not $ver) { Fail 'cannot read version from Cargo.toml' }

# --- Third-party notices bundled as an APK asset ---
$notices = Join-Path $Root 'android\app\src\main\assets\THIRD_PARTY_NOTICES.txt'
New-Item -ItemType Directory -Force (Split-Path $notices) | Out-Null
Run 'python' @('scripts/gen-third-party-notices.py', $notices)

# Keep local user/home paths out of the shipped binaries (panic locations etc.).
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~ --remap-path-prefix=$((Get-Location).Path)=src"
# --- Rust -> libgloam_game.so ---
$jni = Join-Path $Root 'android\app\src\main\jniLibs'
$cargoArgs = @('ndk', '-t', 'arm64-v8a', '-P', '26', '-o', $jni, 'build', '-p', 'gloam_game', '--lib')
if (-not $Debug) { $cargoArgs += '--release' }
Write-Host "== cargo $($cargoArgs -join ' ')  (CARGO_TARGET_DIR=$env:CARGO_TARGET_DIR)"
Run 'cargo' $cargoArgs
if (-not (Test-Path "$jni\arm64-v8a\libgloam_game.so")) { Fail 'libgloam_game.so was not produced' }

# --- Gradle (debug-signed APK; release variant also reuses the debug key, see app/build.gradle) ---
Write-Host '== gradle assembleDebug'
Push-Location android
try { $parts = $ver.Split('.'); $code = [int]$parts[0] * 10000 + [int]$parts[1] * 100 + [int]$parts[2]
    Run '.\gradlew.bat' @('--no-daemon', "-PgloamVersionName=$ver", "-PgloamVersionCode=$code", 'assembleDebug') } finally { Pop-Location }
$apk = 'android\app\build\outputs\apk\debug\app-debug.apk'
if (-not (Test-Path $apk)) { Fail "APK not found at $apk" }

New-Item -ItemType Directory -Force 'dist\android' | Out-Null
$out = "dist\android\Gloamgrid-$ver.apk"
Copy-Item $apk $out -Force
Write-Host ("OK: {0} ({1:N1} MB)" -f $out, ((Get-Item $out).Length / 1MB)) -ForegroundColor Green
