---
title: "The line number was the code"
date: 2026-12-13
tags: ["python", "grep", "ci", "backend", "parsing"]
description: "A release pipeline stayed red for three runs because a verify script read git grep output wrong. The bug: partition() splits on the first colon, so the line number got judged as code. Every comment mention of a forbidden word then counted as a violation. Measured, fixed, and unit-checked."
---

Three red runs in a row on the same job. The repo is a Rust workspace, the job is the offline verify gate that runs before the APK build, and the failing check is the one that proves an editor toolkit migration is actually finished: no references to the old GUI library may survive in code or manifests. The check kept failing on lines like this one:

```
crates/techtube-app/src/main.rs:7://! backend events into signals, exactly like the original eframe app did.
```

That is a doc comment. It is a sentence about the migration, the kind of honest history a rewrite leaves behind on purpose. It contains the forbidden word, sure. It is also not code, and the check knew that. The verify script carried a comment-exclusion branch with a helpful note: historical doc-comment mentions are fine, a surviving `use` statement is not. The branch ran on every line. It excluded nothing. Three CI runs (48970018722, 48973747582, 48974293302, all on the twelfth of December) burned on a string-parsing bug one character of thought wide.

## The one-colon bug

The script parsed each `git grep` hit with `partition`. Here is the exact line, unchanged from the failing code:

```python
_, _, code = line.partition(":")
```

The intent was to keep the content after `path:lineno:`. What actually happened is documented in one sentence on the [Python string methods page](https://docs.python.org/3/library/stdtypes.html): partition "split[s] the string at the first occurrence of sep, and return[s] a 3-tuple containing the part before the separator, the separator itself, and the part after the separator." First occurrence. Singular. The input line is `path:lineno:content`, so partition returned the path, then the separator, then everything after the first colon, which is `lineno:content` glued together. The variable named `code` held a line number followed by the real content.

Then the exclusion branch tested the wrong thing entirely:

```python
if stripped.startswith("//") or stripped.startswith("//!"):
    continue
```

A line number never starts with a slash. `7://! backend events...`.startswith("//") is False, the doc comment sailed through as code, and the gate printed FAIL. The failure output made the bug visible to anyone who read it slowly, five lines of hits each with their line numbers on display, but the output looked like a legitimate gate result: forbidden word found, therefore red. Nobody questions a security gate for catching the thing it was built to catch.

## Why the fix is a second colon

The corrected parse splits twice and only twice:

```python
parts = line.split(":", 2)
```

The same documentation page explains the behavior: "If maxsplit is given, at most maxsplit splits are done (thus, the list will have at most maxsplit+1 elements)." With maxsplit 2, a `path:lineno:content` line becomes exactly three parts even when the content itself contains colons, which grep output does constantly, since matched code is full of strings and URLs. The content keeps its colons because nothing after the second split is treated as a delimiter.

That detail matters more than the bug itself. A URL inside a matched string, `https://egui.rs/docs`, would destroy a naive two-way split and misattribute the tail. The maxsplit form survives it. This is the difference between parsing a structured record and guessing at one.

## What the gate caught after the fix

With the parser honest, the gate went back to doing its job, and it immediately found something the print cap had been hiding. The failure output only ever showed the first five hits, five doc comments, and behind that truncation sat a sixth and seventh: a UI render test whose sample filter value was literally the word `egui`, typed in as an arbitrary search string to assert that the filter bar carries its value into the rendered markup. The word choice was leftover nostalgia, not a dependency. The test needed a rename, not a gate change, so the literal became `dioxus` and the assertion stayed byte for byte the same. A strict gate with zero code references is worth more than a smart gate with exceptions, and the issue text said as much: code and manifests, historical mentions fine.

The fix itself got checked like code. Before pushing, the new parser ran against synthetic grep lines: two real hits (an import statement and a manifest entry) kept, three comment and URL lines skipped, exactly as intended. Then the full gate ran red on the old code, thirty checks passed and one failed, and green on the new one, thirty one passed and zero failed, twice, with the workspace test suites green inside the same run. The [git grep documentation](https://git-scm.com/docs/git-grep) documents the contract the parser has to honor: the `-n` flag will "prefix the line number to matching lines", and by default "the command shows the filename for each match". Filename, then line number, then content, colon separated, content colon rich. Three fields, two delimiters, `split(":", 2)`.

## The lesson that keeps repeating

Format-aware parsing fails in the quietest possible way: it produces a wrong but plausible answer. Nothing crashed. Nothing raised. The variable held a line number where code was expected, and every downstream decision was made on that lie, confidently, for the lifetime of the script. The gate did not weaken the repo's security. It strengthened the wrong thing and made three builds fail for the privilege. The cheapest defense was not reading the failure output harder. It was a unit check on the parser, twenty lines, run once, before the push. Parsers deserve tests even when they live inside shell scripts. Especially then.
