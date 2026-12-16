# Changelog

Notable changes follow [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
The project uses [Semantic Versioning](https://semver.org/) for release versions.

## [Unreleased]

The first public release is planned for **v1.0.0**.

### Added

- Windows 11 power flyout with global shortcut, system tray and Copilot key support.
- Shutdown, restart, sleep, hibernation, lock and sign-out actions, with availability
  checks for sleep and hibernation.
- Independent shutdown and restart confirmations.
- Saved preferences for startup, shortcuts, action order, visibility, themes,
  transparency, menu size, position, animations and the accent indicator.
- GitHub issue forms for bug reports, feature requests and feedback.
- GPL v3 licensing, local legal documents in About and distribution notices.

### Fixed

- In the MSIX build, Win + C and the Copilot key now open the power menu
  without minimizing or restoring an open PowerFlyOut Settings window.
