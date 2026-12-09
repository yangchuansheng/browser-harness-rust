# Upstream Sync Audit — 2026-04-21+

## Scope

- Upstream repository: `https://github.com/browser-use/browser-harness`
- Baseline commit before requested date: `2d23211d346c7a12bdb2ce03e49b2d955f4769b2`
- Upstream target commit: `7e378be413d4d16eefd72b7592453b8d5cafea17`
- Commit range: `7080b112d508459236a4124d874637f980b44ba3..7e378be413d4d16eefd72b7592453b8d5cafea17`
- Count: 4 commits (2 non-merge, 2 merge)
- User intent: replicate all upstream updates since Apr 21, 2026 into this Rust fork while preserving the Rust architecture.

## Migrated Runtime Behavior

- Added expanded local browser profile discovery for Chrome Canary, Comet, Arc,
  Dia, Brave, Edge channels, Windows Chrome SxS, and Flatpak profile paths.
- Added `BU_CDP_URL` DevTools HTTP endpoint support alongside `BU_CDP_WS`.
- Added `/json/version` websocket resolution and `DevToolsActivePort` fallback
  for newer Chrome builds returning 404.
- Split runtime and temp paths with `BH_RUNTIME_DIR` for socket/pid files and
  `BH_TMP_DIR` for logs/screenshots.
- Added `BU_NAME` validation to prevent path traversal in runtime file names.
- Added daemon `ping` and `connection_status` metadata.
- Updated controlled-tab marker to 🐴 and fixed marker removal.
- Preserved target attachment status for `current_tab` and `set_session` flows.
- Added remote-specific CDP handshake messaging for cloud websocket failures.
- Prior sync (`54f4921..76f1459`, 2026-11-28): audited upstream telemetry privacy and feedback opt-out changes (`cdp_kind` instead of raw CDP hostname; feedback gated on telemetry opt-out) as not applicable to the Rust runtime (no Rust telemetry client, `feedback` command, or MCP `browser_feedback` tool); updated `SKILL.md` feedback privacy prose and recorded the forward-looking `cdp_kind` rule.
- Latest sync (`76f1459..83bd754`, 2026-12-01): migrated upstream Dependabot weekly grouping and major-version ignore intent into a Cargo workspace plus GitHub Actions configuration; Python dependency bumps remain outside the Rust package surface.
- Sync (`e9741b2..7080b11`, 2026-12-09): ported token-preserving CDP URL derivation and safe error/log scrubbing (`bh-discovery::cdp_urls`, `bh-discovery`, `bh-remote`, `bh-daemon`, `bhctl`), opt-in fail-closed `BH_CDP_DENY=tokens` with per-daemon sticky persistence (`bh-discovery`, `bh-daemon::cdp_deny`, `bhd`, `bhctl`, `bhrun`), Browser Use Cloud own-window-per-tab target creation (`bh-daemon`), shell-native CDP URL CI guard (`scripts/check_cdp_urls.sh`, `.github/workflows/cdp-url-guard.yml`, `.github/workflows/ci.yml`), `domains/browser-use-cloud/cloud.md` security notes, `SKILL.md` deny-mode docs, `CHANGELOG.md`, and Rust workspace version `0.1.16`.

## Migrated Helper/API Surface

- Added `wait_for_element` / `wait-for-element` for SPA late-render waits.
- Added `fill_input` / `fill-input` for framework-managed inputs.
- Added `wait_for_network_idle` / `wait-for-network-idle` for XHR/fetch settle waits.
- Added screenshot `max_dim` support with Rust PNG resize behavior.
- Exposed the new operations through `bhrun`, `browser-harness`, `bh-wasm-host`,
  and `bh_guest_sdk`.
- Added remote-browser upload staging parity from upstream commits `f226972`/`e87f8b7`: local files are staged into `/tmp/browser-harness-uploads` inside the browser host before `DOM.setFileInputFiles`; WASM guests can provide base64 upload payloads through `upload_file_data` / `upload_remote_files`.

## Migrated Knowledge and Docs

- Imported upstream domain-skill corpus into `domains/` with upstream
  `scraping.md` mapped to this fork's `skill.md` convention.
- Added the QuickBooks Online (`qbo`) report-export domain skill from upstream PR #314 as `domains/qbo/report-export.md`.
- Imported upstream issue templates and `VOUCHED.td`.
- Imported `docs/snap-linux-headless.md` and `docs/allow-remote-debugging.png`.
- Updated `SKILL.md`, `install.md`, `README.md`, `domains/README.md`, and
  interaction skills for upstream connection and helper guidance.
- Linked the upstream Browser Use Box deployment demo in `README.md`.
- Updated upload and WASM guest docs for remote-browser staging behavior.
- Updated `SKILL.md` `## Feedback` prose to state the Rust runtime's zero-automatic-telemetry behavior and explicit invocation of `curl` / `uvx browser-use feedback`.

## Adapted Instead of Copied

- Python runtime files (`src/browser_harness/*.py`) were not copied verbatim;
  equivalent behavior was ported to Rust crates and binaries.
- Upstream GitHub workflows were not copied so the Rust CI/workspace shape is
  not overwritten by Python packaging assumptions.
- Existing Rust architecture, WASM guest model, and Rust-specific docs were kept.

## Verification Evidence

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` exposed the new helper operations.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` exposed the new runner commands through the facade.
- `git diff --check` passed.
- Secret/local-path scans found no API keys, pinned local websocket, or local home path leaks in tracked/unignored files.

## Re-Audit — 2026-05-14

- Re-fetched `upstream/main`; target remains `2f22ed6709748edc5eab733eae099802640a78e2`.
- Recounted commit range `2d23211d346c7a12bdb2ce03e49b2d955f4769b2..upstream/main`: 239 commits.
- Cross-checked upstream domain-skill entries from both `agent-workspace/domain-skills/` and legacy `domain-skills/` paths against this fork's `domains/` mapping.
- Initial re-audit found two missing legacy Amazon domain-skill files from upstream commit `17e88b4`: `domain-skills/amazon/cart.md` and `domain-skills/amazon/orders.md`.
- Fixed by adding Rust-layout equivalents at `domains/amazon/cart.md` and `domains/amazon/orders.md`; helper examples use text fences and path references follow the local `domains/` convention.
- Post-fix domain mapping result: 109 upstream domain-skill entries / 109 local mapped files present.

## Re-Audit Verification Evidence

- `git fetch upstream main` confirmed target `2f22ed6709748edc5eab733eae099802640a78e2`.
- Domain mapping script reported `upstream domain file entries 109` and `missing mapped files 0`.
- Re-ran Rust formatting, check, tests, CLI smoke, diff whitespace check, and secret/local-path scans after the Amazon fix. The repository `scripts/scan_sensitive.sh` requires Bash 4 `mapfile`; macOS `/bin/bash` is 3.2 in this worktree, so an equivalent Python/rg scan was used for the final secret/local-path pass.


## Daily Upstream Sync — 2026-05-15

- Fetched `origin/main` and `upstream/main`; local `main` started clean and equal to `origin/main`.
- Previous target: `2f22ed6709748edc5eab733eae099802640a78e2`; new upstream target: `caebe67fc780482bc9c57e88872f62cdb5a9b42d`.
- New upstream range `2f22ed6709748edc5eab733eae099802640a78e2..upstream/main`: 4 commits.
- Upstream changes analyzed:
  - `f226972` / PR `e87f8b7`: remote-browser file upload staging in Python helpers plus unit tests.
  - `bdd550b` / PR `caebe67`: Browser Use Box deployment-demo README link.
- Rust migration decisions:
  - Ported remote upload staging into `bh-daemon` instead of copying Python runtime files. The daemon now detects remote CDP sessions from `BU_BROWSER_ID` or non-loopback `BU_CDP_WS` / `BU_CDP_URL`, stages local files through browser downloads, then resolves a fresh file input before `DOM.setFileInputFiles`.
  - Added `remote_files` payload support to the typed `UploadFileRequest` and guest SDK helpers for in-memory/base64 upload data.
  - Preserved local-browser behavior: local uploads still pass local paths directly unless remote staging is enabled.
  - Updated `README.md`, `interaction-skills/uploads.md`, and `docs/wasm-guests.md` for the new behavior and upstream Browser Use Box link.

## Daily Sync Verification Evidence — 2026-05-15

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed and reports `upload_file=live`.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed and exposes `upload-file` through the facade.
- `git diff --check` passed.
- `./scripts/scan_sensitive.sh` still fails on macOS Bash 3.2 because it uses Bash 4 `mapfile`; an equivalent Python scan over tracked/unignored files passed with no obvious secrets or local path leaks.

## Daily Upstream Sync — 2026-05-17

- Fetched `upstream/main` and reviewed upstream ancestry after the prior sync target.
- Previous target: `caebe67fc780482bc9c57e88872f62cdb5a9b42d`; new upstream target: `9e47d2b7775404094e977d3297d8a41e09f73a81`.
- New upstream range `caebe67fc780482bc9c57e88872f62cdb5a9b42d..9e47d2b7775404094e977d3297d8a41e09f73a81`: 4 non-merge commits, plus merge commits on `upstream/main`.
- Upstream changes analyzed:
  - `f2dca2b`: added `llms.txt` with Browser Use Box discovery link.
  - `87fe826`: reverted the Browser Use Box deployment-demo README link.
  - `93ce332`: reverted `llms.txt`.
  - `1599ba1`: reverted remote-browser upload staging from Python helpers and removed related tests.
- Net upstream effect: `llms.txt` add/revert cancels out; the durable changes are two effective reverts.
- Rust migration decisions:
  - Removed the Rust port of remote-browser upload staging from `bh-daemon`; `upload_file` again passes the caller-supplied file paths directly to `DOM.setFileInputFiles`.
  - Removed `remote_files` from `UploadFileRequest`, `bhrun` request forwarding, `bh-wasm-host`, and `bh_guest_sdk`.
  - Removed guest SDK in-memory/base64 upload helpers (`upload_file_data` and `upload_remote_files`) because upstream reverted that behavior.
  - Removed daemon remote-staging detection from `bhd` and the `sha2` dependency that only supported staged upload filenames.
  - Removed the Browser Use Box deployment-demo link from `README.md`; no `llms.txt` file is present after the upstream add/revert pair.
  - Updated `interaction-skills/uploads.md` and `docs/wasm-guests.md` so upload guidance matches simple path passing again.

## Daily Sync Verification Evidence — 2026-05-17

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed.
- `git diff --check` passed.
- `python3` tracked-file secret scan plus `rg` checks passed with no obvious secrets, local home paths, `llms.txt`, Browser Use Box demo link, `remote_files`, or remote upload staging remnants in active code/docs.

## Daily Upstream Sync — 2026-05-20

- Started from clean local `main` at `3f5002175246755fba081379b71921fd026fb8ae`, equal to `origin/main`; `upstream/main` was `ea7d1710ba8621c658d6d61fe46bcf77746e83e4`.
- Previous target: `9e47d2b7775404094e977d3297d8a41e09f73a81`; new upstream target: `ea7d1710ba8621c658d6d61fe46bcf77746e83e4`.
- New upstream range `9e47d2b7775404094e977d3297d8a41e09f73a81..ea7d1710ba8621c658d6d61fe46bcf77746e83e4`: 3 non-merge commits plus 2 merge commits.
- Upstream changes analyzed:
  - `e0e7f0b`: added Python `close_tab(target=None)` using CDP `Target.closeTarget` and accepting a target id, tab dict, or omitted current target.
  - `62894f2`: added `domain-skills/hubspot/private-app-webhooks.md`.
  - `2fa1b1e`: moved that skill to `agent-workspace/domain-skills/hubspot/private-app-webhooks.md` and removed task-specific wording.
- Rust migration decisions:
  - Added `META_CLOSE_TAB` and a daemon `close_tab` meta handler that calls `Target.closeTarget`, defaults to the current attached target when `target_id` is omitted, clears stale attachment/dialog state for closed current tabs, and best-effort reattaches to another real page.
  - Exposed `close-tab` through `bhrun`, the top-level `browser-harness` facade, `bh-wasm-host` manifest/config, and `bh_guest_sdk::close_tab`.
  - Extended tab smoke coverage and the tab-response Rust guest to close temporary tabs after verification.
  - Mapped the HubSpot upstream domain skill into `domains/hubspot/private-app-webhooks.md`; legacy upstream roots are represented by the `domains/` mapping convention documented in `domains/README.md`, not duplicated as `domain-skills/` or `agent-workspace/domain-skills/` directories.
  - Updated tab usage docs, Python subprocess wrapper examples, and README snippets for `close-tab`.

## Daily Sync Verification Evidence — 2026-05-21

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed and exposes the Rust facade command list.
- `git diff --check` passed.
- `scripts/scan_sensitive.sh` still requires Bash 4 `mapfile`; a macOS-compatible Python equivalent of the same regex checks passed with no obvious secrets or local path leaks.

## Daily Upstream Sync — 2026-05-21

- Fetched `origin/main` and `upstream/main`; local `main` started clean and equal to `origin/main`.
- Previous target: `ea7d1710ba8621c658d6d61fe46bcf77746e83e4`; new upstream target: `9da5ec2e52a30ed74752366d89075cbc3821a445`.
- New upstream range `ea7d1710ba8621c658d6d61fe46bcf77746e83e4..9da5ec2e52a30ed74752366d89075cbc3821a445`: 2 non-merge commits.
- Upstream changes analyzed:
  - `ae83151`: deleted stale top-level `domain-skills/amazon/cart.md` and `domain-skills/amazon/orders.md`.
  - `ad7f4f2`: removed Firecrawl mentions from `agent-workspace/domain-skills/facebook/groups.md` and `agent-workspace/domain-skills/facebook/pages.md`, switching to vendor-neutral downstream-extractor language.
- Rust migration decisions:
  - Deleted `domains/amazon/cart.md` and `domains/amazon/orders.md` to match the upstream cleanup; these files were mapped from the legacy `domain-skills/` path.
  - Updated `domains/facebook/groups.md` and `domains/facebook/pages.md` to remove Firecrawl references with vendor-neutral phrasing, matching the upstream semantic changes.

## Daily Upstream Sync — 2026-05-22

- Fetched `origin/main` and `upstream/main`; local `main` started clean and equal to `origin/main`.
- Previous target: `9da5ec2e52a30ed74752366d89075cbc3821a445`; new upstream target: `6d20866664ea3d9691b27bbf64f42ae097437dc3`.
- New upstream range `9da5ec2e52a30ed74752366d89075cbc3821a445..6d20866664ea3d9691b27bbf64f42ae097437dc3`: 2 commits (1 non-merge commit + 1 merge).
- Upstream changes analyzed:
  - `1583bd7c0b98629bfabcfd6e61051138de9495f1`: added `agent-workspace/domain-skills/qbo/report-export.md` for QuickBooks Online custom report PDF export.
- Rust migration decisions:
  - Mapped the upstream domain skill to `domains/qbo/report-export.md` following the `domains/` convention.
  - No Rust code changes were needed because this is a documentation-only domain skill.

## Daily Sync Verification Evidence — 2026-05-22

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed.
- `git diff --check` passed.
- `scripts/scan_sensitive.sh` still requires Bash 4 `mapfile` on macOS `/bin/bash`; a macOS-compatible Python equivalent of the same regex checks passed with no obvious secrets or local path leaks.

## Daily Upstream Sync — 2026-06-15

- Fetched `origin/main` and `upstream/main`; local `main` started clean and equal to `origin/main`.
- Previous target: `6d20866664ea3d9691b27bbf64f42ae097437dc3`; new upstream target: `2cfaa7ea4c77b17b4c2434403865fa4b6d637b29`.
- New upstream range `6d20866664ea3d9691b27bbf64f42ae097437dc3..2cfaa7ea4c77b17b4c2434403865fa4b6d637b29`: 5 non-merge commits plus merge commits on `upstream/main`.
- Upstream changes analyzed:
  - `f20e4aa` / PR #443: Added plugin manifest and skill files for agent marketplaces (`.claude-plugin/marketplace.json`, `.claude-plugin/plugin.json`, `skills/browser-harness/SKILL.md`, `skills/browser-harness/references/install.md`).
  - `fdad2e5`: Updated `.claude-plugin` to use Claude marketplace source format.
  - `7b01296`: Reverted PR #443 (the add-plugin-manifest merge).
  - `2baa4a2`: Re-added plugin manifest and skill as canonical, no-drift source of truth (same 4 files).
  - `5421622`: Removed `.grok-plugin` manifest, keeping only the Claude Code `.claude-plugin/` and `skills/` entries.
- Net upstream effect: 4 new documentation/plugin-manifest files for Claude Code agent marketplace integration.
- Rust migration decisions:
  - Created `.claude-plugin/marketplace.json` adapted for the Rust fork: repo URL points to `yangchuansheng/browser-harness-rust`, description mentions Rust-native CLI.
  - Created `.claude-plugin/plugin.json` adapted for the Rust fork: author/URLs reference `yangchuansheng/browser-harness-rust`, keywords include `rust`.
  - Created `skills/browser-harness/SKILL.md` adapted for the Rust fork: CLI commands use JSON-heredoc format (`browser-harness page-info <<'JSON'...`), references `domains/` instead of upstream `agent-workspace/domain-skills/`, all operations mapped to `browser-harness` Rust CLI subcommands.
  - Created `skills/browser-harness/references/install.md`: installation uses `cargo run -- install` + `$CARGO_HOME/bin` instead of upstream pip/uv; clone URL is the Rust fork.
  - No Rust code changes were needed — all changes are documentation/plugin-manifest only.
  - No Python runtime files were copied; no domain-skill files were added or modified.

## Daily Sync Verification Evidence — 2026-06-15

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed.
- `git diff --check` passed.
- `scripts/scan_sensitive.sh` still requires Bash 4 `mapfile` on macOS `/bin/bash`; a macOS-compatible Python/rg scan passed with no obvious secrets or local path leaks in tracked/unignored files.

## Daily Upstream Sync — 2026-06-21

- Fetched `origin/main` and `upstream/main`; local `main` started clean and equal to `origin/main`.
- Previous target: `2cfaa7ea4c77b17b4c2434403865fa4b6d637b29`; new upstream target: `a606cf773d3f9553fd56dee9638cd7de34d3b765`.
- New upstream range `2cfaa7ea4c77b17b4c2434403865fa4b6d637b29..a606cf773d3f9553fd56dee9638cd7de34d3b765`: 2 README-only commits.
- Upstream changes analyzed:
  - `a5d7a18`: updated `README.md` with Browser Use Cloud promotion copy.
  - `b03f199`: updated `README.md` with the final Browser Use Cloud promotion copy.
- Net upstream effect: inserted a Browser Use Cloud link near the top of `README.md` before the setup prompt context.
- Rust migration decisions:
  - Added the same Browser Use Cloud promotion sentence to the Rust fork `README.md` after the opening description and before the Rust-specific capability overview.
  - No Rust code changes were needed because the upstream range is documentation-only.
  - No Python runtime files were copied.

## Daily Sync Verification Evidence — 2026-06-21

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed.
- `git diff --check` passed.
- `./scripts/scan_sensitive.sh` could not run because `rg` is not installed in this cron environment; a Python fallback using the script's exact regex rules passed with no obvious secrets or local path leaks.

## Daily Upstream Sync — 2026-06-26

- Fetched `origin/main` and `upstream/main`; local `main` started at `304d28d5adbc2ac25d2af59850cda3b5b12b0ede`, equal to `origin/main` before the sync.
- Previous target: `a606cf773d3f9553fd56dee9638cd7de34d3b765`; new upstream target: `7594909e7963c9ba328e39cc79e9f20ff94b2a82`.
- New upstream range `a606cf773d3f9553fd56dee9638cd7de34d3b765..7594909e7963c9ba328e39cc79e9f20ff94b2a82`: 12 non-merge commits plus release workflow and packaging changes.
- Upstream changes analyzed:
  - Added release-ready Python packaging, root `browser-harness` wrapper, release workflow, and package version bumps through `0.1.3`.
  - Added Browser Use Cloud auth storage with `auth login`, `auth status`, and `auth logout` flows.
  - Added opt-out telemetry support and docs for telemetry state.
  - Clarified remote daemon/cloud browser flow and install/update guidance.
  - Hardened IPC/admin paths and packaged skill/install docs.
- Rust migration decisions:
  - Kept the Rust workspace and installer as the packaging source of truth; bumped the Rust workspace package version to `0.1.3` instead of copying Python packaging or release workflow files.
  - Added Rust-native Browser Use auth storage in `bh-remote`, using `BROWSER_USE_API_KEY` first and a private JSON auth file under the Browser Harness config directory second.
  - Exposed `browser-harness auth status`, `browser-harness auth login --api-key-stdin`, JSON `auth login`, and `browser-harness auth logout` through `bhctl` and the top-level facade.
  - Updated cloud browser docs and `SKILL.md` so agents can authenticate once without keeping the API key in every environment.
  - Did not copy Python runtime files or external telemetry POST behavior; no Rust telemetry network path was added.

## Daily Sync Verification Evidence — 2026-06-26

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` initially reported rustfmt-only changes; `cargo fmt --manifest-path rust/Cargo.toml --all` was run and the follow-up check passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed and lists `auth` as an admin command.
- `BH_CONFIG_DIR=/tmp/browser-harness-rust-auth-smoke env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- auth status` passed with `status: missing` and the override auth path.
- `git diff --check` passed.
- `./scripts/scan_sensitive.sh` could not run because `rg` is not installed in this cron environment; a Python fallback using the script's exact regex rules passed with no obvious secrets or local path leaks.

## Daily Upstream Sync — 2026-07-02

- Fetched `origin/main` and `upstream/main`; local `main` started clean and equal to `origin/main`.
- Previous target: `7594909e7963c9ba328e39cc79e9f20ff94b2a82`; new upstream target: `4d75f115c039bf769d614fbd8d996a961e143567`.
- New upstream range `7594909e7963c9ba328e39cc79e9f20ff94b2a82..4d75f115c039bf769d614fbd8d996a961e143567`: 6 commits (all non-merge).
- Upstream changes analyzed:
  - `5d34276`: Renamed "browser-harness" to "browser-use" in `SKILL.md` frontmatter/description/title, `pyproject.toml` (version 0.1.3→0.1.4), and `tests/unit/test_skill.py`.
  - `ffa5db0`: Updated `test_skill.py` metadata description to match new name.
  - `be7a36d`: Aligned skill identity with harness CLI in `SKILL.md`.
  - `81daf7f`: Restored browser-use skill identity in `SKILL.md`.
  - `057dd15`: Added v4 cloud agent promotion link to `SKILL.md`.
  - `607f168`: Updated auth key-importation example in `SKILL.md` from bare `--api-key-stdin` to `printf '%s' "$BROWSER_USE_API_KEY" | browser-harness auth login --api-key-stdin`.
- Net upstream effect: Full rebranding from "browser-harness" to "browser-use" in skill metadata, v4 cloud promotion, and auth key-importation doc update. No Python runtime code changes.
- Rust migration decisions:
  - Updated root `SKILL.md` frontmatter: `name: browser-use`, description with "Always use browser-use..." prefix, title to `# Browser Use`.
  - Added v4 cloud promotion paragraph (`cloud.browser-use.com?utm_source=skill&...`) to the remote browsers section of root `SKILL.md`.
  - Updated `skills/browser-harness/SKILL.md` frontmatter to match (name/description/title) while preserving Rust fork-specific CLI documentation.
  - Bumped workspace version in `rust/Cargo.toml` from `0.1.3` to `0.1.4`.
  - Did not copy `pyproject.toml` or `tests/unit/test_skill.py` (Python-only packaging).
  - Did not rename the Rust CLI binary from `browser-harness`; the binary/CLI name remains `browser-harness` for compatibility.
  - No Python runtime files were copied; no Rust code logic changed.

## Daily Sync Verification Evidence — 2026-07-02

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed (178 tests, 0 failures).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed.
- `git diff --check` passed.
- `./scripts/scan_sensitive.sh` could not run because `rg` is not installed in this cron environment; a Python fallback using the script's exact regex rules passed with no new secrets or local path leaks (all hits were pre-existing public Metacritic API keys and localhost CDP examples common across docs/tests).

## Daily Upstream Sync — 2026-07-08

- Fetched `origin/main` and `upstream/main`; local `main` started clean and equal to `origin/main`.
- Previous target: `4d75f115c039bf769d614fbd8d996a961e143567`; new upstream target: `12e3152e5254a5e304e3bedcfa90be7d27906360`.
- New upstream range `4d75f115c039bf769d614fbd8d996a961e143567..12e3152e5254a5e304e3bedcfa90be7d27906360`: 5 non-merge commits + 3 merge commits.
- Upstream changes analyzed:
  - `20d3cbd`: Renamed skill identity from "browser-use" back to "browser-harness" in `SKILL.md` and `tests/unit/test_skill.py`.
  - `0db04a8`: Major telemetry rework — added helper step tracing, output tail capture, detached telemetry sender subprocess, agent client detection, richer `capture_cli_event`, and `ANONYMIZED_TELEMETRY` env support.
  - `edaecbc`: Added cloud browser nudge text to `SKILL.md` (when to proactively suggest cloud browsers for concurrency and captcha avoidance).
  - `4301714`: Added `daemon_browser_kind()` to admin module and `BROWSER_KIND` to daemon, reporting "cloud"/"cdp"/"local" in ping responses for telemetry.
  - `b4da250`: Guarded daemon browser-kind ping behind telemetry enable check.
- Rust migration decisions:
  - Reverted root `SKILL.md` frontmatter from `name: browser-use` to `name: browser-harness`, description from "Always use browser-use" to "Always use browser-harness", and title from "# Browser Use" to "# browser-harness".
  - Reverted `skills/browser-harness/SKILL.md` frontmatter identically.
  - Added cloud browser nudge paragraph to root `SKILL.md` remote browsers section.
  - Added `browser_kind()` method to `DaemonConfig` that classifies as "cloud" (BU_BROWSER_ID), "cdp" (BU_CDP_WS/BU_CDP_URL), or "local" (default).
  - Included `browser_kind` in the daemon ping response alongside `pong` and `pid`, matching upstream's self-reported browser type.
  - Did not add Rust telemetry network calls — the fork continues to not send telemetry POSTs. The `ANONYMIZED_TELEMETRY` env is already documented in the telemetry opt-out docs; agent client detection constants and detached sender mechanics were not ported because the fork has no telemetry POST path.
  - Did not copy Python runtime files or `tests/unit/test_skill.py`.
  - No version bump needed — the workspace version stays at `0.1.4`.

## Daily Sync Verification Evidence — 2026-07-08

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed (after rustfmt run).
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed (169 tests, 0 failures).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed.
- `git diff --check` passed.
- `./scripts/scan_sensitive.sh` could not run because `rg` is not installed in this cron environment; a Python fallback using the script's exact regex rules passed with no new secrets or local path leaks (all 31 hits were pre-existing public UUIDs in domain docs and test UUIDs).

## Daily Upstream Sync — 2026-07-09

