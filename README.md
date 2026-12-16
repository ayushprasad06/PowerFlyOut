# PowerFlyOut

PowerFlyOut is a free, open-source power menu for Windows 11. Press **Alt + Q**
by default or choose **Show Power Menu** from the system tray. Open **Settings**
from the tray to customize the shortcut and menu.

**PowerFlyOut v1.0.0 is in preparation.** No public release is available yet.
See the [changelog](CHANGELOG.md) for what’s planned.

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
