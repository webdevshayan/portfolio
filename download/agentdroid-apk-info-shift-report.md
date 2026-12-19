# Agent M — shift report: webdevshayan/agent-droid (feat/apk-info)

**Date:** 2026-12-08 · **Branch:** `feat/apk-info` · **Commit:** `4e2708a` · **Scope:** replace the fake-data loop with a real-data path — make APK files genuinely usable/testable through the CLI.

## What the user asked for, and what was possible

The request: no fake details with the real APK — real data for the real phantom APK, with the CLI making APK files usable/testable, like agent-browser does for the web.

**The execution constraint (established by probe, not assumption):** this sandbox has no `/dev/kvm`, no ARM64 emulation (`box64`/`qemu-aarch64` absent), no ATL/WineDroid launchers, 2 CPUs and 3 GB RAM — and the phantom APK is arm64-v8a-only. Real *execution* of the APK is physically impossible here. What IS possible — and is exactly the step an agent needs before driving anything — is **real introspection of the real artifact bytes**. That is what was built.

## The feature: `agentdroid apk info <path.apk> [--json]`

New `core/apk` package (stdlib-only, ~900 lines + tests) that parses the genuine artifact:

- **Binary AndroidManifest.xml (AXML)** — the real chunk format: package, versionCode/versionName (literal or `@res/id` reference, formatted per its true encoding), min/target SDK, permissions, all components with their intent filters (actions, categories, deep-link schemes/hosts), exported flags, and the launchable (MAIN+LAUNCHER) activity.
- **resources.arsc** — resolves the app label (and referenced versionName) through the real resource table to the default-config string. For the phantom APK it resolves the literal string **"Phantom"**.
- **APK Signing Block** — v2/v3/v3.1 detection with a self-validating size-field walk, reverse-engineered from the real phantom bytes after the spec-recalled layout disagreed with the artifact (field 1 = 0xff8 confirmed empirically at blockStart; the embedded certificate reads `Phantom Mobile` / O=webdevshayan).
- **Native ABIs** from `lib/<abi>/` member paths, dex file count, zip stats.
- Design contracts preserved: zero dependencies, read caps (20 MiB manifest / 64 MiB arsc, checked before decompression), errors never panics, unresolved facts are annotated (`LabelNote`) — **never invented**. `--json` gives agents machine-readable output.

## Verified against the REAL phantom APK

`phantom-mobile-0.2.2-arm64-v8a.apk` (release v0.2.2, 6,548,051 B):

```
package:       dev.phantom.mobile
version:       0.2.2 (code 2002)
sdk:           24 → 36
label:         Phantom            (resolved from resources.arsc)
abi:           arm64-v8a
launchable:    dev.phantom.mobile.MainActivity (exported=true)
permissions:   2 — android.permission.INTERNET, dev.phantom.mobile.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION
signing:       APK Sig Block: v2 + v3
```

Cross-checked against independent artifact sources (`unzip` listing, `file(1)` "with APK Signing Block", embedded signing certificate). Three-way test evidence: hand-encoded real-format fixtures (AXML, ARSC, signing block spliced before a real ZIP central directory), branch-level hostile-input unit tests, and an env-gated integration test (`AGENTDROID_TEST_APK`) that passes against the real APK.

## Fuzzing found and fixed three real bugs

`FuzzParseAXML` (new, wired into both CI fuzz lanes) crashed within minutes on day one — proving its worth:

1. **Infinite loop (DoS):** zero-size chunks passed the `size < hdr` guard (`0 < 0` false) and stalled all three chunk walks forever. Fix: minimum chunk size 8 in `parseAXML`, `resolveString`, `findEntry`.
2. **Out-of-bounds slice:** a short resources.arsc package chunk made `resolveString` slice `buf[12:8]` before header validation. Fix: header-vs-size check before slicing; bounds check in `findEntry`.
3. **Nil dereference:** a start element placed before the string pool panicked on the nil pool reader. Fix: explicit guard.

Both crashing inputs are committed as regression seeds (`tests/testdata/fuzz/FuzzParseAXML/`). Post-fix: 60s fuzz run clean, zero crashes.

## Gates (all reproduced locally, Go 1.22.12)

| Gate | Result |
| --- | --- |
| Build + vet (workspace) | PASS |
| Full suite (`-count=1`, coverage profile) | PASS — 0 failures |
| Coverage ≥ 90% over core | **90.7%** |
| Race (`-race -short`) | PASS |
| golangci-lint 1.64.8 (core + tests) | PASS — zero findings |
| Fuzz smoke ×5 (Args, XML, Ref, **AXML**, ParseTree) | PASS — plus 60s on the new parser |
| E2E vs real phantom APK (`scripts/agentdroid_e2e_phantom.sh`) | **36/36** — incl. 12 new real-introspection checks |

## Files changed (commit `4e2708a`)

- `core/apk/{apk,axml,arsc,manifest}.go` — new package
- `core/cli/parser.go`, `core/app/{run,usage}.go` — `apk info` verb, `--json`, strict flag guards, driver-free dispatch
- `tests/apk_test.go`, `tests/apk_unit_test.go`, `tests/testdata/fuzz/FuzzParseAXML/*` — quality suite + regression seeds
- `.github/workflows/ci.yml` — FuzzParseAXML in the smoke and weekly long-fuzz lanes
- `README.md`, `core/README.md`, `docs/site/frag-commands.html` — command docs

## Honest limits + next steps

- Real execution on a device/emulator still needs adb (unchanged); ATL/WineDroid view-tree/framebuffer hooks remain upstream (issue #4/#5 territory, unchanged).
- `apk info` detects signing blocks; cryptographic verification (hash the v2/v3 digests) is logged on the roadmap.
- The commit sits on local branch `feat/apk-info`, tree clean. **Not pushed** — pushing/PR awaits Shayan's go-ahead.
