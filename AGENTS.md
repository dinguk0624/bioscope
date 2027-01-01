# BIOScope Agent Guidelines

Single-binary Rust Windows 10/11 BIOS/UEFI and hardware inspector with an embedded browser UI.

## Scope and Invariants

- Target platform: Windows 10/11 only for releases. Never add Linux release binaries or re-introduce a static GitHub Pages live web demo.
- Language: all UI strings, code comments, and `README.md` must be in English.
- Safety: BIOS/UEFI inspection is read-only by default. Host power actions (`POST /api/reboot-uefi`, `POST /api/boot-next`) must remain double-confirmed and no-op in `--demo` mode.
- UI design system: follow the `unslop` skill (4px spacing grid, neutral graphite surfaces, 16px/1.5px stroke icons, sentence-case labels, transform/opacity transitions only) while preserving OEM BIOS skin auto-matching (`msi`, `asus`, `gigabyte`, `asrock`, `thinkpad`, `dell`, `hp`, `apple-dark`, `apple-light`, `classic`).

## Engineering Principles (Karpathy + Matt Pocock)

1. **Think before coding:** state assumptions explicitly, surface tradeoffs, and ask when ambiguity carries real risk.
2. **Simplicity first:** write the minimum code that solves the current request. No speculative abstractions or unrequested configurability.
3. **Surgical changes:** touch only files needed for the task, match local style, and clean up only orphans your own edit created.
4. **Goal-driven execution:** verify every change against concrete checks rather than assuming it works.
5. **Test at public seams:** write behavior tests against public functions (`detect_oem_bios_theme`, `build_firmware_audit`, `build_demo_snapshot`, `format_snapshot_markdown`, `trigger_boot_next`) using independent expected literals. Do not mock internals or write tautological assertions.

## Verification

Run before committing:

```bash
cargo test
cargo clippy --all-targets -- -W clippy::all
node --check web/app.js
```

When UI files (`web/index.html`, `web/styles.css`, `web/app.js`) change, re-record `assets/demo.gif` so the README preview stays current.
