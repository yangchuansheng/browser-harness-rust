# Changelog

## Unreleased

### Breaking Changes

- Installed packages no longer ship `helpers.py` or `admin.py`.
  Prefer the Rust-native `browser-harness` CLI. Historical shim code now lives
  only under `archive/python-legacy/`.
- Installed packages no longer ship `browser-harness-py` or `run.py`.
  The distributed package is now Rust-only.

### Compatibility Notes

- The active source tree no longer keeps repo-local Python shims.
- The old helper-loaded shell, shim modules, and deprecated import aliases now
  live under `archive/python-legacy/`.
- Optional Python examples should shell out to `browser-harness`; see
  `docs/python-integration.md`.
- Installed-package regression coverage now runs through
  `browser-harness verify-install` to check that the Python shell and Python
  compatibility modules are intentionally absent.

## 0.1.16

### CDP URLs

- Derived CDP URLs preserve the `?token=...` query across `/json/version` lookups and `DevToolsActivePort` WebSocket derivation through `bh_discovery::cdp_urls`.
- `BU_CDP_URL` unreachable errors and remote `/json/version` failures report only the safe connection label plus the HTTP status or error class, keeping URL paths and tokens out of errors and logs.
- Added a shell-native CI guard (`scripts/check_cdp_urls.sh` and `.github/workflows/cdp-url-guard.yml`) to reject raw text-joined CDP URLs.

### Cloud browsers

- On Browser Use Cloud browsers (`BU_BROWSER_ID`), new daemon targets open in their own window (`newWindow: true`) so background tab screenshots return promptly. Local Chrome and `BU_CDP_URL` / `BU_CDP_WS` browsers keep a single window.

### CDP deny list (opt-in, `BH_CDP_DENY=tokens`)

- With `BH_CDP_DENY=tokens`, `bhd` enforces a fail-closed CDP allowlist that blocks token-reading and interception methods, privileged targets, unconfined upload/download paths, and `*ExtraInfo` / sensitive wire headers in drained events.
- The mode persists per daemon name in `bu-<name>.deny`, validates typos fail-closed, clears with `BH_CDP_DENY=off`, and is verified by `bhctl` and `bhrun` before using a live daemon.

### Behavior changes to know

- Cloud browsers open one window per agent tab; local Chrome and `BU_CDP_URL` / `BU_CDP_WS` browsers keep shared-window tabs.
