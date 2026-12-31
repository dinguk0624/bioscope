<div align="center">

<img src="assets/banner.svg" alt="BIOScope — Your motherboard firmware. Reimagined in the browser." width="100%">

<br><br>

**A single-binary Rust hardware scanner and browser-based BIOS / UEFI inspector.**  
Inspect real SMBIOS tables, UEFI boot order, firmware security, motherboard topology, and live thermal telemetry—without rebooting into BIOS.

<p>
  <a href="https://github.com/dinguk0624/bioscope/releases">Downloads</a> ·
  <a href="https://dinguk0624.github.io/bioscope/">Live Web Demo</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#architecture">Architecture</a>
</p>

</div>

---

## Why BIOScope?

Checking your BIOS version, verifying Secure Boot or TPM 2.0 for Windows 11, inspecting populated RAM DIMM slots, or comparing firmware changes before and after a BIOS update normally requires rebooting and navigating cryptic menus.

**BIOScope** scans your live Windows (or Linux) machine directly from a single standalone Rust executable (`bioscope.exe`) and presents your firmware in a calm, precision-crafted browser interface inspired by macOS System Settings—with an optional **Classic 1998 BIOS** skin when you want pure nostalgia.

---

## Capabilities

| Module | What It Scans & Does |
| :--- | :--- |
| **System & BIOS** | Reads live SMBIOS Type 0–17 tables via Windows `GetSystemFirmwareTable` (or Linux DMI): BIOS vendor, version, release date, UEFI/Legacy mode, motherboard model, CPU socket, and every populated or empty RAM DIMM slot. |
| **Health Audit** | Computes an automated **A+ to D** firmware readiness score across UEFI architecture, Windows 11 & Anti-Cheat readiness (Secure Boot + TPM 2.0), CPU virtualization (`SVM`/`VT-x`), RAM dual-channel/XMP speed, and BIOS age. |
| **Board Explorer** | Interactive hardware schematic highlighting your CPU socket, DIMM banks, M.2 NVMe drives, PCIe x16 GPU, Rear I/O network/audio adapters, and SPI BIOS chip from live host scans. |
| **Thermal & Fans** | Streams 1 Hz telemetry over WebSocket (`sysinfo` + automatic Windows **LibreHardwareMonitor / OpenHardwareMonitor** WMI sensor detection) with a draggable 4-node **Q-Fan PWM curve** editor. |
| **SMBIOS & Raw Hex** | Filterable SMBIOS/DMI table browser with an interactive **Offset \| Hex \| ASCII** binary structure viewer and one-click Hex copy. |
| **Snapshot Diff** | Export a `.json` snapshot before a BIOS update, then compare Before vs. After side-by-side to verify every firmware, RAM, and security change. |
| **Safe Sandbox + UEFI Reboot** | Experiment with BIOS toggles (XMP/EXPO, Resizable BAR, Boot Priority) with zero NVRAM risk—or trigger a double-confirmed Windows restart straight into physical UEFI (`shutdown /r /fw /t 5`). |

---

## Quick Start

### 1. Run on Windows (Recommended: Administrator Terminal)

Download `bioscope-windows-x86_64.exe` from **Releases** (or build from source) and run:

```powershell
.\bioscope.exe
```

BIOScope scans your hardware in milliseconds, starts a local server on `http://127.0.0.1:8080`, and opens your default browser automatically.

### 2. Build From Source (Windows / Linux)

```bash
git clone https://github.com/dinguk0624/bioscope.git
cd bioscope
cargo run --release
```

### 3. Run with Docker

```bash
docker run --rm -p 8080:8080 ghcr.io/dinguk0624/bioscope:latest
```

Or build and start locally with Docker Compose:

```bash
docker compose up --build
```

### CLI Flags

```text
bioscope [OPTIONS]

  -p, --port <PORT>   Local HTTP server port [default: 8080]
      --host <HOST>   Bind address [default: 127.0.0.1]
      --demo          Launch with sample hardware data instead of scanning the host
      --no-open       Start server without opening a browser tab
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
Windows / Linux Host                             Browser (Zero Build, Embedded in Binary)
┌─────────────────────────────────────────┐      ┌────────────────────────────────────────┐
│ bioscope.exe (Single Rust Binary)       │      │ Apple Dark / Light / Classic BIOS UI   │
│  • smbios-lib  → Raw SMBIOS & Hex       │ HTTP │  • System & BIOS   • Health Audit      │
│  • CIM / WMI   → GPU, Disk, NIC, Audio  │◄────►│  • Board Explorer  • Q-Fan Curve       │
│  • bcdedit/TPM → UEFI Boot & Security   │  WS  │  • SMBIOS Hex Dump • Snapshot Diff     │
│  • LHM / sysinfo → Live 1 Hz Telemetry  │      │  • Standalone GitHub Pages Demo Mode   │
└─────────────────────────────────────────┘      └────────────────────────────────────────┘
```

---

## License

MIT © [dinguk0624](https://github.com/dinguk0624)
