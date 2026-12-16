# PowerFlyOut private VM testing

Use clean x64 Windows 10 22H2 (19045) and Windows 11 snapshots. Test the
standalone and MSIX variants in separate snapshots. Both share a single-instance
identifier and can register startup and a global shortcut. Do not install over
a Store copy.

For the upcoming v1.0.0 release, expect application version `1.0.0` and MSIX
version `1.0.0.0`. Earlier private builds of app version `0.1.0` used the same
MSIX version, so check the app version in Settings as well.

## Before launching

1. Verify SHA256SUMS.txt against a trusted copy from the build machine. Record
   the OS build and whether Microsoft Edge WebView2 Evergreen is present.
   If missing, install it from Microsoft in the VM before testing the UI.
2. For standalone tests run Standalone\PowerFlyOut.exe. Keep legal alongside it.
3. For MSIX tests verify the CER hash independently. In an elevated PowerShell
   session in the VM only, from this folder, run

   ```powershell
   Import-Certificate -FilePath .\MSIX\PowerFlyOut-LocalTesting.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
   ```

   In a normal PowerShell session for the test user run

   ```powershell
   $msix = (Get-Item .\MSIX\*_Local.msix).FullName
   if ((Get-AuthenticodeSignature $msix).Status -ne 'Valid') { throw 'Check signature and trust' }
   Add-AppxPackage -Path $msix
   Get-AppxPackage AyushPrasad.PowerFlyOut | Select-Object Name, Publisher, Version, PackageFamilyName, Status
   Get-StartApps | Where-Object AppID -Like 'AyushPrasad.PowerFlyOut_remt1w4ar1fj8!*'
   ```

   Expect version `1.0.0.0`, publisher CN=8EFDE5AB-ABD4-4BC3-844A-2A17D5B49731, family
   AyushPrasad.PowerFlyOut_remt1w4ar1fj8 and the !App and !Settings entries.
   This certificate establishes local test trust only. Never import it into
   Trusted Root. Revert the VM snapshot when finished.

## Exercise activation without executing power actions

- Launch PowerFlyOut and dismiss the flyout with Escape. Open PowerFlyOut
  Settings separately. For standalone use --settings. Try each first after
  quitting from the tray and again with the other window open. Expect one
  powerflyout process and one tray icon.
- In both variants, open Settings → About and verify `Version 1.0.0`.
  Check the shortcut, theme, About links and saved preferences. Test startup
  enabled and disabled at the next manual VM sign-in. Enabled startup should
  create the tray icon without opening either window.
- In the packaged VM open powerflyout://flyout/ via Run, dismiss with Escape,
  then open powerflyout://release/ and verify the flyout stays closed.
- On supported Windows 11 builds, open Windows Settings from Shortcuts and
  select PowerFlyOut in the Copilot key picker. Return and verify Configured
  and Active. Test Win + C with no dedicated key. Where available, also test
  tap, hold and release on the physical key. Launch the menu first, dismiss it,
  then open PowerFlyOut Settings. Repeat Win + C with Settings focused, behind
  another app, minimized and closed. Each tap should open the menu without
  minimizing or restoring Settings. Dismiss the menu between taps. Repeat
  after exiting via the tray and launching Settings first.
  Switch to Search and verify
  Not configured on return. On Windows 10 verify Not supported and test
  the custom shortcut.

Never select an action in the power menu during these checks. Report missing
runtime DLLs, OS-specific behavior and activation differences with the OS build.
The legal folder contains LICENSE, THIRD_PARTY_NOTICES.txt and SOURCE.md.
These private builds have no published source tag.