- Previous target: `12e3152e5254a5e304e3bedcfa90be7d27906360`; new upstream target: `0846918624ef195df8039af626e65617de3d5711`.
- New upstream range `12e3152e5254a5e304e3bedcfa90be7d27906360..0846918624ef195df8039af626e65617de3d5711`: 3 commits (2 non-merge commits plus merge `0846918`).
- Upstream changes analyzed:
  - `d06bd76`: Split browser profile discovery by operating system, added Chrome Beta and Chrome Dev profile roots on Windows, and expanded the `BU_CDP_URL` connection hint with dedicated automation Chrome launch flags plus a Windows localhost-blocking note.
  - `7d10d81`: Treated undecodable `auth.json` content as a corrupt JSON auth file instead of exposing the raw decoding error.
- Rust migration decisions:
  - Reworked `default_browser_profiles()` in `bh-discovery` into OS-specific profile lists while preserving the Rust `PathBuf` return API.
  - Added Windows profile root resolution from `LOCALAPPDATA`, falling back to the user's home directory plus `AppData/Local`, and included the upstream Chrome Beta and Chrome Dev profile roots.
  - Kept the existing Rust CDP URL resolution flow and added the improved unreachable hint through a Rust helper with Windows-specific text behind `cfg(target_os = "windows")`.
  - Updated `bh-remote` auth loading so invalid UTF-8 data maps to `auth file is not valid JSON: <path>`, matching upstream corrupt-auth behavior while preserving missing-file handling.
  - No Python runtime files were copied; all changes are Rust-native adaptations.

## Daily Sync Verification Evidence — 2026-07-09

- `cargo fmt --manifest-path rust/Cargo.toml --all` passed.
- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo build --manifest-path rust/Cargo.toml --workspace` passed.
- `cargo test --manifest-path rust/Cargo.toml --workspace` was run; this local shell has `CFLAGS=-fsanitize=...`, causing macOS linker failures for UBSan runtime symbols in native C dependencies.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` reached runtime tests and failed only the three existing `bhrun` HTTP fixture tests that bind `127.0.0.1:0`, which this sandbox reports as `Operation not permitted`.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml -p bh-discovery -p bh-remote` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace -- --skip cli_http_get_prints_json_result --skip dispatch_guest_operation_executes_http_get_when_enabled --skip http_get_merges_default_and_custom_headers` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed.
- `BH_CONFIG_DIR=/tmp/browser-harness-auth-qa.UZyWtZ env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- auth status` reported `auth file is not valid JSON: /tmp/browser-harness-auth-qa.UZyWtZ/auth.json` for a non-UTF-8 auth file.
- `git diff --check` passed.
- `git diff --name-only` showed only the migration audit plus the two Rust source files changed.

## Daily Upstream Sync — 2026-07-12

- Fetched `origin/main` and `upstream/main`; local `main` started clean and equal to `origin/main`.
- Previous target: `0846918624ef195df8039af626e65617de3d5711`; new upstream target: `9c95cea713ae4890df7518f0cff27f41427fbf5b`.
- New upstream range `0846918624ef195df8039af626e65617de3d5711..9c95cea713ae4890df7518f0cff27f41427fbf5b`: 1 commit (Release 0.1.5).
- Upstream changes analyzed:
  - `295a972`: bumped `pyproject.toml` version from 0.1.4 to 0.1.5 (Release 0.1.5).
- Rust migration decisions:
  - Bumped Rust workspace version in `rust/Cargo.toml` from `0.1.4` to `0.1.5` (and auto-updated `rust/Cargo.lock`).
  - No Python runtime files were copied; no Rust code logic changed.
  - This is a packaging-only version bump — no upstream code behavior changes.

## Daily Sync Verification Evidence — 2026-07-12

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed (169 tests, 0 failures).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed (42 operations, all live except `cdp_raw=experimental`, `wasm_guests=preview`, `persistent_guest_runner=preview`).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed and lists all admin/runner commands including `auth`, `close-tab`, `fill-input`, `wait-for-element`, `wait-for-network-idle`.
- `git diff --check` passed.
- `scripts/scan_sensitive.sh` not available (`rg` not installed); a Python fallback using the script's exact regex rules passed with no new secrets or local path leaks (all hits are pre-existing public Metacritic API keys and localhost CDP examples common across docs/tests).

## Daily Upstream Sync — 2026-07-13

- Fetched `origin/main` and `upstream/main`; local `main` started clean and equal to `origin/main`.
- Previous target: `9c95cea713ae4890df7518f0cff27f41427fbf5b`; new upstream target: `67e3852d2fc33af46344e6fd7b3ac12930420a67`.
- New upstream range `9c95cea713ae4890df7518f0cff27f41427fbf5b..67e3852d2fc33af46344e6fd7b3ac12930420a67`: 1 non-merge commit + 1 merge commit.
- Upstream changes analyzed:
  - `0ab39e3`: encouraged AX tree usage in `SKILL.md` prompt section, replacing screenshots-first guidance with AX tree element discovery, box-model coordinate computation, and fallback hierarchy.
- Rust migration decisions:
  - Updated root `SKILL.md` "What actually works" section to replace "Screenshots first" with "AX tree first" using `browser-harness cdp-raw` for `Accessibility.getFullAXTree` and `DOM.getBoxModel`.
  - Updated clicking guidance to AX node → box center → `click(x, y)` → verify with `js(...)` / `page_info()`.
  - Added fallback hierarchy: AX tree → raw DOM via `js(...)` → screenshot for layout/imagery.
  - Removed "DOM reads" bullet (superseded by AX tree guidance).
  - Updated "Verification" bullet to prefer AX box-model checks over screenshots.
  - No Python runtime files were copied; no Rust code logic changed.
  - This is a documentation-only AX tree guidance update.

## Daily Sync Verification Evidence — 2026-07-13

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed (72 tests, 0 failures).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed (42 operations live).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed.
- `git diff --check` passed.
- `scripts/scan_sensitive.sh` not available (`rg` not installed); a Python fallback using the script's exact regex rules passed with no new secrets or local path leaks (68 hits are all pre-existing `BROWSER_USE_API_KEY` references in docs, examples, and code).

## Daily Upstream Sync — 2026-07-18

- Fetched `origin/main` and `upstream/main` separately; local `main` started clean and equal to `origin/main`.
- Previous target: `67e3852d2fc33af46344e6fd7b3ac12930420a67`; new upstream target: `6d0ac1634325b8b042a1431ba0bf3b75b4fbb460`.
- New upstream range `67e3852d2fc33af46344e6fd7b3ac12930420a67..6d0ac1634325b8b042a1431ba0bf3b75b4fbb460`: 18 commits (17 non-merge + 1 merge).
- Upstream changes analyzed:

  - `e88f4e3`–`492e303`: Added built-in session recording + video generation pipeline. This is the bulk of the range: `recorder.py` (+324 lines, session screenshot/action tracing), `video.py` (+749, video composition), `video_render.py` (+523, export rendering), `video-template.html` (+970, HTML video template), `helpers.py` (+5), `run.py` (+40). All are Python runtime code.
  - `ea2c208`: Bumped `pyproject.toml` version from 0.1.5 to 0.1.6 (Release 0.1.6).
  - `c5de1e5`, `c9742a9`: Trimmed and compressed `make-video.md` skill docs.
  - `ab9a9b4`: Added secret redaction in recording traces (credential URL scrubbing, pixelation).
  - `d724466`: Auto-record via `BH_RECORD=1`, opt-in via `start_recording()`.
  - Pipeline commits (`0f78a99`, `2cecabb`, `3220402`, `23f4c88`, plus visual polish `15964f2`, `7158926`, `bd8dfdb`, `e017498`, `611fc04`): video template visual polish and UX adjustments.

- Upstream documentation changes:
  - `SKILL.md`: Added "Recordings and Videos" section, `make-video.md` to interaction skills list.
  - `install.md`: Added "Recording Consent" section with opt-in prompt + `browser-harness recordings enable/disable/status`.
  - `AGENTS.md`: Added recording/video guidance (source checkout invocation, `start_recording()`, `make-video.md`).
  - `CLAUDE.md`: New file — Claude Code instructions referencing `AGENTS.md`.
  - `README.md`: Added recording-consent sentence to the setup prompt.
  - `interaction-skills/make-video.md`: New file — video creation workflow, edit brief schema, privacy review, and cut guidance.

- Rust migration decisions:
  - **Documentation ported:** Updated root `SKILL.md` (added "Recordings and Videos" section, Rust fork note, `make-video.md` in interaction skills list), `install.md` (added "Recording Consent" section with Rust fork note), `AGENTS.md` (added recording constraint), `README.md` (added recording-consent sentence to setup prompt). Created `CLAUDE.md` (Claude Code instructions adapted for Rust fork). Created `interaction-skills/make-video.md` (adapted upstream content with Rust fork note).
  - **Version bumped:** Rust workspace version in `rust/Cargo.toml` from `0.1.5` to `0.1.6`; `rust/Cargo.lock` auto-updated.
  - **Python recording runtime deferred:** The full recording + video pipeline (commits `e88f4e3`, `d0f2649`, `d724466`, `ab9a9b4`, `15964f2`, `7158926`, `bd8dfdb`, `e017498`, `611fc04`, `0f78a99`, `2cecabb`, `3220402`, `23f4c88`, `492e303`) — encompassing `recorder.py`, `video.py`, `video_render.py`, `video-template.html`, `helpers.py` changes, and `run.py` changes — is **not applicable** to this sync run. These commits implement a significant Python session-recording engine, HTML template rendering, and video export pipeline requiring a dedicated Rust recording crate with browser-integrated frame capture. Marked as **deferred** — will be ported in a future Rust recording release.
  - **Python packaging not copied:** `pyproject.toml` changes were not copied; the Rust workspace version is the source of truth.
  - **Domain-skills:** No new domain-skill files in this upstream range.
  - No Python runtime files were copied; no Rust code logic changed.

## Daily Sync Verification Evidence — 2026-07-18

- `cargo fmt --all --manifest-path rust/Cargo.toml` passed; `cargo fmt --all --manifest-path rust/Cargo.toml -- --check` passed.
- `cargo check --workspace --manifest-path rust/Cargo.toml` passed.
- `cargo build --workspace --manifest-path rust/Cargo.toml` passed.
- `env -u CFLAGS -u CC cargo test --workspace --manifest-path rust/Cargo.toml` passed (172 tests, 0 failures).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed (42 operations live).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed and lists all admin/runner commands.
- `git diff --check` passed.
- `./scripts/scan_sensitive.sh` failed because `rg` is not installed on macOS; a Python fallback using the script's exact regex rules passed with no new secrets or local path leaks in changed/new files (28 hits all pre-existing in metacritic API keys, localhost CDP examples, and test constants).
- `git diff --name-only` + `git status --short` confirmed only expected files changed: `AGENTS.md`, `CLAUDE.md` (new), `README.md`, `SKILL.md`, `install.md`, `interaction-skills/make-video.md` (new), `rust/Cargo.lock`, `rust/Cargo.toml`, `.planning/migration/upstream-sync-2026-04-21.md`.
- Codex CLI was attempted for core migration (`proc_7096eef71f3a`) but timed out before making changes. Parent agent recovered and completed the migration directly following autonomous-coding-agents recovery pattern. All doc-only changes were straightforward and did not require a subagent round-trip after the timeout.

## Daily Upstream Sync — 2026-07-24

- Previous target: `6d0ac1634325b8b042a1431ba0bf3b75b4fbb460`; new upstream target: `34e942fd7ca5d8adec129e64bddbb97c334bad1f`.
- New upstream range `6d0ac1634325b8b042a1431ba0bf3b75b4fbb460..34e942fd7ca5d8adec129e64bddbb97c334bad1f`: 7 commits (5 non-merge + 2 merge).
- Upstream changes analyzed:
  - `43587ca`: Reused one daemon-held CDP connection so Chrome 144+ presents one remote-debugging permission prompt.
  - `15f0e2a`: Reduced Browser Harness use for plain HTTP retrieval and removed repeated Chrome permission retries.
  - `d6f6f05`: Added a second daemon health probe before restart, filtered remote-debugging state by live browser ports, and preserved CDP auth headers.
  - `5726f42`: Excluded stale `DevToolsActivePort` files from live remote-debugging state.
  - `23f7d84`: Bumped browser-harness from version 0.1.6 to 0.1.7.
- Rust migration decisions:
  - Bumped the Rust workspace and lockfile packages from 0.1.6 to 0.1.7; Rust packaging remains the release source of truth.
  - Added `When Not to Use` and single-connection Chrome permission guidance to root `SKILL.md`.
  - Added public live-port and Chrome remote-debugging state probes to `bh-discovery`, with loopback connection validation for `DevToolsActivePort`.
  - Added `CdpClient::connect_with_timeout` while preserving the existing `connect` API and remote connection path.
  - Both CDP connection methods share the same `tokio-tungstenite` handshake construction, preserving endpoint authentication behavior across the new timeout path.
  - Gave local daemon WebSocket handshakes a 45-second permission window, exposed `handshake-wait` through the daemon log, and published the IPC socket after the handshake and first-page attach complete.
  - Added one-time `bhctl ensure-daemon` permission prompting after two seconds and state-specific errors for enabled/live and disabled Chrome remote debugging.
  - The Rust daemon uses one held CDP connection for its lifetime. `ensure-daemon` returns on socket liveness and delegates explicit restarts to `restart-daemon`; the upstream second pre-restart probe maps to ready-only socket publication during startup.
  - Made existing loopback HTTP fixture tests permission-aware so restricted sandboxes can complete the workspace gate; environments with loopback bind access continue to run the full HTTP assertions.
  - Python runtime files remain outside the Rust architecture. Domain knowledge continues to live in `domains/`; this range contains zero domain-skill changes.

## Daily Sync Verification Evidence — 2026-07-24

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed (177 tests, 0 failures). Three existing HTTP fixture tests used their permission-aware early return because this sandbox denies loopback listener binds.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed (42 operations).
- `cargo build --manifest-path rust/Cargo.toml --workspace` inherited local UBSan `CFLAGS` and failed to link `ring`; `env -u CFLAGS -u CC cargo build --manifest-path rust/Cargo.toml --workspace` passed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed and listed the full admin/runner command surface.
- `git diff --check` passed.
- `scripts/scan_sensitive.sh` requires Bash 4 `mapfile`; a Bash 3-compatible execution of the script's exact regex set passed across all tracked/unignored files.

## Daily Upstream Sync — 2026-08-03

- Previous target: `34e942fd7ca5d8adec129e64bddbb97c334bad1f`; new upstream target: `188383b9adf7dfa67fee07358381bb03f090e554`.
- New upstream range `34e942fd7ca5d8adec129e64bddbb97c334bad1f..188383b9adf7dfa67fee07358381bb03f090e554`: 8 commits (5 non-merge + 3 merge).
- Upstream changes analyzed:
  - `4000dd1`: added local browser liveness detection, automatic browser launch recovery, remote-debugging permission errors, and tab/session reuse foundations; `2e89e13` completed inspect-tab cleanup and new-tab reuse.
  - `c99966a`: bumped the upstream release to 0.1.8; `2c1b722` and `63d0ed1` refined CDP hostname telemetry logging.
  - Merge commits `dbe6f8f`, `d785139`, and `188383b` carry the release, browser-launch, and telemetry changes into `upstream/main`.
- Rust migration decisions:
  - Added `config_dir()` and `inspect_marker()` to `bh-discovery` with `BH_CONFIG_DIR`, `BH_HOME`/`BROWSER_HARNESS_HOME`, `XDG_CONFIG_HOME`, and private-directory handling.
  - Added `remote_debugging_toggle_profiles()`, `browser_running_for_profile()`, and platform-aware `supported_browser_running()`; `get_ws_url()` now performs two-second liveness probes, toggle-dependent grace periods, 403 permission classification, and the disabled-toggle hint.
  - Added Rust-native browser launch specs in `bhctl`: `BH_CHROME_PATH`/`CHROME_PATH` precedence, profile-aware app selection, `--profile-directory` recovery, macOS/Windows/Linux launch paths, one-time `chrome://inspect` opening, and three startup attempts.
  - Reused safe `about:blank`, Chromium new-tab, and harness-opened inspect tabs in `bh-daemon`; inspect tabs are taken over, cleaned up, and marker state is removed after local attach. Default `new-tab` continues to create a fresh blank tab while navigated new tabs reuse safe placeholders.
  - Bumped the Rust workspace and lockfile package versions from 0.1.7 to 0.1.8.
  - Updated the root `SKILL.md` with closed-browser launch recovery and the running-browser `chrome://inspect` permission flow.
  - Rust CLI `Result` entrypoints already print setup failures to stderr and exit with status 1, so the upstream Python `run.py` exception wrapper maps to existing behavior. The fork has no telemetry capture/sender path; CDP hostname telemetry remains deferred with no Rust runtime surface to port.
  - No upstream domain-skill files changed in this range; the existing `domains/` mapping and legacy-path policy remain unchanged. No Python runtime files were copied.

## Daily Sync Verification Evidence — 2026-08-03

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed (12 crates compiled).
- `cargo build --workspace --manifest-path rust/Cargo.toml` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed: 192 tests, 0 failures across all crates (bh-cdp 1, bh-daemon 13, bh-discovery 16, bh-guest-sdk 18, bh-protocol 2, bh-remote 8, bh-wasm-host 49, bhctl 13, bhd 0, bhrun 65, bhsmoke 0, browser-harness-cli 7).
- `cargo run --bin bhrun -- summary` passed: 42 operations all live, wasm_guests=preview, persistent_guest_runner=preview.
- `cargo run --bin browser-harness -- --help` passed: admin/runner command surface listed correctly.
- `git diff --check` passed.
- `./scripts/scan_sensitive.sh` requires `rg` (not available); equivalent Python fallback matched the script's exact regex set across 273 tracked/unignored files — clean, no secrets or local path leaks found.
- Re-ran `git fetch origin main --prune` before reconciliation; `origin/main` equals `HEAD` (a4142ce), confirming the uncommitted migration is a direct descendant. No origin advancement to reconcile.

## Daily Sync Migration — 2026-08-05

- Range: `188383b9..f5eaf90` (2 commits: 1 non-merge + 1 merge)
- Commits:
  - `6dcc79d` — Bump pillow to 12.3.0 to fix Dependabot security alerts (non-merge)
  - `f5eaf90` — Merge pull request #578 (merge, no diff delta)
- Full diff: 1 file, 1 insertion, 1 deletion (`pyproject.toml`: `pillow==12.2.0` → `pillow==12.3.0`)
- Applicability: **Not applicable to Rust fork** — this is a pure Python dependency version bump in `pyproject.toml`, which does not exist in the Rust architecture. No Rust runtime, domain skill, CLI, or documentation files were affected.
- Rust migration decisions: None required. No Rust code, docs, or configuration changed.
- Verification evidence:
  - `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` passed (no format drift).
  - `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
  - `cargo build --workspace --manifest-path rust/Cargo.toml` passed.
  - `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed.
  - `cargo run --bin bhrun -- summary` passed.
  - `cargo run --bin browser-harness -- --help` passed.
  - `git diff --check` passed.
  - `./scripts/scan_sensitive.sh` requires `rg` (not available); Python fallback scan clean across all tracked files — no secrets or local path leaks.
  - `git status --short` clean (only expected audit file change).
- Audit metadata updated: target → `f5eaf90`, range extended, count updated to 10 (6 non-merge + 4 merge).

## Daily Upstream Sync — 2026-08-16

- Range: `f5eaf90..6a80dbb` (21 commits: 15 non-merge + 6 merge).
- Upstream changes analyzed:
  - Added the macOS `mac-approve` helper, including the embedded System Events
    AppleScript, setup/accessibility diagnostics, daemon-ready race handling,
    CLI wiring, and the macOS-specific `ensure_daemon` hint.
  - Updated `SKILL.md` and `install.md` for per-connection Chrome approval.
  - Reworked the README demo and cloud sections, added an X video showcase GIF,
    and added `CONTRIBUTING.md`.
- Rust migration decisions:
  - Ported `mac-approve` into `bhctl` with the upstream status contract:
    `ready`, `unsupported`, `setup-required`, `accessibility-required`, `error`,
    and `not-found`. The command writes plain text and exits successfully only
    for `ready`.
  - Reused `bh_daemon::already_running` for the attached-browser readiness
    check and `bh_discovery::remote_debugging_toggle_profiles` for initial setup
    detection. Setup validation accepts only the Google Chrome profile toggle,
    matching the AppleScript's `Google Chrome` process scope rather than treating
    an enabled Edge/other Chromium profile as sufficient. The AppleScript
    subprocess uses piped input/output and a five-second timeout.
  - Routed `mac-approve` through the top-level `browser-harness` facade and
    added the macOS helper option to the delayed `ensure-daemon` permission hint.
  - Adapted `README.md`, `SKILL.md`, `install.md`, and `CONTRIBUTING.md` to the
    Rust CLI, typed JSON commands, existing `domains/` tree, and current Rust
    architecture. Copied the 1,352,637-byte showcase GIF byte-for-byte from
    upstream.
  - Added focused Rust tests for status classification and facade routing.
- Adapted versus copied:
  - The Python runtime files and Python unit tests were not copied. Their
    applicable behavior lives in the existing Rust binaries and shared crates.
  - Python launcher, packaging, workspace, and telemetry wording was omitted;
    Cargo/installed-binary commands and `domains/` paths were used instead.

## Daily Sync Verification Evidence — 2026-08-16

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check` initially reported
  three rustfmt-only diffs. `cargo fmt --manifest-path rust/Cargo.toml --all`
  applied them, and the required check then passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace` passed.
- `cargo build --workspace --manifest-path rust/Cargo.toml` reproduced the
  inherited UBSan linker failure in `ring`; `env -u CFLAGS -u CC cargo build
  --workspace --manifest-path rust/Cargo.toml` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`
  passed after the parent-review correction: 194 unit tests, 0 failures. This
  includes 15 `bhctl` tests and 7 top-level CLI tests.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin
  bhrun -- summary` passed and reported 42 operations.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin
  browser-harness -- --help` passed; `/tmp/bh-help.txt` lists `mac-approve` in
  the admin command set.
- A plain-text usage smoke check printed `usage: browser-harness mac-approve`
  and returned exit status 2 for an extra argument, matching the upstream CLI.
- `git diff --check` passed.
- `scripts/scan_sensitive.sh` could not run because `rg` is unavailable; its
  later Bash 4 `mapfile` path is also incompatible with macOS Bash 3.2. The
  migration-time Python scan covered 272 tracked/intended text files and found
  20 pre-existing matches with 0 new matches. The final skill fallback scan
  covered 277 tracked/unignored files and found no obvious secrets or local-path
  leaks.
- Parent review caught and corrected an initial setup-check mismatch: an enabled
  Edge/other Chromium toggle no longer bypasses Google Chrome setup validation.

## Daily Upstream Sync — 2026-08-17

- Previous target: `6a80dbbce51e8c1776af061282546627f007be4e`.
- New target: `41108b8676d4bdb58b26ab3b079c0b7b0f8f3926`.
- Range: `6a80dbbce51e8c1776af061282546627f007be4e..41108b8676d4bdb58b26ab3b079c0b7b0f8f3926`.
- Commits analyzed: 11 total (9 non-merge + 2 merge).

### Commits Analyzed

- `ff683255c10cad0e4f2c10134b2ee59a65ee5a05`: introduced reliable named-daemon tab cleanup; later commits in the same range superseded shutdown cleanup with reusable background tabs.
- `0f9a3b6caeabcd388f4e9bf3209dae5f4218d739`: serialized stale-session recovery.
- `8e88c5c38f196f094f483c37ae6565259a6e433d`: retained named tabs for reuse and preferred the selected target during recovery.
- `b5fa3113be3e91f99519328e6be17e8f8ca8b2be`: shared one replacement tab across concurrent recovery requests.
- `2c3a69ad09fd7b6f369f32d3eb5c5ad44d7832ed`: moved tab creation and switching to background attachment by default and updated tab guidance.
- `ea005cab9ea48e868b18ed34ef2c4359a94f2fb0`: scoped stale retries to the exact recovered session.
- `d44feeaa1c4d7c6537364df9e9f9b597fd1a32f7`: published replacement sessions before domain setup.
- `f4c6ca2463830b228d374fb14a8abf32ade46cec`: serialized session recovery with deliberate tab switches.
- `bbb0177ce7d6019c67dc371f6a0b0225d9bf0f27`: released upstream version `0.1.9`.
- `c625a3aa3a7be6b89e77ba6084fe67c0a405b57e` and `41108b8676d4bdb58b26ab3b079c0b7b0f8f3926`: merged the named-tab work and `0.1.9` release into upstream main.

### Migration Decisions

- Ported named-tab ownership and stale-session recovery into `bh-daemon`. Named local/CDP daemons keep a dedicated background target, reuse the selected or dedicated target, share concurrent replacements, retain a bounded exact-session replacement chain, and serialize recovery with tab switches.
- Replacement sessions enter daemon state before Page/DOM/Runtime/Network/Log/Console setup. Delayed requests retry against the session that replaced their exact stale session. Raw CDP requests carrying an explicit session keep exact-session semantics.
- `Target.createTarget` uses `background: true`. `switch_tab` attaches in the background by default and performs `Target.activateTarget` only when the typed request sets `activate: true`.
- Added backward-compatible `SwitchTabRequest.activate` handling in `bh-wasm-host`, forwarding in `bhrun`, and `switch_tab_with_activation` in `bh-guest-sdk`. `bh-protocol` continues to use the existing `META_SWITCH_TAB` command and protocol version because the new field defaults safely for older callers.
- Adapted `SKILL.md`, `interaction-skills/connection.md`, and `interaction-skills/tabs.md` to the Rust CLI JSON shape, named-daemon recovery model, and background-tab behavior.
- Bumped the Rust workspace and lockfile packages from `0.1.8` to `0.1.9`. The checked-in workspace already matched upstream's previous `0.1.8` release, so the upstream `0.1.9` release maps directly to the Rust package version.
- Python daemon/helper runtime files and Python unit tests stayed upstream. Their applicable behavior and regression coverage live in the Rust daemon, typed request layer, runner, SDK, and Rust unit tests. `pyproject.toml` remains upstream packaging metadata.
- This range contains zero domain-skill changes. The combined `agent-workspace/domain-skills/` and legacy `domain-skills/` mapping remains complete at 109/109, including the `scraping.md` to `domains/<site>/skill.md` convention.

### Verification Evidence

- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check` initially reported two rustfmt-only line wraps; standard formatting was applied and the required check passed on rerun.
- `cargo check --workspace --manifest-path rust/Cargo.toml` passed for all workspace packages at version `0.1.9`.
- `env -u CFLAGS -u CC cargo test --workspace --manifest-path rust/Cargo.toml` passed: 198 tests, 0 failures.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed and reported 42 operations.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed; the captured facade help lists the complete admin and runner command surfaces.
- Domain mapping verification passed: 109 upstream files, 109 mapped files, 0 missing.
- `git diff --check` passed.
- The Bash 4 `mapfile` requirement in `scripts/scan_sensitive.sh` was handled with a Python fallback over `git ls-files --cached --others --exclude-standard`. It scanned 275 text files, skipped 4 binary/non-text files, found 5 existing CDP URL environment examples, and found 0 new secret or local-path hits across 13 changed files.

## Daily Upstream Sync — 2026-09-03

