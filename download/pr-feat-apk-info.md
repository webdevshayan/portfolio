# PR: feat/apk-info → main

## Title

```
feat(apk): real APK facts from the file itself — agentdroid apk info, no device needed
```

## Body

```markdown
The agent loop on this repo had one honest gap: everything "worked", but nothing in the CLI could look inside a real APK. Launching one meant either a device with adb or the simulated runtime — and an agent got no real facts about the artifact it was about to install: no package id, no launchable activity, no permissions, no ABIs, no signing info. This PR closes that gap: `agentdroid apk info <path.apk> [--json]` parses the genuine APK bytes — binary AndroidManifest.xml, resources.arsc, APK signing block, lib/<abi>/ layout — and reports them. Stdlib-only, no adb, no device, no runtime.

What it reads from the real artifact:

- **AXML manifest**: package, version code/name (literal or @res/id reference, formatted per its true encoding), min/target SDK, permissions, components with intent filters (actions, categories, deep-link schemes/hosts), exported flags, and the launchable (MAIN+LAUNCHER) activity
- **resources.arsc**: resolves @res/id labels — the real app name a launcher would show, not a placeholder
- **APK Signing Block**: v2/v3/v3.1 detection with a self-validating size-field walk, verified against a real apksig-written artifact
- **ABIs + dex count + zip stats**

Contract kept: read caps checked before decompression (20 MiB manifest / 64 MiB arsc), errors never panics, unresolved facts annotated — never invented. `--json` gives agents machine-readable output.

Fuzzing earned its keep on day one: the new `FuzzParseAXML` target (wired into both CI fuzz lanes) found three hostile-input bugs, all fixed, crash inputs kept as regression seeds — a zero-size chunk that stalled all three chunk walks forever, an out-of-bounds slice on short resources.arsc package chunks, and a nil deref when a start element precedes the string pool.

Verified end-to-end against a real release APK (dev.phantom.mobile 0.2.2, arm64-v8a, signed v2+v3): text and JSON modes, 36/36 E2E checks. Gates: build+vet clean, full suite ok, coverage 90.7% (gate 90%), race clean, golangci-lint clean, all 5 fuzz targets green.

Created with GLM (zgo/glm-5.3-flash) in ZCode.
```

## Commands to run from your machine (repo clone)

```bash
git fetch origin
git push origin feat/apk-info
gh pr create --base main --head feat/apk-info \
  --title "feat(apk): real APK facts from the file itself — agentdroid apk info, no device needed" \
  --body-file pr-body-feat-apk-info.md
```

(`pr-body-feat-apk-info.md` = the markdown body block above, saved as a file next to the clone — content below the title header only.)
