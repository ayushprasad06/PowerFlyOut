# Preparing a Windows release

Before making the repository public, enable GitHub private vulnerability
reporting and test the link in SECURITY.md. Check the reporting options in
CODE_OF_CONDUCT.md. Direct reports to admins require an eligible public
organization repository. On personal repositories use GitHub Support for
platform abuse. Never request sensitive details in issues.

## Windows x64 packaging

Store product [9MT65GVFD44Q](https://apps.microsoft.com/detail/9MT65GVFD44Q)
uses AyushPrasad.PowerFlyOut, publisher CN=8EFDE5AB-ABD4-4BC3-844A-2A17D5B49731
and display name Ayush Prasad. The family AyushPrasad.PowerFlyOut_remt1w4ar1fj8
has application IDs App and Settings. Only App registers the startup task,
powerflyout protocol and Copilot provider. Both entries share the executable.

For the upcoming `v1.0.0` release, verify that npm, Cargo, Tauri and the
application entries in both lockfiles specify `1.0.0`. The corresponding
MSIX identity version in `msix/AppxManifest.xml` is `1.0.0.0`. Increase
subsequent Store package versions monotonically with the fourth field at zero.

Build once on an x64 Windows host with SDK 10.0.26100.0, from the repository
root. Both packaging modes copy the existing release executable. Rebuild it
after any version change, then run both modes against that same fresh build.

```powershell
npm ci
npm run build
cargo build --release --locked --features tauri/custom-protocol --manifest-path src-tauri/Cargo.toml
.\msix\Package.ps1 -Mode Local
.\msix\Package.ps1 -Mode Store
```

Stop at any failed step. Local writes to D:\PowerFlyOut-Testing. It creates
or reuses a local non-exportable signing key in CurrentUser\My and exports
only the public CER. Never submit the local package or share private keys.
Store writes an unsigned package to src-tauri/target/release/bundle/store
without accessing the certificate store. Neither mode changes device trust,
installs an app or uploads files. Follow [VM checks](msix/TESTING.md) and
review the runFullTrust justification and Store certification requirements.
Use separate snapshots for local and Store builds sharing a package family.
The previous package is a separate installation. Do not remove its data.

## Review distribution rights

- Check the actual Windows target and compiler version. The initial notice
  inventory uses x86_64-pc-windows-msvc and Rust 1.100.1. Review changes to
  both lockfiles, generated frontend helpers, icons and native payloads.
  Use `cargo tree --manifest-path src-tauri/Cargo.toml --locked --target x86_64-pc-windows-msvc -e normal,no-proc-macro`
  as a starting point. Check generated code separately. For each distributed
  component, compare its actual license, copyright and NOTICE files with
  THIRD_PARTY_NOTICES.txt. Preserve nested notices and both sides of AND
  expressions. For webview2-rs and alloc-stdlib, consult the upstream commit
  in the crate's .cargo_vcs_info.json when the package omits the license.
- **Open WebView2 review before binary distribution.** The x64 static loader
  from webview2-com-sys 0.39.1 matched the file in Microsoft's
  [WebView2 SDK 1.0.3800.47](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47).
  Its LICENSE.txt and NOTICE.txt are included. Verify the final loader,
  installer, bootstrapper and any runtime redistribution terms separately.
  Resolve corresponding source availability or document an applicable
  exclusion before shipping. No GPL exception has been added. See
  [Microsoft's distribution guidance](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution).
- Check the preferred editable sources for the logo, derived icons and inline
  artwork, and include them and any necessary generation instructions.

## Match the binaries and source

1. Synchronize the npm, Cargo and Tauri versions and lockfiles. Record
   actual release changes in CHANGELOG.md. Check MSIX version mapping
   separately. Use one immutable annotated tag named `vVERSION` per build
   from a clean commit. Never reuse a tag for different binaries.
2. In a clean checkout of that tag, record the commit, target, toolchain
   versions, build flags and commands. Run the README build and contribution
   checks. Build installers from that checkout using the steps above.
   Keep private keys outside the archive.
3. Start with `git archive --format=zip --output=project.zip vVERSION`.
   Unpack it into a clean staging directory. Add exact dependency sources
   and required modifications, build scripts, installation instructions
   and build environment details. Use Cargo vendor with the locked manifest
   and include its source replacement configuration. Collect the locked npm
   source packages, checking integrity against package-lock.json. Obtain
   preferred editable sources separately where packages contain only built
   output. Include MPL-covered source such as option-ext and any other
   required linked or generated code. Exclude credentials and personal data.
4. Verify that the staged source can rebuild the application on a clean
   machine. Package it as `PowerFlyOut-VERSION-source.zip`. List SHA-256
   checksums, the exact commit and the mapping from binaries to source
   in the release notes. Check each installer and portable archive for
   LICENSE, THIRD_PARTY_NOTICES.txt and SOURCE.md in the legal folder.
   Verify About links open the published tag in the browser. Set GITHUB_REF_TYPE
   to tag and GITHUB_REF_NAME to the actual tag for manual release builds.
5. When authorized to release, attach the matching source archive alongside
   each binary on the same GitHub release with equivalent free access.
   Verify the download links and keep source available while providing
   binaries. Mirror the source or provide clear matching source directions
   on any other distribution channel. See [GPLv3 section 6](LICENSE).

## Generate release checksums

After signing and packaging, place only the final public downloads (including
the corresponding source archive) in a clean staging folder. Run this in
PowerShell from that folder before uploading. Keep signing keys outside it.

```powershell
$files = Get-ChildItem -File -Exclude SHA256SUMS.txt | Sort-Object Name
if (-not $files) { throw "No release files found" }
$files | ForEach-Object {
    $digest = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash
    "$digest  $($_.Name)"
} | Set-Content -LiteralPath SHA256SUMS.txt -Encoding utf8
```

Attach `SHA256SUMS.txt` and copy its contents into the release notes. Recompute
after any file changes. Verify each downloaded asset against its published hash.