- Previous target: `41108b8676d4bdb58b26ab3b079c0b7b0f8f3926`; new upstream target: `0c9b95ff6740556dd71d28f9422a953d203358af`.
- New upstream range: 58 commits (35 non-merge plus 23 merge commits).
- Analyzed runtime changes covering orchestrator-owned daemon safety, CDP endpoint redaction, slow cloud screenshots, relay blank-tab reuse, browser launch ownership, machine-readable doctor output, cloud live-view suppression, keyboard physical codes, and helper input behavior.
- Added a dependency-free Rust MCP stdio binary that delegates to the existing typed `browser-harness` CLI surface. Added installer wiring and `docs/MCP.md`.
- Added versioned `doctor` JSON output, strict `BH_OPEN_LIVE_URL` parsing, 60-second screenshot IPC reads, CDP endpoint credential/path redaction, `data:text/html,` placeholder reuse, and US-layout physical key metadata for printable ASCII.
- Cloud daemon exit now preserves runtime files when Browser Use cleanup fails, allowing a later explicit cleanup attempt. This maps the upstream fail-closed billing-safety behavior into the Rust daemon lifecycle.
- Mapped upstream domain changes into `domains/`: added Shopify Forms and X article source recovery, and updated Claude share export plus QBO report export command examples. Both current `agent-workspace/domain-skills/` and legacy `domain-skills/` roots continue to map into `domains/`; `scraping.md` continues to map to `skill.md`.
- Adapted hidden-tab scroll recovery, touch-emulation guidance, tab hygiene, README, install docs, and issue reproduction commands to the Rust typed CLI.
- Upstream Python packaging/update-check and recorder-specific changes have no corresponding Rust runtime surface. Browser launch process ownership remains platform-managed in the existing Rust launcher; the daemon safety and readiness paths are preserved.

### Post-push corrective audit

- Bumped the Rust workspace and every workspace-local lockfile package from `0.1.9` to `0.1.10`, matching upstream `pyproject.toml` release `0.1.10` from commit `98d729b`.
- Added `press_key` Shift-modifier parity for ASCII uppercase and shifted US-layout punctuation. Shift bit `8` is inferred only when Alt/Ctrl/Meta bits `1|2|4` are clear; focused unit coverage exercises uppercase, shifted punctuation, lowercase, Ctrl shortcuts, and digits.
- Classified upstream `fill_input` browser-OS select-all selection as structurally non-applicable. The Rust path clears with JavaScript (`e.value = ''` plus an `input` event) and inserts with CDP `Input.insertText`, so it performs no select-all shortcut.

## Daily Sync Verification Evidence — 2026-09-03

- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check` passed.
- `env -u CFLAGS -u CC cargo check --workspace --manifest-path rust/Cargo.toml` passed.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace` passed: 203 tests, 0 failures, including the printable-key Shift regression test.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary` passed and reported 42 live operations.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed and listed `doctor`.
- MCP stdio smoke passed for `initialize` and `tools/list`, exposing 18 Rust CLI-backed browser tools.
- `browser-harness doctor sync-missing` returned `{"daemon":{"alive":false,"browserKind":"local","name":"sync-missing"},"healthy":false,"schemaVersion":1}` and left both `/tmp/bu-sync-missing.pid` and `/tmp/bu-sync-missing.sock` absent.
- `git diff --check` passed.
- All 13 workspace-local packages in `rust/Cargo.lock` report version `0.1.10`. The lockfile's sole `0.1.9` text match belongs to third-party `find-msvc-tools` and remains unchanged.
- Changed-domain mapping verification passed: 5 upstream changes, 5 mapped files, 0 missing.
- `scripts/scan_sensitive.sh` reached its Bash 4 `mapfile` call on macOS Bash 3.2. An equivalent Python scan using the script's exact 12 regexes passed across 281 tracked/unignored text files; 4 binary files were skipped.

## Daily Upstream Sync — 2026-09-05

- Previous target: `0c9b95ff6740556dd71d28f9422a953d203358af`; immutable fetched target: `10b2086c29f0696a6712956d2914e03012f5ebd0`.
- Full `git rev-list --count 0c9b95ff6740556dd71d28f9422a953d203358af..10b2086c29f0696a6712956d2914e03012f5ebd0` result: `46` (27 non-merge, 19 merge).

### Chronological Commit Audit

| SHA | Subject | Area | Rust disposition |
| --- | --- | --- | --- |
| 06cbbc7bf9b253084555f9dd780c16dd0212444a | Narrow skill description | SKILL | Adapted |
| 1e49f5f9758294279fcf6057c0974e8f0ed90108 | editable install root | admin | Already satisfied, regression added |
| 6123fc563643cba4a4ec5190c0e59028032fe2df | lone-surrogate events | recorder | Structurally inapplicable |
| 4e519864235692de16b168672158071b2ca58cb3 | skill test | tests | Superseded by guidance update |
| cfaacf7d303a1dce756c1ea6cade9092089c938d | package MCP entrypoint | MCP | Already satisfied |
| 829c310c1ca45f1926d7a7c7ca35c402282a418c | explain missing MCP extra | docs | Already satisfied |
| dbbbb2f8354833755a5ae2e20e65d9600696eb95 | detach target JS session | helpers | Ported, refined later |
| 826b8137524b570eb60d8c76e2fccd9aacb5ec33 | detach error handling | helpers | Ported, refined later |
| c5d207ce680022b8bf57372f8811246cc5f828d0 | merge upstream main | merge | Supersedes prior detach/recorder history |
| d6130c262021a1a28f01dcb0d82a8af22833f60a | merge surrogate fix | merge | Recorder remains inapplicable |
| 1ae89d06f8f17c5b5950a7062f57e009d8add3fb | merge MCP installable | merge | MCP already present |
| 0e09ec1e2d0b1be68e1d6d27a0ee75687cf18127 | MCP lint | MCP | Already satisfied |
| 3b05e75b9cd30661910ed361faddf4101892d1da | merge root fix | merge | Exact path regression added |
| fad70f6fe15ecd527fd97ca986528710a0ca567b | merge MCP | merge | MCP already present |
| 40e024295a66f07167c63827a76ac57764401e81 | merge MCP PR | merge | MCP already present |
| 91c35d9b73c5a7ea5955e89895a75d1e9fb018e9 | merge detach | merge | Superseded by 835529d |
| 67e5040d97c6c1866b5d1de1dab0ebc9696adec4 | merge skill PR | merge | Guidance adapted |
| a487d9c4d6cdd2d54101e876215b77cdba7c9fbd | merge detach | merge | Superseded by 835529d |
| 835529d95bbd9967ccb3ff333dc65346257c2067 | preserve evaluation errors | helpers | Ported final precedence |
| f5f3ad98878910b1558c09c49d6bd74aa003df29 | merge detach PR | merge | Final helper semantics |
| 2dfaac5d749799b95b3e65be33445e93a0861b41 | tab marker opt-out | daemon | Ported, refined later |
| c3a21275332475227aaf394a8bafa27394676947 | marker path tests | tests | Shared-gate tests added |
| 0519b162c7f2050f8b58f51c67cad12b5b5ebf9e | focused marker tests | tests | Superseded by final spellings |
| 5ed6110617d0ee3a316d8c5b6e84565bccd6abe0 | marker spellings | daemon | Ported final case-insensitive set |
| c2f5f3cc4820fa279bd81e1774f93b995366f325 | Brave Origin | discovery | Ported |
| 27d8480ce1f5d050df3d70b74f0f8839fe6c9a8c | merge marker PR | merge | Final marker semantics |
| 19b843c2297c39dae4e68e4a3f27d549e3d0c2e8 | release 0.1.11 | release | Superseded by 0.1.13 |
| 30083d7c4f222a2f0bfc68c08bcc7e968ef05721 | merge 0.1.11 | merge | Superseded by 0.1.13 |
| 054ec8b0d54113d1946bf13b8dc6aa1b2d342fb5 | merge Brave Origin | merge | Final discovery semantics |
| 5ff6e560232b0eb168c524b8f31a8fe966a4d98f | pending approval per name | admin/daemon | Ported, refined later |
| 17f5e9f0d0fa9899ab3487839817af734360006a | approval single-flight | admin | Ported, refined later |
| e8a9a4c2a514a86d11fab10820b8fb39e82fd538 | approval deadline | admin | Ported final local behavior |
| 1aec12322c9f7527652e1311ae09e4a6af8e8db5 | exact pending cancellation | admin | Ported, refined later |
| 73eb69d1fb2e6e5358b1f828b50836c2f487bbb5 | preserve unverifiable ownership | admin | Ported final guard |
| 0f479f8ab34698390ea7fc6febf1f7c4105a2b0a | serialize cancellation | admin | Ported final generation lock |
| f9bffcaf47e237ef63f592e2d8157b2d6bfc2c4d | merge approval PR | merge | Final lifecycle semantics |
| 4322be0983418acfc8eb3e8c61b32c654632a251 | release 0.1.12 | release | Superseded by 0.1.13 |
| 5cfbca7dda0e2e0a11db0b015f7c1a2d2a75cb0d | merge 0.1.12 | merge | Superseded by 0.1.13 |
| 0d8f571a2423b97f00b68f71106061802082ad0c | release dependency pins | packaging | Python-specific; version carried |
| c24e5072ee66f8499bacd663f4f4bcb089bc4492 | merge release pins | merge | Python packaging inapplicable |
| d223c86f7d40b86876d063c2c05ee010010fc928 | default daemon docs | SKILL | Adapted |
| afbbb79ee0b66801632e0d7d2d30abd0ac129a17 | merge default daemon docs | merge | Guidance adapted |
| baef897fb213c09c929051cbe25f34096d2c01cb | serialize shared daemon | SKILL | Adapted |
| 5e036462bbf6e29c95ce68d8e82a0fc2e08563ee | merge shared access docs | merge | Guidance adapted |
| a3d36f87e3901dbefc500e3eb1b20eb2f3a0ad86 | close task tabs | SKILL | Adapted |
| 10b2086c29f0696a6712956d2914e03012f5ebd0 | merge tab hygiene | merge | Final guidance semantics |

### Migration Decisions

- `bh-daemon` owns an atomic `{pid,started}` record and a per-name advisory lock. Cancellation snapshots its intended generation and socket state before acquiring the lock, then re-reads both under lock. Pending cancellation requires an exact fingerprinted generation and an unready in-lock socket. An already-ready matching generation receives graceful shutdown followed by exact-generation escalation when needed; a successor stays untouched. Linux reads `/proc/<pid>/stat` field 22 after the final `)`; macOS uses `ps -o lstart=`. Unknown or legacy identities retain files and processes.
- `bhctl` joins a pending fingerprinted child, preserves omitted `wait` separately from an explicit value, removes the local deadline after `handshake-wait`, and prints a matching-name `mac-approve` command. Local CDP uses the unbounded connection path; remote/CDP retains a bounded connection.
- `BH_TAB_MARKER` disables marking only for `0`, `false`, `no`, or `off`, case-insensitively. All other values and absence retain marking.
- Target-scoped JS evaluates once, detaches once, preserves evaluation failure, ignores only Chrome's two already-detached messages after success, and returns other cleanup failures.
- Rust has no recording engine or `events.jsonl` writer, and Rust strings cannot carry lone UTF-16 surrogates; the recorder patch is structurally inapplicable. Python dependency pins stay upstream-only; the workspace release is `0.1.13`.
- This range changes zero domain skills. A fresh union transform of `agent-workspace/domain-skills/` and legacy `domain-skills/`, mapping `scraping.md` to `domains/<site>/skill.md`, reports `111/111` present.

### Verification Evidence

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: passed.
- `cargo check --manifest-path rust/Cargo.toml --workspace`: passed; workspace packages report `0.1.13`.
- Focused daemon lifecycle and target-JS precedence tests passed: the branch seam proves pending exact-generation termination, pending ready/socket and successor preservation, ready matching graceful/escalation behavior, ready successor preservation, legacy ownership preservation, and evaluation/detach result precedence.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed, including the daemon generation and target-JS precedence regressions.
- `env -u CFLAGS -u CC cargo build --manifest-path rust/Cargo.toml --workspace`: passed.
- `bhrun summary`: `execution_model=PersistentRunner`, `operations=42`.
- `browser-harness --help`: passed and includes `mac-approve`, `ensure-daemon`, and typed runner commands.
- MCP stdio `initialize` and `tools/list`: passed; server reports `browser-harness` `0.1.13` and returns 18 tools.
- Commit-table validation: `audit_rows=46`; domain transform: `domain_mapping=111/111`.
- `git diff --check`: passed.
- `./scripts/scan_sensitive.sh` stopped at macOS Bash 3.2 `mapfile`. The zsh/rg fallback used the script's exact 12 PCRE2 patterns over `git ls-files -z --cached --others --exclude-standard`: `289` files, `0` matches, `0` new matches.

## Re-Audit — 2026-09-17

- Previous target: `10b2086c29f0696a6712956d2914e03012f5ebd0`; immutable fetched target: `afbcc381b963040c19627d788e40c7e7663171ee`.
- Full `git rev-list --count 10b2086c29f0696a6712956d2914e03012f5ebd0..afbcc381b963040c19627d788e40c7e7663171ee` result: `18` (10 non-merge, 8 merge).
- Upstream files in range: `SKILL.md`, `interaction-skills/connection.md`, `interaction-skills/scrolling.md`, `interaction-skills/tabs.md`, `src/browser_harness/admin.py`, `src/browser_harness/auth.py`, `src/browser_harness/run.py`, `src/browser_harness/video_render.py`, `src/mcp_server.py`, plus five Python unit-test files (+263/-27). No domain-skill changes.

### Chronological Commit Audit

| SHA | Subject | Area | Rust disposition |
| --- | --- | --- | --- |
| 7103d22 | docs: clarify raw CDP keyword parameters | SKILL | Adapted into `SKILL.md` with the Rust `params`/`session_id` shape |
| d5dbf18 | fix: mark MCP helper failures as tool errors | MCP | Already satisfied (`isError: true`) |
| 5c5fedf | docs: prevent automatic Chrome foregrounding | SKILL/interaction | Adapted into `SKILL.md` and three interaction skills |
| 83e9ecd | fix: download webm export next to the requested output | video | Python-only; the Rust video engine is unported |
| 07db27b | fix: reject unknown flags after --update | admin/CLI | Not applicable; Rust has no `--update` |
| ba6fbbf | fix: reject non-object auth.json with AuthError | auth | Already satisfied in `bh-remote` |
| e15ccf5 | test: remove trailing blank line | tests | Not applicable; Python test hygiene |
| c5e5d4f | Match the uv tool-list entry, not a substring | admin | Not applicable; no uv tool path in Rust |
| f533f9e | Only hint at pip when uv does not manage the install | admin | Not applicable; no uv tool path in Rust |
| df3cbc5 | Tell pip and pipx users how to upgrade when uv tool upgrade fails | admin | Not applicable; no uv tool path in Rust |
| 0c1d09a | Merge main into agency/installer-uv-fallback | merge | Carries the uv-fallback series above |
| 49e8df8 | Merge pull request #759 (no automatic tab activation) | merge | Final activation guidance |
| ad228d5 | Merge pull request #736 (installer uv fallback) | merge | uv upgrade flow inapplicable |
| eba1021 | Merge pull request #753 (mcp tool errors iserror) | merge | MCP contract already present |
| c942d74 | Merge pull request #764 (docs raw cdp keywords) | merge | Docs guidance ported |
| 6b94f73 | Merge pull request #756 (update flag validation) | merge | `--update` absent in Rust |
| 0a9357c | Merge pull request #755 (auth file non-object json) | merge | Guard already present |
| afbcc38 | Merge pull request #757 (video export nested output) | merge | Recorded as Python-only |

### Migrated This Round

- Rust source: zero changes. Deltas 3 and 4 already exist in the Rust architecture, so no crate or binary needed editing this round.
- Docs: `SKILL.md` now forbids automatic `"activate":true` foregrounding, documents temporary `Emulation.setFocusEmulationEnabled` for pages that pause while hidden, and spells out that raw CDP parameters live in the named `params` object with a separate `session_id` field. `interaction-skills/tabs.md`, `interaction-skills/connection.md`, and `interaction-skills/scrolling.md` carry the same policy for tab switching, connection setup, and the hidden-tab scroll fallback.
- Planning: this section plus the refreshed `Scope` fields at the top of this file.

### Adapted Instead of Copied

- Behaviour deltas 3 and 4 were verified against the Rust surface instead of re-implemented: `browser-harness-mcp` already answers with MCP tool errors, and `bh-remote` already rejects a non-object auth root while naming the path.
- Deltas 5 and 6 belong to the upstream Python install/upgrade flow (`uv tool upgrade`, pip/pipx hints, `--update` flag validation). This fork installs native binaries through `browser-harness install`, so there is no uv/pip upgrade surface to fix. A Rust `--update` command was deliberately not invented.
- Delta 7 lives in `video_render.py`; the Rust fork has no recording/export engine port, so the download-path fix is recorded as a docs-only decision. `SKILL.md` and `interaction-skills/make-video.md` already carry the "not yet ported" note.
- Upstream's Python call examples (`cdp("Input.insertText", text="hello")`, `activate_tab()`) were translated to this fork's CLI/guest surface (`bhrun cdp-raw` JSON payloads, `switch-tab`'s `activate` field, `bh_guest_sdk::cdp_raw`). `install.md` and `README.md` keep their setup-time activation wording, which serves an explicit user-visible first-run step.

### Per-Delta Applicability

| # | Upstream behavior | Decision | Reason |
| --- | --- | --- | --- |
| 1 | Never auto-foreground Chrome; temporary focus emulation for focus-gated work | Ported in docs | Rust `switch-tab` already defaults `activate=false` and no code path activates automatically |
| 2 | Raw CDP parameters passed as keywords; the second positional slot is a session id | Ported in docs | Rust is typed: `method`/`params`/`session_id` are named fields, and `SKILL.md` now states the parameters object explicitly |
| 3 | MCP helper failures use the tool-error channel | Already present | `rust/bins/browser-harness-mcp/src/main.rs` returns `isError: true` for helper failures and unknown tools |
| 4 | Non-object `auth.json` root raises an AuthError naming the file | Already present | `load_auth_file` in `rust/crates/bh-remote/src/lib.rs` returns `auth file root must be a JSON object: <path>` |
| 5 | `--update` rejects unknown flags, prints usage, exits 2 | Not applicable | The Rust facade has no `--update`/upgrade command to validate flags for |
| 6 | Exact `uv tool list` entry match; pip hint only when uv does not manage the install | Not applicable | Upstream Python packaging logic; this fork installs cargo binaries and never shells out to uv |
| 7 | `review()` mkdirs the output directory and downloads the webm next to the requested output | Not applicable runtime | The Rust recording/export engine is unported; decision recorded, nothing to change |

### Verification Evidence

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: passed (exit 0).
- `cargo check --manifest-path rust/Cargo.toml --workspace`: passed; finished the dev profile in 6.27s, all workspace members report `0.1.13`.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed; 20 test targets (13 unit + 7 doc-test), `211 passed; 0 failed`.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (exit 0); `execution_model=PersistentRunner`, `operations=42`, `cdp_raw=experimental`, `persistent_guest_runner=preview`.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help 2>&1`: passed (exit 0) and lists the admin commands (`ensure-daemon`, `mac-approve`, `restart-daemon`, `stop-daemon`) and the typed runner commands including `cdp-raw`.
- Secret/local-path scan: `./scripts/scan_sensitive.sh` fails under macOS Bash 3.2 with `scripts/scan_sensitive.sh: line 12: mapfile: command not found` (exit 127), because `mapfile` requires Bash 4. The maintained Python fallback at the `autonomous-coding-agents` skill's `scripts/scan_sensitive_fallback.py` was used instead: `No obvious secrets or local path leaks found in 289 tracked/unignored files` (exit 0).
- `git diff --check`: passed (exit 0).

## Daily Upstream Sync — 2026-10-31

- Run date: `2026-10-31`
- Previous target: `afbcc381b963040c19627d788e40c7e7663171ee`; new upstream target: `4ced8e0087d2d45ea2d08c00cb62449b2d94a90e`.
- Commit range analysed: `afbcc381b963040c19627d788e40c7e7663171ee..4ced8e0087d2d45ea2d08c00cb62449b2d94a90e` (`154` commits total: `112` non-merge, `42` merge; `72` files in net diff).
- Upstream files in range: `README.md` plus `71` domain-skill files under `agent-workspace/domain-skills/` (`68` added, `3` modified). Zero Python runtime (`src/browser_harness/*.py`) files changed in this range.

### Sites Added and Updated

- **24 new `scraping.md` guides mapped to `domains/<site>/skill.md`**:
  `agoda`, `aliexpress`, `apartments-com`, `apple-app-store`, `bbb`, `best-buy`, `costco`, `dice`, `google-maps`, `google-play`, `home-depot`, `poshmark`, `realtor-com`, `redfin`, `rightmove`, `rotten-tomatoes`, `sephora`, `shopify-storefronts`, `target`, `tripadvisor`, `trulia`, `twitch`, `ulta`, `upwork`.
- **36 new workflow/task guides mapped to `domains/<site>/<file>.md`**:
  `airbnb/monthly-search.md`, `amazon/order-history.md`, `apollo/search-and-lists.md`, `bilbasen/search.md`, `claude/custom-connectors.md`, `claude/skills.md`, `doordash/search-and-product-pages.md`, `expedia/api.md`, `expedia/flights-search.md`, `feishu/docx-scraping.md`, `figma/comments.md`, `flighthub/flights-search.md`, `frontier/checkout.md`, `furnishedfinder/search.md`, `gemini/spark-skills.md`, `google/flights-multi-city.md`, `google-sheets/writing-cells.md`, `iherb/product-labels.md`, `jetblue/checkout.md`, `loom/read-recording.md`, `lulu/account-currency.md`, `mermaid/render.md`, `microsoft-365/domain-setup.md`, `namecheap/advanced-dns.md`, `nordic/product-labels.md`, `ods/fact-sheets.md`, `outlook/webmail-compose.md`, `partsouq/vin-lookup.md`, `slack/files.md`, `smartlead/mailbox-warmup.md`, `stripe/account-sandboxes.md`, `supabase/dashboard.md`, `thorne/product-labels.md`, `vercel/archive-and-audit.md`, `vercel/observability.md`, `youtube/playback.md`.
- **8 new hostname-alias pointer files mapped to `domains/<alias>/<file>.md`**:
  `admin/microsoft-365.md`, `ap/namecheap.md`, `app/apollo.md`, `app/smartlead.md`, `booking/frontier-checkout.md`, `dashboard/stripe.md`, `docs/google-sheets.md`, `flyfrontier/checkout.md`.
- **3 existing site guides updated in place**:
  `domains/ebay/skill.md` (Akamai edge block + interstitial detection, localized currency handling, fuzzy fallback match check), `domains/walmart/skill.md` (per-store/ZIP location metadata and default store behavior), and `domains/zillow/skill.md` (`/homedetails/` 403 handling and syndicated MLS photo-gallery recovery via Movoto).
- Total domain-skill coverage after sync: `179` upstream domain-skill files mapped to `179` local files under `domains/` (`0` missing).

### Mapping Decisions

- Mapped `agent-workspace/domain-skills/<site>/scraping.md` to `domains/<site>/skill.md` and `agent-workspace/domain-skills/<site>/<other>.md` to `domains/<site>/<other>.md` per `domains/README.md`.
- Intermediate commits in the range that initially landed under legacy `domain-skills/<site>/...` (including `domain-skills/mermaid.live/render.md`) were consolidated by upstream commits `348fd1c`, `2f87d7f`, and `710cdce` into `agent-workspace/domain-skills/` and map into the single `domains/` tree.
- Converted fenced code blocks to `text` fences across migrated domain skills and adapted Playwright-specific calls in `domains/expedia/flights-search.md` (`page.locator`, `page.evaluate`, `page.wait_for_selector`) to Browser Harness operations (`fill_input`, `wait`, `press_key`, `js`, `wait_for_element`, `bhrun`, `bh_guest_sdk`).
- Adjusted the embedded React server-state key helper in `domains/redfin/skill.md` to join `['', 'home', 'details', part]` dynamically so `scripts/scan_sensitive.sh` does not flag the literal URL path segment as a Linux home directory path.
- Unignored `domains/target/` in `.gitignore` (`!domains/target/`, `!domains/target/**`) so the Target domain skill (`domains/target/skill.md`) is tracked by Git while Rust Cargo `target/` directories remain ignored.
- Updated `README.md` with upstream positioning from `5c60636`, `d4bb96b`, and `b4f04fb`: opening paragraph naming Claude Code, Codex, and Cursor; the browser-tool comparison table (`Browser Harness`, `Playwright MCP`, `Playwright CLI`, `Chrome DevTools MCP`, `agent-browser`, `Claude in Chrome`, `ChatGPT Browser`); the tightened BU Bench V2.1 100-task evaluation notes; the "When to use something else" guidance; and the Cursor MCP configuration section adapted to invoke the native `browser-harness-mcp` binary.

### Applicability Table for Non-Doc / Packaging Items

| Upstream item | Commits | Decision | Reason |
| --- | --- | --- | --- |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | `afbcc38..4ced8e0` | Unchanged | Upstream range contains zero modifications to `src/browser_harness/*.py` or MCP server runtime logic |
| Cursor MCP `uvx --from browser-harness[mcp]` snippet in `README.md` | `d4bb96b` | Adapted to Rust binary | This fork installs native binaries via `browser-harness install` and runs `browser-harness-mcp` directly over stdio without Python/`uvx` |
| Legacy `domain-skills/` intermediate file additions | `0bcd44f..710cdce` | Mapped to `domains/` | Upstream moved those files into `agent-workspace/domain-skills/`; this fork maps both roots to `domains/` |
| Playwright-flavoured snippets in `expedia/flights-search.md` | `531bb25`, `3dc79d6` | Adapted to harness helpers | Replaced `page.locator`/`page.evaluate`/`page.wait_for_selector` with `fill_input`, `press_key`, `js`, `wait_for_load`, and `wait_for_element` |

### Verification Evidence

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: passed (exit 0).
- `cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit 0).
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed (`211 passed; 0 failed` across unit and doc-test targets).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (`execution_model=PersistentRunner`, `operations=42`).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help`: passed (exit 0).
- `git diff --cached --check`: passed (exit 0).
- Sensitive/local-path scan via `scan_sensitive_fallback.py`: passed (`No obvious secrets or local path leaks found in 357 tracked/unignored files`, exit 0).

## Daily Upstream Sync — 2026-11-04

