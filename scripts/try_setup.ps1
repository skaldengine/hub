$ErrorActionPreference = 'Stop'
$setup = (Get-Item out/skald-hub-*-setup.exe).FullName
$app = "$env:LOCALAPPDATA\Programs\Skald Hub"
$link = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Skald Hub.lnk"
$place = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*"

function Assert-True($what, $text) { if (-not $what) { throw $text } else { "good: $text" } }
function Get-UserPath { [Environment]::GetEnvironmentVariable('Path', 'User') }
function Invoke-Quiet($file) {
    $p = Start-Process $file '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
    Assert-True ($p.ExitCode -eq 0) "$(Split-Path $file -Leaf) ends with 0"
}

$before = Get-UserPath
Invoke-Quiet $setup
Assert-True (Test-Path "$app\skald-hub-app.exe") 'the window is installed for the user only'
Assert-True (Test-Path $link) 'the start menu has an entry'
Assert-True ((Get-ItemProperty $place).DisplayName -contains 'Skald Hub') 'Windows lists it among the apps'
Assert-True ((Get-UserPath) -like "*$app*") 'the command is in the PATH'
$env:SKALD_HUB_HOME = Join-Path $env:RUNNER_TEMP 'hub'
$said = & "$app\skald-hub.exe" settings | ConvertFrom-Json
Assert-True ($said.home -eq $env:SKALD_HUB_HOME) 'the installed command answers'
Invoke-Quiet $setup
Assert-True ((Get-UserPath).Split(';').Where({ $_ -eq $app }).Count -eq 1) 'a second setup adds no second PATH entry'
New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\Skald Hub\backups" | Out-Null
Invoke-Quiet "$app\unins000.exe"
Start-Sleep 3
Assert-True (-not (Test-Path "$app\skald-hub.exe")) 'the uninstaller removes the programs'
Assert-True (-not (Test-Path $link)) 'the uninstaller removes the entry in the start menu'
Assert-True ("$(Get-UserPath)".TrimEnd(';') -eq "$before".TrimEnd(';')) 'the PATH is as before'
Assert-True (Test-Path "$env:LOCALAPPDATA\Skald Hub\backups") 'backups stay'
