# ConsoleMode-Arabic installer: Console Mode 2.0 Beta 4 + JoyChromium 0.1.6 + PadSwitch, in Arabic.
# مثبّت ConsoleMode-Arabic: يثبّت Console Mode وJoyChromium وPadSwitch بالعربية مع نسخ احتياطية.
#
#   install.cmd            (or: powershell -ExecutionPolicy Bypass -File install.ps1)
#   install.ps1 -Yes       no questions
#   install.ps1 -NoSettings   keep your settings as they are
param([switch]$Yes, [switch]$NoSettings)
$ErrorActionPreference = 'Stop'
$here  = $PSScriptRoot
$files = Join-Path $here 'files'
$local = $env:LOCALAPPDATA
$utf8  = New-Object System.Text.UTF8Encoding $false

# ---------------------------------------------------------------- what this release expects
$CM_DIR   = Join-Path $local 'Programs\Console Mode'
$CM_EXE   = Join-Path $CM_DIR 'ConsoleMode.exe'
$CM_BETA4 = '485c973e3b53b43f5ecec8b80a9d94070d313c22a00ed384fbc6d3c1f9a1ed6c'   # official ConsoleMode.exe 2.0.0-beta.4
$CM_SETUP_URL = 'https://github.com/lippdev/consolemode/releases/download/v2.0.0-beta.4/ConsoleMode-Setup-x64.exe'
$CM_SETUP_SHA = '029d04f248007a724e8262f143841fe9f5ccb9be0db52b161c62164923a02c1f'
$JC_DIR   = Join-Path $local 'Programs\joychromium'
$JC_EXE   = Join-Path $JC_DIR 'JoyChromium.exe'
$JC_ASAR  = Join-Path $JC_DIR 'resources\app.asar'
$JC_016   = 'c0832f2e74a72bb2802e86537287e5389780f5075700b4013769287a15ae4e77'   # official app.asar 0.1.6
$JC_SETUP_URL = 'https://github.com/lippdev/joychromium/releases/download/v0.1.6/JoyChromium-0.1.6-win-x64.exe'
$JC_SETUP_SHA512 = 'SjG7eFQBhv1f/SKC13Fg9/sm/13MTqTLxjjVhMNjRo8Efnio3xaRgSe6Rzo6VZOlR0zBdP92Jc7/dO1G5Lr6DA=='

function Say([string]$ar, [string]$en) { Write-Host "  $ar"; Write-Host "  $en" -ForegroundColor DarkGray }
function Ask([string]$ar, [string]$en) {
    if ($Yes) { return $true }
    Say $ar $en
    $a = Read-Host '  [Y/N] (نعم/لا)'
    return $a -match '^(y|yes|ن|نعم)'
}
function Sha256([string]$path) { (Get-FileHash $path -Algorithm SHA256).Hash.ToLower() }
function Backup([string]$path, [string]$backup) {
    if ((Test-Path $path) -and -not (Test-Path $backup)) { Copy-Item $path $backup }
}
function Download([string]$url, [string]$to) {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $url -OutFile $to -UseBasicParsing
}

Write-Host ''
Write-Host '  ConsoleMode-Arabic' -ForegroundColor Cyan
Write-Host ''
Get-ChildItem $here -Recurse -File | Unblock-File -ErrorAction SilentlyContinue

# ---------------------------------------------------------------- close the three apps
$running = Get-Process ConsoleMode, ConsoleMode2Home, JoyChromium, PadSwitch -ErrorAction SilentlyContinue
if ($running) {
    if (-not (Ask 'يجب إغلاق Console Mode وJoyChromium وPadSwitch أثناء التثبيت. أغلقها الآن؟' 'Console Mode, JoyChromium and PadSwitch must be closed. Close them now?')) { exit 1 }
    $running | Stop-Process -Force
    Start-Sleep -Seconds 2
}

