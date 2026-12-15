# SPDX-FileCopyrightText: 2026 Ayush Prasad
# SPDX-License-Identifier: GPL-3.0-only

$ErrorActionPreference = 'Stop'
$name = 'Ayush.PowerFlyOutDemo'
$subject = 'CN=PowerFlyOut Local Demo'
$state = Join-Path $env:LOCALAPPDATA 'PowerFlyOutPickerDemo'
$record = Join-Path $state 'thumbprint.txt'
$id = (Get-Content $record -Raw).Trim()
if ($id -notmatch '^[0-9A-F]{40}$') {throw 'Invalid thumbprint'}
$cert = Get-Item "Cert:\CurrentUser\My\$id"
if ($cert.Subject -ne $subject -or !$cert.HasPrivateKey -or $cert.NotAfter -lt (Get-Date)) { throw 'Check demo certificate' }
if (Get-Process powerflyout -ErrorAction SilentlyContinue) {throw 'Quit PowerFlyOut from the tray first.'}
$exe = (Resolve-Path '.\src-tauri\target\release\powerflyout.exe').Path
$icon = (Resolve-Path '.\src-tauri\icons\128x128@2x.png').Path
$reader = [IO.BinaryReader]::new([IO.File]::OpenRead($exe))
try {
    $reader.BaseStream.Position = 60
    $offset = $reader.ReadInt32()
    $reader.BaseStream.Position = $offset + 4
    if ($reader.ReadUInt16() -ne 0x8664) {throw 'This demo requires an x64 executable.'}
} finally {$reader.Dispose()}
$sdk = "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.0.26100.0\x64"
$stage = Join-Path $state ([guid]::NewGuid().ToString())
$msix = Join-Path $state 'PowerFlyOut.msix'
New-Item -ItemType Directory -Path "$stage\Assets","$stage\Public" -Force | Out-Null
Copy-Item $exe $stage
$legal = New-Item -ItemType Directory -Path "$stage\legal"
foreach ($file in 'LICENSE', 'COPYRIGHT.md', 'THIRD_PARTY_NOTICES.txt', 'PRIVACY.md', 'SOURCE.md') {
    Copy-Item -LiteralPath (Join-Path "$PSScriptRoot\.." $file) -Destination $legal.FullName
}
Copy-Item "$PSScriptRoot\AppxManifest.xml" $stage
Set-Content "$stage\Public\demo.txt" 'PowerFlyOut demo'
Add-Type -AssemblyName System.Drawing
$image = [Drawing.Image]::FromFile($icon)
try {
    $sizes = @{Small=44;Large=150;StoreLogo=50}
    foreach ($item in $sizes.GetEnumerator()) {
        $bitmap = [Drawing.Bitmap]::new($image,$item.Value,$item.Value)
        try {$bitmap.Save("$stage\Assets\$($item.Key).png",[Drawing.Imaging.ImageFormat]::Png)} finally {$bitmap.Dispose()}
    }
} finally {$image.Dispose()}
& "$sdk\makeappx.exe" pack /d $stage /p $msix /o
if ($LASTEXITCODE) {throw 'MakeAppx failed'}
& "$sdk\signtool.exe" sign /fd SHA256 /s My /sha1 $id $msix
if ($LASTEXITCODE) {throw 'Signing failed.'}
Add-AppxPackage -Path $msix
Get-AppxPackage -Name $name | Select-Object Name,Version,Status
