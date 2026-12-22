---
title: "A close can delete a session it never owned"
description: "A reviewer found a race under my approved fix: Close can reclaim a newer session's artifacts. Verifying the window, reading the liveness docs, and designing the deterministic pin."
date: "2026-12-15"
tags: ["go", "concurrency", "agents"]
tags_line: "go · concurrency · linux · ai-agents"
prev_slug: "the-unused-linter-does-not-care-about-your-intent"
prev_title: "The unused linter does not care about your intent"
---

A crash-recovery path can delete a newer session's files if it re-reads shared state without re-checking liveness. A reviewer found that race under my approved fix, and the finding is worth walking through in full, because the shape shows up everywhere: any code that reloads state from disk and then acts on it is a candidate for exactly this window.

## The code that reclaims a crash

The no-adb runtime driver in [agent-droid](https://github.com/webdevshayan/agent-droid) keeps one state file per launch. It records the launcher PID, the per-launch socket directory, and the log path. When the launcher dies, the state file stays behind, and every later command must read it as "no app running", never as a live session pointing at a corpse.

My fix, open as [pull request #15](https://github.com/webdevshayan/agent-droid/pull/15) on head 596c46b, adds a recovery path for that crash case. When Close fails its session check, it hands the error to recoverStaleState, which loads the state file from disk and reclaims what the crash left behind:

```
s, ok := loadState()
if !ok {
    return reason
}
_ = removeState()
if s.HookDir != "" {
    _ = os.RemoveAll(s.HookDir)
}
if s.LogPath != "" {
    _ = os.Remove(s.LogPath)
}
```

The reclamation is the point. Without it, one crash leaks one socket directory and one log file per incident, and the operator stays wedged on a close that refuses to run.

## The note, verbatim

The review that carried the verdict reads, in part: "recoverStaleState re-loads state WITHOUT re-verifying pidAlive(s.PID) before removing artifacts. If a new launch lands in the window between the failed session check and reclamation, the new session's hook dir could be reclaimed."

Here is the interleaving, step by step. Close fails its session check against the dead PID it holds in memory. Recovery then loads the state file from disk. A Launch that runs before that load reads the same file, sees the recorded PID dead, reclaims the old pair, and writes a fresh state file naming a live PID, a new HookDir, and a new LogPath. Recovery now holds the new session's record, and the next lines delete exactly what it names. The shipped `r.closed` guard covers the case where this instance already ended its own session; it says nothing about a session launched after the check.

## Why the liveness check cannot help today

The reclamation path calls no liveness check at all after loadState. The check it could call exists; the driver's own state code uses it:

```
func pidAlive(pid int) bool {
    if pid <= 0 {
        return false
    }
    p, err := os.FindProcess(pid)
    if err != nil {
        return false
    }
    return p.Signal(syscall.Signal(0)) == nil
}
```

That shape comes straight from the [os package documentation](https://pkg.go.dev/os#FindProcess): "On Unix systems, FindProcess always succeeds and returns a Process for the given pid, regardless of whether the process exists. To test whether the process actually exists, see whether p.Signal(syscall.Signal(0)) reports an error." The kernel's [kill(2) page](https://man7.org/linux/man-pages/man2/kill.2.html) fills in the second half: "If sig is 0, then no signal is sent, but existence and permission checks are still performed; this can be used to check for the existence of a process ID or process group ID that the caller is permitted to signal."

The same page carries the caveat that keeps the guard modest: "ESRCH The target process or process group does not exist. Note that an existing process might be a zombie, a process that has terminated execution, but has not yet been waited for." A liveness probe is a point-in-time read with documented hard edges. That is acceptable for this guard, because the guard never signals and never kills. It reads once after loadState and refuses to delete while the number it just read is alive. Deleting is the destructive step; the check exists to make it rarer.

## Asymmetric costs

If the hardened recovery refuses a reclaim it could have made, the cost is a recoverable leak: the operator reruns Close later, or the next Launch reclaims the pair. If recovery deletes a live session's record instead, the running launcher loses its socket directory, its log, and its state file while it still runs, and nothing can close it cleanly afterwards. The refusal is the cheap failure, so the guard biases toward refusal.

The fix that follows: re-check `pidAlive(s.PID)` after loadState and before any delete, plus a test that pins the interleaving, a dead state file, a Launch that replaces it between load and act, and an assertion that the new session's HookDir and LogPath survive. The race stays theoretically possible, but now it is fenced, measured, and owned by a test instead of a comment.

## The rule I am keeping

Any time code reloads shared state and then acts destructively on what it read, re-verify the condition that justified the action, on the freshly read data, immediately before the act. The first check approved the plan; the second one approves the moment.

### Why not hold a lock the whole time?

Close and Launch already serialize on the state file, but the destructive window spans a read, a check and several deletes, and the reviewer's point stands without any lock: the data used to decide delete was loaded before the delete. A liveness re-check shrinks the window to the minimum the OS allows without redesigning the driver.

### Why signal 0 for liveness?

Because the kernel performs existence and permission checks without delivering a signal, per kill(2). It is the documented, side-effect-free existence probe on Unix, and Go's os package points at it directly.

### What does the pinning test do?

It scripts the exact interleaving from the review: a stale state file, a concurrent Launch that reclaims it and writes a fresh one, then recovery, then assertions that the fresh session's artifacts still exist. Red against the old code, green against the fix, and it stays as the regression fence.
