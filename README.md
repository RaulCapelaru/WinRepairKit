<p align="center"><img src="assets/icon.png" width="96" alt="WinRepairKit icon"></p>

# WinRepairKit

English | [Română](README.ro.md)

[![Downloads](https://img.shields.io/github/downloads/RaulCapelaru/WinRepairKit/total?style=for-the-badge&label=Downloads&color=34d399)](../../releases/latest) [![Release](https://img.shields.io/github/v/release/RaulCapelaru/WinRepairKit?style=for-the-badge&color=2dd4bf)](../../releases/latest) [![Stars](https://img.shields.io/github/stars/RaulCapelaru/WinRepairKit?style=for-the-badge&color=f59e0b)](../../stargazers) [![License](https://img.shields.io/github/license/RaulCapelaru/WinRepairKit?style=for-the-badge&color=8aa097)](LICENSE) [![Ko-fi](https://img.shields.io/badge/Ko--fi-Support-ff5e5b?style=for-the-badge&logo=ko-fi&logoColor=white)](https://ko-fi.com/raulcapelaru)

Free, open-source repair toolkit for **Windows 10 / 11**, written in Rust. One small `.exe`, no installer, no telemetry.

<p align="center"><img src="assets/screenshot.png" alt="WinRepairKit screenshot" width="820"></p>

## Features
- **Quick scan**: DISM CheckHealth and ScanHealth, changes nothing
- **Full repair**: DISM RestoreHealth, then SFC /scannow
- **Repair + cleanup**: adds component store cleanup and a read-only disk check
- **Windows Update reset**: stops update services, renames `SoftwareDistribution` and `catroot2`, restarts services
- **Network reset**: flush DNS, Winsock reset, IP stack reset
- Live console and real progress bar, restore point before repairs, logs saved to `Desktop\WinRepairKit_Logs`
- English and Romanian, auto-detected (switch in the sidebar)

## Download
Get `WinRepairKit.exe` from the [latest release](../../releases/latest). The exe asks for Administrator rights when it starts.

Windows SmartScreen may warn about an unsigned app: click **More info**, then **Run anyway**. You can verify the download against `SHA256SUMS.txt` from the release:

```
certutil -hashfile WinRepairKit.exe SHA256
```

## Command line
`WinRepairKit-cli.exe` has the same actions in a console menu, and can run unattended:

```
WinRepairKit-cli.exe --quick | --full | --full-plus | --wu | --net   [--lang ro]
```

## What it runs
Only built-in Windows tools, and nothing is installed:

| Action | Commands |
| --- | --- |
| Quick scan | `DISM /Online /Cleanup-Image /CheckHealth`, `/ScanHealth` |
| Full repair | `DISM /Online /Cleanup-Image /RestoreHealth`, `sfc /scannow` |
| Repair + cleanup | the above, `DISM /StartComponentCleanup`, `chkdsk /scan` |
| Windows Update reset | `net stop/start wuauserv, cryptSvc, bits, msiserver`, rename two cache folders |
| Network reset | `ipconfig /flushdns`, `netsh winsock reset`, `netsh int ip reset` |

## Build from source
Requires [Rust](https://rustup.rs). On Windows, the Windows SDK is needed only to embed the exe icon.

```
cargo build --release
```

- GUI: `target\release\winrepairkit.exe`
- CLI: `target\release\winrepairkit-cli.exe`

## Troubleshooting
- **DISM error 0x800f081f**: source files not found. Connect to the internet, or mount a Windows ISO and run
  `DISM /Online /Cleanup-Image /RestoreHealth /Source:WIM:D:\sources\install.wim:1 /LimitAccess`
- **SFC "could not fix some files"**: run Full repair again, then read `SFC_details_*.txt` in the log folder
- **Progress looks stuck at 20% or 62%**: normal for DISM, wait
- **Restore point skipped**: Windows allows one per 24 hours, the repair continues anyway

## Support
WinRepairKit is free. If it saved you time, you can [support it on Ko-fi](https://ko-fi.com/raulcapelaru).

## License
MIT, see [LICENSE](LICENSE).


Built together with [Claude](https://claude.ai).
