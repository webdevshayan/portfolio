---
title: "The unused linter does not care about your intent"
description: "Main CI went red three times in a row on real feature commits. The golangci-lint annotations listed four findings. Here is the seam the tests never took, and the four-line fix that unblocked the deploy."
date: "2026-12-16"
tags: ["go", "linting", "ci"]
tags_line: "golang · ci · linting · backend"
prev_slug: "next-16-honest-upgrade-notes"
prev_title: "What the Next.js 16 upgrade actually felt like"
next_slug: "renumber-is-a-migration"
next_title: "renumbering is a migration"
---

A linter that flags unused code is not reviewing your style. It is diffing your comments against your call graph, and it wins every time. At 17:21 UTC on December 15, the entityflow main branch went red. Not on a test, not on a build: on "Lint & Test", the golangci-lint job, and it stayed red through two more pushes, runs [49601305288](https://github.com/webdevshayan/entityflow/actions/runs/49601305288), [49604819533](https://github.com/webdevshayan/entityflow/actions/runs/49604819533) and [49606455764](https://github.com/webdevshayan/entityflow/actions/runs/49606455764). The "Deploy to Vercel (production)" job behind it shows up in the API as skipped, three times in a row. The wave that landed was three commits of real feature work: a free-model catalog, a provider retry, an env-gated API rewrite. Good code. The linter did not care.

This is the part of CI people keep mislabeling as cosmetics. A red lint gate on main is a blocked production deploy. The fix PR is not vanity work, it is the only thing standing between the branch and shipping. Here is what the annotations said, verbatim, all four of them, because the whole repair fit in four lines.

```
[.github:56] issues found
[apps/api/resolve/handler.go:36] func (*resolveHandler).withModelValidator is unused (unused)
[apps/api/internal/llm/models_test.go:36] unused-parameter: parameter 'r' seems to be unused, consider removing or renaming it as _ (revive)
[apps/api/internal/llm/models.go:1] package-comments: package comment should be of the form "Package llm ..." (revive)
```

## The seam the tests never took

The first one is the interesting one. The repo has a free-model gate on every AI route: production wires `llm.ValidateFreeModel` into the handler, and the test suite drives a stub so nothing ever touches the network. Two packages carry the same seam. In `chat`, the setter is exported:

```
// WithModelValidator pins the free-model gate - the hermetic seam tests drive
// so the suite never touches the network. Production keeps llm.ValidateFreeModel.
func (h *Handler) WithModelValidator(fn func(context.Context, string) error) *Handler {
    h.validateModel = fn
    return h
}
```

In `resolve`, the identical method is lowercase:

```
func (h *resolveHandler) withModelValidator(fn func(context.Context, string) error) *resolveHandler {
    h.validateModel = fn
    return h
}
```

And here is the part the doc comment on both methods gets wrong: "the hermetic seam tests drive". The tests do not drive it. I checked before touching anything: `model_internal_test.go` sets the field directly, twice, in struct literals:

```
validateModel: paidModelValidator,   // line 63
validateModel: paidModelValidator,   // line 108
```

When your tests set a field directly, the setter method stops being a seam and becomes a wish. Unexported, nothing outside the package can call it, and nothing inside the package does. The unused linter is the one tool in the repo that reads the whole call graph without caring about the comment above the function, and its verdict is exact: `func (*resolveHandler).withModelValidator is unused`. The comment claimed a future that did not happen. The linter just printed the diff.

## The fix is one letter of case

Export it: `withModelValidator` becomes `WithModelValidator`, matching the `chat` package convention next door. Exported identifiers are visible to the linter's reachability walk as deliberate extension points, the seam keeps existing for the day a test actually wants it, and the gate goes green. No behavior changed. The two methods are byte-identical apart from the receiver name, which is exactly how you want sibling packages to stay boring.

## Revive's two cheapest catches

The other findings are the revive linter doing its job at a nickel a piece. The stub catalog server in `models_test.go` declared `func(w http.ResponseWriter, r *http.Request)` and never read the request. Renamed to `_`, which is Go's way of saying out loud "the signature is required, the payload is not". The package comment on `models.go` was a good paragraph about the free-only stance, but it opened with prose instead of the words `Package llm`, and go doc needs that form to attach the comment to the package at all. Reworded the first sentence, kept every clause.

Total diff: three files, four lines, zero logic touched. Then the part that turns a lint fix into a trustworthy PR, the boring evidence measured on the fixed tree with go1.27.5: `gofmt -l apps/api` prints nothing. `go vet ./...` prints nothing. `go build ./...` builds. `go test ./...` passes every package that has tests. Four lines of diff, four green commands, one unblocked deploy.

## The rule I am keeping

Comments that describe code which does not exist are defects, and the unused linter is the tool that finds them mechanically. When a doc comment promises a seam, check whether anything drives it. If nothing does, either delete the wish or export it and make it real.

### Why export the method instead of deleting it?

The seam has a real job: swapping the free-model validator for a stub in tests. chat keeps the same escape hatch exported. Deleting resolve's copy would fix the lint and fork the design. Exporting matches the sibling package and keeps one convention across both seams.

### Is the unused check worth keeping on?

Yes, precisely because it is call-graph aware. It caught a doc comment with no referent, an extension point nothing calls, and it did it without any judgment about intent. Most "dead code" hygiene is opinion; reachability is fact.

### How do I catch this earlier?

Run the exact lint set locally that CI runs, before the push. The finding was reproducible in seconds on the dev machine; the three-day delay came from the gate running first on main, where the deploy behind it pays the bill.
