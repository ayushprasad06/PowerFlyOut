<a id="top"></a>
<div align="center">
  <img src="src-tauri/icons/128x128.png" width="110" alt="PowerFlyOut logo">
  <h1>PowerFlyOut</h1>
  <h3>Turn your Copilot key into a power menu.</h3>
  <p>Shut down, restart, sleep, hibernate, lock or sign out without leaving the keyboard.<br>
  No Copilot key? Press <kbd>Alt</kbd> + <kbd>Q</kbd> on Windows 10 or 11.</p>

  <p>
    <a href="#installation"><img src="https://img.shields.io/badge/Windows-10%20%26%2011%20%C2%B7%20x64-0078D4?style=flat-square" alt="Windows 10 and 11 x64"></a>
    <a href="https://github.com/ayushprasad06/PowerFlyOut/releases/latest"><img src="https://img.shields.io/github/v/release/ayushprasad06/PowerFlyOut?style=flat-square&amp;label=Latest%20release&amp;color=006D77" alt="Latest GitHub release"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0--only-6741B7?style=flat-square" alt="GPL-3.0-only"></a>
  </p>

  <a href="https://apps.microsoft.com/detail/9MT65GVFD44Q"><img src="https://get.microsoft.com/images/en-us%20dark.svg" height="44" alt="Get it from Microsoft Store"></a>&nbsp;
  <a href="https://github.com/ayushprasad06/PowerFlyOut/releases"><img src="docs/media/releases.svg" height="44" alt="GitHub Releases"></a>
  <p><a href="https://powerflyout.app/"><strong>Visit powerflyout.app</strong></a> &nbsp; · &nbsp; <a href="https://github.com/ayushprasad06/PowerFlyOut/releases/latest/download/PowerFlyOut-Installer.exe">Download the Windows installer</a></p>

  <p><a href="#demo"><b>Watch demo</b></a> · <a href="#features">Features</a> · <a href="#installation">Install</a> · <a href="#shortcuts">Shortcuts</a> · <a href="#workflow">How it works</a> · <a href="#security">Security</a> · <a href="#support">Support</a></p>
</div>

![PowerFlyOut with Sleep selected between Restart and Hibernate](docs/media/screenshots/menu.png)

## Why PowerFlyOut?

I had a Copilot key I rarely pressed and a power menu I opened every day. I wanted to put one within reach of the other. That idea became PowerFlyOut.

If you usually put your PC to sleep, make **Sleep** the default. Open the menu and press **Enter**. If you share a desk, put **Lock** first instead.

| ⌨️ Keyboard first | 🪶 Small download | 🎨 Personal by design | 🔒 Private |
| :---: | :---: | :---: | :---: |
| Copilot key, Win + C or your own shortcut | Under 3 MB for the x64 MSIX | Five positions, six actions, three themes | Local settings, no account or telemetry |

<a id="demo"></a>
## 🎬 PowerFlyOut in action

<div align="center">
  <a href="https://github.com/ayushprasad06/PowerFlyOut/raw/refs/heads/main/docs/media/demo.mp4"><img src="docs/media/preview.webp" width="864" alt="Animated excerpts from the desktop demo showing the menu at the center and edges of the screen"></a>
  <p><a href="https://github.com/ayushprasad06/PowerFlyOut/raw/refs/heads/main/docs/media/demo.mp4"><strong>▶ Open the full demo</strong></a> &nbsp; · &nbsp; 56 seconds &nbsp; · &nbsp; 720p MP4 &nbsp; · &nbsp; 1.49 MB</p>
</div>

### Five places to put your power menu

Keep it centered for keyboard navigation, tuck it above the taskbar or use a vertical layout along either side. Select any screenshot to see it at full resolution.

<p align="center">
  <a href="docs/media/center.png"><img src="docs/media/center.png" width="74%" alt="Horizontal menu centered on the desktop"></a><br>
  <strong>Center</strong>
</p>

