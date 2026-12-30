# Puts back what install.ps1 replaced (the files ending in .before-arabic).
# يرجع النسخ الأصلية التي استبدلها install.ps1 (الملفات المنتهية بـ .before-arabic).
$ErrorActionPreference = 'Stop'
$local = $env:LOCALAPPDATA
Get-Process ConsoleMode, ConsoleMode2Home, JoyChromium, PadSwitch -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2
$pairs = @(
    @("$local\Programs\Console Mode\ConsoleMode.before-arabic.exe", "$local\Programs\Console Mode\ConsoleMode.exe"),
    @("$local\Programs\joychromium\JoyChromium.before-arabic.exe", "$local\Programs\joychromium\JoyChromium.exe"),
    @("$local\Programs\joychromium\resources\app.before-arabic.asar", "$local\Programs\joychromium\resources\app.asar"),
    @("$local\ConsoleMode2\config.json.before-arabic", "$local\ConsoleMode2\config.json"),
    @("$env:APPDATA\JoyChromium\settings.json.before-arabic", "$env:APPDATA\JoyChromium\settings.json"),
    @("$local\PadSwitch\settings.txt.before-arabic", "$local\PadSwitch\settings.txt")
)
# PadSwitch: where it runs from (status.txt), else Programs\PadSwitch
$psDirs = @("$local\Programs\PadSwitch")
$status = "$local\PadSwitch\status.txt"
if (Test-Path $status) { $line = Get-Content $status -Encoding UTF8 | Where-Object { $_ -like 'exe=*' } | Select-Object -First 1; if ($line) { $psDirs = @((Split-Path $line.Substring(4))) + $psDirs } }
foreach ($d in $psDirs) { if (Test-Path "$d\PadSwitch.before-arabic.exe") { $pairs += ,@("$d\PadSwitch.before-arabic.exe", "$d\PadSwitch.exe"); break } }
foreach ($p in $pairs) {
    if (Test-Path $p[0]) { Move-Item $p[0] $p[1] -Force; Write-Host "  restored / رجع: $($p[1])" }
}
Write-Host '  Done / تم'
