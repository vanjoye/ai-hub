$ErrorActionPreference = 'Stop'
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = Split-Path -Parent $ScriptDir

$env:HTTP_PROXY = ''
$env:HTTPS_PROXY = ''
$env:ALL_PROXY = ''
$env:NO_PROXY = '*'

if (Test-Path 'D:\DevTools\Rust\.cargo\bin') {
    $env:RUSTUP_HOME = 'D:\DevTools\Rust\.rustup'
    $env:CARGO_HOME = 'D:\DevTools\Rust\.cargo'
    $env:CARGO_TARGET_DIR = 'D:\DevTools\Rust\target\ai-hub'
    $env:PATH = "D:\DevTools\Rust\.cargo\bin;C:\Program Files\nodejs;$env:PATH"
}

$vcvars = 'D:\DevTools\VSBuildTools\VC\Auxiliary\Build\vcvars64.bat'
if (Test-Path $vcvars) {
    $lines = & cmd.exe /c "`"$vcvars`" >nul && set"
    foreach ($line in $lines) {
        if ($line -match '^([^=]+)=(.*)$') {
            [Environment]::SetEnvironmentVariable($matches[1], $matches[2], 'Process')
        }
    }
}

Set-Location "$ProjectRoot\src-tauri"
Write-Host "[1/3] Running Rust unit & security boundary tests..."
& cargo.exe test
if ($LASTEXITCODE -ne 0) { throw "Rust unit tests failed ($LASTEXITCODE)" }

Set-Location $ProjectRoot
if (-not (Test-Path "$ProjectRoot\node_modules")) {
    & npm.cmd install --registry=https://registry.npmmirror.com --noproxy="*" --no-audit --no-fund
}

Write-Host "[2/3] Building standalone EXE + Windows x64 NSIS Installer..."
& "$ProjectRoot\node_modules\.bin\tauri.cmd" build --bundles nsis
if ($LASTEXITCODE -ne 0) { throw "Tauri NSIS build failed ($LASTEXITCODE)" }

Write-Host "[3/3] Build complete!"
