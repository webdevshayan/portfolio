---
title: "The half-imported CSV is a data corruption bug"
date: 2026-12-11
tags: ["go", "sqlite", "backend", "transactions"]
description: "A 500 mid-import left one row behind in SQLite. Statement-level ABORT never made the import atomic. One transaction and an explicit rollback did. Measured."
---

Your CSV import fails halfway. The API answers 500. You fix the file, re-upload, done. Except the first forty rows from the failed attempt are still in the database, and now the re-upload is a duplicate key casino. Nobody filed a bug because the request failed and failed requests write nothing. I measured how wrong that belief is: one row survived a mid-import 500, and one row is all a duplicate needs.

Here is the setup. A lead importer parses a CSV, validates every row, then persists them. The naive version loops over rows and calls Create per row. If the store throws on row two, the handler answers 500 and the code never looks back. Row one is already committed: readable by every list endpoint, counted against the tenant quota, invisible to the client staring at an error page. The failure mode I pinned in a test on the [entityflow backend](https://github.com/webdevshayan/entityflow/pull/73) (part of [issue 39](https://github.com/webdevshayan/entityflow/issues/39)):

```
batch_test.go:89: rows persisted past the 500 = 1, want 0 (imports must be atomic)
```

Two rows in, second row fails, one row survives. That number is from the red commit ([e1c686e](https://github.com/webdevshayan/entityflow/commit/e1c686ecc9d1f04f0b525ea0c09506b8cf3cd5e6)), re-run today on the exact revision, not from memory.

## The trap: statement aborts are not transactions

The fix people reach for first is nothing. "The INSERT failed, SQLite rolled it back, we are fine." Fine means the failed statement is fine. The whole import is not.

SQLite defines this precisely. When a constraint fires with ABORT, the default conflict resolution, the engine "aborts the current SQL statement with an SQLITE_CONSTRAINT error and backs out any changes made by the current SQL statement; but changes caused by prior SQL statements within the same transaction are preserved and the transaction remains active" ([conflict resolution docs](https://sqlite.org/lang_conflict.html)). Read that last clause twice. Prior statements are preserved. The transaction stays open. Row one did not go anywhere.

My test simulates a mid-batch constraint failure with a trigger: `BEFORE INSERT ON leads WHEN new.name = 'fail-me' BEGIN SELECT RAISE(ABORT, 'forced batch failure'); END`. Per the [trigger docs](https://sqlite.org/lang_createtrigger.html), RAISE(ABORT) terminates the current query and returns SQLITE_CONSTRAINT to the application. That is all it does. It has no opinion about the eleven statements that came before it in the same transaction.

So atomicity is not something the engine hands you. It is something you claim, explicitly, before you return.

## The Go contract makes rollback your job

database/sql states the contract in one line: "A transaction must end with a call to [Tx.Commit](https://pkg.go.dev/database/sql#Tx) or [Tx.Rollback](https://pkg.go.dev/database/sql#Tx)." Not "should". Must. After either call, every further operation on the transaction fails with ErrTxDone. If your error path skips the rollback, the transaction sits open on a pooled connection, holding row one hostage, and the next borrower of that connection inherits a live transaction they did not start.

The shape that survives review:

```go
tx, err := s.db.Begin()
if err != nil { return nil, wrap("begin batch transaction", err) }
defer func() { if tx != nil { _ = tx.Rollback() } }()

// quota re-check, then every insert, inside this one tx
...
if err := tx.Commit(); err != nil { return nil, wrap("commit batch", err) }
tx = nil
```

The deferred rollback is a no-op on the success path because `tx = nil` after Commit, and a live rollback on every error path, including panics. Every failure route inside the batch, quota exceeded, insert aborted, commit failure, returns through it. One seam, zero branches to forget.

## Batch is an interface method, not a loop in the handler

The deeper fix is structural. The importer should not own persistence strategy at all. `CreateBatch` joined the store interface, so both implementations must answer the same contract: all rows land or none do.

The SQL store wraps the quota re-check and every insert in one transaction. The in-memory store takes the quota up front and appends under one mutex. Same contract, different engine, and the handler cannot accidentally re-introduce the row-by-row leak because the interface no longer offers a partial write. Mixed-tenant batches are refused before anything touches storage, an import is one tenant per request and pretending otherwise hides a caller bug.

Validation stays outside the seam. A bad email is a row-level skip that lands in the report and its neighbors still import. A store failure is a request-level failure that writes nothing. Those are different failure classes and the API now treats them that way: skips get a report, store errors get an empty database.

## Green, with the race detector on

On the fixed head, the same suite: `go test -race ./leads/...` returns ok for the store (3.001s) and the upload handler (2.490s), including the rollback test that forces a mid-batch abort and asserts total equals zero. Red commit: one row past the 500. Green commit: zero. Same machine, same day, both runs.

One row past a failed 500 sounds harmless. It is a duplicate, a quota thief, and a report that lies on the next import. When your API says "the import failed", the database has to agree: zero rows, every time, at every layer, including the one your in-memory store sits behind. A partial import is a success the client never asked for.