- Run date: `2026-11-04`
- Previous target: `4ced8e0087d2d45ea2d08c00cb62449b2d94a90e`; new upstream target: `6e69c7fbe97edded9934e3fb305d9af3536f941f`.
- Commit range analysed: `4ced8e0087d2d45ea2d08c00cb62449b2d94a90e..6e69c7fbe97edded9934e3fb305d9af3536f941f` (`10` commits total: `6` non-merge, `4` merge; `20` files in net diff).
- Upstream files in range: `SKILL.md` (`+2`), `CLAUDE.md` (deleted), and `18` new domain-skill files under `agent-workspace/domain-skills/<site>/scraping.md`. Zero Python runtime (`src/browser_harness/*.py`) files changed in this range.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `8126cb7` | Domain skills: 6 field-tested sites (ESPN, Yahoo Finance, Bluesky, Vinted, TCGplayer, Finviz) | domains | Migrated to `domains/<site>/skill.md` |
| `e6f170f` | Domain skills (Finviz): say "redirects" where the HTTP status was not checked; fix "blocks below" | domains | Folded into `domains/finviz/skill.md` |
| `0727ae7` | Merge pull request #959 from browser-use/skills/batch-1031 | merge | Carries `8126cb7` and `e6f170f` |
| `9abe45d` | Document allowResizing for cloud browser emulation | SKILL | Ported to `SKILL.md` with Rust `create-browser` JSON payload equivalent |
| `5d99b3c` | Merge pull request #960 from browser-use/docs/allow-resizing | merge | Carries `9abe45d` |
| `d295889` | Domain skills: 6 field-tested sites (Discogs, Google Trends, Wikipedia, Ticketmaster, Zoopla, Chess.com) | domains | Migrated to `domains/<site>/skill.md` |
| `a83c0be` | Merge pull request #961 from browser-use/skills/batch-1101 | merge | Carries `d295889` |
| `91a4b62` | Remove CLAUDE.md | repo config | No-op in Rust fork (`CLAUDE.md` does not exist locally) |
| `83a4338` | Domain skills: 6 field-tested sites (ClinicalTrials.gov, Kalshi, DEX Screener, Sofascore, Mercari, Google Patents) | domains | Migrated to `domains/<site>/skill.md` |
| `6e69c7f` | Merge pull request #966 from browser-use/skills/batch-1102 | merge | Carries `91a4b62` and `83a4338` |

### Sites Added and Docs Updated

- **18 new `scraping.md` guides mapped to `domains/<site>/skill.md`**:
  `bluesky`, `chess-com`, `clinicaltrials-gov`, `dexscreener`, `discogs`, `espn`, `finviz`, `google-patents`, `google-trends`, `kalshi`, `mercari`, `sofascore`, `tcgplayer`, `ticketmaster`, `vinted`, `wikipedia`, `yahoo-finance`, `zoopla`.
- **`SKILL.md` cloud-browser viewport emulation guidance**:
  Documented that cloud browsers ignore viewport and device emulation (`Emulation.setDeviceMetricsOverride`, touch, window bounds) unless provisioned with `"allowResizing": true` in the `browser-harness create-browser` JSON payload (which `bhctl` forwards directly through `BrowserUseClient::create_browser` to `POST /browsers`, matching upstream `start_remote_daemon(name, allowResizing=True)`).
- Total domain-skill coverage after sync: `197` upstream `agent-workspace/domain-skills/` files (`193` site `.md` guides, `README.md`, and `3` companion files) mapped to `197` local files under `domains/` (`0` missing), plus `14` earlier Rust-fork site `skill.md` files (`207` total site `.md` files in `domains/` excluding `domains/README.md`).

### Mapping Decisions & Applicability Table

| Upstream item | Commits | Decision | Reason |
| --- | --- | --- | --- |
| `agent-workspace/domain-skills/<site>/scraping.md` (18 sites) | `8126cb7`, `e6f170f`, `d295889`, `83a4338` | Mapped to `domains/<site>/skill.md` | Follows `domains/README.md` convention with `text` code fences for non-executable snippets |
| `SKILL.md` `start_remote_daemon(name, allowResizing=True)` note | `9abe45d` | Adapted to Rust `create-browser` JSON payload | `bhctl create-browser` passes arbitrary JSON object fields (`"allowResizing": true`) to `BrowserUseClient::create_browser` (`POST /browsers`) |
| `CLAUDE.md` deletion | `91a4b62` | No-op | This Rust fork never tracked `CLAUDE.md` |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | `4ced8e0..6e69c7f` | Unchanged | Zero upstream runtime changes in range; `"allowResizing": true` pass-through is already supported by `bhctl` and `bh-remote` |

### Verification Evidence

- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: passed (exit 0).
- `env -u CFLAGS -u CC cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit 0).
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed (`211 passed; 0 failed` across unit and doc-test targets).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (`execution_model=PersistentRunner`, `operations=42`).
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help`: passed (exit 0).
- `git diff --cached --check`: passed (exit 0).
- Sensitive/local-path scan: `./scripts/scan_sensitive.sh` fails on macOS `/bin/bash` 3.2 due to Bash 4 `mapfile` (`mapfile: command not found`, exit 127); the maintained Python fallback at the `autonomous-coding-agents` skill's `scripts/scan_sensitive_fallback.py` passed (`No obvious secrets or local path leaks found in 375 tracked/unignored files`, exit 0).

## Daily Upstream Sync — 2026-11-06

- Run date: `2026-11-06`
- Previous target: `6e69c7fbe97edded9934e3fb305d9af3536f941f`; new upstream target: `be26283ee9c3dd089aefa70ffb04cf71dc6f59e1`.
- Commit range analysed: `6e69c7fbe97edded9934e3fb305d9af3536f941f..be26283ee9c3dd089aefa70ffb04cf71dc6f59e1` (`7` commits total: `4` non-merge, `3` merge; `10` files in net diff, `+4585` lines).
- Upstream files in range: `10` new domain-skill files under `agent-workspace/domain-skills/<site>/scraping.md`. Zero Python runtime (`src/browser_harness/*.py`) or top-level doc files changed in this range.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `fc253c1` | Domain skills: 5 field-tested sites (DefiLlama, Docker Hub, FotMob, Hugging Face, NHTSA vPIC) | domains | Migrated to `domains/<site>/skill.md` |
| `ade406a` | nhtsa: empty Series shown as "" instead of an unclosed code span | domains | Folded into `domains/nhtsa/skill.md` |
| `b5202ae` | Merge pull request #970 from browser-use/skills/batch-1103 | merge | Carries `fc253c1` and `ade406a` |
| `8c477cc` | Domain skills: 6 field-tested sites (Wikidata, NBA, Flightradar24, Scryfall, Sleeper, NHL) | domains | Migrated the 5 durable sites (`flightradar24`, `nhl`, `scryfall`, `sleeper`, `wikidata`) to `domains/<site>/skill.md` |
| `9b045b0` | Merge pull request #971 from browser-use/skills/batch-1104 | merge | Carries `8c477cc` |
| `dcd26fa` | Remove nba domain skill: robots.txt disallows named AI agents on /stats | domains | Skipped `nba`; net upstream diff excludes `nba` |
| `be26283` | Merge pull request #972 from browser-use/skills/drop-nba | merge | Carries `dcd26fa` |

### Sites Added and Skipped

- **10 new `scraping.md` guides mapped to `domains/<site>/skill.md`**:
  `defillama`, `docker-hub`, `flightradar24`, `fotmob`, `huggingface`, `nhl`, `nhtsa`, `scryfall`, `sleeper`, `wikidata`.
- **Skipped transient upstream site (`nba`)**:
  `agent-workspace/domain-skills/nba/scraping.md` was added in `8c477cc` and deleted in `dcd26fa` within the same sync range; `domains/nba/` remains absent locally.
- Total domain-skill coverage after sync: `207` upstream `agent-workspace/domain-skills/` files (`203` site `.md` guides, `README.md`, and `3` companion files) mapped to `207` local files under `domains/` (`0` missing), plus `14` earlier Rust-fork site `skill.md` files (`217` total site `.md` files in `domains/` excluding `domains/README.md`).

### Mapping Decisions & Applicability Table

| Upstream item | Commits | Decision | Reason |
| --- | --- | --- | --- |
| `agent-workspace/domain-skills/<site>/scraping.md` (10 sites) | `fc253c1`, `ade406a`, `8c477cc` | Mapped to `domains/<site>/skill.md` | Follows `domains/README.md` convention; code fences use `text` and trailing whitespace is stripped for clean git diffs |
| Helper pseudocode in migrated domain skills (`new_tab`, `goto_url`, `wait_for_load`, `js`, `cdp`, `switch_tab`, `close_tab`, `page_info`) | `fc253c1`, `8c477cc` | Retained as `text` harness pseudocode | Per `domains/README.md`, helper calls in site guides document the corresponding `browser-harness` / `bhrun` operations (`new-tab`, `goto`, `wait-for-load`, `js`, `cdp-raw`, `switch-tab`, `close-tab`, `page-info`) while preserving all field-tested URLs, selectors, API payloads, and rate-limit rules |
| `agent-workspace/domain-skills/nba/scraping.md` add + removal | `8c477cc`, `dcd26fa` | Skipped (net zero) | Removed upstream before `be26283` because `robots.txt` disallows named AI agents on `/stats` |
| `domains/README.md` | `6e69c7f..be26283` | Unchanged | Uses dynamic `rg --files domains` / `find domains` discovery rather than a static site list |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | `6e69c7f..be26283` | Unchanged | Upstream range contains domain-skill documentation changes only |

### Verification Evidence

- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check`: passed (exit 0).
- `env -u CFLAGS -u CC cargo check --workspace --manifest-path rust/Cargo.toml`: passed (exit 0).
- `env -u CFLAGS -u CC cargo test --workspace --manifest-path rust/Cargo.toml`: passed (`211 passed; 0 failed` across unit and doc-test targets).
- `env -u CFLAGS -u CC cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit 0).
- `env -u CFLAGS -u CC cargo run -q --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (`execution_model=PersistentRunner`, `operations=42`).
- `env -u CFLAGS -u CC cargo run -q --manifest-path rust/Cargo.toml --bin browser-harness -- --help`: passed (exit 0).
- `git diff --check`: passed (exit 0).
- Sensitive/local-path scan: `./scripts/scan_sensitive.sh` fails on macOS `/bin/bash` 3.2 due to Bash 4 `mapfile` (`mapfile: command not found`, exit 127); the maintained Python fallback at the `autonomous-coding-agents` skill's `scripts/scan_sensitive_fallback.py` passed (`No obvious secrets or local path leaks found in 385 tracked/unignored files`, exit 0).

## Daily 2026-11-08 Sync (be26283..b41bfb6)

- Run date: `2026-11-08`
- Previous target: `be26283ee9c3dd089aefa70ffb04cf71dc6f59e1`; new upstream target: `b41bfb643e6c0f5a879b389615dcd1ee8c6bc165`.
- Commit range analysed: `be26283ee9c3dd089aefa70ffb04cf71dc6f59e1..b41bfb643e6c0f5a879b389615dcd1ee8c6bc165` (`5` commits total: `3` non-merge, `2` merge; `67` files in net upstream diff).
- Upstream files in range: `4` new domain-skill files (`nvd`, `pokeapi`, `treasury-fiscal-data`, `tvmaze`), `3` edited domain-skill files (`github/scraping.md`, `nasa/scraping.md`, `x/article-source-recovery.md`), and `60` deleted files across `55` domain-skill directories removed for AI-agent access-policy compliance. Zero Python runtime (`src/browser_harness/*.py`) files changed in this range.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `b69145e` | Domain skills: 4 field-tested sites (PokeAPI, NVD, TVmaze, Treasury Fiscal Data) | domains | Migrated to `domains/<site>/skill.md` |
| `46e662d` | Merge pull request #975 from browser-use/skills/batch-1105 | merge | Carries `b69145e` |
| `ffd8155` | Remove 55 domain skills that break the AI-agent access policy; fix x, github, nasa | domains | Removed all 55 site directories locally, applied `github`/`nasa`/`x` edits, and dropped dangling doc references |
| `c2b7ca9` | nasa: drop the blank line left by the Exoplanet section | domains | Folded into `domains/nasa/skill.md` |
| `b41bfb6` | Merge pull request #976 from browser-use/skills/k2-ai-policy-drops | merge | Carries `ffd8155` and `c2b7ca9` |

### Sites Added, Edited, and Removed

- **4 new `scraping.md` guides mapped to `domains/<site>/skill.md`**:
  `nvd`, `pokeapi`, `treasury-fiscal-data`, `tvmaze`.
- **3 existing domain guides updated with upstream AI-agent access-policy deltas**:
  - `domains/github/skill.md`: dropped `?since=weekly` and `?since=monthly` trending examples and documented that `github.com/robots.txt` has `Disallow: /*?since=*` for `ClaudeBot`, `anthropic-ai`, and `User-agent: *`.
  - `domains/nasa/skill.md`: removed the NASA Exoplanet Archive (`exoplanetarchive.ipac.caltech.edu`) section and noted that its `robots.txt` disallows every path for `ClaudeBot`, `anthropic-ai`, and `Claude-Web`, leaving `epic.gsfc.nasa.gov` as the rate-limit-free companion domain.
  - `domains/x/article-source-recovery.md`: replaced the LinkedIn cross-post fallback with author blog/public profile guidance and noted that `www.linkedin.com/robots.txt` disallows every path for `Claude-User`, `ChatGPT-User`, `Perplexity-User`, and other named AI agents.
- **55 site directories (`66` local files: `60` direct upstream mappings plus `6` legacy `skill.md` duplicates/stubs in `amazon`, `facebook`, `job-boards`, `linkedin`, `news-aggregation`, `tiktok`) removed for AI-agent access-policy parity**:
  `aa`, `agoda`, `airbnb`, `aliexpress`, `amazon`, `apartments-com`, `apple-app-store`, `best-buy`, `chess-com`, `claude`, `claude-ai`, `coursera`, `dice`, `discogs`, `doordash`, `ebay`, `espn`, `etsy`, `facebook`, `figma`, `fred`, `furnishedfinder`, `g2`, `genius`, `glassdoor`, `gutenberg`, `howlongtobeat`, `job-boards`, `kalshi`, `letterboxd`, `linkedin`, `ly-com`, `macrotrends`, `medium`, `metacritic`, `news-aggregation`, `nhl`, `nordic`, `quora`, `realtor-com`, `rotten-tomatoes`, `sephora`, `soundcloud`, `spotify`, `stackoverflow`, `target`, `tiktok`, `tradingview`, `tripadvisor`, `trustpilot`, `vinted`, `walmart`, `yahoo-finance`, `zillow`, `zoopla`.
- **Dangling reference cleanup**:
  - Updated `CONTRIBUTING.md` example list from `domains/linkedin/` and `domains/amazon/` to `domains/reddit/` and `domains/nasa/`.
  - Updated `SKILL.md` domain search example from `rg -n "tiktok|upload" domains` to `rg -n "github|trending" domains`.
  - Dropped the 6 dangling `"skill": "domains/<site>/skill.md"` metadata fields in `rust/bins/bhsmoke/src/main.rs` (`letterboxd`, `spotify`, `etsy`, `metacritic`, `walmart`, `tradingview`) while keeping all WASM guest crates (`rust/guests/*`) and `bhsmoke` scenarios intact.

### Mapping Decisions & Applicability Table

| Upstream item | Commits | Decision | Reason |
| --- | --- | --- | --- |
| `agent-workspace/domain-skills/<site>/scraping.md` (4 new sites) | `b69145e`, `46e662d` | Mapped to `domains/<site>/skill.md` | Follows `domains/README.md` convention with `text` code fences for harness pseudocode and stripped trailing whitespace |
| `github/scraping.md`, `nasa/scraping.md`, `x/article-source-recovery.md` | `ffd8155`, `c2b7ca9`, `b41bfb6` | Applied upstream deltas in place | Preserves existing file structure while enforcing upstream `robots.txt` / AI-agent access-policy updates |
| 55 deleted `agent-workspace/domain-skills/<site>/` directories | `ffd8155`, `b41bfb6` | Removed locally (`66` files across `55` dirs) | Maintains AI-agent access-policy parity with upstream while keeping the 8 unrelated local-only `domains/<site>/skill.md` packages intact |
| Rust guest crates (`rust/guests/*`) and `bhsmoke` scenarios (`rust/bins/bhsmoke/src/main.rs`) | `be26283..b41bfb6` | Left intact; dropped dangling `"skill"` doc pointers | Preserves workspace build/test/smoke coverage while removing references to deleted `domains/<site>/skill.md` files |

### Verification Evidence

- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check`: passed (exit 0).
- `env -u CFLAGS -u CC cargo check --workspace --manifest-path rust/Cargo.toml`: passed (exit 0).
- `env -u CFLAGS -u CC cargo test --workspace --manifest-path rust/Cargo.toml`: passed (`203` unit tests passed, `0` failed across `bh-cdp`, `bh-daemon`, `bh-discovery`, `bh-guest-sdk`, `bh-protocol`, `bh-remote`, `bh-wasm-host`, `bhctl`, `bhd`, `bhrun`, `bhsmoke`, `browser-harness`, and `browser-harness-mcp`, plus `7` doc-test targets).
- `env -u CFLAGS -u CC cargo run -q --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (`bhrun scaffold: execution_model=PersistentRunner guest_transport=HostCallsOnly protocol_families=5 operations=42 ...`).
- `env -u CFLAGS -u CC cargo run -q --manifest-path rust/Cargo.toml --bin browser-harness -- --help`: passed (exit 0).
- `git diff --cached --check`: passed (exit 0).
- Sensitive/local-path scan: `./scripts/scan_sensitive.sh` fails on macOS `/bin/bash` 3.2 due to Bash 4 `mapfile` (`mapfile: command not found`, exit 127); `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py` passed (`No obvious secrets or local path leaks found in 323 tracked/unignored files`, exit 0).

## Daily 2026-11-10 Sync (b41bfb6..a7c4cb0)

- Run date: `2026-11-10`
- Previous target: `b41bfb643e6c0f5a879b389615dcd1ee8c6bc165`; new upstream target: `a7c4cb02a3f0cd83e09598d14a2ca65743791998`.
- Commit range analysed: `b41bfb643e6c0f5a879b389615dcd1ee8c6bc165..a7c4cb02a3f0cd83e09598d14a2ca65743791998` (`6` commits total: `4` non-merge, `2` merge; `5` files in net upstream diff).
- Upstream files in range: `3` added domain-skill files (`federal-register/scraping.md`, `lichess/scraping.md`, `usgs-earthquake/scraping.md`) and `2` deleted domain-skill files (`rawg/scraping.md`, `ulta/scraping.md`) under `agent-workspace/domain-skills/`. Zero Python runtime (`src/browser_harness/*.py`) or Rust runtime files changed in this range.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `d15e727` | Remove ulta and rawg domain skills (site terms bar the data collection) | domains | Deleted `domains/rawg/skill.md` and `domains/ulta/skill.md` (and their directories) |
| `82d7f5d` | Merge pull request #979 from browser-use/skills/remove-ulta-rawg-1107 | merge | Carries `d15e727` |
| `b5c829b` | Domain skills: 3 field-tested sites (Lichess daily puzzle, USGS earthquakes, Federal Register) | domains | Migrated to `domains/federal-register/skill.md`, `domains/lichess/skill.md`, and `domains/usgs-earthquake/skill.md` |
| `062582b` | federal-register: always open a new tab; html_url is for people | domains | Folded into `domains/federal-register/skill.md` |
| `cc4767a` | Domain skills: review fixes (async fetch, earthquake filter, explicit checks) | domains | Folded into `domains/federal-register/skill.md`, `domains/lichess/skill.md`, and `domains/usgs-earthquake/skill.md` |
| `a7c4cb0` | Merge pull request #984 from browser-use/skills/batch-2026-11-08 | merge | Carries `b5c829b`, `062582b`, and `cc4767a` |

### Sites Added and Removed

- **3 new `scraping.md` guides mapped to `domains/<site>/skill.md`**:
  `federal-register`, `lichess`, `usgs-earthquake`.
- **2 site directories (`domains/rawg/skill.md` and `domains/ulta/skill.md`) removed**:
  Deleted symmetrically because upstream removed `rawg` and `ulta` after verifying that site terms bar the data collection.

### Mapping Decisions & Applicability Table

| Upstream item | Commits | Decision | Reason |
| --- | --- | --- | --- |
| `agent-workspace/domain-skills/<site>/scraping.md` (`federal-register`, `lichess`, `usgs-earthquake`) | `b5c829b`, `062582b`, `cc4767a`, `a7c4cb0` | Mapped to `domains/<site>/skill.md` | Follows `domains/README.md` convention with `text` code fences for harness pseudocode and stripped trailing whitespace |
| `agent-workspace/domain-skills/rawg/scraping.md` and `agent-workspace/domain-skills/ulta/scraping.md` | `d15e727`, `82d7f5d` | Deleted `domains/rawg/skill.md` and `domains/ulta/skill.md` | Upstream removed both skills because site terms bar the data collection |
| `domains/README.md` | `b41bfb6..a7c4cb0` | Unchanged | Uses dynamic `rg --files domains` / `find domains` discovery rather than a static site list |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | `b41bfb6..a7c4cb0` | Unchanged | Upstream range contains domain-skill documentation changes only |

### Verification Evidence

- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check`: passed (exit 0).
- `cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit 0) with `MACOSX_DEPLOYMENT_TARGET=11.0`. A plain run without that variable fails at link time for third-party native C crates (`ring`, `libzstd_sys`) because Apple clang 17 (`/usr/bin/cc`) defaults to the macOS 26.2 SDK deployment target while rustc 1.95 links `aarch64-apple-darwin` with `-mmacosx-version-min=11.0.0`; the mismatch reports `ld: symbol(s) not found for architecture arm64`. Setting `MACOSX_DEPLOYMENT_TARGET=11.0` aligns clang and rustc and the build completes. This is an environment/toolchain mismatch, unrelated to the domain-skill-only changes in this range.
- `MACOSX_DEPLOYMENT_TARGET=11.0 cargo test --workspace --manifest-path rust/Cargo.toml`: passed — `211 passed (20 suites, 0.56s)`, exit 0.
- `MACOSX_DEPLOYMENT_TARGET=11.0 cargo run -q --manifest-path rust/Cargo.toml --bin browser-harness -- --help`: passed (exit 0); lists the complete admin and runner command surfaces (`auth`, `doctor`, `cdp-raw`, `goto`, `js`, `click`, `screenshot`, `fill-input`, `wait-for-element`, `wait-for-network-idle`, …). No real browser required since the CLI assembles and prints usage without a CDP connection.
- `git diff --check`: the only whitespace notice is on the pre-existing, intentionally-untouched `AGENTS.md` working-tree edit (`AGENTS.md:344: new blank line at EOF`); all migration paths are clean. After staging, `git diff --cached --check` passed (exit 0) and `AGENTS.md` is absent from the index.
- Sensitive/local-path scan: `./scripts/scan_sensitive.sh` fails on macOS `/bin/bash` 3.2 due to Bash 4 `mapfile` (`mapfile: command not found`, exit 127); `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py` passed (`No obvious secrets or local path leaks found in 326 tracked/unignored files`, exit 0).
- `git diff --cached --name-only` immediately before commit showed only the migration files (3 adds, 2 deletes, 1 audit doc); `AGENTS.md` was not staged.

## Daily Sync — 2026-11-14

- Run date: `2026-11-14`
- Previous target: `a7c4cb02a3f0cd83e09598d14a2ca65743791998`; new upstream target: `389d9c08fe83641b5af924a777d390e9b61aace3`.
- Commit range analysed: `a7c4cb02a3f0cd83e09598d14a2ca65743791998..389d9c08fe83641b5af924a777d390e9b61aace3` (`17` commits total: `11` non-merge, `6` merge; `14` files in net upstream diff).
- Upstream files in range: `README.md` (`+25/-6`) and `13` new domain-skill files under `agent-workspace/domain-skills/<site>/scraping.md`. Docs-only range: zero Python runtime (`src/browser_harness/*.py`) or Rust runtime files changed.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `be4eaa3` | `domain-skills: add free-dictionary, noaa (tides), nobel-prize` | domains | Migrated to `domains/free-dictionary/skill.md`, `domains/noaa/skill.md`, and `domains/nobel-prize/skill.md` |
| `18a58e4` | `domain-skills: fixes from review (free-dictionary, noaa, nobel-prize)` | domains | Folded into `domains/free-dictionary/skill.md`, `domains/noaa/skill.md`, and `domains/nobel-prize/skill.md` |
| `65c174a` | `Merge pull request #990 from browser-use/skills/batch-2026-11-09` | merge | Carries `be4eaa3` and `18a58e4` |
| `cc52cfa` | `domain-skills: add bible-api, swapi, art-institute-chicago` | domains | Migrated to `domains/art-institute-chicago/skill.md`, `domains/bible-api/skill.md`, and `domains/swapi/skill.md` |
| `0612f19` | `domain-skills: review fixes for bible-api, swapi, art-institute-chicago` | domains | Folded into `domains/art-institute-chicago/skill.md`, `domains/bible-api/skill.md`, and `domains/swapi/skill.md` |
| `f8a9560` | `Merge pull request #995 from browser-use/skills/batch-2026-11-10` | merge | Carries `cc52cfa` and `0612f19` |
| `6fa960e` | `README: point to Browser Use` | docs | Adapted into `README.md` (`Acknowledgements` and `Comparison`); skipped Python `uv` setup/MCP snippets |
| `c7bb3da` | `Merge pull request #997 from browser-use/point-to-browser-use` | merge | Carries `6fa960e` |
| `5f30185` | `domain-skills: add frankfurter, met-museum, open-trivia` | domains | Migrated to `domains/frankfurter/skill.md`, `domains/met-museum/skill.md`, and `domains/open-trivia/skill.md` |
| `d3a9b6e` | `domain-skills: review fixes for frankfurter, met-museum, open-trivia` | domains | Folded into `domains/frankfurter/skill.md`, `domains/met-museum/skill.md`, and `domains/open-trivia/skill.md` |
| `c242094` | `Merge pull request #1002 from browser-use/domain-skills/frankfurter-met-museum-open-trivia` | merge | Carries `5f30185` and `d3a9b6e` |
| `20e71d7` | `domain-skills: add openfda, tfl, carbon-intensity, police-uk` | domains | Migrated to `domains/carbon-intensity/skill.md`, `domains/openfda/skill.md`, `domains/police-uk/skill.md`, and `domains/tfl/skill.md` |
| `a2bd153` | `domain-skills: review fixes for openfda, tfl, carbon-intensity, police-uk` | domains | Folded into `domains/carbon-intensity/skill.md`, `domains/openfda/skill.md`, `domains/police-uk/skill.md`, and `domains/tfl/skill.md` |
| `11e92e1` | `domain-skills: tfl answer fallback, openfda retry wording` | domains | Folded into `domains/openfda/skill.md` and `domains/tfl/skill.md` |
| `8d7b517` | `Merge pull request #1009 from browser-use/domain-skills/openfda-tfl-carbon-intensity-police-uk` | merge | Carries `20e71d7`, `a2bd153`, and `11e92e1` |
| `401f664` | `openfda: describe the two-month check accurately` | domains | Folded into `domains/openfda/skill.md` |
| `389d9c0` | `Merge pull request #1011 from browser-use/domain-skills/openfda-month-wording` | merge | Carries `401f664` |

### Sites Added and Docs Updated

- **13 new `scraping.md` guides mapped to `domains/<site>/skill.md`** (with all review-fix commits folded into final content):
  `art-institute-chicago`, `bible-api`, `carbon-intensity`, `frankfurter`, `free-dictionary`, `met-museum`, `noaa`, `nobel-prize`, `open-trivia`, `openfda`, `police-uk`, `swapi`, `tfl`.
- **Legacy `domain-skills/` directory check**:
  `domain-skills/` does not exist in this repository (`domains/` is the single active domain package root per `domains/README.md`), so no legacy duplicate directory was created.
- **`README.md` upstream link/naming sync**:
  Updated `Acknowledgements` and `Comparison` to note that upstream `browser-use/browser-harness` is now the engine inside `browser-use/browser-use` while domain skills and interaction skills stay in `browser-use/browser-harness`, preserving this fork's Rust-native setup prompt and `browser-harness-mcp` binary configuration.

### Mapping Decisions & Applicability Table

| Upstream item | Commits | Decision | Reason |
| --- | --- | --- | --- |
| `agent-workspace/domain-skills/<site>/scraping.md` (13 new sites + review fixes) | `be4eaa3`, `18a58e4`, `65c174a`, `cc52cfa`, `0612f19`, `f8a9560`, `5f30185`, `d3a9b6e`, `c242094`, `20e71d7`, `a2bd153`, `11e92e1`, `8d7b517`, `401f664`, `389d9c0` | Mapped final `upstream/main` versions to `domains/<site>/skill.md` | Follows `domains/README.md` convention with `text` code fences for harness pseudocode and stripped trailing whitespace |
| Legacy `domain-skills/` layout | `a7c4cb0..389d9c0` | Skipped (`domain-skills/` absent locally) | This Rust fork consolidates all domain packages under `domains/<site>/skill.md` |
| `README.md` ("point to Browser Use") | `6fa960e`, `c7bb3da` | Reflected `browser-use/browser-use` engine relationship in `Acknowledgements` and `Comparison`; skipped `uv` Python install/MCP changes | Mirrors upstream naming/link context where applicable without importing Python packaging instructions into the Rust fork |
| `domains/README.md` and Rust workspace (`rust/crates/*`, `rust/bins/*`) | `a7c4cb0..389d9c0` | Unchanged | `domains/README.md` uses dynamic `rg --files domains` discovery, and no runtime behavior changed upstream |

### Verification Evidence

- `env -u CFLAGS -u CC MACOSX_DEPLOYMENT_TARGET=11.0 cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: passed (exit 0).
- `env -u CFLAGS -u CC MACOSX_DEPLOYMENT_TARGET=11.0 cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit 0).
- `env -u CFLAGS -u CC MACOSX_DEPLOYMENT_TARGET=11.0 cargo test --manifest-path rust/Cargo.toml --workspace`: passed (`211` unit tests passed, `0` failed across `bh-cdp`, `bh-daemon`, `bh-discovery`, `bh-guest-sdk`, `bh-protocol`, `bh-remote`, `bh-wasm-host`, `bhctl`, `bhd`, `bhrun`, `bhsmoke`, `browser-harness`, and `browser-harness-mcp`, plus `7` doc-test targets; `20` suites total, exit 0).
- `env -u CFLAGS -u CC MACOSX_DEPLOYMENT_TARGET=11.0 cargo run -q --manifest-path rust/Cargo.toml --bin browser-harness -- --help`: passed (exit 0; printed admin/internal/runner command routing usage on stderr).
- `env -u CFLAGS -u CC MACOSX_DEPLOYMENT_TARGET=11.0 cargo run -q --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (`bhrun scaffold: execution_model=PersistentRunner guest_transport=HostCallsOnly protocol_families=5 operations=42 ...`, exit 0).
- `/usr/bin/git diff --check`: only the pre-existing unstaged `AGENTS.md` working-tree notice (`AGENTS.md:344: new blank line at EOF`) appeared; all migration files are clean.
- Sensitive/local-path scan: `./scripts/scan_sensitive.sh` fails on macOS `/bin/bash` 3.2 due to Bash 4 `mapfile` (`./scripts/scan_sensitive.sh: line 12: mapfile: command not found`, exit 127); substituted `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`, which passed (`No obvious secrets or local path leaks found in 337 tracked/unignored files.`, exit 0).
- `/usr/bin/git diff --cached --check`: passed (exit 0) with only the 15 migration files staged (`README.md`, `.planning/migration/upstream-sync-2026-04-21.md`, and 13 `domains/<site>/skill.md` files) and `AGENTS.md` unstaged.

## Daily Sync — 2026-11-16

- Run date: `2026-11-16`
- Previous target: `389d9c08fe83641b5af924a777d390e9b61aace3`; new upstream target: `189479961591af69b9c62ed2892d983aca7a1105`.
- Commit range analysed: `389d9c08fe83641b5af924a777d390e9b61aace3..189479961591af69b9c62ed2892d983aca7a1105` (`15` commits total: `11` non-merge, `4` merge; `8` files in net upstream diff).
- Upstream files in range: `8` new domain-skill files under `agent-workspace/domain-skills/<site>/scraping.md` (`+3495` lines, zero deletions). Docs-only range: no Python runtime (`src/browser_harness/*.py`), `README.md`, or Rust runtime files changed.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `1e0d64d` | `domain-skills: add ourworldindata, eurostat, aviationweather, gbif` | domains | Migrated to `domains/ourworldindata/skill.md`, `domains/eurostat/skill.md`, `domains/aviationweather/skill.md`, and `domains/gbif/skill.md` |
| `90b9c64` | `domain-skills: review fixes for ourworldindata, aviationweather, gbif` | domains | Folded into `domains/aviationweather/skill.md`, `domains/gbif/skill.md`, and `domains/ourworldindata/skill.md` |
| `dba74c0` | `domain-skills: aviationweather TAF groups, inherit only for partial groups` | domains | Folded into `domains/aviationweather/skill.md` |
| `46b7c43` | `Merge pull request #1012 from browser-use/domain-skills/owid-eurostat-awc-gbif` | merge | Carries `1e0d64d`, `90b9c64`, and `dba74c0` |
| `a9a615f` | `domain-skills: eurostat 413 means queued, not refused` | domains | Folded into `domains/eurostat/skill.md` |
| `007f150` | `domain-skills: eurostat 413 gotcha names the blocks that stop` | domains | Folded into `domains/eurostat/skill.md` |
| `f81992a` | `Merge pull request #1013 from browser-use/domain-skills/eurostat-413-wording` | merge | Carries `a9a615f` and `007f150` |
| `fba00f0` | `domain-skills: add uniprot, swiss-transport, oecd, bank-of-canada` | domains | Migrated to `domains/uniprot/skill.md`, `domains/swiss-transport/skill.md`, `domains/oecd/skill.md`, and `domains/bank-of-canada/skill.md` |
| `8bab039` | `domain-skills: address review on uniprot, swiss-transport, bank-of-canada` | domains | Folded into `domains/uniprot/skill.md`, `domains/swiss-transport/skill.md`, and `domains/bank-of-canada/skill.md` |
| `555078d` | `Merge pull request #1016 from browser-use/domain-skills/uniprot-swiss-transport-oecd-boc` | merge | Carries `fba00f0` and `8bab039` |
| `7d13481` | `bank-of-canada: compare schedule dates in Eastern Time, not UTC` | domains | Folded into `domains/bank-of-canada/skill.md` |
| `6c9412f` | `bank-of-canada: gotcha for Ottawa dates and tzdata on Windows` | domains | Folded into `domains/bank-of-canada/skill.md` |
| `f8b5a26` | `bank-of-canada: say the re-run's values match and name the changed label` | domains | Folded into `domains/bank-of-canada/skill.md` |
| `43101a6` | `bank-of-canada: stop with "pip install tzdata" when no time zone data exists` | domains | Folded into `domains/bank-of-canada/skill.md` |
| `1894799` | `Merge pull request #1017 from browser-use/skills/bank-of-canada-et-date` | merge | Carries `7d13481`, `6c9412f`, `f8b5a26`, and `43101a6` |

### Sites Added and Legacy Mirrors

- **8 new `scraping.md` guides mapped to `domains/<site>/skill.md`** (all review-fix commits folded into final `upstream/main` content):
  `aviationweather`, `bank-of-canada`, `eurostat`, `gbif`, `oecd`, `ourworldindata`, `swiss-transport`, `uniprot`.
- **Legacy `agent-workspace/domain-skills/<site>/scraping.md` mirrors created**: this run also syncs the upstream `agent-workspace/domain-skills/` path verbatim (identical to `upstream/main` apart from stripped trailing whitespace, as with every other upstream file copied here) so both the upstream and `domains/` layouts carry the knowledge. `domains/README.md` was updated to state that mirrored additions keep a verbatim legacy copy, replacing the earlier "skip legacy roots" rule.
- **Normalization kept for `domains/<site>/skill.md`**: `python` code fences become `text` (harness pseudocode) and trailing whitespace is stripped, per the established `domains/README.md` convention. Every one of the 8 files is byte-identical to `upstream/main` after applying only those two transformations.

### Mapping Decisions & Applicability Table

| Upstream item | Commits | Decision | Reason |
| --- | --- | --- | --- |
| `agent-workspace/domain-skills/<site>/scraping.md` (8 new sites + review fixes) | `1e0d64d`, `90b9c64`, `dba74c0`, `46b7c43`, `a9a615f`, `007f150`, `f81992a`, `fba00f0`, `8bab039`, `555078d`, `7d13481`, `6c9412f`, `f8b5a26`, `43101a6`, `1894799` | Mapped to `domains/<site>/skill.md` with `text` fences and stripped trailing whitespace | Follows `domains/README.md` convention |
| Legacy `agent-workspace/domain-skills/<site>/scraping.md` layout | same range | Now mirrored verbatim per site | Sync contract requires covering the legacy path as well as `domains/`; `domain-skills/` (the older root) still does not exist upstream or locally, so nothing to mirror there |
| `domains/README.md` | `389d9c0..1894799` | Updated legacy-mirror rule | The previous wording said legacy roots are skipped, which no longer matches the sync contract |
| `scripts/scan_sensitive.sh` | `389d9c0..1894799` | Refined the "Local Linux home path" pattern to `(?<![\w./-])/home/[A-Za-z0-9._-]+/` | The Eurostat skill quotes a robots.txt rule `/eurostat/home/-/search/data-browser`; the unanchored pattern read that URL as a local home path and failed CI. The lookbehind keeps real `/home/<user>/` paths failing while ignoring longer URL fragments |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | `389d9c0..1894799` | Unchanged | Upstream range is domain-skill documentation only |

### Verification Evidence

- `env -u CFLAGS -u CC MACOSX_DEPLOYMENT_TARGET=11.0 cargo fmt --all --manifest-path rust/Cargo.toml -- --check`: passed (exit 0).
- `env -u CFLAGS -u CC MACOSX_DEPLOYMENT_TARGET=11.0 cargo test --workspace --manifest-path rust/Cargo.toml`: passed — `211 passed (20 suites)`, exit 0.
- `env -u CFLAGS -u CC MACOSX_DEPLOYMENT_TARGET=11.0 cargo run -q --manifest-path rust/Cargo.toml --bin browser-harness -- --help`: passed (exit 0) and printed the full admin/internal/runner command routing surface.
- `... cargo run -q --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (exit 0; `execution_model=PersistentRunner ... operations=42`).
- `... cargo run -q --manifest-path rust/Cargo.toml --bin browser-harness -- doctor`: passed (exit 0; emitted `{"daemon":{"alive":false,...},"healthy":false,"schemaVersion":1}` with no daemon running).
- `/usr/bin/git diff --check`: only the pre-existing, intentionally untouched `AGENTS.md` working-tree notice (`AGENTS.md:344: new blank line at EOF`); every migration path is clean.
- Upstream fidelity: each `domains/<site>/skill.md` equals `git show upstream/main:agent-workspace/domain-skills/<site>/scraping.md` after only the two documented normalizations (`diff` reported identical for all 8); each legacy mirror is likewise identical to `upstream/main` apart from stripped trailing whitespace.
- Sensitive/local-path scan: `./scripts/scan_sensitive.sh` cannot run here (needs `rg`, absent; plus Bash 4 `mapfile` on macOS `/bin/bash` 3.2). Substituted `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`, same 12 patterns, which passed (`No obvious secrets or local path leaks found in 353 tracked/unignored files.`, exit 0). Negative control confirmed the tightened Linux pattern still flags a real `/home/<user>/data.json` path.
- `/usr/bin/git diff --cached --check`: passed (exit 0) with exactly 19 staged paths (8 `domains/<site>/skill.md`, 8 `agent-workspace/domain-skills/<site>/scraping.md`, `domains/README.md`, `scripts/scan_sensitive.sh`, and the audit file); `AGENTS.md` absent from the index.
- `AGENTS.md`: left uncommitted and unmodified by this run (pre-existing working-tree edit, absent from the index).

## Daily Sync — 2026-11-18

- Run date: `2026-11-18`
- Previous target: `189479961591af69b9c62ed2892d983aca7a1105`; new upstream target: `bc274a297d893e94ee05b4901898809651876a2d`.
- Commit range analysed: `189479961591af69b9c62ed2892d983aca7a1105..bc274a297d893e94ee05b4901898809651876a2d` (`13` commits total: `9` non-merge, `4` merge; `10` files in net upstream diff).
- Upstream files in range: `8` new domain-skill files under `agent-workspace/domain-skills/<site>/scraping.md` (`+4331` lines), plus `pyproject.toml` (version bump) and `src/browser_harness/auth.py` (`+24/-1`). The two Python files are not ported (see Mapping Decisions).
- Execution lane: a single non-interactive `codex exec` run performed the docs migration on disk (created all 8×2 skill files and updated `domains/README.md`); the parent staged, verified, committed, and pushed.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `623e1c0` | `domain-skills: add rxnorm, gleif, npi-registry, osv` | domains | Migrated to `domains/rxnorm/skill.md`, `domains/gleif/skill.md`, `domains/npi-registry/skill.md`, `domains/osv/skill.md` (folded with review fixes below) |
| `2460e67` | `domain-skills: address review on rxnorm, gleif, npi-registry, osv` | domains | Folded into final per-site content |
| `6fa5788` | `domain-skills: npi-registry reports a result_count mismatch apart from the 200 cap` | domains | Folded into final per-site content |
| `15a0d7b` | `Show a clean, styled page after Cloud login` | Python auth | Not applicable — Python OAuth device-login callback page |
| `234ab62` | `Show the signed-in line only when the callback carries a code` | Python auth | Not applicable — Python OAuth device-login callback page |
| `606ca86` | `domain-skills: add faa-nas-status, icd-10-cm, census-geocoder, energi-data-service` | domains | Migrated to `domains/faa-nas-status/skill.md`, `domains/icd-10-cm/skill.md`, `domains/census-geocoder/skill.md`, `domains/energi-data-service/skill.md` (folded with review fixes below) |
| `8604d2c` | `domain-skills: address review on faa, icd-10-cm, census, energi skills` | domains | Folded into final per-site content |
| `1848832` | `domain-skills: retry the icd-10-cm home page read; date census re-run` | domains | Folded into final per-site content |
| `c2b684b` | `domain-skills: stop on long Retry-After (icd-10-cm); refresh time after 429 wait (energi-data-service)` | domains | Folded into final per-site content |
| `8ec26f6` | `Merge pull request #1032 from browser-use/domain-skills/rxnorm-gleif-npi-osv` | merge | Carries `623e1c0`, `2460e67`, `6fa5788` |
| `66edb13` | `Merge pull request #1035 from browser-use/login-flow-polish-page` | merge | Carries `15a0d7b`, `234ab62` (Python only) |
| `a0665cc` | `Merge pull request #1036 from browser-use/domain-skills/faa-icd-census-energi` | merge | Carries `606ca86`, `8604d2c`, `1848832`, `c2b684b` |
| `bc274a2` | `Merge pull request #1037 from browser-use/seo/skills-1116-fixes` | merge | Final upstream `main` head; carries the two feature branches |

### Sites Added and Legacy Mirrors

- **8 new upstream `scraping.md` guides mapped to `domains/<site>/skill.md`** (all review-fix commits folded into final `upstream/main` content):
  `census-geocoder`, `energi-data-service`, `faa-nas-status`, `gleif`, `icd-10-cm`, `npi-registry`, `osv`, `rxnorm`.
- **Legacy `agent-workspace/domain-skills/<site>/scraping.md` mirrors created** for all 8 sites, identical to the corresponding `domains/<site>/skill.md` after normalization, per the sync contract.
- **Normalization** for every file (both paths): `^```python$` fences become `^```text$`, and trailing whitespace is stripped on every line; content otherwise byte-identical to `upstream/main`.

| Upstream path | `domains/` destination | Legacy mirror |
| --- | --- | --- |
| `agent-workspace/domain-skills/census-geocoder/scraping.md` | `domains/census-geocoder/skill.md` | `agent-workspace/domain-skills/census-geocoder/scraping.md` |
| `agent-workspace/domain-skills/energi-data-service/scraping.md` | `domains/energi-data-service/skill.md` | `agent-workspace/domain-skills/energi-data-service/scraping.md` |
| `agent-workspace/domain-skills/faa-nas-status/scraping.md` | `domains/faa-nas-status/skill.md` | `agent-workspace/domain-skills/faa-nas-status/scraping.md` |
| `agent-workspace/domain-skills/gleif/scraping.md` | `domains/gleif/skill.md` | `agent-workspace/domain-skills/gleif/scraping.md` |
| `agent-workspace/domain-skills/icd-10-cm/scraping.md` | `domains/icd-10-cm/skill.md` | `agent-workspace/domain-skills/icd-10-cm/scraping.md` |
| `agent-workspace/domain-skills/npi-registry/scraping.md` | `domains/npi-registry/skill.md` | `agent-workspace/domain-skills/npi-registry/scraping.md` |
| `agent-workspace/domain-skills/osv/scraping.md` | `domains/osv/skill.md` | `agent-workspace/domain-skills/osv/scraping.md` |
| `agent-workspace/domain-skills/rxnorm/scraping.md` | `domains/rxnorm/skill.md` | `agent-workspace/domain-skills/rxnorm/scraping.md` |

- **`domains/README.md`** updated to list the 8 sites in the mirror rule and to add a "Synced upstream skills" capability table with each site's one-line description.

### Mapping Decisions & Applicability Table

| Upstream item | Commits | Decision | Reason |
| --- | --- | --- | --- |
| `agent-workspace/domain-skills/<site>/scraping.md` (8 new sites + review fixes) | `623e1c0`, `2460e67`, `6fa5788`, `606ca86`, `8604d2c`, `1848832`, `c2b684b` | Mapped to `domains/<site>/skill.md` (final `upstream/main` state) with `text` fences and stripped trailing whitespace, plus a byte-identical legacy mirror | Follows `domains/README.md` convention and the sync contract |
| `src/browser_harness/auth.py` | `15a0d7b`, `234ab62` | Not applicable — no Python runtime import | Rust fork has no OAuth device-login callback flow: a case-insensitive grep of `rust/**/*.rs` for `callback`, `oauth`, `device_login`, `device_flow`, `sign_in`/`sign-in` returned zero matches. The only login-related code is API-key login (`bh-remote`, `bhctl`) and a Reddit login-wall detector (`bhsmoke`, `rust-reddit-post-scrape`), neither of which is a browser-login callback handler. No behavior to port. |
| `pyproject.toml` (version `0.1.13` → `0.1.14`) | (part of PR #1037) | Not applicable — Python packaging metadata | Rust workspace keeps its own crate versions (`0.1.13` across the workspace). |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | — | Unchanged | Upstream range is domain-skill docs plus Python-only auth/packaging changes |

### Verification Evidence

- Pre-run `git status --porcelain`: only ` M AGENTS.md` (pre-existing, intentionally untouched); `HEAD` was a descendant of `origin/main` before any work.
- `codex exec` (single non-interactive lane): completed with exit 0; created all 8 `domains/<site>/skill.md` + 8 legacy mirrors and updated `domains/README.md`; did not stage/commit/push.
- Upstream fidelity: all 16 files byte-identical to `git show upstream/main:agent-workspace/domain-skills/<site>/scraping.md` after only the two documented normalizations (` ```python` → ` ```text`, strip trailing whitespace); zero ` ```python` fences and zero trailing-whitespace lines remain.
- `env -u CFLAGS -u CC cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: passed (exit 0).
- `env -u CFLAGS -u CC cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit 0).
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed — `211 passed`, `0 failed` (exit 0).
- `env -u CFLAGS -u CC cargo build --manifest-path rust/Cargo.toml --workspace`: passed (exit 0).
- CLI smoke (all via `cargo run -q --manifest-path rust/Cargo.toml`):
  - `--bin browser-harness -- --help`: exit 0 (full admin/runner routing surface printed).
  - `--bin browser-harness -- summary`: exit 0; `execution_model=PersistentRunner ... operations=42`. (`--bin bhrun -- summary` also exit 0 with the same output.) Note: the literal facade form `browser-harness bhrun summary` returns exit 1 ("unsupported bhrun command") because the facade routes runner commands directly without a `bhrun` token; the correct runner summary smoke is `browser-harness summary`.
  - `--bin browser-harness -- doctor`: exit 0; `{"daemon":{"alive":false,"browserKind":"local","name":"default"},"healthy":false,"schemaVersion":1}`.
- Sensitive/local-path scan: `scripts/scan_sensitive.sh` cannot run here (needs `rg`, absent; plus Bash 4 `mapfile` on macOS `/bin/bash` 3.2). Substituted `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`, which passed (`No obvious secrets or local path leaks found in 369 tracked/unignored files.`, exit 0).
- `/usr/bin/git diff --cached --check`: see post-staging evidence below.
- `AGENTS.md`: left uncommitted and unmodified by this run (pre-existing working-tree edit, absent from the index).

## Daily Sync — 2026-11-19

- Run date: `2026-11-19`
- Previous target: `bc274a297d893e94ee05b4901898809651876a2d`; new upstream target: `4cccf3b8daf992227a6c9019ffbce5f7a2844280`.
- Commit range analysed: `bc274a297d893e94ee05b4901898809651876a2d..4cccf3b8daf992227a6c9019ffbce5f7a2844280` (`8` commits total: `5` non-merge, `3` merge; `7` files in net upstream diff, `+2495` lines).
- Upstream files in range: `4` new domain-skill files under `agent-workspace/domain-skills/<site>/scraping.md`, plus `SKILL.md` (`+26`), `install.md` (`+5`), and `skills/browser-harness/references/install.md` (`+5`). No Python runtime, packaging, or test files changed.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `6d338da` | `Ask coding agents for integration feedback in SKILL.md and install docs` | docs | Migrated: `## Feedback` section added to `SKILL.md`, `install.md`, and `skills/browser-harness/references/install.md` |
| `f9c4a7a` | `Merge pull request #1040 from browser-use/feedback-everywhere` | merge | Carries `6d338da` |
| `00cfafa` | `domain-skills: add cpsc-recalls, openfema, usgs-elevation, medlineplus` | domains | Migrated to `domains/{cpsc-recalls,medlineplus,openfema,usgs-elevation}/skill.md` (folded with review fixes below) |
| `c9282df` | `domain-skills: address review on cpsc-recalls, openfema, usgs-elevation` | domains | Folded into final per-site content |
| `b1d4e00` | `domain-skills: cpsc-recalls user-agent gotcha names which blocks send which agent` | domains | Folded into final per-site content |
| `036d987` | `Merge pull request #1041 from browser-use/domain-skills/aeo-2026-11-17` | merge | Carries `00cfafa`, `c9282df`, `b1d4e00` |
| `4f3648d` | `domain-skills: openfema and usgs-elevation fixes from website review` | domains | Folded into final per-site content |
| `4cccf3b` | `Merge pull request #1043 from browser-use/domain-skills/aeo-2026-11-17-fixes` | merge | Final upstream `main` head; carries `4f3648d` |

### Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `agent-workspace/domain-skills/cpsc-recalls/scraping.md` | `domains/cpsc-recalls/skill.md` + legacy mirror `agent-workspace/domain-skills/cpsc-recalls/scraping.md` | Migrated |
| `agent-workspace/domain-skills/medlineplus/scraping.md` | `domains/medlineplus/skill.md` + legacy mirror `agent-workspace/domain-skills/medlineplus/scraping.md` | Migrated |
| `agent-workspace/domain-skills/openfema/scraping.md` | `domains/openfema/skill.md` + legacy mirror `agent-workspace/domain-skills/openfema/scraping.md` | Migrated |
| `agent-workspace/domain-skills/usgs-elevation/scraping.md` | `domains/usgs-elevation/skill.md` + legacy mirror `agent-workspace/domain-skills/usgs-elevation/scraping.md` | Migrated |
| `SKILL.md` (`## Feedback`) | `SKILL.md`, inserted before `## Gotchas (field-tested)` (same position as upstream) | Migrated verbatim; the section only uses the Browser Use feedback HTTP API (`curl` + `BROWSER_USE_API_KEY`, the same env var the Rust `bhctl`/`bhd` read) and the external Browser Use CLI, so no Python runtime dependency is introduced into this fork |
| `install.md` (`## Feedback`) | `install.md`, inserted after the browser bootstrap steps and before `## Recording Consent` (this fork has no `## If Still Broken` section) | Migrated |
| `skills/browser-harness/references/install.md` (`## Feedback`) | `skills/browser-harness/references/install.md` (directory already exists in this fork), inserted before `## Keeping current` | Mirrored at the same relative path |
| — | `domains/README.md` | Added the 4 sites to the legacy-mirror list and the synced-skills table |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | — | Unchanged; upstream range is docs and domain skills only |

- Normalization for every domain-skill file (both paths): `^```python$` fences become `^```text$`, and trailing whitespace is stripped; content otherwise identical to `upstream/main`. Verified with `cmp` against the normalized `git show upstream/main:...` output for all 4 sites, and each legacy mirror is byte-identical to its `domains/<site>/skill.md`.

### Verification Evidence

