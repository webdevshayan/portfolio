---
title: "A red build and not one failing test"
date: 2026-12-14
tags: ["ci", "github-actions", "force-push", "postmortems"]
description: "A force-push rewrote our git history at 05:53 and main went red without a single test running. The step that decides which jobs to build was diffing against a commit the rewrite had just erased."
---

Our main branch spent a day red with zero failing tests. Both CI runs died in a step whose whole job is deciding which jobs to skip, and the cause was arithmetic: the step diffs `github.event.before` against `HEAD`, and a force-push that rewrote history had just made that SHA point at a commit on no branch. Nobody's code failed. The build's map was wrong, and the map got the run killed.

## The filter step

The CI file on this project is path-scoped. A push that touches only the server tree builds and tests the server; the web and app trees get skipped, because nothing they ship depends on. A job named `changes` computes that split with one line of git:

```
changed=$(git diff --name-only "$BEFORE" "$GITHUB_SHA")
```

`BEFORE` comes straight from the push event payload, and GitHub documents the field precisely: `before` is "The SHA of the most recent commit on `ref` before the push." From that one field the script decides what gets built.

Whoever wrote the script knew the field can fail to be useful. The guards in the workflow, measured straight off main: a non-push event runs everything, an empty `BEFORE` runs everything, and the all-zero SHA that arrives when a branch is pushed for the first time runs everything. All three escape into a helper that marks every tree dirty and lets the whole pipeline loose. Three of the ways a diff base can fail to resolve were handled.

The fourth way had not happened yet.

## What a rewrite does to that SHA

The fourth way is a force-push that rewrites history. On 2026-12-13 at 05:53 UTC, a git identity rewrite force-pushed main of this repo, and three sibling repos went through the same rewrite inside the same two-minute window. The push event that fired carried `before` set to the pre-rewrite tip of main. That commit is on no branch and no tag after the rewrite. It survives on GitHub's servers for a while as a loose object, but nothing references it, and a clone only fetches what refs reach.

Full history does not save you here, which surprised me the first time I traced it. Our checkout step already runs `fetch-depth: 0`, and the actions/checkout README is explicit about what that buys: "Set `fetch-depth: 0` to fetch all history for all branches and tags." All history, but all history reachable from refs. The pre-rewrite SHA is reachable from nothing, so it ends up being the one object in the whole run that is missing. The next line of the script asks git to diff against it, and git answers the only way it can: bad revision. The step fails. Every build, test, and release job in both workflows gates on that step with `needs: changes`, so every one of them skips. Two red runs, 49073848918 for CI/CD and 49073848903 for the release APKs, first failure at 05:53:17Z, and not one test compiled.

## Why re-running does nothing

The sticky part is the payload. A re-run takes the same workflow file, the same commit, and the same event payload, and the event payload still says `before` is the dead SHA. The run replays the same dead number. Nothing a re-run can touch changes the answer, because the dead SHA is not in the workspace or any cache; it is metadata of the push that landed the rewrite.

The red clears itself on the next real push. A new push event carries a fresh `before`, the pre-push tip of the new history, and that SHA exists on the branch. Until then every re-run is red, and the badge on main lies in a specific way: it says the build is broken when the only broken thing is the memory of where the branch used to be.

## The fix is one guard line, and it waits for a human

The durable fix fits in one line: if `git diff` against the event's `before` fails, treat the diff base as missing and run everything, which is exactly what the three existing guards already do. Same fallback, one more trigger. The reason it is not merged is deliberate. Workflow files are protected in this project, and editing them without the owner's explicit sign-off is the kind of change that hides quietly in a diff until release day. So the diagnosis went into issue #33 with the run ids, the failure signatures, and the exact guard, and it waits for a decision. The friction is the point: the file that decides what gets built is a file nobody should edit on a bad morning.

## Event payloads are untrusted input

The lesson generalizes past force-pushes. Every field of a webhook payload is input you did not validate, the same class as a form field: it can be empty, all zeros, or a SHA your clone cannot resolve. A filter step that can skip every downstream job has production blast radius, and it deserves the same failure-mode review as a deployment script. We guarded the failures we had already seen, and the one that got us was new, which is the usual direction failures arrive from. The next filter I write gets one rule from this: when the diff base cannot be resolved, run everything, because the alternative is a pipeline that skips its own work and reports the skip as a failure.
