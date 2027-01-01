<div align="center">

<img src="assets/banner.svg" alt="BIOScope — Your motherboard firmware. Reimagined in the browser." width="100%">

<br><br>

**A single-binary Rust hardware scanner and browser-based BIOS/UEFI inspector for Windows 10 and 11.**  
Read real SMBIOS tables, UEFI boot order, firmware security status, motherboard topology, and live thermal telemetry without rebooting into BIOS.

<br>

[![Download for Windows](https://img.shields.io/badge/Download%20for%20Windows-bioscope.exe-0A84FF?style=for-the-badge)](https://github.com/dinguk0624/bioscope/releases/latest)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-18181B?style=for-the-badge)](https://www.rust-lang.org/)

<p>
  <a href="#demo">Demo</a> ·
  <a href="https://github.com/dinguk0624/bioscope/releases">Windows Downloads</a> ·
  <a href="#quick-start-windows">Quick Start</a> ·
  <a href="#architecture">Architecture</a>
</p>

</div>

---

## Demo

<div align="center">
  <img src="assets/demo.gif" alt="BIOScope walkthrough: Auto-Match MSI/ASUS OEM BIOS, Health Audit, Board Explorer, Q-Fan Curve, SMBIOS Hex Dump, and Spec Card" width="100%">
</div>

*Recorded from BIOScope: startup splash, System & BIOS, auto-matched **MSI PRO H610M-E DDR4 (MSI Click BIOS 5)**, Health Audit (`A+`), Board Explorer, Q-Fan PWM curve, SMBIOS raw hex, and Spec Card export.*

---

## Why BIOScope?

Checking your BIOS version, confirming Secure Boot or TPM 2.0 for Windows 11 and anti-cheat, seeing which RAM DIMM slots are populated, or comparing firmware settings before and after an update usually means rebooting into BIOS menus.

**BIOScope** scans a running **Windows 10/11** PC from a single Rust executable (`bioscope.exe`) and opens the results in your browser. It matches the interface to your motherboard vendor automatically, with an optional **Classic 1998 BIOS** skin if you prefer the old blue screen.

---

## Capabilities

| Module | What it scans and does on Windows |
| :--- | :--- |
| **Auto-Match OEM BIOS** | Reads your motherboard vendor and model (for example, **MSI PRO H610M-E DDR4** → **MSI Click BIOS 5**, **ASUS** → **ASUS UEFI**, **Gigabyte/AORUS**, **ASRock**, **ThinkPad**, **Dell**, **HP**) and switches the interface to match. Press `F7` to pick any skin manually. |
| **System & BIOS** | Reads live SMBIOS Type 0–17 tables via Windows `GetSystemFirmwareTable`: BIOS vendor, version, release date, UEFI/Legacy mode, motherboard model, CPU socket, and every populated or empty RAM DIMM slot. |
| **Health Audit** | Scores your firmware from **A+ to D** across UEFI boot mode, Windows 11 and anti-cheat readiness (Secure Boot + TPM 2.0), CPU virtualization (`SVM`/`VT-x`), dual-channel/XMP RAM speed, and BIOS age. |
| **Board Explorer** | Interactive motherboard schematic showing your CPU socket, DIMM banks, M.2 NVMe drives, PCIe x16 GPU (`Win32_VideoController`), Rear I/O network/audio adapters, and SPI BIOS chip. |
| **Thermal & Fans** | Streams 1 Hz telemetry over WebSocket (`sysinfo` plus automatic Windows **LibreHardwareMonitor / OpenHardwareMonitor** WMI sensor detection) alongside a draggable 4-node **Q-Fan PWM curve** editor. |
| **SMBIOS & Raw Hex** | Filterable SMBIOS table browser with an **Offset \| Hex \| ASCII** binary viewer and one-click hex copy. |
| **Snapshot Diff** | Export a `.json` snapshot before a BIOS update, then diff Before vs. After side by side to see every firmware, RAM, and security change. |
| **Dual-Boot "Boot Next"** | Sets a one-time UEFI next boot target (`bcdedit /set {fwbootmgr} bootsequence`) from Windows so you can boot into Linux or USB on the next restart without changing your default boot order. |
| **Second Screen LAN HUD** | Start with `bioscope.exe --lan` (and optional `--pin 1234`), scan the QR code from a phone or tablet, and use it as a full-screen 1 Hz telemetry HUD while gaming. |
| **CLI Scan & Spec Card** | Run `bioscope.exe scan --json` or `bioscope.exe scan --markdown` in PowerShell, or click **Spec Card** in the UI to export a 1200×630 PNG/SVG hardware card. |
| **Safe Sandbox + UEFI Reboot** | Test BIOS toggles (XMP/EXPO, Resizable BAR, Boot Priority) without touching NVRAM, or run a double-confirmed Windows restart directly into physical UEFI (`shutdown /r /fw /t 5`). |

---

## Auto-Matched OEM BIOS Skins

When `bioscope.exe` scans your Windows PC, it reads the SMBIOS motherboard vendor and model and switches to the matching BIOS skin. Press **`F7`** at any time to override it or preview other boards in Demo Mode:

| Detected Motherboard / Vendor | Automatic BIOS Skin |
| :--- | :--- |
| **MSI** (`Micro-Star`, `PRO H610M-E DDR4`, `MS-7xxx`, `MAG/MPG/MEG`, `Tomahawk`, `Mortar`) | **MSI Click BIOS 5** |
| **ASUS** (`ASUSTeK`, `ROG`, `TUF`, `Prime`, `ProArt`) | **ASUS UEFI BIOS Utility** |
| **Gigabyte** (`Gigabyte`, `AORUS`) | **Gigabyte / AORUS UEFI** |
| **ASRock** (`ASRock`, `Taichi`, `Steel Legend`) | **ASRock UEFI Utility** |
| **Lenovo** (`ThinkPad`, `ThinkCentre`, `Legion`) | **Lenovo / ThinkPad UEFI** |
| **Dell** (`Dell`, `Alienware`, `XPS`, `OptiPlex`, `Latitude`) | **Dell / Alienware UEFI** |
| **HP** (`HP`, `Hewlett-Packard`, `OMEN`, `EliteBook`, `ProBook`) | **HP Computer Setup** |
| **Other / Manual Override** | **Apple Dark**, **Apple Light**, or **Classic 1998 BIOS** |

---

## Quick Start (Windows)

> **Platform Support:** Windows 10 & Windows 11 (`x86_64`). Run from an **Administrator** PowerShell terminal for full SMBIOS, UEFI boot order, Secure Boot, TPM 2.0, and `Boot Next` access.

### 1. Download `bioscope.exe` (Recommended)

Download `bioscope-windows-x86_64.exe` from [**GitHub Releases**](https://github.com/dinguk0624/bioscope/releases/latest) and run:

```powershell
.\bioscope-windows-x86_64.exe
```

BIOScope scans your Windows PC in milliseconds, starts a local server on `http://127.0.0.1:8080`, and opens your default browser automatically.

### 2. Build From Source on Windows

```powershell
git clone https://github.com/dinguk0624/bioscope.git
cd bioscope
cargo run --release
```

### 3. Run Demo / Container with Docker

```powershell
docker run --rm -p 8080:8080 ghcr.io/dinguk0624/bioscope:latest
```

### CLI Commands & Flags

```text
bioscope.exe [OPTIONS] [COMMAND]

Commands:
  scan                Scan BIOS/UEFI & hardware from PowerShell (--json, --markdown)

Options:
  -p, --port <PORT>   Local HTTP server port [default: 8080]
      --host <HOST>   Bind address [default: 127.0.0.1]
      --lan           Expose on local Wi-Fi/LAN for Phone/Tablet Second Screen QR & HUD
      --pin <PIN>     Optional access PIN to protect API/WebSocket in --lan mode
      --demo          Launch with sample hardware data instead of scanning the host
      --no-open       Start server without opening a browser tab
```

```powershell
# Phone/Tablet Second Screen HUD over Wi-Fi with PIN protection
.\bioscope.exe --lan --pin 1234

# Headless PowerShell scan for scripts or Discord/GitHub Markdown
.\bioscope.exe scan --markdown
.\bioscope.exe scan --json
```

---

## Keyboard Shortcuts

| Key | Action |
| :--- | :--- |
| `←` `→` `↑` `↓` | Navigate sections and rows |
| `Enter` / `+` `-` | Open option picker, cycle value, or reorder UEFI boot entries |
| `F1` | Keyboard shortcuts |
| `F6` | Toggle startup chime & subtle click audio |
| `F7` | Open Motherboard BIOS Appearance picker (Auto-Match OEM, Apple Dark/Light, Classic) |
| `F8` | Toggle retro CRT scanline overlay |
| `F9` / `F10` | Load defaults / Save sandbox changes & replay startup |

---

## Architecture

```text
Windows 10 / 11 Host                             Browser (Zero Build, Embedded in .exe)
┌─────────────────────────────────────────┐      ┌────────────────────────────────────────┐
│ bioscope.exe (Single Rust Binary)       │      │ Apple Dark / Light / Classic BIOS UI   │
│  • GetSystemFirmwareTable → SMBIOS/Hex  │ HTTP │  • System & BIOS   • Health Audit      │
│  • CIM / WMI → GPU, Disk, NIC, Audio    │◄────►│  • Board Explorer  • Q-Fan Curve       │
│  • bcdedit / TPM / Secure Boot          │  WS  │  • SMBIOS Hex Dump • Snapshot Diff     │
│  • LibreHardwareMonitor → Live Sensors  │      │  • Second Screen HUD & Spec Card PNG   │
└─────────────────────────────────────────┘      └────────────────────────────────────────┘
```

---

## License

MIT © [dinguk0624](https://github.com/dinguk0624)
