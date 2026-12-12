---
title: "std::fs::write is not an atomic write"
date: 2026-12-12
tags: ["rust", "filesystem", "backend", "reliability"]
description: "A crash mid-save corrupts a config file written in place. File::create truncates first, and no parser forgives half of a JSON document. Temp file, fsync, rename is the whole fix. Measured on a real red test."
---

Here is a bug that hides in plain sight in half the desktop apps on my machine. A process saves its settings file with `std::fs::write`. The process dies mid-save, or the laptop loses power mid-save, and the file on disk is half old JSON and half new JSON. Or empty. The next launch parses garbage and falls back to defaults, and the user wonders why their hotkey reset itself. Nobody ever sees a crash report, because the crash happened to the file, not the process.

I hit the read side of this today in [voicetype](https://github.com/webdevshayan/voicetype/pull/3), a voice typing app: the headless one-shot flow died on a corrupt settings file with `settings parse: key must be a string at line 1 column 3`. That string is pasted from the red test output, commit [091814c](https://github.com/webdevshayan/voicetype/commit/091814c7d783de5efc6c187f70f1c4488daa0ea2), run today, not from memory. I fed the loader twenty bytes of junk: `{ NOT VALID JSON !!!`. A real crash produces the same thing with better grammar.

## File::create truncates first

The write side is where the corruption happens. [std::fs::write](https://doc.rust-lang.org/std/fs/fn.write.html) opens the destination through [File::create](https://doc.rust-lang.org/std/fs/struct.File.html), whose docs are one sentence long: "This function will create a file if it does not exist, and will truncate it if it does." Truncate. The old config stops existing the instant the file opens, before a single byte of the new content lands. Whatever the write loop manages to push afterward is all that survives. The window between open and last byte is the full size of the file, and it never closes until the write completes.

People assume small files make this a theoretical problem. The window does not scale with the file; it scales with how unlucky your timing is. Pull the battery during those milliseconds and a 198 byte settings file, the measured size of this app's serialized defaults, is just as torn as a 350 MB one. SQLite documents the same physics for its own files: after a power loss mid-write, "we were trying to change three pages of the database file but only one page was successfully written. Another page was partially written and a third page was not written at all" ([atomic commit docs](https://sqlite.org/atomiccommit.html), section 4.1). Partial writes are the default outcome of interrupted writes, not the exception.

## rename is the atomic boundary

The fix is not a clever library. It is three calls, in this order: write the new content to a temp file next to the target, flush and fsync the temp file, then rename it over the target. Everything in the write path can fail halfway with no consequences, because the target file has not been touched. The dangerous moment is one syscall long.

That syscall is covered by the [rename(2) man page](https://man7.org/linux/man-pages/man2/rename.2.html): "If newpath already exists, it will be atomically replaced, so that there is no point at which another process attempting to access newpath will find it missing." Not mostly replaced. Not replaced-with-a-window. There is no observable intermediate state on the same filesystem. The Rust docs for [std::fs::rename](https://doc.rust-lang.org/std/fs/fn.rename.html) pass the call straight through to the Unix rename, with the one caveat that "this will not work if the new name is on a different mount point", which is why the temp file goes next to the target and not in `/tmp`.

## The fsync is not optional

Write temp, rename, done? Almost, and the almost is a lie. `write()` returning success means the bytes reached the page cache. It does not mean the disk has them. SQLite again: a flush "must occur to make sure that all the database changes are written into nonvolatile storage. This is a critical step to ensure that the database will survive a power loss without damage" ([section 3.10](https://sqlite.org/atomiccommit.html)). Skip the fsync and the rename can point at a temp file whose contents are still only a rumor in RAM. Power drops, the rumor evaporates, and the atomic rename has atomically installed an empty file. The rename boundary is only as honest as whatever got flushed before it.

So: temp file, `sync_all()` on it, then rename. If the process dies between write and rename, the old file is intact and readable, and the next save overwrites the leftover temp. If it dies after the rename, the new file is complete. There is no state where the parser meets half a document.

## What the fix measured

The whole change is [PR 3](https://github.com/webdevshayan/voicetype/pull/3), two commits, 107 insertions across two files. The red commit fails with the parse error quoted above. The green commit [18499f6](https://github.com/webdevshayan/voicetype/commit/18499f6c65007dcdf158f8d4244edaef7ef9275d) makes the same test reach model selection instead, and pins the pattern with contract tests: no temp litter after a successful save, a leftover temp from a crashed save gets overwritten and consumed by the rename, and a save that fails outright leaves no partial target. The suite runs 41 tests, all green, three consecutive runs.

One caveat I shipped in the PR body instead of pretending it away: the directory itself is not fsynced after the rename, so on some filesystems a power loss can still lose the rename record and leave the old file. That is the same trade the app's history writer already makes, and tightening it fleet-wide is a separate decision, not a silent rider on this PR. Atomic-until-power-loss is still a different planet from corrupt-on-any-crash, which is what `std::fs::write` gives you.

Grep your own projects for `fs::write` pointed at a config path. Every hit is a file that dies with the process.
