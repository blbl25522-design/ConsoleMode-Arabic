# Builds the Arabic app.asar of JoyChromium 0.1.6 from the official one.
# Needs: Python 3 and JoyChromium 0.1.6 installed (or its app.asar given with -Asar).
param([string]$Asar = "$env:LOCALAPPDATA\Programs\joychromium\resources\app.asar")
$ErrorActionPreference = 'Stop'
$dir  = Join-Path $PSScriptRoot 'joychromium'
$work = Join-Path $dir 'work'
$out  = Join-Path $dir 'out'
$original = 'c0832f2e74a72bb2802e86537287e5389780f5075700b4013769287a15ae4e77'
if ((Get-FileHash $Asar -Algorithm SHA256).Hash.ToLower() -ne $original) { throw "$Asar is not the original JoyChromium 0.1.6 app.asar" }
Remove-Item $work, $out -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $out | Out-Null
python -I "$dir\asar.py" extract $Asar $work
python -I "$dir\patch_joy.py" $work
python -I "$dir\asar.py" pack $work "$out\app.asar"
Write-Host "app.asar: $out\app.asar (install.ps1 installs it and updates JoyChromium.exe's integrity hash)"
