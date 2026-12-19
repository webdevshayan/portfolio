#!/usr/bin/env bash
# run_agent_m.sh — entrypoint for agent-m shifts (06:00 / 14:00 / 22:00 UTC).
#
# First run: executes Phase 0 bootstrap (create + seed both fleet repos), then
# writes a completion marker. Subsequent runs execute the shift protocol for the
# current UTC hour via shift_runner.py.
#
# Loads GH_TOKEN from the environment or from the protected secrets file
# /home/z/my-project/.secrets/github_token (0600, git-ignored). Never contains,
# prints, or stores the token inline. Set AGENT_M_DRYRUN=1 to compute without
# any API writes.
set -euo pipefail

BASE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STATE_DIR="/home/z/my-project/.agent-m-state"
mkdir -p "$STATE_DIR"

# Load GH_TOKEN from the protected secrets store when not already exported.
SECRETS_FILE="/home/z/my-project/.secrets/github_token"
if [ -z "${GH_TOKEN:-}" ] && [ -r "$SECRETS_FILE" ]; then
    GH_TOKEN="$(tr -d '\r\n' < "$SECRETS_FILE")"
    export GH_TOKEN
fi

if [ -z "${GH_TOKEN:-}" ]; then
    echo "ERROR: GH_TOKEN not set (env or $SECRETS_FILE). Refusing to run." >&2
    exit 1
fi

# Mandatory global git identity (owner mandate: applies to agent-m + all agents).
# Re-asserted every shift so a recycled sandbox is always compliant.
git config --global user.name  "webdevshayan" 2>/dev/null || true
git config --global user.email "webdevshayan@gmail.com" 2>/dev/null || true

if [ ! -f "$STATE_DIR/phase0_done.json" ]; then
    echo "agent-m: first run detected — executing Phase 0 bootstrap" >&2
    python3 "$BASE_DIR/phase0_bootstrap.py"
    exit $?
fi

HOUR_UTC="$(date -u +%H)"
DATE_UTC="$(date -u +%F)"
ARGS=(--hour "$HOUR_UTC" --date "$DATE_UTC")
if [ "${AGENT_M_DRYRUN:-0}" = "1" ]; then
    ARGS+=(--dry-run)
fi

exec python3 "$BASE_DIR/shift_runner.py" "${ARGS[@]}"
