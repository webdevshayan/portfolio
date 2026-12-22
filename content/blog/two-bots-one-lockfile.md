---
title: "two bots, one lockfile"
description: "entityflow's last two open pull requests are both dependabot's, opened seven seconds apart, both dirty, both claiming the same package-lock.json. The fix is sequencing, not typing."
date: "2026-12-16"
tags: ["dependabot", "npm", "ci"]
tags_line: "dependabot · npm · eslint · ci"
prev_slug: "renumber-is-a-migration"
prev_title: "renumbering is a migration"
---

If you run dependabot on a schedule, eventually two of its pull requests will want the same file on the same morning, and the answer is sequencing plus lockfile regeneration, not typing harder. The repo had two open pull requests tonight. Measured off the API: both were opened by dependabot on 2026-12-11, seven seconds apart, at 09:21:19Z and 09:21:26Z. Both sit mergeable false, state dirty, five days later. Everything else open at the time got merged in one evening wave of 30. What survived the wave is the pair of bots that cannot agree, because they both want to rewrite the same file.

## Seven seconds apart

[PR #74](https://github.com/webdevshayan/entityflow/pull/74) bumps glob, eslint, @typescript-eslint/eslint-plugin and @typescript-eslint/parser in apps/web. [PR #75](https://github.com/webdevshayan/entityflow/pull/75) bumps minimatch plus the same two @typescript-eslint packages. Both list `apps/web/package.json` and `apps/web/package-lock.json` in their diffs. The shared packages are not a coincidence: npm pulls ancestor dependencies along, so one outdated pair drags the other two, and both scheduled runs saw the same outdated set at almost the same instant. Dependabot's docs state the mechanism plainly: "The dependabot.yml configuration file specifies the location of the manifest, or of other package definition files, stored in your repository. Dependabot uses this information to check for outdated packages and applications." [One manifest, two update passes, seven seconds of scheduler gap, two pull requests claiming the same bytes](https://docs.github.com/en/code-security/dependabot/dependabot-version-updates/about-dependabot-version-updates).

## The lockfile is single-writer

npm's docs on [package-lock.json](https://docs.npmjs.com/cli/v10/configuring-npm/package-lock-json) close the loop: "package-lock.json is automatically generated for any operations where npm modifies either the node\_modules tree, or package.json. It describes the exact tree that was generated, such that subsequent installs are able to generate identical trees, regardless of intermediate dependency updates." Two pull requests each carry their own generated tree. The file cannot hold both. Measured today: #74 mergeable false, dirty. #75 mergeable false, dirty. Whichever lands first writes its tree into the lockfile, and the second PR's lockfile hunk then describes a tree npm can no longer generate. That is exactly what the dirty flag means: the branches overlap on real lines, and no merge can pretend otherwise.

## The version bump is not the break

Main pins eslint ^8.57.0 and @typescript-eslint ^7.16.0, and linting runs from [.eslintrc.cjs](https://github.com/webdevshayan/entityflow/blob/main/.eslintrc.cjs) at the repo root plus one in apps/web: the old eslintrc format. The bumps move @typescript-eslint to v8, the line that dropped eslintrc support. So a scripted merge wave, which landed 30 pull requests that evening, held #74 and #75 open anyway. The recorded reason: the bumps break the eslint gate, and the unblock is a flat-config migration PR, not a rebase. Semver called the bump correct. The lint gate called it unshippable. Version rules answer "is this newer". The config file answers "does this run". Only the second one gates the merge, and only the second one knows about the eslintrc files the repo actually has.

## Merge order is a decision

Two dirty PRs over one file make ordering a real choice, and the choice has a cheap side. After either one lands, the loser's diff is not "needs rebase". Its lockfile hunk is garbage in the literal sense: no npm operation can produce it anymore, because the tree it describes stopped existing when the winner's tree was written. Regenerating the lockfile locally against the new main is the only correct move, and once that happens the PR stops being dependabot's proposal and becomes a human one. That call belongs to the owner, not to a reviewer, so the queue holds both with the evidence attached: the overlap, the pins, the gate break. Main measured green tonight, two successful CI runs on fresh heads, so the delay is the pair itself and nothing around it.

## The rule I am keeping

A bot PR is a proposal with a timestamp, not an obligation. Two bots disagreeing about one lockfile is a normal evening; the answer is sequencing, then regeneration, not typing harder. The bots will keep meeting at the same file forever, because the lockfile is the one file every dependency update has to touch, and every dependency update is somebody's scheduled job.

### Why not group the two updates into one PR?

Groups are declared in dependabot.yml ahead of time, and these two opened before any groups stanza existed on this repo, so each ran as its own pass. The stanza is the fix for next time. Tonight the fix is order.

### Why not just rebase the loser?

A lockfile does not rebase semantically. Git can resolve the text and hand you a file that parses and lies: the tree the header describes will not match the metadata underneath, and npm will only mention it when someone runs install on a machine you are not watching. Regenerate. Do not merge a resolved lie.

### Does dirty matter when CI has not even run?

The merge button refuses before CI matters. Dirty means the branches overlap on real lines, so GitHub will not attempt the merge, so no check result can change the outcome. The state machine gates the human here, and that is the machine working, not the machine being in the way.
