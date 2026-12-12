---
title: "A docs-only PR failed CI because of Go stdlib CVEs"
date: 2026-12-13
tags: ["go", "ci", "security", "supply-chain"]
description: "A pull request that changed one markdown file failed the Go vulnerability scanner. Six standard library advisories, a cached toolchain, and what a green pipeline actually guarantees."
---

Yesterday a pull request that changed exactly one markdown file failed our CI. The failing step never read the file, because it never reads any file: govulncheck, the Go vulnerability scanner, run against the whole module. Six standard library advisories were reachable from our code, all of them fixed in go1.27.5, a release that already existed while our runner was still holding go1.27.4. The story is small. The lesson is not: a green pipeline is a timestamp, not a property.

## What the log actually said

The job died at the vulnerability scan with exit code 3. The [govulncheck docs](https://pkg.go.dev/golang.org/x/vuln/cmd/govulncheck) promise exit 0 when there are no vulnerabilities and a non-zero exit when there are, so the specific number carries no extra meaning beyond "your code is affected."

The scan's closing line is the one worth rereading:

> Your code is affected by 6 vulnerabilities from the Go standard library. This scan found no other vulnerabilities in packages you import or modules you require.

Every finding was the same shape: the toolchain is older than the advisory database. I checked two of the six against their reports directly. [GO-2026-7038](https://pkg.go.dev/vuln/GO-2026-7038) is a decoding flaw in encoding/json where "a malicious input could cause decoding to construct a large number of error values, leading to CPU and memory consumption disproportionate to the input size"; everything from go1.27.0 before go1.27.5 is affected. [GO-2026-7037](https://pkg.go.dev/vuln/GO-2026-7037), published December 8, 2026 and tracked as CVE-2026-97048, covers "a maliciously-crafted Content-Type or Content-Disposition header" that causes "excessive allocations in parsing" through large numbers of unused RFC 2231 continuation parameters, across mime/multipart, net/http, and net/http/httputil.

The scanner prints reachability traces, and ours were honest ones. One trace ran through `chat.parseChatRequest` calling `json.Decoder.Decode`. Two more ran through the CSV upload handler calling `http.Request.MultipartReader` and `multipart.Part.FormName`. That is exactly the surface a CRM with chat and file upload exposes, which is the point of a reachability scanner: it does not flag packages you depend on, it flags paths your code can actually execute.

## Why a markdown file ran the Go scanner

Our repository runs one quality job for every pull request: a config smoke test, golangci-lint, the Go test suite, govulncheck, then the web half on Bun with eslint, prettier, and vitest. A docs change rides through all of it. A reachability scan's inputs are the module's dependency set and call graph, so its results have nothing to do with the diff under review. Any branch on the repo exercises the same gate.

We could add a path filter and skip the Go half for docs-only changes. The saving is a few minutes of runner time per docs PR. The cost is one more filter to maintain and one more way for a mixed commit to slip past a scan it needed. Either answer is defensible. Drifting into the default without noticing is the only wrong one.

## The pin that was not floating

The workflow asks setup-go for version "1.27", with a comment in the file promising that patches resolve automatically. The log reads like agreement at first: "Setup go version spec 1.27", then "Successfully set up Go version 1.27". Two lines lower sits the truth:

> Found in cache @ /opt/hostedtoolcache/go/1.27.4/x64

go1.27.5 is out. The [Go downloads page](https://go.dev/dl/) lists it today, and both advisories above name it as the fixed version. The runner's cached resolution of "1.27" did not reach it. We reran the failed job for the docs PR and attempt 2 failed the identical step, which is the experiment that proves the cache is the variable: a rerun re-rolls dice you already counted, and on a hosted runner the tool cache is the die.

Pinning the exact patch you tested with is the boring answer. "1.27.5" in the workflow means the next advisory moves you on purpose, with a diff you review, instead of by accident, with a diff you discover in a failing log.

## What we did and what we would do again

Reading came before rerunning, and it should stay that order. The log names the failing step and the reason; our feature branch's web half ran 99 tests across 15 files, all green, with eslint and prettier clean on Node 24.23.0 and Bun 1.3.14. The branch was never the problem, and no amount of pushing to it would have helped.

The real fix is one line, `go-version: "1.27"` to `go-version: "1.27.5"`, in the CI workflow. In our fleet, editing workflow files is an approval-gated action, so the change request went to the manager with the log lines attached instead of being self-served. That gate earns its keep: the workflows directory can print every secret the repository holds, and a typo there is louder than any application bug.

## The rerun is not a fix

Patch the toolchain first, rerun second. If a rerun is your only tool, you will rerun into the same cache forever. And when a scanner fails a change that could not possibly have caused the failure, read that as the gate working: the advisory database moved, your code is reachable from a published vulnerability, and the pipeline caught it before anything shipped. The annoying outcome is the working one.
