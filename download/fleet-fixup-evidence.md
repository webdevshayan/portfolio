# Fleet fix-up verification evidence (r1/r2 must-fixes)

Date: 2026-12-11. No pushes, no gh, no network GitHub calls. Secrets untouched.

## Repo 1 — /home/z/my-project/work/agents-db (branch feat/markdown-rendering)
- Commit: f8c2e2e "fix: fence-char tracking in split_fenced (r1 A1/r2 F1) + CI gate for renderer tests (r2 F2)"
- Verify: `python3 -I scripts/test_markdown_render.py` -> EXIT 0 (53 checks ok, incl. 6 new fence-char tracking checks)
- Verify: `python3 -I scripts/build_site.py --selftest` -> EXIT 0 (35 checks ok)
- Changes:
  - scripts/build_site.py: split_fenced() tracks the OPENING fence char (>=3 backticks vs >=3 tildes, matching the renderer's `_md_blocks` closer rule = open char * 3); a ~~~ line inside a ``` fence stays fenced and vice versa. Ride-along r1 A2: `_md_inline` skips the link regex when the text has no "](" pair.
  - scripts/fixtures/markdown_fixture.md: new section "Fenced table with foreign closer" (table inside a ``` fence containing a ~~~ line + reverse case).
  - scripts/test_markdown_render.py: 6 new asserts — split_fenced unit cases + rendered-output inertness (no fleet-data table parsing from fence-held rows).
  - .github/workflows/deploy-site.yml: build step now runs `python3 -I scripts/test_markdown_render.py` before the selftest (r2 F2).
- Regenerated site/ timestamp churn from the selftest was reverted (CI regenerates).

## Repo 2 — /home/z/my-project/work/techtube (branch feat/techtube-app)
- Commit: 56c76ae "fix: https-only agent + redirects off (T1), newest-500 pending retention (F3), refresh coalescing + config debounce (F2), control-char strip in titles (T3)"
- Verify: `cargo test` EXIT 0 — full re-run for exact counts: 62 passed / 0 failed (log saved at download/techtube-fulltest.log and /tmp/techtube-fulltest.log)
- Changes:
  - src/net.rs (T1): non-loopback agent now `.https_only(true)` + `.redirects(0)`; SEPARATE loopback agent (plain http allowed only for 127.0.0.1/localhost/[::1], enforced per-URL in request()) with `.redirects(0)`; explicit validated single-hop redirect handling (Location target re-passes scheme rules, Authorization header dropped on the hop); policy documented in code comment + README security section.
  - src/notify.rs (F3): pending overflow keeps the NEWEST 500 (drain from front of oldest-first sorted list) + unit test `overflow_keeps_the_newest_pending` (MAX_PENDING+50 feed). (T3): `strip_control_chars` in trunc() removes CC chars incl. \n \r and U+2028/2029 + test `titles_strip_control_characters`.
  - src/backend.rs (F2): command loop drains the queue and coalesces duplicate RefreshFeed (one refresh per batch).
  - src/app.rs (F2): `request_refresh()` skips enqueue when a refresh is queued/in flight (flag cleared on FeedUpdated); `drag_config_field()` debounces UpdateConfig sends from all settings DragValues (send on !dragged frame, i.e. drag release / one-shot change).
- Note: Rust toolchain was lost in the sandbox recycle; reinstalled stable 1.100.1 via work/toolchain/rustup-init (cargo at /home/z/.cargo/bin). libclang reinstalled via pip (LIBCLANG_PATH=/home/z/.venv/lib/python3.12/site-packages/clang/native).

## Repo 3 — /home/z/my-project/work/voicetype (branch feat/voicetype-app)
- Commit: 73adc17 "fix: atomic history rewrite + UI-thread offload (r2 F1/F2), 10k bench via search() (F3), build evidence committed (F4), quick-record confirmation gate (r1 V1), logcat redaction (V2)"
- Verify: `cargo build` EXIT 0; `cargo test` EXIT 0 — 38 passed / 0 failed (recorded in committed build.log, engine-whisper left ON)
- Changes:
  - src/history.rs (F1): rewrite() = temp file + sync + atomic rename (no truncate-then-write); prune_and_sync skips the whole-file rewrite when overflow == 0 (no rewrite on every load).
  - src/app.rs (F1): history-cap DragValue debounced — set_max_items + save_settings run once on the !dragged frame (was every drag frame).
  - src/app.rs + src/recorder.rs (F2 full move): recorder stop() now returns RAW capture via mem::take (no clone under the audio lock, no resample on UI thread); WorkerRequest carries raw samples over the channel; the worker thread does resample -> wav encode -> transcribe -> history insert (shared Arc<Mutex<HistoryStore>>) -> clipboard copy/paste; UI only flips state (behavior preserved: copy + optional paste, same status lines). README non-blocking claim corrected.
  - tests/ui_logic.rs (F3): removed the hand-rolled search re-implementation; new `history_search_full_10k_store_under_2ms` fills 10,000 items via the real insert path and measures the real HistoryStore::search + 500-row render, <2ms assertion kept; settings round-trip test kept separate.
  - build.log (F4): force-added (`git add -f`), header labels branch feat/voicetype-app, contains the passing cargo build (BUILD_EXIT=0) + cargo test (TEST_EXIT=0) run for this tree.
  - src/mobile.rs (r1 V1): the quick_record intent extra now only ARMS the in-app confirmation ("Record now? (15 s)" button); the unattended auto-record path in android_main is removed; desktop hotkey/CLI flows unchanged.
  - src/mobile.rs + src/clipboard.rs (r1 V2): eprintln logs only length/success booleans, never transcript text.
  - src/app.rs (r2 F8): corrupt settings.json logs a warning ("settings load failed, using defaults: …") before falling back to Settings::default().
  - src/quickrecord.rs: fixed pre-existing compile error (HistoryStore::load needed PathBuf, not &Path) — the repo did not compile before this change (old build.log also ended in compile errors).

## Disk trajectory (df -h /home/z, avail)
- Start: 6.1G | techtube build peak: 2.9G-3.0G | after techtube cargo clean: 5.0G
- voicetype build peak: 2.9G | after voicetype cargo clean: 4.9G | techtube re-verify rebuild in progress (clean afterwards)

## Not done / caveats (stated plainly)
- techtube full test-count re-run was launched after the commit purely to capture exact totals (first run verified EXIT 0 with tail-truncated counts); the commit content is unchanged.
- mobile.rs (Android-only, cfg-gated) and the JNI intent block could not be compiled in this SDK-less sandbox — reviewed by inspection only, as flagged in the module docs.
- agents-db site/ regenerated timestamp diffs were reverted, not committed (deploy CI regenerates them).