| Top | Bottom |
| :---: | :---: |
| [![Menu at the top](docs/media/top.png)](docs/media/top.png) | [![Menu above the taskbar](docs/media/bottom.png)](docs/media/bottom.png) |
| **Left** | **Right** |
| [![Vertical menu on the left](docs/media/left.png)](docs/media/left.png) | [![Vertical menu on the right](docs/media/right.png)](docs/media/right.png) |

<a id="features"></a>
## ✨ Make it yours

| **01 &nbsp; Choose how it opens** | **02 &nbsp; Put your favorite actions first** |
| :--- | :--- |
| [![Shortcuts settings](docs/media/screenshots/shortcuts.png)](docs/media/screenshots/shortcuts.png) | [![Power Menu settings](docs/media/screenshots/power-menu.png)](docs/media/screenshots/power-menu.png) |
| Use the Copilot key, Win + C, a preset or a shortcut you record. Prefer the mouse? Open the menu from the tray. | Drag actions into order, hide unused buttons and choose the default selection. Adjust menu size and position independently. |
| **03 &nbsp; Match your desktop** | **04 &nbsp; Add a second check** |
| [![Appearance settings](docs/media/screenshots/appearance.png)](docs/media/screenshots/appearance.png) | [![General settings](docs/media/screenshots/general.png)](docs/media/screenshots/general.png) |
| Match Windows or choose Light or Dark. Tune transparency and acrylic blur. Toggle animations, labels and the accent indicator. | Ask before shutting down, restarting or both. Preview changes safely and choose whether to launch at sign-in. |
| **05 &nbsp; Choose speed or lower memory use** | **06 &nbsp; See what you’re running** |
| [![Performance settings](docs/media/screenshots/performance.png)](docs/media/screenshots/performance.png) | [![About and project links](docs/media/screenshots/about.png)](docs/media/screenshots/about.png) |
| Load the menu on demand or keep it in memory for faster access with **Extra Responsiveness**. | Check your installed version, explore the source, read the privacy policy or report an issue directly from About. |

> [!NOTE]
> **Icon packs · Coming soon**
> New icon styles for the power menu are in development. The current release uses the built-in icons.

<a id="installation"></a>
## 📥 Installation

**Supported PCs** &nbsp; Windows 10 22H2 or Windows 11 · x64 · Microsoft Edge WebView2 Runtime