# ---------------------------------------------------------------- the official apps first
if (-not (Test-Path $CM_EXE)) {
    if (-not (Ask 'Console Mode غير مثبت. تنزيل المثبت الرسمي 2.0 Beta 4 من GitHub وتشغيله؟' 'Console Mode is not installed. Download and run the official 2.0 Beta 4 installer from GitHub?')) { exit 1 }
    $setup = Join-Path $env:TEMP 'ConsoleMode-Setup-x64.exe'
    Download $CM_SETUP_URL $setup
    if ((Sha256 $setup) -ne $CM_SETUP_SHA) { throw 'ConsoleMode-Setup-x64.exe: checksum mismatch' }
    Start-Process $setup -Wait
    Get-Process ConsoleMode, ConsoleMode2Home -ErrorAction SilentlyContinue | Stop-Process -Force
    if (-not (Test-Path $CM_EXE)) { throw "Console Mode was not installed to $CM_DIR" }
}
if (-not (Test-Path $JC_EXE)) {
    if (-not (Ask 'JoyChromium غير مثبت. تنزيل المثبت الرسمي 0.1.6 من GitHub وتشغيله؟' 'JoyChromium is not installed. Download and run the official 0.1.6 installer from GitHub?')) { exit 1 }
    $setup = Join-Path $env:TEMP 'JoyChromium-0.1.6-win-x64.exe'
    Download $JC_SETUP_URL $setup
    $sha512 = [Convert]::ToBase64String([Security.Cryptography.SHA512]::Create().ComputeHash([IO.File]::ReadAllBytes($setup)))
    if ($sha512 -ne $JC_SETUP_SHA512) { throw 'JoyChromium-0.1.6-win-x64.exe: checksum mismatch' }
    Start-Process $setup -Wait
    Start-Sleep -Seconds 3
    Get-Process JoyChromium -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Seconds 2
    if (-not (Test-Path $JC_EXE)) { throw "JoyChromium was not installed to $JC_DIR" }
}

# ---------------------------------------------------------------- Console Mode
$cmBackup = Join-Path $CM_DIR 'ConsoleMode.before-arabic.exe'
$cmNow = Sha256 $CM_EXE
$cmNew = Sha256 (Join-Path $files 'ConsoleMode.exe')
if ($cmNow -ne $CM_BETA4 -and $cmNow -ne $cmNew -and -not (Test-Path $cmBackup)) {
    if (-not (Ask 'نسخة Console Mode المثبتة ليست 2.0 Beta 4. هذا الإصدار مبني عليها. المتابعة؟' 'The installed Console Mode is not 2.0 Beta 4, which this release is built on. Continue anyway?')) { exit 1 }
}
if ($cmNow -ne $cmNew) { Backup $CM_EXE $cmBackup }
Copy-Item (Join-Path $files 'ConsoleMode.exe') $CM_EXE -Force
Say 'تم: Console Mode بالعربية' 'Done: Console Mode in Arabic'

# ---------------------------------------------------------------- JoyChromium
# Electron checks app.asar against a hash stored in JoyChromium.exe: the new asar's hash replaces it.
$newAsar = Join-Path $files 'app.asar'
$asarBackup = Join-Path $JC_DIR 'resources\app.before-arabic.asar'
$exeBackup  = Join-Path $JC_DIR 'JoyChromium.before-arabic.exe'
$asarNow = Sha256 $JC_ASAR
if ($asarNow -ne $JC_016 -and $asarNow -ne (Sha256 $newAsar) -and -not (Test-Path $asarBackup)) {
    if (-not (Ask 'نسخة JoyChromium المثبتة ليست 0.1.6. هذا الإصدار مبني عليها. المتابعة؟' 'The installed JoyChromium is not 0.1.6, which this release is built on. Continue anyway?')) { exit 1 }
}
$bytes = [IO.File]::ReadAllBytes($newAsar)
$headerLength = [BitConverter]::ToUInt32($bytes, 12)
$header = New-Object byte[] $headerLength
[Array]::Copy($bytes, 16, $header, 0, $headerLength)
$newHash = -join ([Security.Cryptography.SHA256]::Create().ComputeHash($header) | ForEach-Object { $_.ToString('x2') })
$exe = [IO.File]::ReadAllBytes($JC_EXE)
$latin = [Text.Encoding]::GetEncoding(28591)
$text = $latin.GetString($exe)
$m = [regex]::Match($text, '"file":"resources\\\\app\.asar","alg":"SHA256","value":"([0-9a-f]{64})"')
if (-not $m.Success) { throw 'JoyChromium.exe: integrity entry for app.asar not found' }
Backup $JC_EXE $exeBackup
Backup $JC_ASAR $asarBackup
$at = $m.Groups[1].Index
$latin.GetBytes($newHash).CopyTo($exe, $at)
[IO.File]::WriteAllBytes($JC_EXE, $exe)
Copy-Item $newAsar $JC_ASAR -Force
Say 'تم: JoyChromium بالعربية مع الكيبورد العربي' 'Done: JoyChromium in Arabic with the Arabic keyboard'

# ---------------------------------------------------------------- PadSwitch
# where Console Mode finds it: the folder it runs from (status.txt), else Programs\PadSwitch
$psData = Join-Path $local 'PadSwitch'
$psDir = Join-Path $local 'Programs\PadSwitch'
$status = Join-Path $psData 'status.txt'
if (Test-Path $status) {
    $line = Get-Content $status -Encoding UTF8 | Where-Object { $_ -like 'exe=*' } | Select-Object -First 1
    if ($line -and (Test-Path $line.Substring(4))) { $psDir = Split-Path $line.Substring(4) }
}
New-Item -ItemType Directory $psDir -Force | Out-Null
$psExe = Join-Path $psDir 'PadSwitch.exe'
Backup $psExe (Join-Path $psDir 'PadSwitch.before-arabic.exe')
Copy-Item (Join-Path $files 'PadSwitch\*') $psDir -Force
$lnk = Join-Path ([Environment]::GetFolderPath('Programs')) 'PadSwitch.lnk'
if (-not (Test-Path $lnk)) {
    $s = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
    $s.TargetPath = $psExe; $s.WorkingDirectory = $psDir; $s.Save()
}
Say "تم: PadSwitch في $psDir" "Done: PadSwitch in $psDir"

