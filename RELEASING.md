# Preparing a Windows release

Before making the repository public, enable GitHub private vulnerability
reporting and test the link in SECURITY.md. Check the reporting options in
CODE_OF_CONDUCT.md. Direct reports to admins require an eligible public
organization repository. On personal repositories use GitHub Support for
platform abuse. Never request sensitive details in issues.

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
   checks. Build the intended installers from the same checkout. The local
   MSIX demo script signs and installs the app. Use isolated staging for
   verification and keep private keys outside the archive.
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
   legal/LICENSE, COPYRIGHT.md, THIRD_PARTY_NOTICES.txt, PRIVACY.md and
   SOURCE.md together in the legal folder. Verify About works offline.
5. When authorized to release, attach the matching source archive alongside
   each binary on the same GitHub release with equivalent free access.
   Verify the download links and keep source available while providing
   binaries. Mirror the source or provide clear matching source directions
   on any other distribution channel. See [GPLv3 section 6](LICENSE).