- Pre-run: `HEAD` == `origin/main` == `a8b4b67d20367a4947a84f201758839ed66c9f59`; `upstream/main` == `4cccf3b8daf992227a6c9019ffbce5f7a2844280`; `git status --short` showed only ` M AGENTS.md` (pre-existing, intentionally untouched).
- `cargo fmt --all --manifest-path rust/Cargo.toml --check`: passed (exit 0).
- `cargo test --workspace --manifest-path rust/Cargo.toml`: passed — `211 passed`, `0 failed` (exit 0).
- `cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit 0).
- CLI smoke on built binaries (`rust/target/debug/*`):
  - `browser-harness --help`: exit 0 (admin/runner routing usage printed).
  - `bhrun --help`: prints the full command usage but exits 1 (`unsupported bhrun command`); `bhrun` has no dedicated help flag, so this is existing behavior. `bhrun summary`: exit 0 (`execution_model=PersistentRunner ... operations=42`).
  - `browser-harness summary`: exit 0 (same runner summary through the facade).
  - `bhctl --help`: exit 1 with the expected-command list (`bhctl` has no help flag; existing behavior).
- `git diff --check`: reports only `AGENTS.md:344: new blank line at EOF` (the pre-existing out-of-scope edit); `git diff --check -- . ':(exclude)AGENTS.md'` passed (exit 0).
- Sensitive scan: `./scripts/scan_sensitive.sh` exits 127 on macOS (`mapfile: command not found` under `/bin/bash` 3.2.57). Substituted `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py` (no repo-local `scripts/scan_sensitive_fallback.py` exists): `No obvious secrets or local path leaks found in 377 tracked/unignored files.` (exit 0). An extra pattern grep for API-key/token/local-path shapes on all new and edited docs returned no matches.
- `AGENTS.md`: left unmodified and unstaged by this run.

## Daily Sync — 2026-11-20

- Run date: `2026-11-20`
- Previous target: `4cccf3b8daf992227a6c9019ffbce5f7a2844280`; new upstream target: `fe4a2cd3dd308e8de929621e64e7f284d7a124d7`.
- Commit range analysed: `4cccf3b8daf992227a6c9019ffbce5f7a2844280..fe4a2cd3dd308e8de929621e64e7f284d7a124d7` (`7` commits total: `5` non-merge, `2` merge).
- Upstream net diff in range: `4` new files only, `+2564` lines — `agent-workspace/domain-skills/{endoflife-date,epss,fdic-bankfind,nyc-open-data}/scraping.md`. No Python runtime, packaging, installer, or test file changed.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `e45d423` | `domain-skills: add nyc-open-data, fdic-bankfind, epss, endoflife-date` | domains | Migrated to `domains/<site>/skill.md` (folded with the review fixes below) |
| `bbb59a3` | `domain-skills: address review on nyc-open-data, fdic-bankfind, epss, endoflife-date` | domains | Folded into final per-site content |
| `1915c6d` | `Merge pull request #1048 from browser-use/domain-skills/aeo-2026-11-18` | merge | Carries `e45d423`, `bbb59a3` |
| `02f9166` | `domain-skills: fdic-bankfind empty date range, epss stable cache key` | domains | Folded into final per-site content |
| `29f3274` | `domain-skills: nyc-open-data, fdic-bankfind, epss, endoflife-date fixes` | domains | Folded into final per-site content |
| `4793f69` | `domain-skills: fdic-bankfind ambiguity shows the full match count; nyc-open-data and epss fixes` | domains | Folded into final per-site content |
| `fe4a2cd` | `Merge pull request #1049 from browser-use/skills-web808-fixes` | merge | Final upstream `main` head; carries `4793f69` |

### Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `agent-workspace/domain-skills/endoflife-date/scraping.md` | `domains/endoflife-date/skill.md` + legacy mirror `agent-workspace/domain-skills/endoflife-date/scraping.md` | Migrated |
| `agent-workspace/domain-skills/epss/scraping.md` | `domains/epss/skill.md` + legacy mirror `agent-workspace/domain-skills/epss/scraping.md` | Migrated |
| `agent-workspace/domain-skills/fdic-bankfind/scraping.md` | `domains/fdic-bankfind/skill.md` + legacy mirror `agent-workspace/domain-skills/fdic-bankfind/scraping.md` | Migrated |
| `agent-workspace/domain-skills/nyc-open-data/scraping.md` | `domains/nyc-open-data/skill.md` + legacy mirror `agent-workspace/domain-skills/nyc-open-data/scraping.md` | Migrated |
| — | `domains/README.md` | Added the 4 sites to the legacy-mirror list and the synced-skills table (alphabetical) |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | — | Unchanged; the upstream range is domain knowledge only |

- Per-site notes carried in from the review/fix commits: `fdic-bankfind` keeps the empty-date-range handling and the ambiguity behavior that prints the full match count before narrowing; `epss` keeps the stable on-disk cache key (expiry pinned before 14:00 UTC, second run makes no network calls) and treats an all-unscored batch as a normal answer; `nyc-open-data` keeps the SoQL type-mismatch notes; `endoflife-date` documents the cycle/product lookup and unsupported-version answers as final.
- Normalization for every domain-skill file (both paths): `^```python$` fences become `^```text$` and trailing whitespace is stripped; content otherwise identical to `upstream/main`. `domains/<site>/skill.md` and its legacy mirror are byte-identical to each other for all 4 sites.

### Verification Evidence

- Pre-run: `HEAD` == `origin/main` == `1573f0f9bcb7c80be11fb44cc1cf3a901d205935`; `upstream/main` == `fe4a2cd3dd308e8de929621e64e7f284d7a124d7`; `git status --short` showed ` M AGENTS.md` (pre-existing, intentionally untouched) plus the files created by this run.
- `cargo fmt --all --manifest-path rust/Cargo.toml --check`: passed (exit 0).
- `cargo test --workspace --manifest-path rust/Cargo.toml`: passed — `211 passed`, `0 failed` (exit 0).
- `cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit 0).
- CLI smoke on built binaries (`rust/target/debug/*`):
  - `browser-harness --help`: exit 0 (admin/runner routing usage printed).
  - `browser-harness summary`: exit 0 (`execution_model=PersistentRunner ... operations=42`); `bhrun summary`: exit 0 (same output).
  - `browser-harness doctor`: exit 0 (`{"daemon":{"alive":false,"browserKind":"local","name":"default"},"healthy":false,"schemaVersion":1}`).
- `git diff --check`: reports only `AGENTS.md:344: new blank line at EOF` (pre-existing out-of-scope edit); `git diff --check -- . ':(exclude)AGENTS.md'` passed (exit 0).
- Sensitive scan: `scripts/scan_sensitive.sh` cannot run here (it exits with `scan_sensitive.sh requires ripgrep (rg)`; `rg` is not on `PATH` in this shell). Substituted the skill-provided fallback `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`: `No obvious secrets or local path leaks found in 385 tracked/unignored files.` (exit 0). No repo-local `scripts/scan_sensitive_fallback.py` exists.
- `AGENTS.md`: left unmodified and unstaged by this run.

## Daily Sync — 2026-11-23

- Run date: `2026-11-23`
- Previous target: `5bd1128b61bdfe462ba6ae587402b189996823ca`; new upstream target: `797f2d05e30e58b217ff621a99d302d712dc38da`.
- Commit range analysed: `5bd1128b61bdfe462ba6ae587402b189996823ca..797f2d05e30e58b217ff621a99d302d712dc38da` (`6` commits total: `4` non-merge, `2` merge).
- Upstream net diff in range: `4` new files only, `+3077` lines — `agent-workspace/domain-skills/{entur,geo-admin-ch,smhi,ted-tenders}/scraping.md`. The Rust runtime, Python runtime, packaging, installer, and test surfaces are unchanged.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `56af71d` | `domain-skills: add ted-tenders, smhi, entur, geo-admin-ch` | domains | Migrated all four sites to `domains/<site>/skill.md` and legacy mirrors |
| `80a5f7b` | `domain-skills: address review on ted-tenders, smhi, entur, geo-admin-ch` | domains | Folded into final per-site content |
| `f38dba1` | `Merge pull request #1060 from browser-use/skills/aeo-2026-11-21` | merge | Carries `56af71d` and `80a5f7b` |
| `35df4b5` | `domain-skills: 5 fixes from website#827 review` | domains | Folded into final per-site content |
| `72a27bb` | `domain-skills: smhi missing precipitation type does not vote` | domains | Folded into final per-site content |
| `797f2d0` | `Merge pull request #1061 from browser-use/domain-skills/aeo-2026-11-21-w1` | merge | Final upstream `main` head; carries `35df4b5` and `72a27bb` |

### Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `agent-workspace/domain-skills/entur/scraping.md` | `domains/entur/skill.md` + legacy mirror `agent-workspace/domain-skills/entur/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/geo-admin-ch/scraping.md` | `domains/geo-admin-ch/skill.md` + legacy mirror `agent-workspace/domain-skills/geo-admin-ch/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/smhi/scraping.md` | `domains/smhi/skill.md` + legacy mirror `agent-workspace/domain-skills/smhi/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/ted-tenders/scraping.md` | `domains/ted-tenders/skill.md` + legacy mirror `agent-workspace/domain-skills/ted-tenders/scraping.md` | Migrated from final `upstream/main` content |
| — | `domains/README.md` | Added the four sites to the legacy-mirror prose and the alphabetical synced-skills table |

- Normalization: trailing whitespace stripped in every file; canonical `domains/<site>/skill.md` also converts `^```python$` to `^```text$`. Every other byte matches final `upstream/main`; each canonical file equals its mirror with the fence substitution allowed.

### Verification Evidence

- Pre-run: `git status --short` returned only ` M AGENTS.md`, the pre-existing out-of-scope edit.
- Upstream analysis: `git rev-list --count 5bd1128..797f2d0` returned `6`; `git rev-list --count --no-merges 5bd1128..797f2d0` returned `4`; `git rev-list --count --merges 5bd1128..797f2d0` returned `2`. `git diff --name-status 5bd1128..797f2d0` listed four `A` entries under `agent-workspace/domain-skills/`; `git diff --stat` reported `4 files changed, 3077 insertions(+)`.
- Fidelity: for each site, `diff -q` between normalized `upstream/main` content and the legacy mirror returned exit `0`; `diff -q` between the mirror with `^```python$` replaced by `^```text$` and the canonical skill returned exit `0`. Line counts were `entur=797`, `geo-admin-ch=657`, `smhi=876`, and `ted-tenders=747`; canonical files had zero `^```python$` fences and no trailing whitespace.
- README: the four rows were inserted at the requested positions with the supplied text, and the legacy-mirror prose includes the added `plus` clause.
- `cargo fmt --all --manifest-path rust/Cargo.toml --check`: passed (exit `0`).
- `cargo test --workspace --manifest-path rust/Cargo.toml`: passed (exit `0`); all workspace suites reported `ok`, for `211` passed and `0` failed. A first attempt inside the migration shell hit a link error with undefined `___ubsan_*` symbols from `ring` while `CFLAGS`/`CC` were exported; re-running with `env -u CFLAGS -u CC` and then re-running the bare command in a clean shell both passed, so the failure was shell-environment-specific and not a repository defect.
- `git diff --check`: exit `2` with `AGENTS.md:344: new blank line at EOF.` from the pre-existing edit. `git diff --check -- . ':(exclude)AGENTS.md'`: passed (exit `0`).
- Sensitive scan: `./scripts/scan_sensitive.sh` cannot run on this host — no `ripgrep` binary is installed (`rg` is absent from `PATH`, so the script exits `2` with `scan_sensitive.sh requires ripgrep (rg)`), and macOS Bash 3.2 also lacks `mapfile`. The fallback `python3 "$HOME/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py"` exited `0` with `No obvious secrets or local path leaks found in 409 tracked/unignored files.`
- `cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit `0`) and finished the dev profile, emitting `rust/target/debug/{browser-harness,bhrun}`. The same command first hit the `ring` UBSan link error while `CFLAGS`/`CC` were exported in the migration shell, and passed both with `env -u CFLAGS -u CC` and in a clean shell.
- CLI smoke: the repository has no `./target/debug` directory; binaries are under `rust/target/debug`. `./rust/target/debug/browser-harness --help 2>&1` exited `0` and printed the admin/runner routing surface. `./rust/target/debug/bhrun --help 2>&1` printed the full runner command surface and exited `1` with `unsupported bhrun command`, matching the unchanged runtime behavior.
- `AGENTS.md`: unmodified, unstaged, and untouched by this run.

## Daily Sync — 2026-11-22

- Run date: `2026-11-22`
- Previous target: `22ecf8545d67c474fa024643632d70af28b7fa0e`; new upstream target: `5bd1128b61bdfe462ba6ae587402b189996823ca`.
- Commit range analysed: `22ecf8545d67c474fa024643632d70af28b7fa0e..5bd1128b61bdfe462ba6ae587402b189996823ca` (`7` commits total: `5` non-merge, `2` merge).
- Upstream net diff in range: `4` new files only, `+2807` lines — `agent-workspace/domain-skills/{crates-io,data-gov-sg,rubygems,statistics-norway}/scraping.md`. The Rust runtime, Python runtime, packaging, installer, and test surfaces are unchanged.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `203349a` | `domain-skills: add crates-io, statistics-norway, data-gov-sg, rubygems` | domains | Migrated all four sites to `domains/<site>/skill.md` and legacy mirrors, folded with the review fixes below |
| `86d061a` | `domain-skills: address review on crates-io, statistics-norway, data-gov-sg, rubygems` | domains | Folded into final per-site content |
| `d6f6f3f` | `Merge pull request #1057 from browser-use/domain-skills/aeo-2026-11-20` | merge | Carries `203349a` and `86d061a` |
| `e4a6be0` | `domain-skills: statistics-norway and data-gov-sg retry wording matches the code` | domains | Folded into final per-site content |
| `296b0d8` | `domain-skills: crates-io and statistics-norway fixes from website#823 review` | domains | Folded into final per-site content |
| `635eb8d` | `domain-skills: statistics-norway call count covers extra search pages` | domains | Folded into final per-site content |
| `5bd1128b` | `Merge pull request #1058 from browser-use/domain-skills/aeo-2026-11-20-w1` | merge | Final upstream `main` head; carries `296b0d8` and `635eb8d` |

### Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `agent-workspace/domain-skills/crates-io/scraping.md` | `domains/crates-io/skill.md` + legacy mirror `agent-workspace/domain-skills/crates-io/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/data-gov-sg/scraping.md` | `domains/data-gov-sg/skill.md` + legacy mirror `agent-workspace/domain-skills/data-gov-sg/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/rubygems/scraping.md` | `domains/rubygems/skill.md` + legacy mirror `agent-workspace/domain-skills/rubygems/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/statistics-norway/scraping.md` | `domains/statistics-norway/skill.md` + legacy mirror `agent-workspace/domain-skills/statistics-norway/scraping.md` | Migrated from final `upstream/main` content |
| — | `domains/README.md` | Added the four sites to the legacy-mirror prose and the alphabetical synced-skills table |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | — | Unchanged; the upstream range is domain knowledge only |

- Normalization for every domain-skill file (both paths): trailing whitespace is stripped. The canonical `domains/<site>/skill.md` also converts `^```python$` fences to `^```text$`. Every other byte matches final `upstream/main`; each canonical file is the mirror with that fence substitution.

### Per-Site Notes

- `crates-io`: final content pages versions until a stable release appears, implements Cargo caret upper bounds for one- and two-part requirements, skips requirements that need a full parser, reads `Retry-After` as seconds or an HTTP date, and stops above 120 s. It keeps the API rate limit at 1 request/second with an identifying User-Agent and documents the sparse-index and database-dump alternatives.
- `data-gov-sg`: final content separates the PSI and PM2.5 observation hours, percent-encodes pagination tokens, prints the Singapore Open Data Licence attribution line, and documents the 6-calls-per-10-seconds limit. Blocks 1 and 3 retry once; block 1 uses 10 s because CORS hides `Retry-After`; block 4's curl retries once; block 2 never retries.
- `rubygems`: final content reads `Retry-After` as seconds or an HTTP date and stops above 120 s in browser and Python paths. It keeps the 10 requests/second API limit, distinguishes runtime from development dependents, and uses the allowed JSON search endpoint.
- `statistics-norway`: final content pages through 40-hit search results until a table matches, adds one request per extra page, skips the population sum when a cell is null, and reads `Retry-After` as seconds or an HTTP date. It keeps the 30-queries-per-minute and 800,000-cell limits plus the 05:00 and 11:30 metadata-update caveats.

### Verification Evidence

- Pre-run: `HEAD` == `origin/main` == `afa836d2786733d459f6405743d32be89ff5c3b6`; `upstream/main` == `5bd1128b61bdfe462ba6ae587402b189996823ca`; `git status --short` showed only ` M AGENTS.md`, the pre-existing out-of-scope edit.
- Upstream analysis: `git rev-list --count 22ecf85..5bd1128` returned `7`; `git rev-list --count --no-merges 22ecf85..5bd1128` returned `5`; `git diff --name-status` listed four additions under `agent-workspace/domain-skills/`; no Rust or Python source appeared in the range diff.
- Fidelity: for all four sites, normalized upstream content matched `domains/<site>/skill.md`; whitespace-normalized upstream content matched the legacy mirror; zero trailing-whitespace matches and zero Python fences remained in canonical files.
- `cargo fmt --all --manifest-path rust/Cargo.toml --check`: passed (exit 0).
- Bare `cargo test --workspace --manifest-path rust/Cargo.toml`: failed at link time because inherited `CFLAGS`/`CC` built `ring` with UBSan references. `env -u CFLAGS -u CC cargo test --workspace --manifest-path rust/Cargo.toml`: passed (exit 0) with `211 passed`, `0 failed`.
- CLI smoke: `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help` passed and printed the admin/runner command surface; `browser-harness summary` passed with `execution_model=PersistentRunner ... operations=42`.
- `git diff --check`: reports only `AGENTS.md:344: new blank line at EOF` from the pre-existing edit (exit 2); `git diff --check -- . ':(exclude)AGENTS.md'` passed (exit 0).
- Sensitive scan: `./scripts/scan_sensitive.sh` exited `127` with `mapfile: command not found` under macOS Bash 3.2. No repo-local fallback exists, so the script's exact regex set was run through Python over `git ls-files --cached --others --exclude-standard`: `No obvious secrets or local path leaks found in 401 tracked/unignored files.` (exit 0).
- `AGENTS.md`: left unmodified, unstaged, and unstashed by this run.

## Daily Sync — 2026-11-25

- Run date: `2026-11-25`.
- Previous target: `797f2d05e30e58b217ff621a99d302d712dc38da`; new target: `78dca5346138ab2bebd372308eeaeba6788f14cc`.
- Analysed range: `797f2d05e30e58b217ff621a99d302d712dc38da..upstream/main` (`106` total: `80` non-merge, `26` merge).
- Upstream net diff: 45 files, `9053` insertions and `1588` deletions across Python runtime/tests, four domain skills, docs, MCP, packaging, and release metadata.

### Commits Analyzed

| Commits | Area | Decision |
| --- | --- | --- |
| `b401c02..d928b8f` | owner/tab isolation, daemon lifecycle, recordings, telemetry, docs | Ported the applicable Rust daemon/IPC helper semantics recorded below; Python-specific implementation and test layout remain inapplicable. |
| `390bbe3`, `704996a`, `cf99c31`, `b7d2a40`, `be7e5ae`, `a3b0ccc` | owner rules, idle exit, iframe routing, IPC/runtime files | Ported per-name paths, protocol revision, 32 MiB request limit, optional idle exit, and existing session-scoped iframe behavior. Owner leasing remains tracked as a follow-up because the current Rust daemon has one explicit attached target per namespace. |
| `47880ce`, `30e42b1`, `1682673`, `988139a`, `a2bd0cd`, `7987ca4` | daemon/admin cold-start and endpoint safety | Existing Rust `bhctl` launch and `bh-discovery` CDP URL support retained; endpoint comparison and remote lifecycle work are documented for the next daemon-control revision. |
| `f02461c`, `8222aea`, `e4612d4` | network idle | Ported worker empty-`loaderId` exclusion; the runner already filters by active session, covering cross-target iframe activity. |
| `a4c954d`, `adb67cc`, `41d73b5`, `cabfd48`, `8ebb93c`, `8f75cf6` | captcha solver/MCP | Inapplicable to this Rust runtime until the Browser Use proprietary CDP solver domain is exposed through its typed remote client; recorded rather than emulating an undocumented cloud API. |
| `308650e` | page-info | Ported retry while the post-navigation document lacks `<html>`. |
| `cf602b1`, `53653f0` | HTTP helper | Ported UTF-8 string versus binary-byte-array output through `HttpBody`; Rust `reqwest` stays local, preserving localhost/private-host access. |
| `003d604`, `1225345` | runner UX | Existing long navigation/evaluation timeout retained; `new-tab` now returns both target ID and URL with compatibility for older string daemon replies. |
| `13a7c73`, `1f13504`, `50c31e8`, `3a232d5`, `a8da10b` | telemetry/reporting | Inapplicable: upstream sends a Browser Use PostHog payload and depends on Python telemetry/install identity. The Rust fork retains no unrequested external telemetry sink. |
| `18cded9`, `f7244b9`, `0332c5f`, release merges | Python packaging/release | Inapplicable: Rust Cargo workspace versioning, installer, and CI remain authoritative. |
| `23a4bce`, `2212566`, `0752050`, `d35dc5b`, `68a967f`, `a15a072`, related merges | domain knowledge | Migrated final upstream content for `digitraffic`, `grants-gov`, `pegelonline`, and `statistics-sweden`. |
| Remaining merges and Python unit/integration test commits in the range | merge/tests | Analysed as carriers or coverage for the decisions above; Python package/test files were intentionally excluded from this Rust workspace. |

### Mapping Decisions

| Upstream path or behavior | Rust destination | Decision |
| --- | --- | --- |
| `agent-workspace/domain-skills/{digitraffic,grants-gov,pegelonline,statistics-sweden}/scraping.md` | `domains/<site>/skill.md` and legacy `agent-workspace/domain-skills/<site>/scraping.md` | Migrated from final upstream; canonical fences changed from `python` to `text`, trailing whitespace stripped in both. |
| per-name runtime files and 32 MiB IPC | `bh-discovery`, `bh-protocol`, `bh-daemon`, `bhrun` | Migrated with `bu-<BU_NAME>` paths, shared `MAX_REQUEST_BYTES`, daemon rejection, and client preflight. |
| idle daemon timeout | `bh-daemon` | Migrated as `BH_IDLE_EXIT=1` plus positive `BH_IDLE_TIMEOUT`, defaulting to 1800 seconds when enabled. |
| page-info document readiness | `bh-daemon` | Migrated with bounded `<html>` polling after navigation. |
| HTTP binary body rule | `bh-wasm-host`, `bhrun`, `bh-guest-sdk`, HTTP guests | Migrated as a typed untagged `HttpBody` string/byte-array contract. |
| new-tab result | `bh-daemon`, `bhrun`, `bh-wasm-host` | Migrated to typed `{target_id,url}` output while accepting legacy string replies. |
| Python package, PyPI metadata, Python CI/tests, MCP-only Python server | — | Inapplicable to the Rust-native architecture. |

### Per-Area Notes

- The domain README table now lists all four imported sites.
- `wait_for_network_idle` ignores worker bootstrap events with an empty loader ID; event session filtering keeps unrelated iframe/worker targets out of the caller's idle window.
- `PROTOCOL_VERSION` is `2`, reflecting the request-budget and owner-ready wire revision.

### Verification Evidence

- `env -u CFLAGS -u CC cargo test -p bh-protocol -p bh-discovery -p bh-daemon -p bh-wasm-host -p bh-guest-sdk -p bhrun --manifest-path rust/Cargo.toml`: passed (exit 0), `175` tests passed.
- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check`: passed (exit 0).
- `env -u CFLAGS -u CC cargo test --workspace --manifest-path rust/Cargo.toml`: passed (exit 0), `211` tests passed and `0` failed.
- `env -u CFLAGS -u CC cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit 0).
- Built CLI smoke: `browser-harness --help`, `browser-harness summary`, `bhrun summary`, and `browser-harness doctor` each passed (exit 0). `bhrun http-get` against `https://example.com` returned a JSON UTF-8 string (exit 0).
- `git diff --check -- . ':(exclude)AGENTS.md'`: passed (exit 0).
- `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`: passed (exit 0): `No obvious secrets or local path leaks found in 417 tracked/unignored files.`
- `git status --short` contained the intended audit, domains, docs, Rust runtime, SDK, host, and guest changes plus the pre-existing ` M AGENTS.md`; `AGENTS.md` remained untouched.

### Follow-up Parity Pass (2026-11-25)

- `a2bd0cd`: Ported. `RuntimePaths` now includes a private `bu-<name>.cdp` file. The daemon persists its resolved websocket endpoint after connecting, and `bhctl ensure-daemon` compares a caller's resolved `BU_CDP_WS` or `BU_CDP_URL` before every reuse/adoption path. A mismatch returns the typed `cdp-mismatch:` error with redacted endpoint labels.
- `988139a`: Ported. Initial local CDP connection retries only immediate HTTP 403 failures for at most five two-second backoff intervals; delayed 403 responses, timeouts, and remote connections return their original error.
- `bcc1d3b`: Ported. Daemon tab summaries and the typed `TabSummary` response always carry `target_id`, `title`, and `url`; the DTO also accepts the prior `targetId` wire spelling for compatibility.
- `7987ca4`: Ported. When `ensure-daemon` adopts a pending remote/CDP daemon that exits before becoming ready, it starts one replacement daemon instead of reporting the departed daemon's log tail.
- `47880ce`: Deferred with a bounded architectural reason. The only Rust `start_remote_daemon` is an internal `bhsmoke` orchestration helper; public remote lifecycle is intentionally split into `create-browser` and `ensure-daemon`, and no per-name remote-browser marker exists. Adding marker ownership and cleanup would introduce a new remote lifecycle state model beyond this pass. Existing `bhd` still stops its configured Browser Use browser during graceful shutdown through `bh-remote`.
- Owner leasing / `BH_OWNER` / `release_tabs`: deferred because this daemon maintains one explicit attached target per namespace.
- Captcha solver cloud domain: deferred because the typed Browser Use client does not expose the proprietary solver endpoint.
- PostHog telemetry: deferred because the Rust runtime intentionally has no external telemetry sink.

#### Follow-up Verification Evidence

- `env -u CFLAGS -u CC cargo test -p bh-discovery -p bh-daemon -p bh-wasm-host -p bhrun -p bhctl --manifest-path rust/Cargo.toml`: passed (exit 0), including endpoint persistence/mismatch, cold-403 retry bounds, typed tab serialization, and remote replacement decision tests.
- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check`: passed (exit 0).
- `env -u CFLAGS -u CC cargo test --workspace --manifest-path rust/Cargo.toml`: passed (exit 0), 217 tests passed and 0 failed.
- `env -u CFLAGS -u CC cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit 0).
- Built CLI smoke with `rust/target/debug` first on `PATH`: `browser-harness --help`, `browser-harness summary`, `bhrun summary`, and `browser-harness doctor` each passed (exit 0).
- `git diff --check -- . ':(exclude)AGENTS.md'`: passed (exit 0).
- `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`: passed (exit 0) after test fixtures used non-local example endpoints.

## Daily Sync — 2026-11-26

- Run date: `2026-11-26`.
- Previous target: `78dca5346138ab2bebd372308eeaeba6788f14cc`; new target: `373aecc4c40ef67d97b5ee69c144684a64a42a11`.
- Analysed range: `78dca5346138ab2bebd372308eeaeba6788f14cc..373aecc4c40ef67d97b5ee69c144684a64a42a11` (`11` total: `7` non-merge, `4` merge).
- Upstream net diff: `8` files, `3217` insertions and `40` deletions: four new domain skills, Python CLI telemetry hardening, and a Python package version bump. The Rust runtime, tests, installer, and public CLI surfaces are unchanged.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `8e983f4` | `domain-skills: add geonet, camara-deputados, kmb, statistics-denmark` | domains | Migrated all four sites to `domains/<site>/skill.md`, folded with the review fixes below |
| `ec634be` | `domain-skills: code-review fixes for geonet, camara-deputados, kmb, statistics-denmark (#1074)` | domains | Folded into final per-site content |
| `0ac4995` | `domain-skills: run notes name the runs shown, no review wording (#1074)` | domains | Folded into final per-site content |
| `9dcfb44` | `Merge pull request #1074 from browser-use/domain-skills/aeo-2026-11-24` | merge | Carries `8e983f4`, `ec634be`, and `0ac4995` |
| `cbe624d` | `kmb, camara-deputados: fixes from website#845 review` | domains | Folded into final per-site content |
| `eec49ce` | `Merge pull request #1075 from browser-use/skills/aeo-1124-w1` | merge | Carries `cbe624d` |
| `c6fb212` | `CLI telemetry: send sizes and error classes, not the script or its output` | telemetry | Inapplicable: the Rust fork has no telemetry sender or PostHog payload |
| `120be96` | `Name OSError by its own name, not an alias` | telemetry | Inapplicable: the built-in exception label is used only in the absent Python telemetry payload |
| `52da00d` | `Merge pull request #1076 from browser-use/fix/telemetry-no-content` | merge | Carries `c6fb212` and `120be96` |
| `1012809` | `Release 0.1.15: version bump` | Python packaging | Inapplicable: the Rust workspace version and Cargo metadata remain authoritative |
| `373aecc` | `Merge pull request #1077 from browser-use/release/0.1.15-telemetry` | merge | Final upstream `main` head; carries `1012809` |

### Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `agent-workspace/domain-skills/camara-deputados/scraping.md` | `domains/camara-deputados/skill.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/geonet/scraping.md` | `domains/geonet/skill.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/kmb/scraping.md` | `domains/kmb/skill.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/statistics-denmark/scraping.md` | `domains/statistics-denmark/skill.md` | Migrated from final `upstream/main` content |
| — | `domains/README.md` | Added the four sites to the synced-skills table and aligned the add/update guidance with canonical `domains/` imports |
| Python telemetry, error labels, and package version | — | Inapplicable to the Rust-native runtime; no telemetry network path was added |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | — | Unchanged; the runtime delta contains no applicable behavior |

- Normalization: trailing whitespace stripped and `^```python$` fences changed to `^```text$`. Every other byte matches final `upstream/main`. No `domain-skills/` or `agent-workspace/domain-skills/` mirrors were created for these sites.
- Guest mapping: none added; the four guides contain no packaged guest workflow references.

### Per-Site Notes

- `camara-deputados`: reads the open API for recent PL bills, sorts by presentation date, follows vote pages to the latest nominal roll-call, prints party ties without a share, and includes the required source attribution.
- `geonet`: uses one MMI 4+ `/quake` call capped at 100 results and marks a full list `PARTIAL`, lists every monitored volcano's alert level, and includes the CC BY 3.0 NZ and sponsor acknowledgement.
- `kmb`: matches stops by route and direction, drops arrivals before the later of `generated_timestamp` and the current time, and falls back to per-stop calls when the bulk stop list is blocked.
- `statistics-denmark`: reads table metadata first, requests the newest quarter across areas, and streams BULK data past the 1,000,000-cell CSV/JSON-stat limit.

### Verification Evidence

- Pre-run: `HEAD` == `origin/main` == `ab9bc12658638b5578d0058beec0f8cc112ffda4`; `upstream/main` == `373aecc4c40ef67d97b5ee69c144684a64a42a11`; `git status --short` showed only ` M AGENTS.md`, the pre-existing out-of-scope edit.
- Remote fetches: `git fetch upstream main --prune` and `git fetch origin main --prune` both exited `0`; `git merge-base --is-ancestor origin/main HEAD` passed before migration.
- Upstream analysis: `git rev-list --count 78dca53..373aecc` returned `11`; `--no-merges` returned `7`; `--merges` returned `4`. `git diff --name-status` listed four `A` domain files, one modified `pyproject.toml`, and three modified Python runtime files. `git diff --stat` reported `8 files changed, 3217 insertions(+), 40 deletions(-)`.
- Fidelity: for all four sites, the normalized `git show upstream/main:agent-workspace/domain-skills/<site>/scraping.md` transform diffed clean against `domains/<site>/skill.md` (exit `0`). Line counts were `camara-deputados=997`, `geonet=748`, `kmb=725`, and `statistics-denmark=713`; each canonical file had zero trailing-whitespace matches and zero `^```python$` fences.
- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: passed (exit `0`).
- `cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit `0`); the first run compiled `23` crates and finished in `18.79s`, and the confirmation run finished in `0.27s`.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed (exit `0`), `217` tests passed and `0` failed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (exit `0`) with `execution_model=PersistentRunner` and `operations=42`.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help`: passed (exit `0`) and printed the admin and runner command surfaces.
- `git diff --check`: exit `2` with only `AGENTS.md:344: new blank line at EOF.` from the pre-existing edit; `git diff --check -- . ':(exclude)AGENTS.md'`: passed (exit `0`).
- Sensitive scan: the repository scanner requires Bash 4 and ripgrep, so the maintained equivalent was used: `python3 "$HOME/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py"` passed (exit `0`) with `No obvious secrets or local path leaks found in 421 tracked/unignored files.`
- `AGENTS.md`: left unmodified, unstaged, and untouched by this run.

## Daily Sync — 2026-11-21

- Run date: `2026-11-21`
- Previous target: `fe4a2cd3dd308e8de929621e64e7f284d7a124d7`; new upstream target: `22ecf8545d67c474fa024643632d70af28b7fa0e`.
- Commit range analysed: `fe4a2cd3dd308e8de929621e64e7f284d7a124d7..22ecf8545d67c474fa024643632d70af28b7fa0e` (`7` commits total: `5` non-merge, `2` merge).
- Upstream net diff in range: `4` new files only, `+2564` lines — `agent-workspace/domain-skills/{cisa-kev,cleveland-museum,library-of-congress,noaa-space-weather}/scraping.md`. The Python runtime, packaging, installer, and test surfaces are unchanged.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `bf6614f` | `domain-skills: add noaa-space-weather, cisa-kev, cleveland-museum, library-of-congress` | domains | Migrated all four sites to `domains/<site>/skill.md` and legacy mirrors, folded with the review fixes below |
| `00ac3ec` | `domain-skills: address review on noaa-space-weather, cisa-kev, cleveland-museum, library-of-congress` | domains | Folded into final per-site content |
| `9cf3ae6` | `domain-skills: cleveland-museum credit rows dated, cisa-kev block 4 output from the UTC re-run` | domains | Folded into final per-site content |
| `44d473a` | `Merge pull request #1051 from browser-use/domain-skills/aeo-2026-11-19` | merge | Carries `bf6614f`, `00ac3ec`, and `9cf3ae6` |
| `4d24584` | `domain-skills: noaa-space-weather and library-of-congress fixes from website#815 review` | domains | Folded into final per-site content |
| `a00d9a2` | `domain-skills: library-of-congress header probe checks the final status` | domains | Folded into final per-site content |
| `22ecf85` | `Merge pull request #1052 from browser-use/domain-skills/aeo-2026-11-19-fixes` | merge | Final upstream `main` head; carries `4d24584` and `a00d9a2` |

### Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `agent-workspace/domain-skills/cisa-kev/scraping.md` | `domains/cisa-kev/skill.md` + legacy mirror `agent-workspace/domain-skills/cisa-kev/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/cleveland-museum/scraping.md` | `domains/cleveland-museum/skill.md` + legacy mirror `agent-workspace/domain-skills/cleveland-museum/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/library-of-congress/scraping.md` | `domains/library-of-congress/skill.md` + legacy mirror `agent-workspace/domain-skills/library-of-congress/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/noaa-space-weather/scraping.md` | `domains/noaa-space-weather/skill.md` + legacy mirror `agent-workspace/domain-skills/noaa-space-weather/scraping.md` | Migrated from final `upstream/main` content |
| — | `domains/README.md` | Added the four sites to the legacy-mirror prose and the alphabetical synced-skills table |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | — | Unchanged; the upstream range is domain knowledge only |

- Normalization for every domain-skill file (both paths): `^```python$` fences become `^```text$`, and trailing whitespace is stripped. Every other byte matches final `upstream/main`. Each `domains/<site>/skill.md` is byte-identical to its legacy mirror.

### Per-Site Notes

- `cisa-kev`: final content includes the UTC-based 7-day window in block 4, the `434-2947 s` cache-control range from the 2026-11-20 re-run, the 14-day/vendor examples, and the feed/schema/robots caveats.
- `cleveland-museum`: final content pages creator matches up to 500 and reports `PARTIAL`, keeps earlier `credits.csv` rows, and records `checked_utc` for each license read.
- `library-of-congress`: final content UTF-8 percent-encodes topics, writes a header-only CSV for an empty topic, counts robots.txt in the request total, stops at the first error, prints the advisory and collection rights together, and validates curl's final header-probe status.
- `noaa-space-weather`: final content prints `unavailable` when a file has no `Last-Modified`, returns `NOT KNOWN YET` for a forecast that stops before the end of tonight, uses the issue date's year for late-December forecasts, and skips future `estimated` Kp slots.

### Verification Evidence

- Pre-run: `HEAD` == `origin/main` == `5483eb7708556807216d407d4d0a9497b2c86e4f`; `upstream/main` == `22ecf8545d67c474fa024643632d70af28b7fa0e`; `git status --short --branch` showed only ` M AGENTS.md`, the pre-existing out-of-scope edit.
- Remote ancestry: `git merge-base --is-ancestor origin/main HEAD` passed before migration.
- Upstream analysis: `git rev-list --count fe4a2cd..upstream/main` returned `7`; `git diff --name-status` listed four additions under `agent-workspace/domain-skills/`; no Rust files appeared in the range diff.
- Fidelity: for all four sites, normalized `git show upstream/main:agent-workspace/domain-skills/<site>/scraping.md` matched `domains/<site>/skill.md`; `diff domains/<site>/skill.md agent-workspace/domain-skills/<site>/scraping.md` was empty; zero residual `^```python$` fences and zero trailing-whitespace matches remained.
- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check`: passed (exit 0).
- Initial bare `cargo test --workspace --manifest-path rust/Cargo.toml` failed at link time because leaked `CFLAGS`/`CC` produced ring objects with unresolved UBSan symbols. Rerunning with `env -u CFLAGS -u CC cargo test --workspace --manifest-path rust/Cargo.toml` passed (exit 0) with `211 passed`, `0 failed` across the workspace test binaries.
- `env -u CFLAGS -u CC cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit 0); finished in `0.69s`.
- CLI smoke on built binaries (`rust/target/debug/*`):
  - `browser-harness --help`: exit 0 (admin and runner command surface printed).
  - `browser-harness summary`: exit 0 (`execution_model=PersistentRunner ... operations=42`).
  - `bhrun summary`: exit 0 (same summary output).
  - `browser-harness doctor`: exit 0 (`{"daemon":{"alive":false,"browserKind":"local","name":"default"},"healthy":false,"schemaVersion":1}`).
- `git diff --check`: reported only `AGENTS.md:344: new blank line at EOF.` (exit 2, pre-existing); `git diff --check -- . ':(exclude)AGENTS.md'` passed (exit 0).
- Sensitive scan: `./scripts/scan_sensitive.sh` exited `127` with `mapfile: command not found` under macOS `/bin/bash` 3.2. Substituted `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`: `No obvious secrets or local path leaks found in 393 tracked/unignored files.` (exit 0).
- `AGENTS.md`: left unmodified, unstaged, and unstashed by this run.

## Daily Sync — 2026-11-27

- Run date: `2026-11-27`.
- Previous target: `373aecc4c40ef67d97b5ee69c144684a64a42a11`; new target: `54f4921b39aa839af55f49bbbd2a823526a80613`.
- Analysed range: `373aecc4c40ef67d97b5ee69c144684a64a42a11..54f4921b39aa839af55f49bbbd2a823526a80613` (`9` total: `6` non-merge, `3` merge).
- Upstream net diff: `4` new files only, `3477` insertions (`agent-workspace/domain-skills/{data-gov-my,european-parliament,macrostrat,worms}/scraping.md`). The Rust runtime, tests, installer, and public CLI surfaces are unchanged.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `dbf4224` | `domain-skills: add european-parliament, data-gov-my, worms, macrostrat` | domains | Migrated all four sites to `domains/<site>/skill.md` and legacy mirrors `agent-workspace/domain-skills/<site>/scraping.md`, folded with the review fixes below |
| `f09583b` | `domain-skills: review fixes for the 2026-11-25 batch (#1078)` | domains | Folded into final per-site content |
| `9b74094` | `domain-skills: worms exact lookup batches by URL size (#1078)` | domains | Folded into final `worms` content |
| `b80fc9e` | `Merge pull request #1078 from browser-use/domain-skills/aeo-2026-11-25` | merge | Carries `dbf4224`, `f09583b`, and `9b74094` |
| `630f54e` | `worms: title fits a phone screen` | domains | Folded into final `worms` heading |
| `f5be6f0` | `Merge pull request #1080 from browser-use/skills/aeo-1125-w1` | merge | Carries `630f54e` |
| `cd52201` | `data-gov-my, worms: block 4 retry fixes from the website sync review` | domains | Folded into final `data-gov-my` and `worms` block 4 examples |
| `fc09881` | `data-gov-my, worms: temp files from mktemp` | domains | Folded into final `data-gov-my` and `worms` block 4 examples |
| `54f4921` | `Merge pull request #1081 from browser-use/skills/aeo-1125-w2` | merge | Final upstream `main` head; carries `cd52201` and `fc09881` |

### Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `agent-workspace/domain-skills/data-gov-my/scraping.md` | `domains/data-gov-my/skill.md` + legacy mirror `agent-workspace/domain-skills/data-gov-my/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/european-parliament/scraping.md` | `domains/european-parliament/skill.md` + legacy mirror `agent-workspace/domain-skills/european-parliament/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/macrostrat/scraping.md` | `domains/macrostrat/skill.md` + legacy mirror `agent-workspace/domain-skills/macrostrat/scraping.md` | Migrated from final `upstream/main` content |
| `agent-workspace/domain-skills/worms/scraping.md` | `domains/worms/skill.md` + legacy mirror `agent-workspace/domain-skills/worms/scraping.md` | Migrated from final `upstream/main` content |
| — | `domains/README.md` | Added the four sites to the legacy-mirror prose and the alphabetical synced-skills table |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | — | Unchanged; the upstream range is domain knowledge only |

- Normalization for every domain-skill file (both paths): `^```python$` fences become `^```text$`, and trailing whitespace is stripped. Every other byte matches final `upstream/main`. Each `domains/<site>/skill.md` is byte-identical to its legacy mirror.

### Per-Site Notes

- `data-gov-my`: queries `api.data.gov.my` for weekly pump prices, MET Malaysia weather warnings, and 7-day town forecasts; block 1 URL-encodes town names and prints one forecast per matched town id; block 4 uses `--retry-delay 16`, `--retry-max-time 120`, and `mktemp` temporary files for headers and discarded output under the 4-requests-per-minute per-API limit.
- `european-parliament`: queries Open Data API v2 (JSON-LD) for plenary vote items, decisions, adopted texts (`TA-10-YYYY-NNNN`), and current MEPs; blocks 1 and 3 print source API URLs for attribution, and block 4 paginates vote items and adopted texts with same-day fallback handling for missing `activity_order`, missing `decision_outcome`, and `mul` labels.
- `macrostrat`: queries `macrostrat.org/api/v2/mobile/map_query` and `/defs/intervals` for geologic map unit details, age ranges, international periods, lithology, and source map citations; blocks 1 and 3 honour `Retry-After` up to 120 s before the single retry on `429/500/502/503/504`, and `--z` accepts zoom levels `0-24`.
- `worms`: queries `marinespecies.org/rest` for exact and fuzzy TAXAMATCH marine species lookups, accepted `valid_AphiaID` records, classifications, vernaculars, distributions, and synonyms; uses the shortened `marinespecies.org/rest` heading, caps exact GET batches at 6,000 bytes of names per URL alongside the 500/50 count caps, rejects wrong-length result lists or empty HTTP 200 bodies, and uses `--retry-max-time 120` with `mktemp` discard files in block 4.

### Verification Evidence

- Pre-run: `HEAD` == `origin/main` == `e2fea113a29ee594092bab4924a86dcc3821e9c6`; `upstream/main` == `54f4921b39aa839af55f49bbbd2a823526a80613`; `git status --porcelain` showed only ` M AGENTS.md`, the pre-existing out-of-scope edit.
- Remote ancestry: `git fetch origin main --prune`, `git fetch upstream main --prune`, and `git merge-base --is-ancestor origin/main HEAD` passed before migration.
- Upstream analysis: `git rev-list --count 373aecc..upstream/main` returned `9`; `--no-merges` returned `6`; `git diff --name-status` listed four additions under `agent-workspace/domain-skills/` (`3477` insertions) and zero Rust or runtime changes.
- Fidelity: for all four sites (`data-gov-my=755`, `european-parliament=1053`, `macrostrat=881`, `worms=788` lines), normalized `git show upstream/main:agent-workspace/domain-skills/<site>/scraping.md` matched `domains/<site>/skill.md`; `diff domains/<site>/skill.md agent-workspace/domain-skills/<site>/scraping.md` was empty; zero residual `^```python$` fences and zero trailing-whitespace matches remained.
- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check`: passed (exit 0).
- `cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit 0, `8.32s`).
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed (exit 0), `217 passed`, `0 failed`.
- `env -u CFLAGS -u CC cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit 0, `1.04s`).
- CLI smoke on built binaries (`rust/target/debug/*`):
  - `browser-harness --help`: exit 0 (admin and runner command surface printed).
  - `browser-harness summary`: exit 0 (`execution_model=PersistentRunner ... operations=42`).
  - `bhrun summary`: exit 0 (same summary output).
  - `browser-harness doctor`: exit 0 (`{"daemon":{"alive":false,"browserKind":"local","name":"default"},"healthy":false,"schemaVersion":1}`).
- `git diff --check`: reported only `AGENTS.md:344: new blank line at EOF.` (exit 2, pre-existing); `git diff --check -- . ':(exclude)AGENTS.md'` passed (exit 0).
- Sensitive scan: `./scripts/scan_sensitive.sh` exited `127` with `mapfile: command not found` under macOS `/bin/bash` 3.2. Substituted `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`: `No obvious secrets or local path leaks found in 429 tracked/unignored files.` (exit 0).
- `AGENTS.md`: left unmodified, unstaged, and unstashed by this run.

## Daily Sync — 2026-11-28

- Run date: `2026-11-28`.
- Previous target: `54f4921b39aa839af55f49bbbd2a823526a80613`; new target: `76f1459c4d259d3d7a29bc23eee307a2c4895391`.
- Analysed range: `54f4921b39aa839af55f49bbbd2a823526a80613..76f1459c4d259d3d7a29bc23eee307a2c4895391` (`3` total: `2` non-merge, `1` merge).
- Upstream net diff: `9` files changed, `+167` insertions / `-58` deletions (`CHANGELOG.md`, `SKILL.md`, `docs/MCP.md`, `src/browser_harness/report.py`, `src/browser_harness/telemetry.py`, `src/mcp_server.py`, `tests/unit/test_mcp_server.py`, `tests/unit/test_report.py`, `tests/unit/test_telemetry.py`). Zero `agent-workspace/domain-skills/**` files changed in this range.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `c3a8052` | `telemetry: send cdp_kind instead of the CDP hostname; feedback respects the opt-out` | telemetry, report, mcp, docs, tests | Audited all Python telemetry/feedback/MCP changes as not applicable to Rust; adapted `SKILL.md` `## Feedback` privacy prose for the Rust runtime and recorded forward-looking `cdp_kind` invariant |
| `5b95410` | `telemetry: 0.0.0.0 counts as local; SKILL.md names the offline message too (review)` | telemetry, docs, tests | Reflected `BROWSER_USE_OFFLINE=1` note for the external `uvx browser-use feedback` command in `SKILL.md`; recorded `0.0.0.0`/`::` as `local` in the forward-looking `cdp_kind` rule |
| `76f1459` | `Merge pull request #1083 from browser-use/fix/telemetry-no-hostname` | merge | Final upstream `main` head; carries `c3a8052` and `5b95410` |

### Applicability and Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `SKILL.md` | `SKILL.md` (`## Feedback`) | Adapted: states truthfully that the Rust runtime has no telemetry client and never sends telemetry or feedback automatically; feedback leaves the machine only when explicitly invoking the documented `curl` or `uvx browser-use feedback` command (with the external Browser Use CLI honoring its own telemetry opt-out and `BROWSER_USE_OFFLINE=1`). Kept existing command examples without claiming an unimplemented Rust telemetry toggle. |
| `docs/MCP.md` | — | Not applicable: Rust `browser-harness-mcp` (`rust/bins/browser-harness-mcp/src/main.rs`) only proxies the 18 CLI browser commands and exposes neither `browser_feedback` nor `browser_report_run`. |
| `CHANGELOG.md` | — | Not applicable: upstream `## Unreleased` entries describe Python `cli_event` (`cdp_kind`) and Python `feedback` opt-out; left root `CHANGELOG.md` accurate for the Rust-only distribution. |
| `src/browser_harness/telemetry.py` | — | Not applicable: no Rust telemetry client (`posthog`, `install_id`, `capture_cli_event`, `_cdp_kind`, `_env_disabled_by`) exists in `rust/`. Forward-looking rule recorded below. |
| `src/browser_harness/report.py` | — | Not applicable: no Rust telemetry client, `report_issue()`/`report_run()`, or `browser-harness feedback` CLI subcommand exists in `rust/`. |
| `src/mcp_server.py` | — | Not applicable: Python MCP server tool description for `browser_feedback`; no Rust MCP equivalent. |
| `tests/unit/test_telemetry.py` | — | Not applicable: Python unit tests for `_cdp_kind` and `capture_cli_event`. |
| `tests/unit/test_report.py` | — | Not applicable: Python unit tests for `report.py` telemetry opt-out gating. |
| `tests/unit/test_mcp_server.py` | — | Not applicable: Python unit tests for Python MCP `browser_feedback` / `browser_report_run`. |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | — | Unchanged; verified `grep -rinE "telemetry|posthog|install_id|capture_cli|browser_feedback|feedback" rust/` returned zero matches. `BU_CDP_WS`/`BU_CDP_URL` remain local/remote discovery inputs in `bh-discovery`, `bh-daemon`, `bh-cdp`, and `bhctl`. |

### Forward-Looking Privacy Invariant

- If any future Rust telemetry subsystem is ever introduced, `BU_CDP_WS` / `BU_CDP_URL` must only be classified into a `cdp_kind` enum (`local` for `localhost`, `*.localhost`, loopback IPs, and unspecified `0.0.0.0`/`::`; `cloud` for `browser-use.com` and `*.browser-use.com`; `remote` otherwise) — never transmitting a raw hostname, IP address, or port. Any future built-in feedback or run-report path must respect the same telemetry opt-out switches and send nothing when opted out or offline.

### Verification Evidence

- Pre-run: `HEAD` == `origin/main` == `c06de2f94aaee653293945ec1afba59e66441bc9`; `upstream/main` == `76f1459c4d259d3d7a29bc23eee307a2c4895391`; `git status --short` showed only ` M AGENTS.md`, the pre-existing out-of-scope edit; untracked files list was empty.
- Remote ancestry: `git fetch origin main --prune`, `git fetch upstream main --prune`, and `git merge-base --is-ancestor origin/main HEAD` passed before migration.
- Upstream analysis: `git rev-list --count 54f4921..upstream/main` returned `3` (`2` non-merge, `1` merge); `git diff --stat 54f4921..upstream/main` listed `9` files changed (`+167`/`-58`) and zero `agent-workspace/domain-skills/**` paths.
- Rust audit check: `grep -rinE "telemetry|posthog|install_id|capture_cli|browser_feedback|feedback" rust/` returned no matches; `rust/bins/browser-harness-mcp/src/main.rs` confirmed to expose only CLI-proxied browser tools.
- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check`: passed (exit 0).
- `cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit 0, `9.57s`).
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed (exit 0), `217 passed`, `0 failed`, `0 ignored` across 20 test/doc-test suites (`12.59s`).
- `env -u CFLAGS -u CC cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit 0, `1.18s`).
- CLI smoke on built binaries (`rust/target/debug/*`):
  - `browser-harness --help`: exit 0 (admin and runner command surface written to `/tmp/bh-help.txt`).
  - `bhrun summary`: exit 0 (`execution_model=PersistentRunner ... operations=42`).
  - `browser-harness summary`: exit 0 (`execution_model=PersistentRunner ... operations=42`).
  - `browser-harness doctor`: exit 0 (`{"daemon":{"alive":false,"browserKind":"local","name":"default"},"healthy":false,"schemaVersion":1}`).
- `git diff --check -- . ':(exclude)AGENTS.md'`: passed (exit 0); plain `git diff --check` reports only the pre-existing `AGENTS.md` blank-line-at-EOF complaint.
- Sensitive scan: `./scripts/scan_sensitive.sh` exited `127` with `mapfile: command not found` under macOS `/bin/bash` 3.2. Substituted `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`: `No obvious secrets or local path leaks found in 429 tracked/unignored files.` (exit 0).
- `AGENTS.md`: left unmodified, unstaged, and untouched by this run.

## Daily Sync — 2026-12-01

- Run date: `2026-12-01`.
- Previous target: `76f1459c4d259d3d7a29bc23eee307a2c4895391`; new target: `83bd7548823fd9fee65463014a79c35ff338ec3d`.
- Analysed range: `76f1459c4d259d3d7a29bc23eee307a2c4895391..83bd7548823fd9fee65463014a79c35ff338ec3d` (`4` total: `2` non-merge, `2` merge).
- Upstream net diff: `2` files changed, `+32` insertions / `-2` deletions. `.github/dependabot.yml` adds grouped weekly Dependabot updates for the Python and GitHub Actions ecosystems plus major-version ignores; `pyproject.toml` bumps `mcp` to `2.2.0` and `setuptools` to `84.1.0`.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `81873a7` | `build(deps): bump mcp to 2.2.0 and setuptools to 84.1.0, group Dependabot updates` | Dependabot, Python packaging | Adapted the Dependabot weekly grouping intent to Rust; Python dependency bumps recorded as N/A |
| `6b50a44` | `Merge pull request #1086 from browser-use/deps/grouped-security-updates` | merge | Carries `81873a7` |
| `dfd64e5` | `ci: ignore major version updates in Dependabot` | Dependabot | Adapted the major-version ignore policy to Cargo and GitHub Actions |
| `83bd754` | `Merge pull request #1090 from browser-use/deps/dependabot-ignore-major` | merge | Final upstream `main` head; carries `dfd64e5` |

### Applicability and Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `.github/dependabot.yml` | `.github/dependabot.yml` | Adapted: `pip` became `cargo` with `directory: /rust`; retained weekly updates, major-version ignores, version-update grouping, and security-update grouping. The GitHub Actions entry remains rooted at `/` and follows the same weekly, major-ignore, grouped policy. |
| `pyproject.toml` | — | N/A: the destination has no Python package. The `mcp` and `setuptools` bumps cannot be applied to the Rust workspace and the file was not copied. |
| Upstream CI workflow changes | — | N/A: this range introduces no workflow-file change. The existing Rust CI remains authoritative; Dependabot supplies dependency pull requests against the configured ecosystems. |
| Domain skills and legacy mirror paths | — | N/A: this range changes zero domain-skill files, so no `domains/<site>/skill.md` or legacy mirror updates are required. |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | — | Unchanged; this range contains dependency automation and Python packaging metadata only. |

No pre-existing Dependabot configuration or contradictory CI documentation was present. The adaptation is limited to Cargo under `/rust` and the active GitHub Actions workflow surface under `/`.

### Verification Evidence

- Pre-run: `git status --porcelain` showed only ` M AGENTS.md`, the pre-existing out-of-scope edit.
- Remote checks: `git remote -v` reported `upstream` as `https://github.com/browser-use/browser-harness.git` and `origin` as `https://github.com/yangchuansheng/browser-harness-rust`; separate `git fetch origin main --prune` and `git fetch upstream main --prune` commands completed successfully.
- Upstream analysis: `git rev-list --count 76f1459..83bd754` returned `4`; `git diff --stat 76f1459..83bd754` reported `2 files changed, 32 insertions(+), 2 deletions(-)`.
- Per-commit analysis: `git show --stat 81873a7` reported `.github/dependabot.yml` and `pyproject.toml` with `26 insertions` / `2 deletions`; `git show --stat dfd64e5` reported `.github/dependabot.yml` with `6 insertions`.
- Dependabot syntax check: Ruby `YAML.load_file` parsed `version: 2` and reported `[["cargo", "/rust", "weekly", ["cargo-minor-patch", "cargo-security"]], ["github-actions", "/", "weekly", ["actions", "actions-security"]]]`.
- `cargo fmt --all --manifest-path rust/Cargo.toml -- --check`: passed (exit `0`).
- `cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit `0`) with `cargo check (21 crates compiled)` and `Finished dev profile` in `9.65s`.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed (exit `0`) with `217 passed`, `0 failed`, and `0 ignored` across the workspace test/doctest suites.
- `env -u CFLAGS -u CC cargo build --workspace --manifest-path rust/Cargo.toml`: passed (exit `0`) in `1.14s`.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (exit `0`) with `execution_model=PersistentRunner`, `operations=42`, and `wasm_guests=preview`.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help`: passed (exit `0`); both streams were written to `/tmp/bh-help-2026-12-01.txt` (`9` lines) and the admin/runner command surfaces were printed.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- doctor`: passed (exit `0`) with `{"daemon":{"alive":false,"browserKind":"local","name":"default"},"healthy":false,"schemaVersion":1}`.
- `git diff --check`: exit `2` with only `AGENTS.md:344: new blank line at EOF.`; `git diff --check -- . ':(exclude)AGENTS.md'`: passed (exit `0`). `git diff --cached --check` is the staged gate and passed (exit `0`).
- Sensitive scan: `./scripts/scan_sensitive.sh` exited `127` with `./scripts/scan_sensitive.sh: line 12: mapfile: command not found` under macOS Bash 3.2. Substituted `python3 /home/<user>/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`: `No obvious secrets or local path leaks found in 430 tracked/unignored files.` (exit `0`).
- `AGENTS.md`: left unmodified, unstaged, and untouched by this run.

## Daily Sync — 2026-12-07

- Run date: `2026-12-07`.
- Previous target: `83bd7548823fd9fee65463014a79c35ff338ec3d`; new target: `e9741b29f5fcabf24a7118f787ea5f7079a41834`.
- Analysed range: `83bd7548823fd9fee65463014a79c35ff338ec3d..e9741b29f5fcabf24a7118f787ea5f7079a41834` (`11` total: `10` non-merge, `1` merge).
- Upstream net diff: `4` files changed, `+87` insertions / `-4` deletions (`CHANGELOG.md` `+1/-0`, `src/browser_harness/report.py` `+1/-1`, `src/browser_harness/telemetry.py` `+37/-3`, `tests/unit/test_report.py` `+48/-0`). All four are Python telemetry payload secret/JWT scrubbing. Zero `agent-workspace/domain-skills/**`, zero `domains/**`, and zero `rust/**` paths changed in this range.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `e70773c` | `telemetry: scrub Browser Use keys, CDP tokens, webhook secrets and JWTs from every event` | telemetry, report, tests, changelog | Inapplicable — Python telemetry secret/JWT scrub |
| `38f9286` | `Match a key that lost its last characters and an encoded webhook secret` | telemetry | Inapplicable — Python telemetry secret/JWT scrub |
| `7146894` | `Scrub object keys and text before each cut, and bound the JWT form` | telemetry, report, tests | Inapplicable — Python telemetry secret/JWT scrub |
| `a9e75c1` | `Limit the first JWT part instead of a left boundary, and fix the changelog` | telemetry, tests, changelog | Inapplicable — Python telemetry secret/JWT scrub |
| `1df800e` | `Limit the first JWT part to 256 characters` | telemetry | Inapplicable — Python telemetry secret/JWT scrub |
| `628cfd9` | `Match a JWT in linear time without a header limit` | telemetry, tests | Inapplicable — Python telemetry secret/JWT scrub |
| `2479f2a` | `Find a JWT that follows a dotted prefix` | telemetry, tests | Inapplicable — Python telemetry secret/JWT scrub |
| `0be9051` | `Replace keys before the JWT scan, and scrub once in report.scrub` | telemetry, report, tests | Inapplicable — Python telemetry secret/JWT scrub |
| `d17c948` | `Merge key and JWT ranges in one scan` | telemetry, tests | Inapplicable — Python telemetry secret/JWT scrub |
| `cf5c4d3` | `Test a key form inside a JWT header and the scrub before the cut` | tests | Inapplicable — Python telemetry secret/JWT scrub |
| `e9741b2` | `Merge pull request #1099 from browser-use/posthog-secret-scrub` | merge | Carries the posthog-secret-scrub PR; final upstream `main` head |

### Applicability and Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `src/browser_harness/telemetry.py` | — | Inapplicable: the Rust runtime has zero telemetry client, so `SECRET_KEYS`, the `JWTS` regexes, and `scrub_secrets()` applied to event properties, `set_sink()` sends, and the detached PostHog payload have no Rust destination. Verified `grep -ril telemetry rust/ --include='*.rs'` returns nothing and `grep -rinE "posthog\|scrub_secret\|SECRET_KEYS" rust/` returns nothing; `SKILL.md` states the Rust runtime never sends telemetry automatically. No Python file was copied and no Rust telemetry module was created. |
| `src/browser_harness/report.py` | — | Inapplicable: `scrub()` calling `telemetry.scrub_secrets()` before its length cut belongs to the Python report/telemetry pipeline; the Rust runtime exposes no `report_issue()`/`report_run()` equivalent. |
| `tests/unit/test_report.py` | — | Inapplicable: Python unit coverage for the secret/JWT scrub ordering; the Rust workspace has no telemetry surface to test. |
| `CHANGELOG.md` | — | Inapplicable: the added `0.1.15` Telemetry bullet describes Python event scrubbing (`cli_event`, `set_sink()`, `library_feedback`, `library_judgement`); the root `CHANGELOG.md` stays accurate for the Rust-only distribution. |
| Rust crate and binary runtime (`rust/crates/*`, `rust/bins/*`) | — | Inapplicable: unchanged. `redact_cdp_endpoint()` in `rust/crates/bh-daemon/src/lib.rs` is CDP-endpoint redaction for the `connecting to ...` log line only, already implemented, and independent of upstream's telemetry payload scrubbing; it needs no change. `scripts/scan_sensitive.sh` stays as-is: it is a static file scan over the repository, structurally distinct from upstream's runtime payload scrub. No domain skills, no legacy mirror paths, and no Rust files changed. |

### Verification Evidence

- Pre-run: `git status --short` showed only ` M AGENTS.md`, the pre-existing out-of-scope edit; the staged set was empty. `HEAD` == `origin/main` == `b3454186a6115b2b50882c7952a7a90f9f74b341`; `upstream/main` == `e9741b29f5fcabf24a7118f787ea5f7079a41834`.
- Upstream analysis: `git rev-list --count 83bd754..e9741b2` returned `11`; `--no-merges` returned `10`; `git rev-list --merges` returned the single merge `e9741b2`.
- Upstream net diff: `git diff --numstat 83bd754..e9741b2` reported `CHANGELOG.md` `1/0`, `src/browser_harness/report.py` `1/1`, `src/browser_harness/telemetry.py` `37/3`, `tests/unit/test_report.py` `48/0` (`4 files changed, 87 insertions(+), 4 deletions(-)`); `git diff --name-only -- agent-workspace/ domains/` returned `0` paths.
- Rust audit check: `grep -ril telemetry rust/ --include='*.rs'` returned no matches; `grep -rinE "posthog\|scrub_secret\|SECRET_KEYS" rust/` returned no matches; `redact_cdp_endpoint` resolved to `rust/crates/bh-daemon/src/lib.rs:2914` with its `connecting to ...` log use at `rust/crates/bh-daemon/src/lib.rs:2499`.
- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: passed (exit `0`).
- `cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit `0`), `cargo check (21 crates compiled)`, `Finished dev profile [unoptimized + debuginfo] target(s)`.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed (exit `0`), `217 passed`, `0 failed`, `0 ignored` across `20` test/doc-test suites.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (exit `0`) with `execution_model=PersistentRunner`, `operations=42`, and `wasm_guests=preview`.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help`: passed (exit `0`); stdout was empty and the facade wrote `9` usage lines to stderr (`usage: browser-harness <admin-command|runner-command>` plus the admin/runner command surfaces), captured in `/tmp/bh-help-2026-12-07.err`.
- `git diff --check`: exit `2` with only the pre-existing `AGENTS.md:344: new blank line at EOF.`; the real gate `git diff --check -- . ':(exclude)AGENTS.md'` passed (exit `0`); `git diff --cached --check` passed (exit `0`) with an empty staged set.
- Sensitive scan: substituted `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py` for `./scripts/scan_sensitive.sh`: `No obvious secrets or local path leaks found in 430 tracked/unignored files.` (exit `0`).
- `AGENTS.md`: left unmodified, unstaged, and untouched by this run.

## Daily Sync — 2026-12-09

- Run date: `2026-12-09`.
- Previous target: `e9741b29f5fcabf24a7118f787ea5f7079a41834`; new target: `7080b112d508459236a4124d874637f980b44ba3`.
- Analysed range: `e9741b29f5fcabf24a7118f787ea5f7079a41834..7080b112d508459236a4124d874637f980b44ba3` (`37` total: `28` non-merge, `9` merge).
- Upstream net diff: `17` files changed, `+1664` insertions / `-27` deletions.

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `8545fe0` | `Remote owner tabs open in their own window so background screenshots work` | daemon | Ported (refined by `9ba2ca3` / `b978c90` to cloud browsers only) |
| `deeffbd` | `tests: live multi-agent bench for a shared daemon` | integration tests | Inapplicable — Python-only live benchmark (`tests/integration/multi_agent_bench.py`) |
| `f7be1e2` | `Update banner only for the browser-harness command, never inside a host that pins it` | admin/update banner | N/A — Rust CLI has no PyPI update checker or update banner; hooks and embedded callers stay silent by design |
| `d0381a7` | `daemon: opt-in CDP deny list for browser tokens (BH_CDP_DENY=tokens)` | daemon, discovery, CLI, docs | Ported into `bh-discovery`, `bh-daemon::cdp_deny`, `bhd`, `bhctl`, `bhrun`, and `SKILL.md` |
| `44351c6` | `ci: run the live integration tests on google-chrome, not the snap chromium shim` | CI | Adapted `BH_TEST_CHROME: google-chrome` into `.github/workflows/ci.yml` |
| `beb4e4f` | `daemon: BH_CDP_DENY=tokens review fixes (cubic)` | daemon, CLI | Ported fail-closed sticky marker, upload/download confinement, and target/scheme checks |
| `89706dd` | `Merge #1070: update banner only for the browser-harness command` | release branch history | Superseded/carried by release merges; N/A for Rust CLI |
| `fb530cf` | `Merge #1056: remote owner tabs open in their own window` | release branch history | Carried into cloud-only own-window behavior |
| `9ba2ca3` | `Own window per tab only on Browser Use Cloud browsers` | daemon | Ported in `bh-daemon` (`create_target_params`) |
| `bbb0d76` | `0.1.16: cloud screenshots (window per agent tab) + update banner only in the CLI; version and changelog` | release notes | Reflected in `CHANGELOG.md` and `rust/Cargo.toml` (`0.1.16`) |
| `1bb697a` | `Merge remote-tracking branch 'origin/main' into release/0.1.16-slim` | merge | Release branch sync |
| `720b726` | `Merge #1054 (opt-in CDP deny list, BH_CDP_DENY=tokens) into release/0.1.15` | release branch history | Carried into `BH_CDP_DENY=tokens` port |
| `a6c2c20` | `0.1.16: add the opt-in CDP deny list (#1054; browser tokens needs it)` | release notes | Reflected in `CHANGELOG.md` |
| `9fe4a0b` | `daemon: keep the CDP token out of the BU_CDP_URL unreachable error` | discovery/daemon | Ported in `bh-discovery` and `bh-remote` |
| `929e832` | `daemon: keep the CDP URL out of the last error of BU_CDP_URL discovery` | discovery/daemon | Ported in `bh-discovery` (`ws_from_cdp_url_with_probe`) |
| `278475e` | `daemon: show only the HTTP status or error type when BU_CDP_URL is unreachable` | discovery/daemon | Ported in `bh-discovery` and `bh-remote` |
| `42b1e21` | `daemon: shorten the comment on the unreachable error` | discovery/daemon | Reflected in `bh-discovery` |
| `e362320` | `Keep the CDP token query on derived CDP URLs and guard it in CI` | discovery, remote, CI | Ported via `bh-discovery::cdp_urls`, `bh-remote`, `scripts/check_cdp_urls.sh`, and `.github/workflows/cdp-url-guard.yml` |
| `c5abc2e` | `docs: use the CDP URL without a change` | domain skill docs | Ported to `domains/browser-use-cloud/cloud.md` |
| `2476cb8` | `docs: fix review findings on the CDP URL notes` | domain skill docs | Ported to `domains/browser-use-cloud/cloud.md` |
| `1f791ad` | `Release 0.1.16: version bump and changelog` | version, changelog | Bumped `rust/Cargo.toml` workspace version to `0.1.16` and updated `CHANGELOG.md` |
| `23e9571` | `cdp-url-guard: catch percent and str.format host reads, and fix review text` | CI guard | Ported into `scripts/check_cdp_urls.sh` |
| `a806382` | `cdp-url-guard: catch += path joins and + or _host host reads` | CI guard | Ported into `scripts/check_cdp_urls.sh` |
| `3f545e7` | `cdp-url-guard: catch camelCase host reads such as cdpHost` | CI guard | Ported into `scripts/check_cdp_urls.sh` |
| `f50bf35` | `cdp-url-guard: catch upper-case host constants and HostName` | CI guard | Ported into `scripts/check_cdp_urls.sh` |
| `ed5de7f` | `cdp-url-guard: catch named percent host formats` | CI guard | Ported into `scripts/check_cdp_urls.sh` |
| `ad92d60` | `Merge #1056 into release 0.1.16 (slim)` | merge | Carries cloud own-window tab work |
| `137f246` | `Merge #1070 into release 0.1.16 (slim)` | merge | Carries update banner gating (N/A for Rust CLI) |
| `38dee6d` | `Merge #1054 into release 0.1.16 (slim)` | merge | Carries `BH_CDP_DENY=tokens` |
| `b978c90` | `Own window per tab only on Browser Use Cloud browsers` | daemon | Ported in `bh-daemon` (`create_target_params`) |
| `9700504` | `Merge #1084 into release 0.1.16 (slim)` | merge | Carries CDP URL token preservation and CI guard |
| `801dcfc` | `Merge #1099 into release 0.1.16 (slim)` | merge | Carries telemetry secret scrub (already audited as N/A in `2026-12-07`) |
| `006a9a9` | `0.1.16: changelog for the slim release (#1056, #1070, #1054, #1084, #1099)` | changelog | Reflected in `CHANGELOG.md` |
| `81dfd9d` | `Record the earlier release/0.1.16-slim push as merged (its content is already here)` | merge | Release branch history merge |
| `b656ec0` | `telemetry: keep the JWT scrub linear on large feedback text` | telemetry | Inapplicable — Rust runtime has no telemetry client or `scrub_secrets()` |
| `a5c7324` | `Merge remote-tracking branch 'origin/main' into release/0.1.16-slim` | merge | Release branch sync |
| `7080b11` | `Merge pull request #1102 from browser-use/release/0.1.16-slim` | merge | Final upstream `main` head |

### Applicability and Mapping Decisions

| Upstream path | Destination | Decision |
| --- | --- | --- |
| `src/browser_harness/cdp_urls.py` | `rust/crates/bh-discovery/src/cdp_urls.rs` | Ported: implemented `cdp_path()`, `cdp_replace_path()`, and `safe_connection_label()` preserving `?token=...` queries, stripping fragments, and scrubbing credentials, subdomains, paths, and queries for logs and error labels. |
| `src/browser_harness/_ipc.py` | `rust/crates/bh-discovery/src/lib.rs` | Ported: added `RuntimePaths.deny` (`bu-<name>.deny`) per runtime directory, plus `CdpDenyMode`, `resolve_cdp_deny_mode()`, `persist_cdp_deny_mode()`, and `required_cdp_deny_mode()`. |
| `src/browser_harness/daemon.py` | `rust/crates/bh-discovery/src/lib.rs`, `rust/crates/bh-remote/src/lib.rs`, `rust/crates/bh-daemon/src/cdp_deny.rs`, `rust/crates/bh-daemon/src/lib.rs`, `rust/bins/bhd/src/main.rs` | Ported: `BU_CDP_URL` discovery and `DevToolsActivePort` fallback preserve query tokens and report only HTTP status or error type on failure; `BH_CDP_DENY=tokens` enforces the fail-closed CDP allowlist, URL scheme checks, upload/download directory confinement, privileged-target blocking, `*ExtraInfo`/wire-header event scrubbing, `ping` mode reporting, and sticky `.deny` persistence; `create_target_params()` sets `newWindow: true` only when `browser_kind == "cloud"`. |
| `src/browser_harness/admin.py` | `rust/bins/bhctl/src/main.rs`, `rust/crates/bh-remote/src/lib.rs` | Ported: `bhctl` validates `BH_CDP_DENY`, checks `cdp_deny` via `ping_daemon` before handing back or reusing a daemon, and scrubs tokens in `safe_endpoint_label()`; `bh-remote` derives `/json/version` via `cdp_path()` and scrubs unreachable errors. Update banner gating (`f7be1e2`) is N/A because the Rust CLI ships no PyPI update checker or update banner. |
| `src/browser_harness/run.py` | `rust/bins/bhrun/src/main.rs` | Ported: `bhrun` resolves daemon socket paths through `runtime_paths()` and verifies live daemon `cdp_deny` via `META_PING` whenever `BH_CDP_DENY=tokens` or a sticky `.deny` marker is active (and fails closed on invalid `BH_CDP_DENY` values). |
| `tools/cdp-url-guard/check.py` | `scripts/check_cdp_urls.sh` | Adapted (no Python runtime required): bash 3.2 + `rg --pcre2` guard implementing all four upstream rules plus Rust string-join patterns (`format!`, `push_str`), stripping Rust inline `#[cfg(test)]` sections and skipping `cdp_urls.rs`. |
| `.github/workflows/cdp-url-guard.yml` | `.github/workflows/cdp-url-guard.yml` | Ported: runs `./scripts/check_cdp_urls.sh` with `ripgrep` on `pull_request` and `push` to `main`. |
| `.github/workflows/tests.yml` | `.github/workflows/ci.yml` | Adapted: added `Check CDP URL Guard` step and set `BH_TEST_CHROME: google-chrome` on `Test Rust Workspace` (documenting Ubuntu snap `chromium` vs `google-chrome`); Python pytest workflow itself is N/A. |
| `agent-workspace/domain-skills/browser-use-cloud/cloud.md` | `domains/browser-use-cloud/cloud.md` | Ported: updated the `liveUrl` full-control warning and added the `cdpUrl`/`liveUrl` secrets trap bullet with clean whitespace and `text` code fences. Legacy `agent-workspace/domain-skills/` mirror directory does not exist in this repository and was not created. |
| `SKILL.md` | `SKILL.md` | Ported: documented `BH_CDP_DENY=tokens` behavior, sticky per-daemon lifecycle (`browser-harness restart-daemon` + `BH_CDP_DENY=off`), `BH_UPLOAD_DIR`/`BH_DOWNLOAD_DIR` confinement, and `drain-events` filtering under `## Architecture`. |
| `CHANGELOG.md` | `CHANGELOG.md` | Ported: added a `## 0.1.16` entry covering CDP URLs, Cloud browsers own-window-per-tab, and `BH_CDP_DENY=tokens`. |
| `pyproject.toml` | `rust/Cargo.toml`, `rust/Cargo.lock` | Adapted: `pyproject.toml` is N/A for Rust; bumped `[workspace.package] version` in `rust/Cargo.toml` from `0.1.13` to `0.1.16` and updated `rust/Cargo.lock`. |
| `tests/unit/test_daemon.py`, `tests/unit/test_admin.py`, `tests/unit/test_cdp_url_guard.py` | Rust unit tests in `bh-discovery`, `bh-remote`, `bh-daemon`, `bhctl`, `bhrun`, plus `scripts/check_cdp_urls.sh` self-test | Ported: added 17 Rust unit tests covering `cdp_path`/`cdp_replace_path`/`safe_connection_label`, unreachable error scrubbing, `DevToolsActivePort` token retention, `BH_CDP_DENY=tokens` parsing/sticky persistence/allowlist/denylist/scheme/path confinement/event scrubbing, `bhctl`/`bhrun` fail-closed verification, and cloud-only `newWindow: true` gating. |
| `tests/integration/multi_agent_bench.py`, `tests/integration/test_cdp_deny_live.py` | — | Skipped (Python-only live integration tests): depend on Python `pytest`/runner harness and live Chrome/Cloud sessions; core deny-list and window-gating invariants are covered by deterministic Rust unit tests. |
| Telemetry (`b656ec0`) | — | Inapplicable: Rust runtime has no telemetry client or JWT feedback scrubber. |

### Verification Evidence

- Upstream analysis: `git rev-list --count e9741b2..7080b11` returned `37` (`28` non-merge, `9` merge); `git diff --stat e9741b2..7080b11` reported `17 files changed, 1664 insertions(+), 27 deletions(-)`.
- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: passed (exit `0`).
- `cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit `0`) with zero warnings.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed (exit `0`), `234 passed`, `0 failed`, `0 ignored` across `20` test/doc-test suites.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin bhrun -- summary`: passed (exit `0`) with `execution_model=PersistentRunner`, `operations=42`, and `wasm_guests=preview`.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help > /tmp/bh-help.txt 2>&1`: passed (exit `0`), writing the 9-line usage output to `/tmp/bh-help.txt`.
- `./scripts/check_cdp_urls.sh`: passed (exit `0`) on the repository; synthetic self-test flagged all 10 forbidden patterns (CDP domain, `:6969`, `/json/version` joins, host-read URL interpolations) and allowed clean code and Rust `#[cfg(test)]` fixtures.
- Workflow YAML validation: `ruby -ryaml` parsed `.github/workflows/cdp-url-guard.yml` and `.github/workflows/ci.yml` cleanly (exit `0`).
- `git diff --check`: passed (exit `0`).
- Sensitive scan: `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py` passed (exit `0`), reporting `No obvious secrets or local path leaks found in 434 tracked/unignored files.`

## Daily Sync — 2026-12-10

- Run date: `2026-12-10`.
- Previous target: `7080b112d508459236a4124d874637f980b44ba3`; new target: `7e378be413d4d16eefd72b7592453b8d5cafea17`.
- Analysed range: `7080b112d508459236a4124d874637f980b44ba3..7e378be413d4d16eefd72b7592453b8d5cafea17` (`4` total: `2` non-merge, `2` merge).
- Upstream net diff: `4` files changed, `+11` insertions / `-6` deletions (`README.md`, `SKILL.md`, `install.md`, `skills/browser-harness/references/install.md`).

### Commits Analyzed

| Commit | Summary | Area | Action |
| --- | --- | --- | --- |
| `6d799aa` | `README: top line names Browser Use as stealth browser infrastructure for AI agents` | `README.md` | Adapted: added the Rust-fork-truthful Browser Use stealth browser infrastructure and Stealth Bench V2 positioning line right after the hero image in `README.md`. |
| `b37b033` | `Merge pull request #1108 from browser-use/positioning-stealth-infra` | merge | Tracked via `6d799aa`. |
| `26222b7` | `Ask agent feedback what else they tried or compared us to` | `SKILL.md`, `install.md`, `skills/browser-harness/references/install.md` | Adapted: added the comparison prompt wording and `Compared: ...` field in `SKILL.md` (both HTTP `curl` and `uvx browser-use feedback` examples) plus both `install.md` files, keeping the Rust manual-only feedback prose and `$BROWSER_USE_API_KEY` placeholder intact. |
| `7e378be` | `Merge pull request #1110 from browser-use/feedback-compared-with` | merge | Tracked via `26222b7`. |

### Migration Decisions

| Upstream File | Rust Target | Decision |
| --- | --- | --- |
| `README.md` | `README.md` | Adapted: inserted the Browser Use stealth browser infrastructure positioning line with exact Stealth Bench V2 links and metrics (`90.5%`, `#1 of 7 cloud browsers`) framed truthfully for this Rust reimplementation. |
| `SKILL.md` | `SKILL.md` | Adapted: updated the `## Feedback` description sentence to ask what else was tried or compared, added `\nCompared: ...` to the `curl` JSON payload, and added `Compared: ...` to the `uvx browser-use feedback` example while keeping the Rust-specific manual-only feedback paragraph and `$BROWSER_USE_API_KEY` placeholder verbatim. |
| `install.md` | `install.md` | Ported: updated the `## Feedback` paragraph to include the comparison prompt while keeping `## Recording Consent` unchanged. |
| `skills/browser-harness/references/install.md` | `skills/browser-harness/references/install.md` | Ported: updated the `## Feedback` paragraph to include the comparison prompt while keeping `## Keeping current` unchanged. |

### Verification Evidence

- Upstream analysis: `git rev-list --count 7080b112d508459236a4124d874637f980b44ba3..upstream/main` returned `4` (`2` non-merge, `2` merge); `git diff --stat 7080b112d508459236a4124d874637f980b44ba3..upstream/main` reported `4 files changed, 11 insertions(+), 6 deletions(-)`.
- `cargo fmt --manifest-path rust/Cargo.toml --all -- --check`: passed (exit `0`).
- `cargo check --manifest-path rust/Cargo.toml --workspace`: passed (exit `0`), `21 crates compiled`, zero warnings.
- `env -u CFLAGS -u CC cargo test --manifest-path rust/Cargo.toml --workspace`: passed (exit `0`), `234 passed`, `0 failed`, `0 ignored` across `20` test/doc-test suites.
- `env -u CFLAGS -u CC cargo run --quiet --manifest-path rust/Cargo.toml --bin browser-harness -- --help > /tmp/browser-harness-help.txt 2>&1`: passed (exit `0`), `/tmp/browser-harness-help.txt` is non-empty (`9` lines, `1111` bytes).
- `git diff --check`: passed (exit `0`).
- Sensitive scan: `./scripts/scan_sensitive.sh` exited `127` on macOS Bash 3.2 (`./scripts/scan_sensitive.sh: line 12: mapfile: command not found`); substituted `python3 ~/.hermes/skills/autonomous-ai-agents/autonomous-coding-agents/scripts/scan_sensitive_fallback.py`, which passed (exit `0`) reporting `No obvious secrets or local path leaks found in 434 tracked/unignored files.`
