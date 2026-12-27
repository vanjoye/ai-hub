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

Set-Location $ProjectRoot
if (-not (Test-Path "$ProjectRoot\node_modules")) {
    Write-Host "Installing frontend dependencies (direct mirror)..."
    & npm.cmd install --registry=https://registry.npmmirror.com --noproxy="*" --no-audit --no-fund
}

Write-Host "Starting AI Hub (Zhixia) V1.0 in development mode..."
& "$ProjectRoot\node_modules\.bin\tauri.cmd" dev
