# Contributing to PowerFlyOut

Bug reports, design feedback, documentation and code contributions are welcome.
Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Before you start

Search [existing issues](https://github.com/ayushprasad06/PowerFlyOut/issues).
Use the [issue forms](https://github.com/ayushprasad06/PowerFlyOut/issues/new/choose)
for bugs, feature requests or feedback. Include the Windows and app versions,
reproduction steps and expected and actual results. Remove personal details
from screenshots and logs. Use [private vulnerability reporting](SECURITY.md)
for security concerns.

## Pull requests

1. Discuss significant changes in an issue first. Fork the repository and
   create a focused branch from the latest default branch.
2. Follow the [build instructions](README.md#development). Match existing
   conventions and preserve upstream notices. Include tests or describe how
   you checked the change. Avoid triggering real power actions in tests.
3. Run `npm run build` and `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib`
   on Windows. Explain any checks you could not run.
4. Open a pull request against the default branch. Link related issues,
   describe user-visible changes and add screenshots for UI changes.

## Licensing

You retain copyright in your contributions. By submitting original work for
inclusion you license it under [GNU GPL v3 only](LICENSE) (GPL-3.0-only),
unless a file has its own applicable terms, such as the Contributor Covenant.
No assignment or contributor license agreement is required. Only submit
material you have the right to share. Identify third-party sources, confirm
GPL-3.0-only compatibility and include required notices. Use your own name
and year on new original files and keep existing credits intact.
