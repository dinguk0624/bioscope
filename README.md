<div align="center">

<img src="assets/banner.svg" alt="BIOScope — Your motherboard firmware. Reimagined in the browser." width="100%">

<br><br>

**A single-binary Rust hardware scanner and browser-based BIOS / UEFI inspector for Windows 10 & 11.**  
Inspect real SMBIOS tables, UEFI boot order, firmware security, motherboard topology, and live thermal telemetry—without rebooting into BIOS.

<br>

[![Try Live Web Demo](https://img.shields.io/badge/Try%20Live%20Web%20Demo-Open%20in%20Browser-0A84FF?style=for-the-badge)](https://dinguk0624.github.io/bioscope/)
[![Download for Windows](https://img.shields.io/badge/Download%20for%20Windows-bioscope.exe-18181B?style=for-the-badge)](https://github.com/dinguk0624/bioscope/releases/latest)

<p>
  <a href="https://dinguk0624.github.io/bioscope/">Live Demo</a> ·
  <a href="https://github.com/dinguk0624/bioscope/releases">Windows Downloads</a> ·
  <a href="#quick-start-windows">Quick Start</a> ·
  <a href="#architecture">Architecture</a>
</p>

</div>

---

## Live Web Demo

Try **BIOScope** instantly in your browser without downloading anything:

**→ https://dinguk0624.github.io/bioscope/**

The hosted web demo runs automatically in **Demo Profile** mode so you can explore the Apple Dark / Light / Classic BIOS themes, Board Explorer, Q-Fan Curve Editor, SMBIOS Hex Viewer, Spec Card export, and Snapshot Diff before running `bioscope.exe` on your Windows PC.

---

## Why BIOScope?

Checking your BIOS version, verifying Secure Boot or TPM 2.0 for Windows 11 & anti-cheat, inspecting populated RAM DIMM slots, or comparing firmware changes before and after a BIOS update normally requires rebooting into cryptic menus.

**BIOScope** scans your live **Windows 10 / 11** PC from a single standalone Rust executable (`bioscope.exe`) and presents your firmware in a calm, precision-crafted browser interface inspired by macOS System Settings—with an optional **Classic 1998 BIOS** skin when you want pure nostalgia.

---

## Capabilities

| Module | What It Scans & Does on Windows |
| :--- | :--- |
| **Auto-Match OEM BIOS** | Automatically scans your motherboard manufacturer & model (e.g. **MSI PRO H610M-E DDR4** → **MSI Click BIOS 5**, **ASUS** → **ASUS UEFI**, **Gigabyte/AORUS**, **ASRock**, **ThinkPad**, **Dell**, **HP**) and adapts the interface automatically—plus manual `F7` picker. |
| **System & BIOS** | Reads live SMBIOS Type 0–17 tables via Windows `GetSystemFirmwareTable`: BIOS vendor, version, release date, UEFI/Legacy mode, motherboard model, CPU socket, and every populated or empty RAM DIMM slot. |
| **Health Audit** | Computes an automated **A+ to D** firmware readiness score across UEFI architecture, Windows 11 & Anti-Cheat readiness (Secure Boot + TPM 2.0), CPU virtualization (`SVM`/`VT-x`), RAM dual-channel/XMP speed, and BIOS age. |
| **Board Explorer** | Interactive hardware schematic highlighting your CPU socket, DIMM banks, M.2 NVMe drives, PCIe x16 GPU (`Win32_VideoController`), Rear I/O network/audio adapters, and SPI BIOS chip. |
| **Thermal & Fans** | Streams 1 Hz telemetry over WebSocket (`sysinfo` + automatic Windows **LibreHardwareMonitor / OpenHardwareMonitor** WMI sensor detection) with a draggable 4-node **Q-Fan PWM curve** editor. |
| **SMBIOS & Raw Hex** | Filterable SMBIOS table browser with an interactive **Offset \| Hex \| ASCII** binary structure viewer and one-click Hex copy. |
| **Snapshot Diff** | Export a `.json` snapshot before a BIOS update, then compare Before vs. After side-by-side to verify every firmware, RAM, and security change. |
| **Dual-Boot "Boot Next"** | Set a one-time UEFI next boot target (`bcdedit /set {fwbootmgr} bootsequence`) straight from Windows to jump into Linux/USB on your next restart without touching default boot order. |
| **Second Screen LAN HUD** | Start with `bioscope.exe --lan` (and optional `--pin 1234`), scan the generated QR code from your phone or tablet, and use it as a full-screen 1 Hz hardware telemetry HUD while gaming. |
| **CLI Scan & Spec Card** | Run `bioscope.exe scan --json` or `bioscope.exe scan --markdown` from PowerShell, or click **Spec Card** in the UI to export a 1200×630 Apple-style PNG/SVG hardware card. |
| **Safe Sandbox + UEFI Reboot** | Experiment with BIOS toggles (XMP/EXPO, Resizable BAR, Boot Priority) with zero NVRAM risk—or trigger a double-confirmed Windows restart straight into physical UEFI (`shutdown /r /fw /t 5`). |

---

## Auto-Matched OEM BIOS Skins

When `bioscope.exe` scans your Windows PC, it reads your real SMBIOS motherboard vendor & model and automatically switches to the matching BIOS interface (press **`F7`** anytime to override or try other boards in Demo Mode):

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
| `F7` | Switch appearance (`Apple Dark` → `Apple Light` → `Classic BIOS`) |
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
