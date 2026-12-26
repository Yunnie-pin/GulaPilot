# Installs, starts, upgrades and uninstalls GulaPilot, the way a user would. Refuses to touch a copy that is in use.
param(
    [Parameter(Mandatory)] [string] $Setup,
    [string] $Name = 'GulaPilot',
    [string] $Program = 'gulapilot',
    [string] $Id = 'io.github.yunniepin.gulapilot'
)
$ErrorActionPreference = 'Stop'

$folder = "$env:LOCALAPPDATA\$Name"
$exe = "$folder\$Program.exe"
$data = "$env:APPDATA\$Id"
$shortcut = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\$Name.lnk"
$startup = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$listed = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$Name"
$notifications = "HKCU:\Software\Classes\AppUserModelId\$Id"

function Assert([string] $What, [bool] $Holds) {
    if (-not $Holds) { throw "Failed: $What" }
    "ok  $What"
}
function Invoke-Program([string] $Path, [string] $Arguments) {
    $process = Start-Process $Path $Arguments -PassThru -Wait
    Assert "$(Split-Path $Path -Leaf) $Arguments" ($process.ExitCode -eq 0)
}
function Get-Startup { (Get-Item $startup).GetValue($Name) }

foreach ($path in $folder, $data, $listed) {
    if (Test-Path $path) { throw "$path exists. Run this on a computer or account without $Name." }
}

Invoke-Program $Setup '/S'
Assert 'the program, shortcut and entry in the list of apps exist' ((Test-Path $exe) -and (Test-Path $shortcut) -and (Test-Path $listed))

$app = Start-Process $exe '--tray' -PassThru
Start-Sleep 5
Assert 'the app keeps running' (-not $app.HasExited)
Assert 'the app registers its notifications' (Test-Path $notifications)

$command = "`"$exe`" --tray"
if (-not (Test-Path $startup)) { New-Item $startup | Out-Null }
Set-ItemProperty $startup $Name $command
Invoke-Program $Setup '/S'
Assert 'installing again closes the app' $app.WaitForExit(5000)

# What the installer does when the user upgrades with the option it suggests.
Invoke-Program "$folder\uninstall.exe" "/S _?=$folder"
Assert 'the old version is gone' (-not (Test-Path $exe))
Invoke-Program $Setup '/S'
Assert 'it still starts with Windows after an upgrade' ((Get-Startup) -eq $command)

New-Item $data -ItemType Directory -Force | Out-Null
Invoke-Program "$folder\uninstall.exe" '/S'
# The uninstaller goes on in a copy of itself.
for ($wait = 0; $wait -lt 60 -and (Test-Path $folder); $wait++) { Start-Sleep -Milliseconds 250 }
foreach ($path in $folder, $shortcut, $listed, $notifications) { Assert "removed $path" (-not (Test-Path $path)) }
Assert 'it no longer starts with Windows' ($null -eq (Get-Startup))
Assert 'the macros are kept' (Test-Path $data)
