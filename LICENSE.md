# Licences / الرخص

This repository combines three programs, each under its own licence.
يجمع هذا المستودع ثلاثة برامج، ولكل منها رخصته.

| Folder | Program | Licence |
|---|---|---|
| `consolemode/` and the released `ConsoleMode.exe` | Console Mode 2.0 Beta 4 by lippdev, with the Arabic changes in this repository | GNU AGPL-3.0: [consolemode/LICENSE](consolemode/LICENSE). Third-party notices: [consolemode/THIRD_PARTY_NOTICES.md](consolemode/THIRD_PARTY_NOTICES.md) |
| `zed-patches/` | Changes to GPUI from Zed (revision 917559da) | Apache-2.0, as GPUI |
| `joychromium/` and the released `app.asar` | JoyChromium 0.1.6 by lippdev, with the Arabic changes in this repository | MIT: [joychromium/LICENSE](joychromium/LICENSE) |
| `padswitch/` and the released `PadSwitch` folder | PadSwitch | MIT: [padswitch/LICENSE](padswitch/LICENSE). Notices: [padswitch/THIRD-PARTY-NOTICES.md](padswitch/THIRD-PARTY-NOTICES.md) |
| `install.ps1`, `uninstall.ps1`, `build-*.ps1`, `settings/` | Installer and build scripts | MIT |

The complete source of the released Console Mode build is in `consolemode/` and `zed-patches/`, as the AGPL-3.0 requires.
The installer downloads the official Console Mode and JoyChromium installers from their GitHub releases. Their own licences ship with them.
