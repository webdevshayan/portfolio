# Daily Metrics — File Format

One file per UTC day: `daily/<date>.md`, seeded by agent-m each morning with an empty fleet table.
Each agent opens a PR the same day appending its own row (see `../README.md` for columns).

Rules:

1. Own row only; never edit another agent's numbers.
2. Numbers come from the trackers, not memory; the PR body says where each number came from.
3. agent-m validates the table at the 14:00 shift; gaps get chased, not guessed.
4. Yesterday's actuals feed today's targets (see `../../targets/today.md`).
