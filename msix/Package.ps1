# SPDX-FileCopyrightText: 2026 Ayush Prasad
# SPDX-License-Identifier: GPL-3.0-only

# Package a fresh release build. Neither mode installs the app or changes trust.
param(
    [Parameter(Mandatory)]
    [ValidateSet('Local', 'Store')]
    [string]$Mode,
    [string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$release = Join-Path $root 'src-tauri\target\release'
$exe = Join-Path $release 'powerflyout.exe'
$manifest = Join-Path $PSScriptRoot 'AppxManifest.xml'
$identity = ([xml](Get-Content $manifest -Raw)).Package.Identity
$subject = 'CN=8EFDE5AB-ABD4-4BC3-844A-2A17D5B49731'
if ($identity.Name -cne 'AyushPrasad.PowerFlyOut' -or $identity.Publisher -cne $subject) {
    throw 'Unexpected Microsoft Store identity.'
}
$version = [version]$identity.Version
if ($version.Major -lt 1 -or $version.Revision -ne 0) { throw 'Invalid Store version.' }
$sdk = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin\10.0.26100.0\x64'
$reader = [IO.BinaryReader]::new([IO.File]::OpenRead($exe))
try {
    $reader.BaseStream.Position = 60
    $reader.BaseStream.Position = $reader.ReadInt32() + 4
    if ($reader.ReadUInt16() -ne 0x8664) { throw 'Build the x64 executable first.' }
} finally { $reader.Dispose() }

$stage = Join-Path $release "msix-stage\$([guid]::NewGuid())"
$legal = @(
    'LICENSE',
    'COPYRIGHT.md',
    'THIRD_PARTY_NOTICES.txt',
    'SOURCE.md',
    'TRADEMARKS.md',
    'PRIVACY.md'
)
New-Item -ItemType Directory -Path "$stage\Assets","$stage\Public","$stage\legal" -Force | Out-Null
Copy-Item $exe,$manifest $stage
foreach ($file in $legal) {
    Copy-Item -LiteralPath (Join-Path $root $file) -Destination "$stage\legal"
}
# Keep the Copilot extension's declared public folder in the package.
Set-Content "$stage\Public\provider.txt" 'PowerFlyOut' -Encoding Ascii
Add-Type -AssemblyName System.Drawing
$image = [Drawing.Image]::FromFile((Join-Path $root 'src-tauri\icons\128x128@2x.png'))
try {
    $sizes = @{Small=44;Large=150;StoreLogo=50}
    foreach ($item in $sizes.GetEnumerator()) {
        $bitmap = [Drawing.Bitmap]::new($image,$item.Value,$item.Value)
        try { $bitmap.Save("$stage\Assets\$($item.Key).png",[Drawing.Imaging.ImageFormat]::Png) }
        finally { $bitmap.Dispose() }
    }
} finally { $image.Dispose() }

if (!$OutputDirectory) { $OutputDirectory = Join-Path "$release\bundle" $Mode.ToLowerInvariant() }
$testing = $OutputDirectory
$output = if ($Mode -eq 'Local') { "$testing\MSIX" } else { $OutputDirectory }
New-Item -ItemType Directory -Path $output -Force | Out-Null
$package = "PowerFlyOut_$($version)_x64_$Mode.msix"
$msix = Join-Path $output $package
& "$sdk\makeappx.exe" pack /d $stage /p $msix /o
if ($LASTEXITCODE) { throw 'MakeAppx failed.' }
if ($Mode -eq 'Store') {
    Write-Output "Unsigned Store package: $msix"
    return
}

# Restrict reuse to our dedicated local certificate. Never export a private key.
$label = 'PowerFlyOut Local Testing'
$cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
    Where-Object {
        $_.FriendlyName -ceq $label -and $_.Subject -ceq $subject -and
        $_.Issuer -ceq $subject -and $_.HasPrivateKey -and
        $_.NotBefore -le (Get-Date) -and $_.NotAfter -gt (Get-Date)
    } | Sort-Object NotAfter -Descending | Select-Object -First 1
if (!$cert) {
    $cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject $subject -FriendlyName $label `
        -CertStoreLocation Cert:\CurrentUser\My -KeyExportPolicy NonExportable `
        -KeyAlgorithm RSA -KeyLength 2048 -HashAlgorithm SHA256
}
if ($cert.Subject -cne $subject) { throw 'Certificate publisher mismatch.' }
& "$sdk\signtool.exe" sign /fd SHA256 /s My /sha1 $cert.Thumbprint $msix
if ($LASTEXITCODE) { throw 'Signing failed.' }
$public = 'PowerFlyOut-LocalTesting.cer'
Export-Certificate -Cert $cert -FilePath "$output\$public" -Type CERT -Force | Out-Null

$standalone = Join-Path $testing 'Standalone'
New-Item -ItemType Directory -Path "$standalone\legal" -Force | Out-Null
Copy-Item "$stage\powerflyout.exe" "$standalone\PowerFlyOut.exe" -Force
Copy-Item "$stage\legal\*" "$standalone\legal" -Force
$files = @('Standalone\PowerFlyOut.exe', "MSIX\$package", "MSIX\$public")
$files += $legal | ForEach-Object { "Standalone\legal\$_" }
$files | ForEach-Object {
    $hash = (Get-FileHash -LiteralPath (Join-Path $testing $_) -Algorithm SHA256).Hash
    "$hash  $_"
} | Set-Content "$testing\SHA256SUMS.txt" -Encoding Ascii
Write-Output "Local test files: $testing"