# ---------------------------------------------------------------- settings
function Set-JsonValue([string]$text, [string]$key, [string]$json, [switch]$IfEmpty) {
    $pattern = '"' + [regex]::Escape($key) + '"\s*:\s*("(?:[^"\\]|\\.)*"|-?\d+(?:\.\d+)?|true|false|null|\[\s*\])'
    $m = [regex]::Match($text, $pattern)
    if ($m.Success) {
        if ($IfEmpty -and $m.Groups[1].Value -notmatch '^\[\s*\]$') { return $text }
        return $text.Substring(0, $m.Groups[1].Index) + $json + $text.Substring($m.Groups[1].Index + $m.Groups[1].Length)
    }
    if ($IfEmpty -and $text -match ('"' + [regex]::Escape($key) + '"\s*:')) { return $text }   # a list of yours: kept
    $brace = $text.IndexOf('{')
    $rest = $text.Substring($brace + 1).Trim()
    $sep = if ($rest.StartsWith('}')) { '' } else { ',' }
    return $text.Substring(0, $brace + 1) + "`n  `"$key`": $json$sep" + $text.Substring($brace + 1)
}
function Edit-Json([string]$path, [scriptblock]$edit) {
    $dir = Split-Path $path
    New-Item -ItemType Directory $dir -Force | Out-Null
    $text = if (Test-Path $path) { [IO.File]::ReadAllText($path).TrimStart([char]0xFEFF) } else { '{}' }
    Backup $path ($path + '.before-arabic')
    $text = & $edit $text
    [IO.File]::WriteAllText($path, $text, $utf8)
}

if (-not $NoSettings) {
    $preset = Get-Content (Join-Path $here 'settings\presets.json') -Raw -Encoding UTF8 | ConvertFrom-Json
    # Console Mode: Arabic, the Xbox/PS button (held) back to the Home
    Edit-Json (Join-Path $local 'ConsoleMode2\config.json') {
        param($t)
        foreach ($p in $preset.consolemode.PSObject.Properties) { $t = Set-JsonValue $t $p.Name ($p.Value | ConvertTo-Json -Compress) }
        $t
    }
    # JoyChromium: Arabic, opens on the start page (Google search + favourites)
    Edit-Json (Join-Path $env:APPDATA 'JoyChromium\settings.json') {
        param($t)
        foreach ($p in $preset.joychromium.PSObject.Properties) {
            if ($p.Name -eq 'shortcuts') { $t = Set-JsonValue $t 'shortcuts' (ConvertTo-Json @($p.Value) -Compress -Depth 5) -IfEmpty }
            else { $t = Set-JsonValue $t $p.Name ($p.Value | ConvertTo-Json -Compress) }
        }
        $t
    }
    # PadSwitch: Arabic, every pad as PS4, original pads hidden from games (when HidHide is installed)
    New-Item -ItemType Directory $psData -Force | Out-Null
    $txt = Join-Path $psData 'settings.txt'
    Backup $txt ($txt + '.before-arabic')
    $lines = New-Object System.Collections.Generic.List[string]
    if (Test-Path $txt) { Get-Content $txt -Encoding UTF8 | ForEach-Object { $lines.Add($_.TrimStart([char]0xFEFF)) } }
    foreach ($p in $preset.padswitch.PSObject.Properties) {
        $i = $lines.FindIndex([Predicate[string]] { param($l) $l.StartsWith($p.Name + '=') })
        if ($i -ge 0) { $lines[$i] = "$($p.Name)=$($p.Value)" } else { $lines.Add("$($p.Name)=$($p.Value)") }
    }
    [IO.File]::WriteAllLines($txt, $lines, (New-Object System.Text.UTF8Encoding $true))
    Say 'تم: الإعدادات (نسخ احتياطية بامتداد .before-arabic)' 'Done: settings (backups end in .before-arabic)'
}

Write-Host ''
Say 'انتهى التثبيت. افتح Console Mode من قائمة ابدأ.' 'All done. Open Console Mode from the Start menu.'
Say 'للرجوع إلى النسخ الأصلية: uninstall.cmd' 'To go back to the original versions: uninstall.cmd'
Write-Host ''
