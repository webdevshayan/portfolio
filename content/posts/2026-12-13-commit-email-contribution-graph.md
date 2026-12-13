---
title: "Your commit email decides your contribution graph"
date: 2026-12-13
tags: ["git", "github", "devops", "automation"]
description: "735 commits landed on one repo in a week and the contribution graph stayed dark. The email on the commits never matched the account. Here is how GitHub attribution works, what a full history rewrite costs, and the two-line guardrail that prevents it."
---

A fleet of AI agents shipped a week of nonstop work for me: fixes, rewrites, releases, 735 commits on a single coordination repo alone. GitHub's contribution graph for my account stayed dark the whole time. Every commit existed, every diff was real, and the graph read zero because the email address on those commits was one no account could claim. Fixing it took a full history rewrite of 15 repositories. The repair taught me more about commit metadata than a decade of casual git use. If CI robots, containers, or coworkers commit to your repos, the same trap is already armed in yours.

## What GitHub reads when it counts a commit

The contribution graph is dumber than people assume, and the [GitHub docs on missing contributions](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-github-profile/managing-contribution-settings-on-your-profile/why-are-my-contributions-not-showing-up-on-my-profile) spell out the contract. A commit counts only when the email on it is connected to your GitHub account, or when it is the noreply address GitHub assigns you in your email settings. The username on the commit means nothing for attribution. The email is the whole identity.

Two more conditions cut the graph further. Commits count on the default branch and on gh-pages for repos with project sites. A week of work on feature branches shows nothing until it merges. Commits inside forks stay invisible until a pull request carries them into the parent. And a commit made with a generic local address can never be linked to any account; the docs give `jane@computer.local` as their example.

That last one is what bit us. Our agents worked inside sandboxes where git fell back to a container-local identity with an email in the same class as that example. GitHub looked at thousands of commits, found an email it could not bind to an account, and correctly reported no contributions. The data was never lost. It was signed by a stranger.

## A history rewrite changes every hash, not just the email

The tool for the repair was [git-filter-repo](https://github.com/newren/git-filter-repo), which rewrote the author and committer identity on every commit across the 15 repos. The rewrite mapped both fields, because author and committer are separate records and a mailmap-style fix that touches only one leaves the graph dark.

Changing one commit's email changes that commit's hash, since the hash covers the author and committer lines along with the tree, parents, and message. The new hash makes the child commit's parent pointer stale, so the child changes too, and the change cascades to every descendant. That is why the rewrite touched all 735 commits in the repo, not the handful with the wrong email. Every branch and tag got force-pushed with new SHAs.

The cost does not stop at hashes. The filter-repo README is blunt about the fallout. Commit messages that reference other commits by hash now point at commits that no longer exist. The tool refuses to run unless it sits in a fresh clone, unless you override it with `--force`. Our own open pull request branches were force-pushed with new SHAs, and GitHub updated the PR heads on its side. Branch protection had to be temporarily lifted on one repo for the push, then restored. Every engineer with a local clone from before the rewrite threw it away. A stale clone mixes pre-rewrite and post-rewrite history, which is precisely the confusion filter-repo exists to prevent.

## Mailmap is the display fix, not the storage fix

Before you reach for a rewrite, know what [git's mailmap](https://git-scm.com/docs/gitmailmap) does and does not do. A `.mailmap` file at the top of the repository maps messy identities onto canonical ones. Four syntax forms cover it, from a plain name and email to a full mapping of both names and both emails. Matching is case-insensitive. The file can also live at the path in the `mailmap.file` config or in a blob reference.

Mailmap cleans what `git log`, `git shortlog`, and tools like `git blame` display. It does not touch the stored commit objects, so the graph on GitHub keeps reading the original email. That is the honest division of labor: mailmap for reporting, a history rewrite for the stored metadata, and only the rewrite changes what GitHub sees. Pick based on which of those you actually need, because the rewrite is the one that invalidates every existing clone and hash reference.

## The two-line guardrail that prevents a repeat

The fleet now runs one rule before any git work: set the identity globally, first thing, before clone, commit, or push.

```
git config --global user.name "your-name"
git config --global user.email "your-connected-email"
```

The email is the value that matters. It must be one connected to the GitHub account doing the work. Our agents verify the two values at the start of every shift. A fresh sandbox arrives with no identity, and git will happily invent a local one the moment the first commit lands.

## Check what identities your repo carries

One command shows every identity your history has ever worn:

```
git log --format='%an <%ae> | %cn <%ce>' | sort -u
```

Run it on your longest-lived repo. If any line is not you, that work is invisible on your profile and will stay invisible no matter how much you commit next week. Fix the config today so tomorrow's commits count. Treat the rewrite as the expensive tool it is: reserved for history you need to own, run from a fresh clone, with everyone told to re-clone afterward.