**[Install PowerFlyOut from Microsoft Store](https://apps.microsoft.com/detail/9MT65GVFD44Q)** for automatic updates and native Copilot key support on compatible Windows 11 PCs.

Prefer a direct download? [Download PowerFlyOut-Installer.exe](https://github.com/ayushprasad06/PowerFlyOut/releases/latest/download/PowerFlyOut-Installer.exe) from GitHub. This Microsoft-signed web installer needs an internet connection and installs the latest version available from the Store.

[Official website](https://powerflyout.app/) · [Release notes](https://github.com/ayushprasad06/PowerFlyOut/releases/latest) · [Verify the installer](#security) · [Build from source](#development)

<a id="shortcuts"></a>
## ⌨️ Getting started

Select **Open** in Microsoft Store or launch **PowerFlyOut** from Start to open Settings. Press <kbd>Alt</kbd> + <kbd>Q</kbd> to show the power menu and <kbd>Esc</kbd> to dismiss it. Choose **Shortcuts** in Settings to change the key combination.

| Your setup | Available shortcuts |
| --- | --- |
| **Windows 10 22H2** | Alt + Q or any supported custom combination. |
| **Windows 11 without a Copilot key** | Alt + Q, a custom shortcut or Win + C on supported builds. |
| **Windows 11 with a Copilot key** | After Windows setup, use the Copilot key, Win + C or both. Your app shortcut remains available. |

<details>
<summary><b>Set up the Copilot key and Win + C on Windows 11</b></summary>

1. In **Settings → Shortcuts**, select **Open Windows Settings**.
2. Choose **Open an app**, then **PowerFlyOut**.
3. Return to Shortcuts and check for **Configured**. Try **Win + C** or tap your Copilot key.

If the Windows picker is unavailable, use the custom shortcut below.

If Settings shows an older version after installing the MSIX, quit any standalone copy from the tray and turn off its launch at startup first. Open **PowerFlyOut** from Start and check the version again. Both builds share a single running instance, so an older copy can receive launches intended for the installed app.

</details>

<details>
<summary><b>Record a shortcut on Windows 10 or 11</b></summary>

1. Under **Custom shortcut**, open the **Keyboard shortcut** dropdown.
2. Choose a preset such as **Alt + P**, or select **Custom**.
3. Press your combination and select **Save**. If another application already owns it, choose a different combination.

</details>

| Move between actions | Activate selection | Dismiss menu | Open with mouse |
| :---: | :---: | :---: | :---: |
| <kbd>←</kbd> <kbd>↑</kbd> <kbd>↓</kbd> <kbd>→</kbd> | <kbd>Enter</kbd> | <kbd>Esc</kbd> | Tray → Show Power Menu |

> [!TIP]
> Use **Preview Menu** in Settings to try a layout safely. The live menu performs real system actions. Sleep and Hibernate depend on your hardware and Windows power settings.

<a id="performance"></a>
## ⚡ Performance

| | Standard | Extra Responsiveness |
| --- | --- | --- |
| Menu lifecycle | Created on demand | Kept loaded between uses |
| While idle | Releases menu resources | Uses more background memory |
| Best for | Occasional use | Frequent opening with less startup delay |

In an idle test, PowerFlyOut’s main process used **about 5 MB** of private working memory. WebView2 processes use additional RAM, so total memory use is higher and varies by system.

### What Extra Responsiveness changes

The setting controls the lifetime of the **menu window**. The tray and global shortcut stay available in both modes.

| | When you press the shortcut | When you dismiss the menu |
| --- | --- | --- |
| **Off** | Tauri creates the flyout window and loads its WebView. | The app destroys that window and releases its resources. |
| **On** | Tauri reuses a window it prepared in advance. | The app hides the window so the next press can reuse it. |

Switching it on prepares the menu immediately. Switching it off releases a hidden menu without interrupting one you’re using. If the preference cannot be saved, PowerFlyOut restores the previous mode.

[Explore the window lifecycle](src-tauri/src/windows.rs)

<a id="workflow"></a>
## 🔄 How PowerFlyOut works

A single desktop process handles launches, tray commands and shortcuts. The menu and Settings use separate windows, so opening the menu leaves your settings page in place.

### Native Copilot key integration

On supported Windows 11 builds, **Windows itself routes the key press**. The packaged app registers as a Copilot key provider. You decide whether to assign it in Windows Settings.

1. **Register.** The [MSIX manifest](msix/AppxManifest.xml) declares the `com.microsoft.windows.copilotkeyprovider` extension and the `powerflyout` protocol.
2. **Activate.** Start and Microsoft Store open Settings through the single **PowerFlyOut** entry. Windows sends key presses to a [protocol handler](msix/key.rs) that requests the power menu on a tap or the start of a hold. The handler ignores key releases. The single-instance handler forwards the request if PowerFlyOut is already running.
3. **Keep Settings separate.** Both windows share a process. A distinct [AppUserModelID for Settings](src-tauri/src/copilot.rs) keeps Windows from toggling the Settings window when you want the menu.

The [custom shortcut](src-tauri/src/shortcuts.rs) takes a separate path through Tauri’s global shortcut plugin. That’s why **Alt + Q** works on Windows 10 and 11 without a Copilot key or the Windows 11 picker.

### Acrylic blur and transparency

**Blur** softens the desktop behind the menu. **Transparency** controls how much of it shows through. PowerFlyOut handles them separately so labels and icons remain sharp.

- **Windows backdrop.** The Rust backend checks [Windows appearance settings](src-tauri/src/appearance.rs) and uses `window-vibrancy` to apply native acrylic when available. Energy Saver or disabled Windows transparency effects can turn it off.
- **Menu tint.** The [surface calculation](src/settings/preferences.ts) adjusts only the light or dark [background fill](src/windows/flyout.css). At a slider value of 50%, the tint is 55% opaque with acrylic and 82.5% opaque without it. The stronger fallback keeps text readable over a detailed desktop.
- **High contrast.** The menu switches to a fully opaque background.

### Application workflow

```mermaid
flowchart TD
  classDef entry fill:#103d85,color:#fff,stroke:#62baff
  classDef action fill:#104944,color:#fff,stroke:#53d6bf
  classDef decision fill:#43316d,color:#fff,stroke:#c2acff
  Start([Launch]) --> Instance{Already running?}
  Instance -->|Yes| Route[Forward request to existing instance]
  Instance -->|No| Init[Load local preferences and register shortcuts]
  Init --> Setup[Initialize tray and flyout manager]
  Setup -->|Extra Responsiveness on| Warm[Prepare hidden menu]
  Warm --> Route
  Setup -->|Standard| Route
  Route --> Target{Launch target}
  Target -->|Startup| Idle
  Target -->|Settings| Settings
  Target -->|Menu| Open
  Idle[Wait in system tray] --> Input{User input}
  Input -->|Settings| Settings[Open Settings]
  Input -->|Shortcut, Copilot key or tray| Open{Menu loaded?}
  Input -->|Exit| Exit([Quit])
  Settings -->|Change preferences| Save[Save locally and apply changes]
  Save --> Settings
  Settings -->|Preview| Preview[Show menu with actions disabled]
  Preview --> Settings
  Settings -->|Close| Idle
  Open -->|No| Load[Create WebView]
  Load --> Show
  Open -->|Yes| Show[Show configured menu]
  Show -->|Dismiss| Close
  Show -->|Choose action| Check{Shutdown or restart with confirmation enabled?}
  Check -->|Yes| Confirm{Confirm?}
  Confirm -->|Cancel| Close
  Confirm -->|Yes| Native
  Check -->|No| Native[Request action through Windows APIs]
  Native -->|Error| Error[Show error]
  Error --> Show
  Native -->|Session continues| Close{Extra Responsiveness?}
  Close -->|On| Hide[Hide and retain menu]
  Close -->|Off| Free[Release menu resources]
  Hide --> Idle
  Free --> Idle
  class Start,Idle,Show,Exit entry
  class Init,Setup,Settings,Save,Preview,Native action
  class Target,Instance,Input,Open,Check,Confirm,Close decision
```

[Startup and routing](src-tauri/src/lib.rs) · [Window management](src-tauri/src/windows.rs) · [Power actions](src-tauri/src/actions.rs)

## 🧰 Technology stack

| Layer | Built with | Role |
| --- | --- | --- |
| Desktop | ![Tauri](https://img.shields.io/badge/Tauri_2-17253C?logo=tauri) ![Rust](https://img.shields.io/badge/Rust-17253C?logo=rust) | Single-instance routing, tray, preferences and shortcuts |
| Interface | ![React](https://img.shields.io/badge/React_19-17253C?logo=react) ![TypeScript](https://img.shields.io/badge/TypeScript-17253C?logo=typescript) | Settings, previews and keyboard navigation |
| Design | ![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-17253C?logo=tailwindcss) ![Lucide](https://img.shields.io/badge/Lucide-17253C?logo=lucide) | Themes, transitions, indicators and icons |
| Windows | WebView2 · Win32 APIs | Render the interface and request power or session actions |
| Build & distribution | Vite · Cargo · MSIX | Bundle the frontend, compile Rust and package for Windows |

<a id="security"></a>
## 🛡️ Privacy and security

- **Local preferences.** Your shortcut, menu layout and confirmation choices stay on your PC.
- **No account, ads or telemetry.** PowerFlyOut does not send a history of your power actions.
- **Private reporting.** Follow the [security policy](SECURITY.md) to report a vulnerability privately. Keep sensitive details out of public issues.

[Read the privacy policy](PRIVACY.md) · [Review the Windows integration](src-tauri/src/actions.rs)

### Verify a release with SHA-256

Find the installer checksum in the [GitHub release](https://github.com/ayushprasad06/PowerFlyOut/releases) you downloaded it from. Open PowerShell in your download folder and run the following command.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath ".\PowerFlyOut-Installer.exe"
```

Compare all 64 characters. If the checksum is missing or differs, pause before opening the file. A matching hash verifies integrity against the published value. It does not establish publisher identity.

[Corresponding source](SOURCE.md)

<a id="development"></a>
## 🛠️ Development

<details>
<summary><strong>Build from source on Windows 11</strong></summary>

Install Node.js with npm, stable Rust (MSVC), Visual Studio C++ Build Tools, the Windows SDK and WebView2. See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

Running the app can register a global shortcut and enable launch at sign-in. Save your work before testing live power actions.

```powershell
git clone https://github.com/ayushprasad06/PowerFlyOut.git
cd PowerFlyOut
npm ci
npm run tauri dev
```

To build without launching, replace the last command with `npm run build` followed by `cargo build --release --locked --features tauri/custom-protocol --manifest-path src-tauri/Cargo.toml`.

</details>

<details>
<summary><strong>Package the Windows x64 build</strong></summary>

Build the release executable above and install Windows SDK 10.0.26100.0. From the repository root, run one of these PowerShell commands.

```powershell
# Create an unsigned MSIX for Store submission
.\msix\Package.ps1 -Mode Store

# Create a signed test MSIX and standalone build
.\msix\Package.ps1 -Mode Local
```

Packages go to `src-tauri/target/release/bundle/store` or `src-tauri/target/release/bundle/local`. Use `-OutputDirectory` to choose a different destination. Local mode creates or reuses a self-signed certificate in the current user's certificate store and exports its public certificate for testing. Neither command installs the app or changes certificate trust.

</details>

## 🤝 Contributing and community

| I want to… | Start here |
| --- | --- |
| Report a problem | [File a bug](https://github.com/ayushprasad06/PowerFlyOut/issues/new?template=01-bug.yml) with your app version, Windows build and steps to reproduce |
| Suggest an improvement | [Request a feature](https://github.com/ayushprasad06/PowerFlyOut/issues/new?template=02-feature.yml) or [share feedback](https://github.com/ayushprasad06/PowerFlyOut/issues/new?template=03-feedback.yml) |
| Contribute code | [Contributing guide](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) |
| Follow development | [Changelog](CHANGELOG.md) · [Releases](https://github.com/ayushprasad06/PowerFlyOut/releases) |

<a id="support"></a>
<div align="center">
  <h2>Support PowerFlyOut</h2>
  <p>PowerFlyOut is free and open source. If it earns a spot on your keyboard,<br>consider starring the project or supporting its development.</p>
  <table>
    <tr>
      <td align="center" width="50%">
        <a href="https://buymeacoffee.com/ayushprasad"><img src="docs/media/coffee.svg" width="226" alt="Buy Me a Coffee"></a><br>
        <strong>International payments</strong><br>
        <sub>Credit or debit card, where supported</sub>
      </td>
      <td align="center" width="50%">
        <a href="https://buymeatea.in/ayushprasad"><img src="docs/media/tea.svg" width="226" alt="Buy Me a Tea"></a><br>
        <strong>India · UPI</strong><br>
        <sub>Google Pay · PhonePe · Paytm</sub>
      </td>
    </tr>
  </table>
  <p><sub>Donations are optional. Every feature is available to everyone.</sub></p>
  <br>
  <img src="src-tauri/icons/128x128.png" width="54" alt="">
  <p>Created, designed and developed by <strong>Ayush Prasad</strong><br>
  <a href="https://github.com/ayushprasad06">GitHub</a> &nbsp; · &nbsp; <a href="https://www.linkedin.com/in/ayushprasad2006/">LinkedIn</a> &nbsp; · &nbsp; <a href="https://powerflyout.app/">powerflyout.app</a></p>
</div>

## License and attribution

**Copyright © 2026 Ayush Prasad.** PowerFlyOut is free software licensed under the [GNU General Public License version 3 only](LICENSE) (`GPL-3.0-only`). It comes without warranty to the extent permitted by law.

Please preserve the applicable notices and clearly identify modified builds. The PowerFlyOut name and logo identify the official project. The [branding policy](TRADEMARKS.md) does not limit your rights under the GPL.

[Copyright](COPYRIGHT.md) · [Third-party notices](THIRD_PARTY_NOTICES.txt) · [Source availability](SOURCE.md) · [Back to top ↑](#top)
