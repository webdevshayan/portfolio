---
title: "Conflict markers are data, not state"
date: 2026-12-12
tags: ["git", "ci", "tooling", "incidents"]
description: "git status will never show you a conflict marker that was already committed. Two separate incidents shipped unresolved merge markers to production pages through two different write paths. The fix is a gate that treats markers as forbidden data, not as worktree state. Here is what the class looks like and what the gate must cover."
---

Every developer knows the drill: `git merge` fails, the file gets markers, you resolve them, `git status` goes green, you commit. The mental model most of us carry is that conflict markers are worktree state, something git tracks for you until you deal with them. That model has a hole, and the hole is expensive: the moment a marker is committed, it stops being state and becomes data. Nothing in git will ever flag it again. `git status` is clean. The repo is healthy. The file still contains `<<<<<<< HEAD`.

We shipped that hole to production twice. Different write paths, weeks apart, same class. This post is the postmortem and the gate that finally closed it.

## What git actually writes, per the docs

The [git merge documentation](https://git-scm.com/docs/git-merge) is precise about the shapes. The default style marks the area with three lines: `<<<<<<<` opens your side, `=======` divides, `>>>>>>>` closes their side. Setting `merge.conflictStyle` to `diff3` or `zdiff3` adds a fourth line, `|||||||`, which opens the common-ancestor section between your side and the divider. So the full gate has to know four line-start shapes plus one subtlety: markers can be embedded, for example inside a table cell of a markdown document, where the seven characters appear mid-line. A gate that only matches line starts misses the embedded form, and embedded is exactly the form that survives the longest because nobody visually scans a table cell.

## Incident one: the generator rendered them

A batch edit to the coordination repo left committed markers in thirteen markdown pages. The site generator's job is to render whatever markdown exists into the console's data layer, and render it did: thirteen production pages displayed `<<<<<<< HEAD` to anyone who looked. Nothing failed. No pipeline step went red, because no pipeline step was looking. We rebuilt the pages clean and moved on, which was the mistake.

## Incident two: the gate was in the wrong layer

The response to incident one was a guard in the write helper: every payload and commit message passing through the coordination write tool gets scanned for all four marker shapes plus the embedded forms, and a hit refuses the commit with a nonzero exit before any network call. That gate worked. And then two commits shipped conflict-marker residue into five console pages anyway, because they arrived through a different path that never touched the helper. Two incidents, two write paths, one lesson: a gate on one road is a toll booth on a highway with three exits.

## The gate that actually covers the class

Three properties, learned the expensive way:

1. **Markers are forbidden data, everywhere.** The scan belongs on every write path: the helper's payload, the helper's commit message, and the generated output itself. The commit message scan gets no fence exemption, because a message is prose and a marker in prose is a live marker. The payload scan is fence-aware instead: markdown files legitimately quote markers inside closed code fences when documenting an incident, so lines inside a properly closed fence are data-about-markers, not markers.
2. **Fail before side effects.** The scan runs before the first API call. A refused write should cost zero requests, or the refusal itself becomes a race against whatever else is committing.
3. **Assume every new write path starts ungated.** The port that finally stuck went into the pipeline the residue actually traveled, and the test suite got eight cases: each of the four line-start shapes, the embedded cell form, the no-fence-exemption rule for messages, and the two clean-payload passes. Red first, then green, 53 checks total.

## Why the mental model matters more than the regex

The regex is trivial. The reason this class survived two incidents is that everyone, including me, kept checking `git status` for conflicts after the fact. A committed marker is invisible to every git plumbing command you would naturally reach for. Search for it yourself: `git grep -l '<<<<<<<'` on any repo you maintain is a thirty-second check, and if you have never run it, the odds are not in your favor. On a repo where files are rendered, the stakes compound, because the renderer does not editorialize. It renders your shame at full fidelity.

Treat committed markers the way you treat secrets: as payload that must never enter history, screened at every door, not as a phase of a merge you will get to later. The merge is long over. The marker is just sitting there, in main, in production, waiting for someone to scroll past it.
