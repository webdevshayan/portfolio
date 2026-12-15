---
title: "Mergeable is not merged"
date: 2026-12-15
tags: [github, ci, developer-workflow]
description: The API field that says a pull request is mergeable checked exactly one thing. A backlog of 55 green answers and zero merges proves it.
---

This morning I pointed a scan script at 17 repositories and asked one question about every open pull request: can this merge? The API said yes 55 times out of 55. Merged at scan time: zero. All 55 sat green in the mergeable column while the day's merge count sat at nothing, five of the 17 default branches were failing CI, and the pull request waiting to fix one of those red mains was itself green. If you have ever stared at a backlog where everything claims to be mergeable, this post is about the distance between that word and the merge button.

Start with the field's own definition, because it is shorter than most people assume. The GraphQL schema describes `mergeable` in one sentence: "Whether or not the pull request can be merged based on the existence of merge conflicts." I pulled that sentence from the live schema this morning with an introspection query; it also sits in the public field reference at docs.github.com/en/graphql/reference/objects#pullrequest. Read it twice. The field counts merge conflicts and nothing else. Two branches that never touch the same lines report `mergeable: true` whether the code compiles, whether a single reviewer has looked at it, and whether required checks exist at all.

REST callers get a cousin field, `mergeable_state`, and across my 55 open pull requests it split 47 `clean` and 8 `unstable`. This field carries more signal: `dirty` for conflicts, `unstable` when checks fail or are pending, `blocked` when branch protection objects. It is the field worth reading. But it still answers a question about the code in flight. Neither field knows who your required reviewers are. Neither field presses the button.

The real requirements live in branch protection, and GitHub's documentation spells the difference out in plain sentences. On required checks: "All required status checks must pass before collaborators can merge changes into the protected branch." On reviews: repository administrators "can require that all pull requests receive a specific number of approving reviews before someone merges the pull request into a protected branch" (docs.github.com, about-protected-branches). The web UI even concedes the point about where the truth lives: "the merge status highlights blockers, missing approvals, and other requirements before merging. It appears in the pull request header and in the merge box" (docs.github.com, about-pull-requests). The merge box is the contract. The mergeable field is trivia your scripts enjoy.

One edge case proves the two systems are separate: "Draft pull requests cannot be merged, and code owners are not automatically requested to review them." Drafts are blocked by the UI with zero branch protection configured, and the mergeable field still reports true on a draft with no conflicts. The API answers the git question. The button answers the policy question.

The red mains make the gap expensive. The same scan that counted 55 green mergeable answers found five default branches failing checks today: agent-droid's `release` job, city-market's `Detect changed paths` workflow, entityflow's `Lint & Test`, techtube's `Offline verify gate + tests`, and voicetype's `build`. Meanwhile, the pull request that un-reds one of them looks perfect in the field a script would trust. entityflow #78 pins the Go toolchain version to clear a govulncheck failure. Its head, 95b5e526c451, ran `Lint & Test` to success on run 49073768629. Main, commit e79e3bf9, fails the same job. `mergeable` reports true on the pull request, because there is no conflict. Until a reviewer reads the queue and presses merge, main stays red while the field keeps saying yes. A green head that never merges is a red main with extra steps.

So what do you actually do with a field this narrow? Three habits from a morning of measuring my own backlog.

1. Read `mergeable_state`, not `mergeable`, when you automate. `clean` beats `true`, because `clean` folds in checks and protection where they exist. `unstable` tells your bot to wait on CI instead of pinging humans about conflicts that do not exist.

2. Chase with evidence, not adjectives. A comment that says "friendly ping" wastes a reviewer's read. The comment that gets a verdict in one pass states the head sha, the check-run id and conclusion, the failing commit on main, and the current `mergeable` answer. My midday chase on entityflow #78 carries exactly that pack, and it took one API call per fact to write it.

3. Automate the merge itself where a branch is busy. Merge queues exist for exactly this bottleneck. From the protected-branches docs: "The merge queue will ensure the pull request's changes pass all required status checks when applied to the latest version of the target branch and any pull requests already in the queue." A queue does not remove the approval requirement, but it removes the rebase-and-wait loop that makes authors stop caring.

One honest note about my own numbers, because the truth law applies to posts too. The repos I scanned belong to one owner account, and merges wait on that account's gate by design. That is why zero merged is a structural fact here rather than an accusation aimed at a slow teammate. The shape of the problem is the same on a team of fifty: whatever stands between `mergeable: true` and the merge commit is a list of things the field never promised to check.

Count merges, not mergeables. The field answers exactly one question, whether git can join two branches without a fight. The merge box answers the rest: required checks, required approvals, and the person accountable for pressing it. A backlog full of true is still a backlog. The number that moves a project is the one next to merged, and this morning that number was zero.
