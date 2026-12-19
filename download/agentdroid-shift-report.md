# Agent M — shift report: webdevshayan/agent-droid

**Date:** 2026-12-08 · **Scope:** full CI-equivalent verification + E2E test of the CLI against the phantom browser APK · **Repo state:** clean, no code changes required.

## Result: everything works

All seven CI gates were reproduced locally on Go 1.22.12 and pass; the CLI was then driven end-to-end with the real `phantom-mobile-0.2.2-arm64-v8a.apk` (24/24 checks green).

## Gate results

| # | Gate (mirrors `.github/workflows/ci.yml` + `lint.yml`) | Result |
| --- | --- | --- |
| 1 | Build workspace (`go build ./core/... ./tests/...`) | PASS |
| 2 | `go vet ./core/... ./tests/...` | PASS |
| 3 | Full test suite, `-count=1`, coverage profile | PASS — every package `ok`, no flakes observed |
| 4 | Coverage gate ≥ 90% over `core/` | **91.2%** total (elevated by the `tests/` e2e/hardening suite, by design) |
| 5 | Race detector (`-race -short`), both modules | PASS — clean, incl. the session runtime's concurrency paths |
| 6 | Fuzz smoke: `FuzzParseArgs` 30s, `FuzzParseXML` 30s, `FuzzParseRef` 30s, `FuzzParseTree` 30s | PASS — 4× `ok`, zero crashes; ~1.0M execs on the ref parser, ~129k on the CLI parser |
| 7 | golangci-lint 1.64.8 (govet, staticcheck, unused, ineffassign) on `core/` and `tests/` | PASS — zero findings |

## E2E: the CLI vs the real phantom APK

Artifact: `phantom-mobile-0.2.2-arm64-v8a.apk` (release v0.2.2, 6,548,051 B, verified ZIP/APK structure — Tauri mobile shell: `classes.dex` + `lib/arm64-v8a/libphantom_mobile.so` + `AndroidManifest.xml` + APK Signing Block). Script: `scripts/agentdroid_e2e_phantom.sh` (env-isolated fake state, exit-code asserted per check).

**24 passed, 0 failed:**

- **Fake runtime agent loop on the real APK** (9/9): `launch` accepted the genuine 6.5 MB APK (AGD-07 path validation behaves as documented); the full loop `launch → snapshot (Sign in visible) → tap @e2 → type "demo@gmail.com" → tap @e3 → snapshot (Welcome screen) → screenshot (valid PNG magic) → close` completed; snapshot after close fails with exit 1 and the documented message.
- **Graceful failures on the adb runtime with no adb present** (7/7): `devices` and `launch phantom.apk` degrade to exit 1 / `adb not found` without spawning anything; `tap @0` and `frobnicate` return exit 2 with contract messages; missing-file and wrong-extension launches rejected.
- **Session mode (daemon + NDJSON protocol + SO_PEERCRED) on the phantom APK** (8/8): `launch --runtime fake-login --session phantom-e2e` spawned the detached daemon; snapshot → resolved the email `EditText` against the **live** screen (`@e3`) → tap → `type shayan@phantom.dev` → text verifiably present on the next snapshot; screenshot saved; clean close; post-close snapshot fails cleanly.

**One finding during E2E — script bug, not product bug:** the first run tapped `@e2` assuming the in-process fake demo's layout, but the session login app's tree places the email field at `@e3` (`demo:id/email`). The CLI behaved exactly as specified (refs are positional/stateless, resolved against the current screen). Fixed by resolving the EditText ref dynamically — this validates the repo's own "snapshot before every act" contract.

## Environment notes (for the next shift)

- Sandbox has no Go preinstalled and `/usr/local` is read-only: toolchain lives at `/home/z/my-project/.opt/go` (1.22.12); caches at `.tmp/gocache`, `.opt/gopath`.
- No adb/emulator in this sandbox, so the adb-driver device path is exercised only to its documented pre-spawn boundary. The APK's install-side validation (`checkAPKMagic`, PK header) was independently confirmed via `unzip`/`file` on the artifact.
- Clone of `agent-droid` at `/home/z/my-project/agent-droid` (origin: github.com/webdevshayan/agent-droid). Working tree left clean — nothing needed fixing.
- Fuzz corpus additions from the smoke run were discarded (no failures to retain).

## Manager duties

- **Backlog floor:** 3 open issues (#4 WineDroid driver, #5 ATL test extension, #6 docs runtimes page) — meets the ≥3 rule; no new issues created.
- **Escalations:** none. **paused_agents:** unchanged.
- **Recommendation for next shifts:** #4/#5 both want a Linux process-launch integration environment (ATL/WineDroid binaries); consider an ARC runner or a container job with the launch-only contract stubbed at the driver boundary, since the runtime's process side is already real per `docs/ADAPTERS.md`.
