$ErrorActionPreference = 'Stop'
$root = (Get-Item "$PSScriptRoot\..").FullName
$setup = (Get-Item "$root\out\skald-hub-*-setup.exe").FullName
$app = "$env:LOCALAPPDATA\Programs\Skald Hub"
$new = Join-Path $env:RUNNER_TEMP 'new-hub'
$place = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
$programs = 'skald-hub.exe', 'skald-hub-app.exe'
$port = 8377

function Assert-True($what, $text) { if (-not $what) { throw $text } else { "good: $text" } }
function Get-Sums($folder) { ($programs | ForEach-Object { (Get-FileHash "$folder\$_").Hash }) -join ' ' }
function Get-Entry { @(Get-ItemProperty $place | Where-Object DisplayName -EQ 'Skald Hub') }
function Wait-For($what) {
    foreach ($i in 1..90) { if (& $what) { return $true }; Start-Sleep 1 }
    return $false
}
function Invoke-Quiet($file) {
    $p = Start-Process $file '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
    Assert-True ($p.ExitCode -eq 0) "$(Split-Path $file -Leaf) ends with 0"
}

New-Item -ItemType Directory -Force "$new\target\release", "$new\assets", "$new\out" | Out-Null
Copy-Item "$root\LICENSE", "$root\NOTICE" $new
Copy-Item "$root\assets\icon.ico" "$new\assets"
foreach ($name in $programs) {
    Copy-Item "$root\target\release\$name" "$new\target\release"
    [IO.File]::AppendAllText("$new\target\release\$name", 'the next version')
}
& 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe' /Q /DVersion=9.0.0 "/DRoot=$new" "$root\packaging\windows\hub.iss"
Assert-True ($LASTEXITCODE -eq 0) 'the setup file of the next version is made'
$package = "$new\out\skald-hub-9.0.0-windows-x86_64-setup.exe"
$server = Start-Process python "$root\scripts\update_server.py", $package, $port -PassThru -NoNewWindow
try {
    $env:SKALD_HUB_HOME = Join-Path $env:RUNNER_TEMP 'hub-update'
    $env:SKALD_HUB_SERVER = "http://127.0.0.1:$port"
    Invoke-Quiet $setup
    $hub = "$app\skald-hub.exe"
    $old = Get-Sums $app
    Assert-True (Wait-For { "$(& $hub update --check 2>$null)" -like '*"newest": "9.0.0"*' }) 'the next version is found'

    New-Item "$new\out\spoil" | Out-Null
    $said = "$(& $hub update 2>&1)"
    Assert-True ($LASTEXITCODE -eq 1 -and $said -like '*Error:*') "a wrong checksum stops it: $said"
    Start-Sleep 3
    Assert-True ((Get-Sums $app) -eq $old) 'and changes nothing'
    Remove-Item "$new\out\spoil"

    & $hub update
    Assert-True ($LASTEXITCODE -eq 0) 'the update is loaded and started'
    $opened = { (Get-Process skald-hub-app -ErrorAction Ignore).Path -contains "$app\skald-hub-app.exe" }
    Assert-True (Wait-For $opened) 'the new window is started by the setup file'
    Assert-True ((Get-Sums $app) -eq (Get-Sums "$new\target\release")) 'both programs are the new ones'
    Assert-True ((Get-Entry).Count -eq 1 -and (Get-Entry)[0].DisplayVersion -eq '9.0.0') 'Windows lists one Hub, 9.0.0'
    Get-Process skald-hub-app | Stop-Process -Force
    & $hub settings | Out-Null
    Assert-True ($LASTEXITCODE -eq 0) 'the new command answers'
    Invoke-Quiet "$app\unins000.exe"
} finally {
    Stop-Process $server -Force
}
