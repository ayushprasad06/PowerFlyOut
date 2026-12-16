# PowerFlyOut

PowerFlyOut is a free, open-source power menu for Windows 11. Press **Alt + Q**
by default or choose **Show Power Menu** from the system tray. Open **Settings**
from the tray to customize the shortcut and menu.

**In development** · Version 0.1.0 · No public release yet

The current x64 test packages target Windows 10 22H2 and Windows 11.
See the [clean VM checklist](msix/TESTING.md) for compatibility checks.

## Features

- Shut down, restart, sleep, hibernate, lock or sign out using the keyboard or mouse.
- Choose which actions appear, their order and the default selection.
- Enable shutdown and restart confirmations independently.
- Customize the Windows 11-inspired appearance, theme, transparency and placement.
- Configure launch at sign-in and use Win + C or the Copilot key on supported installations.

## Development

Use Windows 11 with Node.js and npm, stable Rust (MSVC), the Visual Studio
C++ build tools, Windows SDK and WebView2. See the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
npm ci
npm run tauri dev
```

The UI uses React, TypeScript, Tailwind CSS, Vite and Lucide. The Rust backend
uses Tauri 2 and Windows APIs. Running the desktop app can register a global
shortcut and enable startup on first use. Power actions affect the real session.

For a local build without launching, run `npm run build` followed by
`cargo build --release --locked --features tauri/custom-protocol --manifest-path src-tauri/Cargo.toml`.
See [release preparation](RELEASING.md) and [corresponding source](SOURCE.md)
before distributing binaries.

## Code walkthrough

1. Start in [lib.rs](src-tauri/src/lib.rs). Initial launches and arguments
   forwarded by the single-instance plugin share the same routing logic.
   The tray keeps the app available after both windows close.
2. [App.tsx](src/App.tsx) selects the flyout or lazy-loads Settings by
   window label. [Settings](src/windows/Settings.tsx) queues preference
   writes. [settings.rs](src-tauri/src/settings.rs) maps those preferences
   to existing JSON keys and preserves unknown fields.
3. Follow a shortcut from [shortcuts.rs](src-tauri/src/shortcuts.rs) into
   [windows.rs](src-tauri/src/windows.rs). Rust controls window reuse,
   placement and focus. [Flyout.tsx](src/windows/Flyout.tsx) renders a
   snapshot and returns its revision with each action request.
4. Trace the checks in `activate_action` and [actions.rs](src-tauri/src/actions.rs)
   before the native calls. Stale revisions, previews and duplicate requests
   must never execute a power action.

## Community

[Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) ·
[Security reporting](SECURITY.md) · [Changelog](CHANGELOG.md)

PowerFlyOut has no advertising, analytics or subscriptions. Donations are
voluntary. See the [privacy policy](PRIVACY.md).

## License

Copyright (C) 2026 Ayush Prasad. PowerFlyOut is licensed under the
[GNU General Public License version 3 only](LICENSE) (`GPL-3.0-only`).
It comes without warranty to the extent permitted by law.

[Copyright](COPYRIGHT.md) · [Third-party notices](THIRD_PARTY_NOTICES.txt) ·
[Trademarks](TRADEMARKS.md)
