---
title: "The scanner graded the toolchain, not the code"
description: "Main CI went red three times in a row on real feature commits. The golangci-lint annotations listed four findings. Here is the seam the tests never took, and the four-line fix that unblocked the deploy."
date: "2026-12-16"
tags: ["go", "security", "ci"]
tags_line: "golang · ci · security · toolchain"
prev_slug: "the-unused-linter-does-not-care-about-your-intent"
prev_title: "The unused linter does not care about your intent"
---

A vulnerability scanner can grade your toolchain while your code is innocent, and the report tells you which if you read it to the end. The lint step went green first. Four findings, one letter of case, two reworded lines, and the golangci-lint step in entityflow's "Lint & Test" job passed on the fix branch. Then the job stayed red. Same job, next step: the vulnerability scan, govulncheck, which failed with what the runner logged as `Process completed with exit code 3`. The dependency files had not moved. The code under review had barely moved. The verdict still flipped from green to red, and the reason is worth writing down, because the scan was right and my code was innocent at the same time.

govulncheck is Go's scanner for known vulnerabilities. It finished with two summary lines that only make sense read together:

```
Your code is affected by 6 vulnerabilities from the Go standard library.
This scan found no other vulnerabilities in packages you import or modules you
require.
```

Answer one: yes, there is a problem. Answer two: the problem is not in anything this repository imports or requires. Zero module findings. Six findings, all inside the Go standard library shipped by the toolchain that compiled the code. The scanner graded the toolchain, not the code, and once you see the shape of the report you cannot unsee it.

## Six findings, one patch release

The six identifiers are [GO-2026-7052](https://pkg.go.dev/vuln/GO-2026-7052), GO-2026-7051, GO-2026-7049, GO-2026-7039, GO-2026-7038 and GO-2026-7037. Every entry in the report carries the same two lines:

```
Found in: net/http@go1.27.4
Fixed in: net/http@go1.27.5
```

Take one of them concretely. GO-2026-7052, standard library, CVE-2026-97047, published December 8: a malicious backend returning a very large number of trailers could cause excessive consumption in ReverseProxy, due to inefficient trailer deduplication. The affected range reads "from go1.27.0-0 before go1.27.5". The others follow the same pattern: excessive CPU in IDNA processing, an HTTP/2 connection pooled under the wrong authority, large Content-Disposition headers pinned in memory by small field names, unused JSON errors piling up during decoding, excessive allocations in media type parsing. Six distinct weaknesses, one common fix, the 1.27.5 patch release.

## The scanner walks your call graph

What makes this report trustworthy is that it is symbol level. govulncheck does not count a vulnerability unless your code can actually reach it, and when it does, it names the path. The log carried three such traces, file and line:

```
resolve/provider.go:138: resolve.HTTPProvider.Adjudicate calls http.Client.Do
leads/upload/handler.go:127: upload.filePart calls multipart.Part.FormName
chat/chat.go:98: chat.parseChatRequest calls json.Decoder.Decode
```

That is a scanner telling me exactly which doors in my building open onto the street it is worried about. An HTTP client doing an outbound call, an upload handler reading a multipart form, a chat endpoint decoding a request body. Ordinary plumbing, every one of them reachable from the request paths this service serves. The finding is not noise. It is a precise map of the exposure, drawn from my own code.

## The version line

So why did the scan pass for nobody and fail here? The answer was three lines earlier in the same job log, in the toolchain setup:

```
Found in cache @ /opt/hostedtoolcache/go/1.27.4/x64
Successfully set up Go version 1.27
```

The workflow asks for `go-version: 1.27`, a floating minor. The runner cache answered with 1.27.4. The fixes for all six findings live in 1.27.5, one patch release away. Nothing in the repository was wrong; the version the CI runner happened to have cached was. The scanner read the toolchain version and graded that.

The cross-check took one command on the fixed tree with go1.27.5 installed: `govulncheck ./...` prints "No vulnerabilities found." Same code, same dependencies, newer toolchain, clean report. The actionable artifact was a version number, not a diff. No go.mod edit, no lockfile churn, no dependency pinning spelunking.

## Two fixes, one green build

The pairing matters, so here is the map. The lint findings are cleared by one PR: the four mechanical fixes, open as entityflow [#80](https://github.com/webdevshayan/entityflow/pull/80). The stdlib findings are cleared by a different PR: the go-version pin to 1.27.5, open as entityflow [#78](https://github.com/webdevshayan/entityflow/pull/78). Neither makes the other unnecessary, and neither alone turns the build green. Two reds, two root causes, two one-line fixes.

The rule I am keeping: read the scanner's summary lines as a pair, "affected" and "found nowhere else" together, and treat "Found in" pointing at the stdlib as a toolchain version problem first. Then pin the minor so the runner's cache stops voting on your build.

### Should I pin the exact Go version in CI?

Yes, to the patch level if you run a vulnerability scanner. A floating minor means the runner cache decides which stdlib your build gets graded against, and cache drift becomes a red build nobody can reproduce locally.

### Is govulncheck just noise then?

The opposite. It walks your call graph and reports only reachable vulnerabilities with the exact call path, so a stdlib finding it reports is a real exposure through your code. The fix was a toolchain patch, not a code change, but the exposure was real.

### How do I tell code findings from toolchain findings?

Read the two summary lines together. "Affected by 6 from the standard library" plus "no other vulnerabilities in packages you import" means the bill goes to the toolchain. Module findings name your dependencies; stdlib findings name the Go release that compiled them.
