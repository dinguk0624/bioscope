# Contributing to BIOScope

Thanks for your interest in contributing to BIOScope. This project is a single-binary Rust hardware scanner and browser-based BIOS/UEFI inspector for Windows 10 and 11.

## Prerequisites

- [Rust](https://rustup.rs/) (stable toolchain)
- Node.js (optional, used only for `node --check web/app.js`)
- Windows 10 or 11 (`x86_64`) for live SMBIOS, WMI, and `bcdedit` testing

## Local Development

```powershell
git clone https://github.com/dinguk0624/bioscope.git
cd bioscope

# Run against your real Windows machine (use Administrator PowerShell for full SMBIOS/UEFI access)
cargo run

# Or run with realistic sample hardware data
cargo run -- --demo
```

The Rust server embeds `web/index.html`, `web/styles.css`, and `web/app.js` at compile time via `include_str!`. Restart `cargo run` after editing frontend files.

## Verification Before Opening a PR

Run all checks locally and make sure they pass with zero warnings:

```bash
cargo test
cargo clippy --all-targets -- -W clippy::all
node --check web/app.js
```

## Guidelines

- **Target platform:** Releases target Windows 10/11 only. Keep host inspection read-only by default and preserve double confirmation plus `--demo` safety guards on `/api/reboot-uefi` and `/api/boot-next`.
- **Language:** Keep all UI labels, code comments, and documentation in English.
- **UI & Styling:** Follow the neutral Graphite surface system in `web/styles.css` (4px spacing grid, 16px/1.5px stroke icons, sentence-case labels, transform/opacity transitions, `prefers-reduced-motion` support) while keeping OEM BIOS skins distinct.
- **Tests:** Add unit tests at public boundaries (for example, `detect_oem_bios_theme`, `build_firmware_audit`, or request origin/PIN validation) rather than testing private internals.
- **Keep diffs focused:** Avoid unrelated formatting or refactors in the same pull request.

## Adding an OEM Motherboard BIOS Skin

1. Add vendor/model matching rules in `detect_oem_bios_theme` in `src/collector.rs`.
2. Add a unit test case for the new board in `src/collector.rs`.
3. Define the theme tokens under `html[data-theme="<id>"]` in `web/styles.css` and register the label in `web/app.js`.

## Reporting Bugs or Requesting Features

Use the issue templates under `.github/ISSUE_TEMPLATE/` and include the output of `bioscope.exe scan` when reporting hardware detection issues.
