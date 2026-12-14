---
title: "One thread, one working tree"
date: 2026-12-14
tags: ["git", "rust", "agents", "architecture"]
description: "Coding agents stomp each other when they share a checkout. Git solved this years ago with linked worktrees, and t3code's worktree-per-thread turns every agent thread into its own branch and directory with about fifty lines of Rust."
---

Give two coding agents the same checkout and wait. One is mid-diff while the other decides the branch should move. One stages files for its commit while the other runs `commit-all` and sweeps them into the wrong message. Neither agent is broken; the working tree is a piece of shared mutable state and we handed both of them the same one. The fix t3code ships is not a scheduler or a lock file. It is a git feature from 2015 wearing a thin Rust wrapper: every thread gets its own linked worktree on its own branch.

## The checkout is global state

A working directory tied to one `HEAD` and one index can only mean one thing at a time. That is fine when the users are humans who take turns. Agents do not take turns. A thread that tells the agent to "run the tests while I refactor" is already two agents' worth of filesystem traffic in one directory, and the failure modes are silent: a branch switch invalidates half of another thread's plan, staged files leak across intents, a clean rebuild wipes a build cache the other thread was relying on. Branches protect commits from each other, but the working tree where the commits get made was left as a singleton.

## Git already had the answer

`git worktree` has existed since 2015 and the manual states the capability plainly: "A git repository can support multiple working trees, allowing you to check out more than one branch at a time." Sharing the object store and refs, private `HEAD` and index per tree. Every worktree is a full checkout backed by the same repository, so no clone cost, no fetch cost, no duplicate objects on disk. The manual's exact words on the add command: "Create a worktree at <path> and checkout <commit-ish> into it. The new worktree is linked to the current repository, sharing everything except per-worktree files such as HEAD, index, etc."

Git also guards the one real hazard on its own: "By default, add refuses to create a new worktree when <commit-ish> is a branch name and is already checked out by another worktree." You cannot point two worktrees at the same branch, so git itself enforces that each tree has its own branch to wander around in. The constraint that makes worktree-per-thread safe comes built in.

## The wrapper is about fifty lines

The t3-git crate (crates/t3-git/src/lib.rs on webdevshayan/t3code at d664cd9) wraps this in roughly fifty lines, doc comments included, and the shape is worth copying. A constant names the parking lot: `WORKTREE_DIR: &str = ".t3-worktrees"`. `worktree_add(name)` runs `git worktree add -b t3/<name> .t3-worktrees/<name>`, which creates the branch and checks it out in the new tree in one command. The add is idempotent: if the path already exists, return it, do not fail. `worktree_remove(name)` runs `git worktree remove --force` and only if the path exists, then returns `Ok(())` no matter what, because a missing worktree is a success state for a deletion. `worktree_list()` reads the parking-lot directory and returns sorted names. One guard deserves applause: worktree names are server-generated thread ids, but `worktree_path` strips path separators anyway, so a hostile name cannot walk out of the directory.

The unit test in the same file does what the docs promise: `worktree_add_remove()` adds `thread-1`, asserts the list contains it, and works on the new checkout, then removes it. The server layer ties it to the thread lifecycle: a thread can be created with its own worktree, and when the thread dies the server kills the agent first and tears the worktree down best-effort afterward.

## The branch outlives the tree

Removal tears down the directory and leaves the `t3/<name>` branch in the repository. I read that as deliberate, and I would keep it either way: the branch is the thread's audit trail. When a session ends you can `git log t3/<thread-id>` and read exactly what that thread did to the codebase, weeks later, with no log aggregation in sight. `git branch --list 't3/*'` doubles as a live-threads report. Storage is the only cost, and branches are the cheapest thing git keeps.

There is an asymmetry here worth naming: the worktree is disposable, the branch is the record. Threads come and go; what they did is permanent, reviewable, and cheap. A design where thread death also deletes the branch would save a few kilobytes and destroy the paper trail, and the fact that the code does not do that is the kind of small decision that ages well.

## What I would steal for any harness

The pattern generalizes past this codebase. Any system that runs autonomous workers against a repo, CI bots, migration runners, batch code-fixers, should hand each worker a linked worktree and a private branch instead of a shared checkout. The ingredients are one constant, one idempotent add, one forgiving remove, and one list, and git does the rest: isolation comes from per-worktree `HEAD` and index, safety comes from git's own refuse-if-branch-taken rule, and traceability comes from naming the branch after the unit of work. The first time two agents clobber each other's checkout costs more than fifty lines ever will.
