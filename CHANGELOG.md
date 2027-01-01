# Changelog

All notable changes to BIOScope are documented in this file.

## [0.3.2] - 2027-01-01

### Added
- Unit tests covering OEM BIOS skin detection, Firmware Health Audit grading, demo snapshot contract, boot-next ID validation, Host/Origin validation, and PIN verification.
- `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, and GitHub issue/PR templates.

### Changed
- Redesigned the web interface with a neutral Graphite surface palette, IBM Plex Sans/Mono typography, uniform 16px/1.5px stroke icons, strict 4px spacing grid, `@starting-style` modal transitions, tactile `:active` button feedback, and `prefers-reduced-motion` support.
- Refreshed `assets/demo.gif` to match the redesigned interface and tightened `README.md` prose.

### Security
- Enforced strict `Host` and `Origin` validation on `/api/*` and `/ws/telemetry` to prevent Cross-Site WebSocket Hijacking (CSWSH) and DNS rebinding.
- Switched `--pin` verification to constant-time byte comparison.

## [0.3.1] - 2026-12-31

### Changed
- Focused releases exclusively on Windows 10/11 (`bioscope-windows-x86_64.exe`).
- Replaced the static GitHub Pages demo with an embedded animated walkthrough (`assets/demo.gif`) in `README.md`.

### Fixed
- Resolved Windows Rust type inference error in `src/collector.rs` CI builds.

## [0.3.0] - 2026-12-31

### Added
- Auto-Match OEM BIOS skins: automatically detects the host motherboard vendor and model (`MSI Click BIOS 5`, `ASUS UEFI`, `Gigabyte / AORUS`, `ASRock`, `Lenovo ThinkPad`, `Dell / Alienware`, `HP Computer Setup`) with an `F7` manual picker.
- Dual-Boot "Boot Next" (`bcdedit /set {fwbootmgr} bootsequence`) one-time UEFI boot override.
- Second Screen LAN Telemetry HUD (`--lan`, `--pin`, `/api/qr.svg`).
- Headless CLI scanner (`bioscope scan --json`, `bioscope scan --markdown`).
- Shareable 1200x630 Spec Card PNG/SVG export and LibreHardwareMonitor/OpenHardwareMonitor WMI sensor probing.

## [0.2.0] - 2026-12-31

### Added
- Firmware Health Audit (`A+` to `D`), interactive Board Explorer SVG schematic, draggable Q-Fan PWM curve editor, SMBIOS Raw Hex viewer, Snapshot Diff, and double-confirmed Restart to UEFI.

## [0.1.0] - 2026-12-31

### Added
- Initial single-binary Rust server with embedded browser BIOS/UEFI viewer and live `sysinfo` telemetry WebSocket.
