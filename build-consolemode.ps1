# Builds Console Mode (Arabic) from this repository.
# Needs: Git, Rust (rustup, stable MSVC), Visual Studio 2022 Build Tools (C++), CMake.
# Console Mode is built on GPUI from Zed at a fixed revision, with the two right-to-left
# patches in zed-patches/ applied. They are cloned into zed/ next to this script.
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$rev  = '917559da35dd4d626205da705b071c800c9c2553'
$zed  = Join-Path $root 'zed'
if (-not (Test-Path (Join-Path $zed '.git'))) {
    git clone --filter=blob:none https://github.com/zed-industries/zed $zed
    git -C $zed checkout $rev
    git -C $zed -c user.name=build -c user.email=build@localhost am (Get-ChildItem (Join-Path $root 'zed-patches') -Filter *.patch | Sort-Object Name | ForEach-Object FullName)
}
Push-Location (Join-Path $root 'consolemode')
try { cargo build -p cm-app --release } finally { Pop-Location }
Write-Host "ConsoleMode2.exe: $root\consolemode\target\release\ConsoleMode2.exe (install it as ConsoleMode.exe)"
