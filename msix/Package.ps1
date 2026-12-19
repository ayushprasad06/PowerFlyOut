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
$packageXml = ([xml](Get-Content $manifest -Raw)).Package
$identity = $packageXml.Identity
$app = $packageXml.Applications.Application
if (@($app).Count -ne 1 -or $app.Id -cne 'App' -or $app.Executable -cne 'PowerFlyOut.exe' -or
    $app.VisualElements.AppListEntry -eq 'none') {
    throw 'Store and Start need one visible PowerFlyOut application with ID App.'
}
$protocol = $app.Extensions.Extension | Where-Object Category -eq 'windows.protocol'
$provider = $app.Extensions.Extension | Where-Object Category -eq 'windows.appExtension'
if ($protocol.Executable -cne 'PowerFlyOutKey.exe' -or $protocol.Protocol.Name -cne 'powerflyout' -or
    $provider.AppExtension.Name -cne 'com.microsoft.windows.copilotkeyprovider') {
    throw 'Check the Copilot provider and powerflyout protocol handler.'
}
$startup = $app.Extensions.Extension | Where-Object Category -eq 'windows.startupTask'
if ($startup.StartupTask.TaskId -cne 'PowerFlyOutStartup' -or $startup.Parameters -cne '--startup') {
    throw 'The Settings application must own the silent startup task.'
}
$subject = 'CN=8EFDE5AB-ABD4-4BC3-844A-2A17D5B49731'
if ($identity.Name -cne 'AyushPrasad.PowerFlyOut' -or $identity.Publisher -cne $subject) {
    throw 'Unexpected Microsoft Store identity.'
}
$version = [version]$identity.Version
if ($version.Major -lt 1 -or $version.Revision -ne 0) { throw 'Invalid Store version.' }
if ((Get-Item $exe).VersionInfo.ProductVersion -ne $version.ToString(3)) {
    throw 'Rebuild the release executable to match the MSIX version.'
}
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
New-Item -ItemType Directory -Path "$stage\Images","$stage\Public","$stage\legal" -Force | Out-Null
Copy-Item $exe "$stage\PowerFlyOut.exe"
Copy-Item $manifest $stage
# Build only for MSIX. The standalone executable retains its existing launch behavior.
& rustc --edition=2024 --target x86_64-pc-windows-msvc -C opt-level=s -C panic=abort -C strip=symbols `
    "$PSScriptRoot\key.rs" -o "$stage\PowerFlyOutKey.exe"
if ($LASTEXITCODE) { throw 'Key handler build failed.' }
foreach ($file in $legal) {
    Copy-Item -LiteralPath (Join-Path $root $file) -Destination "$stage\legal"
}
# Keep the Copilot extension's declared public folder in the package.
Set-Content "$stage\Public\provider.txt" 'PowerFlyOut' -Encoding Ascii
Add-Type -AssemblyName System.Drawing
$image = [Drawing.Image]::FromFile((Join-Path $root 'src-tauri\icons\128x128@2x.png'))
try {
    $sizes = @{Square44x44Logo=44;Square150x150Logo=150;StoreLogo=50}
    foreach ($item in $sizes.GetEnumerator()) {
        $bitmap = [Drawing.Bitmap]::new($image,$item.Value,$item.Value)
        try { $bitmap.Save("$stage\Images\$($item.Key).png",[Drawing.Imaging.ImageFormat]::Png) }
        finally { $bitmap.Dispose() }
    }
    $splash = [Drawing.Bitmap]::new(620,300)
    try {
        $graphics = [Drawing.Graphics]::FromImage($splash)
        try { $graphics.DrawImage($image,235,75,150,150) }
        finally { $graphics.Dispose() }
        $splash.Save("$stage\Images\SplashScreen.png",[Drawing.Imaging.ImageFormat]::Png)
    } finally { $splash.Dispose() }
} finally { $image.Dispose() }

# Keep the resource index in this single MSIX, including all logo scales.
$config = "$stage.priconfig.xml"
& "$sdk\makepri.exe" createconfig /cf $config /dq en-US /o
if ($LASTEXITCODE) { throw 'MakePri configuration failed.' }
$xml = [xml](Get-Content $config -Raw)
foreach ($split in $xml.SelectNodes('//packaging')) {
    [void]$split.ParentNode.RemoveChild($split)
}
$xml.Save($config)
& "$sdk\makepri.exe" new /pr $stage /cf $config /mn "$stage\AppxManifest.xml" /of "$stage\resources.pri" /o
if ($LASTEXITCODE) { throw 'MakePri indexing failed.' }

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
