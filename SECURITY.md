# Security Policy

## Supported Versions

Security fixes are applied to the latest release on `main`.

| Version | Supported |
| :--- | :--- |
| `0.3.x` | Yes |
| `< 0.3.0` | No |

## Security Model

- BIOScope binds to `127.0.0.1` by default and performs read-only firmware and hardware inspection unless you explicitly trigger a power action.
- API and WebSocket endpoints validate `Host` and `Origin` headers to block cross-site WebSocket hijacking (CSWSH) and DNS rebinding attacks.
- When `--lan` is enabled, use `--pin <PIN>` to require constant-time PIN authentication on API and WebSocket endpoints.
- Host power actions (`POST /api/reboot-uefi` and `POST /api/boot-next`) require explicit confirmation, strict boot entry ID validation, Windows Administrator privileges, and are blocked in `--demo` mode.

## Reporting a Vulnerability

Do not open a public GitHub issue for security vulnerabilities.

Instead, report them privately via [GitHub Security Advisories](https://github.com/dinguk0624/bioscope/security/advisories/new) with:

- Affected endpoint, CLI flag, or source file
- Steps to reproduce locally
- Expected vs. observed impact

You will receive an initial response within 72 hours. Once a fix is verified, a new release and advisory will be published.
