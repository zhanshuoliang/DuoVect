param(
  [Parameter(Mandatory = $true)]
  [string]$Version,
  [string]$StagingDir = "",
  [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"

function Fail($msg) {
  Write-Host "FAIL: $msg" -ForegroundColor Red
  exit 1
}

function Ok($msg) {
  Write-Host "OK: $msg" -ForegroundColor Green
}

Write-Host "=== DuoVect Release Check v$Version ===" -ForegroundColor Cyan

# 1. Verify version alignment across all config files
$pkgJson = Get-Content -Raw -Encoding UTF8 "app/package.json" | ConvertFrom-Json
if ($pkgJson.version -ne $Version) { Fail "app/package.json version is $($pkgJson.version), expected $Version" }
Ok "app/package.json = $Version"

$cargoToml = Get-Content -Raw -Encoding UTF8 "app/src-tauri/Cargo.toml"
if ($cargoToml -notmatch "(?m)^version\s*=\s*`"$([regex]::Escape($Version))`"") {
  Fail "app/src-tauri/Cargo.toml version does not match $Version"
}
Ok "app/src-tauri/Cargo.toml = $Version"

$tauriConf = Get-Content -Raw -Encoding UTF8 "app/src-tauri/tauri.conf.json" | ConvertFrom-Json
if ($tauriConf.version -ne $Version) { Fail "app/src-tauri/tauri.conf.json version is $($tauriConf.version), expected $Version" }
Ok "app/src-tauri/tauri.conf.json = $Version"

$tauriAndroid = Get-Content -Raw -Encoding UTF8 "app/src-tauri/tauri.android.conf.json" | ConvertFrom-Json
if ($tauriAndroid.version -ne $Version) { Fail "app/src-tauri/tauri.android.conf.json version is $($tauriAndroid.version), expected $Version" }
Ok "app/src-tauri/tauri.android.conf.json = $Version"

$siteHtml = Get-Content -Raw -Encoding UTF8 "website/index.html"
if ($siteHtml -notmatch "id=`"(hero-version|hero-dl-btn)`"[^>]*>[^<]*v$([regex]::Escape($Version))") {
  Fail "website/index.html hero version does not match v$Version"
}
Ok "website/index.html hero version = v$Version"

# 2. Build frontend + Windows EXE WITH --features tauri/custom-protocol
if (-not $SkipBuild) {
  Write-Host "`n--- Building Frontend ---" -ForegroundColor Cyan
  npm --prefix app run build
  if ($LASTEXITCODE -ne 0) { Fail "Frontend build failed" }

  Write-Host "`n--- Building Windows Release EXE (with tauri/custom-protocol) ---" -ForegroundColor Cyan
  cargo build --offline --release --manifest-path app/src-tauri/Cargo.toml --features tauri/custom-protocol
  if ($LASTEXITCODE -ne 0) { Fail "Windows release build failed" }

  $exePath = "app/src-tauri/target/release/duovect.exe"
  if ($StagingDir) {
    New-Item -ItemType Directory -Force -Path $StagingDir | Out-Null
    $dst = Join-Path $StagingDir "DuoVect-Win64.exe"
    Copy-Item -Force $exePath $dst
    $exePath = $dst
  }

  $fi = Get-Item $exePath
  if ($fi.Length -lt 16MB) {
    Fail "Windows EXE size is $($fi.Length) bytes (< 16 MB). Missing embedded frontend assets (check tauri/custom-protocol)!"
  }
  $vi = $fi.VersionInfo
  if ($vi.ProductName -ne "DuoVect") { Fail "EXE ProductName is '$($vi.ProductName)', expected 'DuoVect'" }
  if ($vi.FileDescription -ne "DuoVect") { Fail "EXE FileDescription is '$($vi.FileDescription)', expected 'DuoVect'" }
  if ($vi.FileVersion -ne $Version) { Fail "EXE FileVersion is '$($vi.FileVersion)', expected '$Version'" }

  $sha = (Get-FileHash -Algorithm SHA256 $exePath).Hash.ToLower()
  Ok "Windows EXE verified: ProductName=DuoVect, FileVersion=$Version, Size=$($fi.Length) B"
  Write-Host "WIN_SIZE=$($fi.Length)"
  Write-Host "WIN_SHA256=$sha"
}

# 3. Verify Android APK if present in StagingDir
if ($StagingDir) {
  $apkPath = Join-Path $StagingDir "DuoVect-Android-arm64.apk"
  if (Test-Path $apkPath) {
    $expectedCert = (Get-Content -Raw -Encoding UTF8 "release-signing-certificate.sha256").Trim().ToLower()
    $sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { "$env:LOCALAPPDATA\Android\Sdk" }
    $bt = Get-ChildItem (Join-Path $sdk "build-tools") -Directory | Sort-Object Name -Descending | Select-Object -First 1
    if (-not $bt) { Fail "Android build-tools not found under $sdk" }
    $aapt2 = Join-Path $bt.FullName "aapt2.exe"
    $apksigner = Join-Path $bt.FullName "apksigner.bat"

    $badging = (& $aapt2 dump badging $apkPath) -join "`n"
    if ($badging -notmatch "package: name='com\.kuaige\.duovect'.*versionName='$([regex]::Escape($Version))'") {
      Fail "APK package or versionName does not match com.kuaige.duovect / $Version"
    }
    if ($badging -notmatch "application-label:'DuoVect'") {
      Fail "APK application-label is not DuoVect"
    }
    $certs = (& $apksigner verify --print-certs $apkPath) -join "`n"
    if ($certs -notmatch $expectedCert) {
      Fail "APK signing certificate SHA-256 does not match release-signing-certificate.sha256 ($expectedCert)"
    }
    $apkFi = Get-Item $apkPath
    $apkSha = (Get-FileHash -Algorithm SHA256 $apkPath).Hash.ToLower()
    Ok "Android APK verified: com.kuaige.duovect v$Version, label=DuoVect, cert matched"
    Write-Host "APK_SIZE=$($apkFi.Length)"
    Write-Host "APK_SHA256=$apkSha"
  }
}

Write-Host "`n=== All checks passed for v$Version ===" -ForegroundColor Green
