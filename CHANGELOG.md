# Changelog

## v2.0.0
- Rewritten in Rust: native GUI (egui, Emerald theme) and a console version
- Renamed from Reparare-Windows-2025 to WinRepairKit; English and Romanian
- Actions: quick scan, full repair, repair + cleanup, Windows Update reset, network reset
- Real progress parsed from DISM and SFC, live console, Stop button
- Restore point before repairs, logs and SFC details saved to `Desktop\WinRepairKit_Logs`
- Release builds and SHA256 checksums produced by GitHub Actions

## v1.x
- Original `ReparaWindows.bat` (DISM + SFC). Kept in the git history only.
