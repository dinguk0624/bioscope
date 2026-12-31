# BIOScope

**Scan and inspect your real Windows BIOS/UEFI, SMBIOS Hex tables, motherboard hardware topology, firmware health score, UEFI boot order, and live telemetry inside an interactive browser BIOS/UEFI interface.**

BIOScope compiles into a **single standalone Rust binary** (`bioscope.exe` on Windows) with the entire web UI embedded inside—no Node.js, no Electron, no external runtime required.

---

## Features

- **Real Deep Host Hardware Scan** — Actively scans your Windows (or Linux) machine at startup and on demand (`Re-Scan Host`):
  - **SMBIOS / DMI Tables + Raw Hex & ASCII Dump** (`GetSystemFirmwareTable` on Windows, `/sys/firmware/dmi/tables` on Linux).
  - **PCIe / Platform Hardware Topology** — Scans GPUs (`Win32_VideoController`), physical disks (`Win32_DiskDrive`), network adapters (`Win32_NetworkAdapter`), audio codecs (`Win32_SoundDevice`), and Linux PCI/NIC interfaces.
  - **Windows UEFI & Security Detection** — Queries real Secure Boot status (`Confirm-SecureBootUEFI`), TPM 2.0 (`Get-Tpm`), CPU virtualization (`SVM`/`VT-x`), and UEFI Boot Order (`bcdedit /enum firmware`).
- **Firmware & Gaming Readiness Audit (`Audit` Tab)** — Computes an automated `A+` to `D` score checking Windows 11 / Anti-Cheat readiness (Secure Boot + TPM 2.0), WSL2/Docker virtualization, memory XMP/EXPO dual-channel topology, and BIOS firmware age.
- **Interactive "Board Explorer" Motherboard Map (`Board Map` Tab)** — Clickable ATX motherboard SVG diagram showing live CPU socket, populated/empty DIMM slots, M.2 NVMe ports, PCIe x16 GPU, Rear I/O, and SPI BIOS Flash chip.
- **Interactive Q-Fan Curve Editor (`Monitor` Tab)** — Drag 4 PWM control nodes (`°C` vs `% Duty`) or switch presets (`Silent`, `Standard`, `Turbo`, `Full Speed`) alongside a live temperature trend chart and voltage rail monitor.
- **LibreHardwareMonitor / OpenHardwareMonitor WMI Sensor Support** — Automatically polls `root\LibreHardwareMonitor` (or `root\OpenHardwareMonitor`) on Windows for real temperatures, fan RPMs, and voltages (`VCore`, `DRAM`, `+3.3V`, `+5V`, `+12V`), with graceful fallback.
- **5 OEM BIOS/UEFI Skins (`F7`) + Retro CRT Mode (`F8`)** — Cycle between **Classic AMI/Award BIOS**, **Modern UEFI**, **ASUS ROG**, **MSI Click BIOS**, and **ThinkPad/Phoenix**, plus toggleable retro **CRT Scanlines**.
- **Web Audio PC Speaker (`F6`)** — Authentic zero-asset POST *BEEP* buzzer and retro menu clicks synthesized with Web Audio API (with instant mute toggle).
- **BIOS Snapshot Diff (`Snapshot Diff` Tab) + Safe Restart to Real UEFI** — Compare before/after `.json` BIOS snapshots side-by-side after a firmware update, and optionally schedule a double-confirmed Windows reboot straight into real physical UEFI (`shutdown /r /fw /t 5`).
- **Zero-Backend GitHub Pages Demo** — The `web/` folder automatically switches to a realistic Demo profile when hosted statically without the local Rust agent.

---

## Quick Start

### Run from Source (Windows / Linux)

```bash
cargo run --release
```

On Windows, run from an **Administrator** terminal for full SMBIOS, UEFI boot order, Secure Boot, and TPM scanning:

```powershell
.\bioscope.exe
```

### CLI Options

```text
bioscope [OPTIONS]

Options:
  -p, --port <PORT>   Port to bind the local HTTP server to [default: 8080]
      --host <HOST>   Host interface to bind to [default: 127.0.0.1]
      --demo          Run with realistic demo hardware/BIOS data instead of scanning the host
      --no-open       Do not automatically open the browser on startup
  -h, --help          Print help
  -V, --version       Print version
```

---

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `←` / `→` | Switch BIOS tabs |
| `↑` / `↓` | Select item |
| `Enter` | Open option picker / execute action |
| `+` / `-` | Cycle setting value or reorder UEFI boot priority |
| `F1` | General Help dialog |
| `F6` | Toggle PC Speaker POST & Menu audio |
| `F7` | Cycle 5 OEM Skins (`Classic`, `UEFI`, `ROG`, `MSI`, `ThinkPad`) |
| `F8` | Toggle Retro CRT Scanlines |
| `F9` | Load Optimized Defaults (Sandbox) |
| `F10` | Save Changes & Simulate Reboot |
| `Esc` | Close active modal |

---

## License

MIT
