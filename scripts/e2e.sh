#!/usr/bin/env bash
# End-to-end parity scenarios (plan §33.2). Run against the fake provider:
#   cargo build && FREEDAS_TEST_PROVIDER=fake scripts/e2e.sh
set -u
# Absolute path: checks run from inside mktemp project dirs.
BIN=$(cd "$(dirname "${FREEDAS_BIN:-./target/debug/freedas}")" && pwd)/$(basename "${FREEDAS_BIN:-./target/debug/freedas}")
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
export FREEDAS_TEST_PROVIDER=fake
export FREEDAS_DATA=$(mktemp -d)/data
export FREEDAS_CONFIG_DIR=$(mktemp -d)/config
export FREEDAS_STATE=$(mktemp -d)/state
export FREEDAS_CACHE=$(mktemp -d)/cache
PASS=0; FAIL=0
ok()  { PASS=$((PASS+1)); echo "  ok: $1"; }
bad() { FAIL=$((FAIL+1)); echo "  FAIL: $1"; }
check(){ if eval "$2" >/dev/null 2>&1; then ok "$1"; else bad "$1 :: $2"; fi }

proj() { local d; d=$(mktemp -d); cd "$d"; git init -q; echo "$d"; }

echo "== 1. quickstart =="
D=$(proj)
check "version"        "$BIN --version | grep -q freedas"
check "help"           "$BIN --help | grep -q run"
check "debug paths"    "$BIN debug paths | grep -q data"

echo "== 2. headless CI =="
cd "$D"
OUT=$($BIN run "WRITE:hello.txt:world" --auto --format json 2>"$D/write.err")
check "jsonl result"        "echo '$OUT' | grep -q '\"completed\":true'"
check "session.started evt" "echo '$OUT' | grep -q 'session.started'"
check "tool.result emitted" "echo '$OUT' | grep -q '\"type\":\"tool.result\"'"
check "session.marker evt"  "echo '$OUT' | grep -q '\"type\":\"session.marker\"'"
check "file written"        "test -f hello.txt && grep -q world hello.txt"
[ -s "$D/write.err" ] && sed 's/^/  write stderr: /' "$D/write.err"

echo "== 3. permissions =="
cd "$D"
echo SECRET=1 > .env; echo SAFE=1 > .env.example
mkdir -p .freedas && printf '{"permission":{"read":{".env":"ask","*.env.example":"allow"},"bash":{"rm -rf /":"deny"}}}' > .freedas/freedas.jsonc
OUT=$($BIN run "READ:.env" --format json 2>/dev/null)
check "env ask blocked"     "echo '$OUT' | grep -q 'read.*env'"
check "blocked array"       "echo '$OUT' | grep -q '\"blocked\"'"
check "env.example allowed" "$BIN run 'READ:.env.example' --format json 2>/dev/null | grep -q 'completed.*true'"
$BIN run "READ:.env" --format json >/dev/null 2>"$D/blocked.err"; RC=$?
check "blocked exits 3"     "[ $RC -eq 3 ]"
check "auto-rejecting stderr" "grep -q 'auto-rejecting' '$D/blocked.err'"

echo "== 3b. no sandbox backend =="
if [ "${FREEDAS_EXPERIMENTAL_SANDBOX:-}" = "false" ]; then
  echo "  skip: the sandbox is disabled for this run (no backend to hide)"
else
  cd "$D"
  mkdir -p fakepath
  for t in bash sh git env uname id cat mkdir touch; do
    command -v "$t" >/dev/null 2>&1 && ln -sf "$(command -v "$t")" "fakepath/$t"
  done
  OUT=$(PATH="$PWD/fakepath" $BIN run "RUN:touch unsandboxed-marker" --auto --format json 2>"$D/nosandbox.err")
  check "refuses unsandboxed" "echo '$OUT' | grep -qi 'sandbox backend'"
  check "marker not written"  "test ! -e unsandboxed-marker"
  PATH="$PWD/fakepath" FREEDAS_EXPERIMENTAL_SANDBOX=false $BIN run "RUN:touch opted-out-marker" --auto --format json >/dev/null 2>&1
  check "opt-out runs direct" "test -e opted-out-marker"
fi

echo "== 4. plan mode =="
cd "$D"
OUT=$($BIN run "WRITE:plan-forbidden.txt:x" --agent plan --format json 2>/dev/null)
check "plan cannot edit" "echo '$OUT' | grep -qiE 'denied|blocked|read-only' || ! test -f plan-forbidden.txt"

echo "== 5. sync =="
cd "$D"; mkdir -p .claude/skills/release .cursor/rules
echo "claude rules" > CLAUDE.md
echo "api rules"   > .cursor/rules/api.mdc
cat > .claude/skills/release/SKILL.md <<'EOF'
---
name: release
description: Cut a release
---
Draft notes from the last tag.
EOF
OUT=$($BIN sync --json 2>/dev/null || $BIN sync 2>/dev/null)
check "sync plans claude"   "echo '$OUT' | grep -q CLAUDE.md"
check "sync plans cursor"   "echo '$OUT' | grep -q api.mdc"
check "sync plans skill"    "echo '$OUT' | grep -q release"
$BIN sync apply >/dev/null 2>&1
check "markers written"     "grep -q 'freedas:sync:begin' AGENTS.md 2>/dev/null"
check "skill copied"        "test -f .freedas/skills/release/SKILL.md"

echo "== 6. worktrees =="
cd "$D"; git add -A; git -c user.email=t@t -c user.name=t commit -qm init 2>/dev/null || true
$BIN run "ECHO:a" --worktree w1 --format json >/dev/null 2>&1 || true
check "worktree created"    "git worktree list | grep -q w1"

echo "== 7. sessions round trip =="
cd "$D"
SID=$($BIN run "ECHO:abc" --format json 2>/dev/null | grep -o 'ses_[A-Z0-9]*' | head -1)
$BIN export "$SID" > /tmp/fexp.json 2>/dev/null
check "export has messages" "grep -q '\"role\"' /tmp/fexp.json || grep -q role /tmp/fexp.json"
check "export has session"  "grep -q '$SID' /tmp/fexp.json"
check "import ok"           "$BIN import /tmp/fexp.json 2>/dev/null | grep -q 'imported session'"
check "session list"        "$BIN session list | grep -q '$SID'"
check "session rename"      "$BIN session rename '$SID' renamed-e2e >/dev/null 2>&1 && $BIN session list | grep -q renamed-e2e"
check "agent list"          "$BIN agent list | grep -q build"
check "bad agent refused"   "$BIN run 'hi' --agent nosuchagent --format json 2>&1 | grep -qi 'unknown agent'"
check "skill list runs"     "$BIN skill list >/dev/null 2>&1"
check "stats runs"          "$BIN stats >/dev/null 2>&1"
check "stats quota runs"    "$BIN stats --quota 2>/dev/null | grep -q 'quota 5h:'"
check "stats quota json"    "$BIN stats --quota --json 2>/dev/null | grep -q '\"window_5h\"'"
check "providers list"      "$BIN providers list >/dev/null 2>&1"
check "router stats"        "$BIN router stats >/dev/null 2>&1"
check "plugin list"         "$BIN plugin list >/dev/null 2>&1"
check "session bad id"      "! $BIN run --session ses_nope 'ECHO:x' --format json >/dev/null 2>&1"
cd /tmp && mkdir -p freedas-e2e-other && cd freedas-e2e-other
check "session cross-proj"  "! $BIN run --session '$SID' 'ECHO:x' --format json >/dev/null 2>&1"
cd "$D"

echo "== 8. mcp (config only) =="
check "mcp list" "$BIN mcp list >/dev/null 2>&1"

echo "== 9. memory =="
cd "$D"
$BIN run "remember that the api uses graphql" --format json >/dev/null 2>&1 || true
check "memory list cmd" "$BIN memory list >/dev/null 2>&1"

echo "== 10. server =="
PORT=4188
$BIN serve --port $PORT --hostname 127.0.0.1 &
SRVPID=$!; sleep 2
check "health"       "curl -sf http://127.0.0.1:$PORT/global/health | grep -q healthy"
check "stats quota api" "curl -sf http://127.0.0.1:$PORT/stats/quota | grep -q '\"window_5h\"'"
SID2=$(curl -sf -X POST http://127.0.0.1:$PORT/session -H 'content-type: application/json' -d '{}' | grep -o 'ses_[A-Z0-9]*')
check "create sess"  "test -n \"$SID2\""
# SSE: PATCH rename must broadcast session.updated to subscribers.
curl -sN http://127.0.0.1:$PORT/event > "$D/sse.log" &
SSEPID=$!; sleep 1
curl -sf -X PATCH "http://127.0.0.1:$PORT/session/$SID2" -H 'content-type: application/json' -d '{"title":"renamed"}' >/dev/null
sleep 1; kill $SSEPID 2>/dev/null
check "sse session.updated" "grep -q 'session.updated' '$D/sse.log'"
check "server archive"      "curl -sf -X POST http://127.0.0.1:$PORT/session/$SID2/archive | grep -q '\"archived\":true'"
check "server list hides archived" "! (curl -sf http://127.0.0.1:$PORT/session | grep -q '$SID2')"
check "server list ?archived=true" "curl -sf 'http://127.0.0.1:$PORT/session?archived=true' | grep -q '$SID2'"
check "server unarchive"    "curl -sf -X POST http://127.0.0.1:$PORT/session/$SID2/unarchive | grep -q '\"archived\":false'"
check "server steer idle 409" "[ \"\$(curl -s -o /dev/null -w '%{http_code}' -X POST http://127.0.0.1:$PORT/session/$SID2/steer -H 'content-type: application/json' -d '{\"text\":\"focus\"}')\" = '409' ]"
cd "$D"
ATTACH_OUT=$($BIN run --attach "http://127.0.0.1:$PORT" "ECHO:attach" --auto --format json 2>/dev/null)
check "attach started"   "echo '$ATTACH_OUT' | grep -q 'session.started'"
check "attach completed" "echo '$ATTACH_OUT' | grep -q 'session.completed'"
check "attach usage"     "echo '$ATTACH_OUT' | grep -q '\"type\":\"usage\"'"
check "attach bad sid"   "$BIN run --attach http://127.0.0.1:$PORT x --session ses_NOPE --format json 2>&1 | grep -qi 'not found'"
# A client that connects while a permission is parked must be told about it:
# the ask is not in the event replay of a fresh connection.
SID3=$(curl -sf -X POST http://127.0.0.1:$PORT/session -H 'content-type: application/json' -d '{}' | grep -o 'ses_[A-Z0-9]*')
curl -sf -X POST "http://127.0.0.1:$PORT/session/$SID3/prompt_async" -H 'content-type: application/json' -d '{"text":"READ:.env"}' >/dev/null
for _ in 1 2 3 4 5; do
  curl -sN --max-time 2 http://127.0.0.1:$PORT/event > "$D/sse2.log"
  grep -q 'permission.asked' "$D/sse2.log" && break
done
check "sse parked permission" "grep -q 'permission.asked' '$D/sse2.log'"
# Answer the parked ask so the run ends and the server can shut down.
PSID=$(grep -o 'ses_[A-Z0-9]*' "$D/sse2.log" | head -1)
PPERM=$(grep -o 'perm_[A-Z0-9]*' "$D/sse2.log" | head -1)
if [ -n "$PPERM" ]; then
  curl -sf -X POST "http://127.0.0.1:$PORT/session/$PSID/permissions/$PPERM" -H 'content-type: application/json' -d '{"response":"reject"}' >/dev/null 2>&1
fi
kill $SRVPID 2>/dev/null

echo "== 11. rules block =="
check "rules prints" "$BIN rules | grep -q 'Freedas picks the model'"

echo "== 12. upgrade/uninstall flags exist =="
check "uninstall help" "$BIN uninstall --help | grep -q keep-data"

echo "== 13. debug =="
check "debug prints sandbox status" "$BIN debug | grep -qi 'sandbox'"

echo "== 14. acp stdio =="
ACP_OUT=$(printf '%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
  "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"session/new\",\"params\":{\"cwd\":\"$(pwd)\"}}" \
  | $BIN acp 2>/dev/null)
check "acp initialize" "echo '$ACP_OUT' | grep -q 'protocolVersion'"
check "acp session/new" "echo '$ACP_OUT' | grep -qo 'ses_[A-Z0-9]*'"
check "acp bad agent"   "printf '%s\n' '{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"session/new\",\"params\":{\"cwd\":\"$(pwd)\",\"agent\":\"nope\"}}' | $BIN acp 2>/dev/null | grep -q 'unknown agent'"

echo "== 15. spa =="
check "spa script parses" "bash '$ROOT/scripts/check-spa.sh'"

echo "== 16. codex parity =="
cd "$D"
check "doctor json"          "$BIN doctor --json | grep -q '\"ok\"'"
check "completion zsh"       "$BIN completion zsh | grep -q '#compdef freedas'"
check "sandbox print"        "$BIN sandbox --print-profile | grep -qE 'seatbelt|bwrap|version 1'"
printf 'prefix_rule(pattern=["git", "push", "--force"], decision="forbidden", justification="no force push")\n' > "$D/test.rules"
check "execpolicy forbidden" "$BIN execpolicy check --rules '$D/test.rules' --json -- git push --force | grep -q '\"decision\": \"forbidden\"'"
check "execpolicy unmatched" "$BIN execpolicy check --rules '$D/test.rules' --json -- git status | grep -q '\"matched\": false'"
check "hooks list"           "$BIN hooks list >/dev/null 2>&1"
check "debug layers"         "$BIN debug layers | grep -q '\"layers\"'"
check "debug prompt"         "$BIN debug prompt | grep -q '\"system_bytes\"'"
check "exec alias + stdin + ephemeral + -o" "printf 'ECHO:from-stdin' | $BIN exec --ephemeral -o '$D/last.txt' >/dev/null 2>&1 && grep -q 'from-stdin' '$D/last.txt'"
check "config override"      "$BIN --config theme=light debug layers | grep -q '\"layer\": \"override\"'"
check "session archive"      "$BIN session archive '$SID' >/dev/null 2>&1 && ! ($BIN session list | grep -q '$SID') && ($BIN session list --archived | grep -q '$SID')"
check "session unarchive"    "$BIN session unarchive '$SID' >/dev/null 2>&1 && ($BIN session list | grep -q '$SID')"
check "sandbox read-only blocks write" "$BIN --sandbox read-only run 'WRITE:ro-blocked.txt:nope' --auto --format json >/dev/null 2>&1; test ! -e '$D/ro-blocked.txt'"
EXTRA_DIR=$(mktemp -d)
check "add-dir allows external write" "$BIN --add-dir '$EXTRA_DIR' run 'WRITE:$EXTRA_DIR/extra.txt:added' --auto --format json >/dev/null 2>&1 && grep -q added '$EXTRA_DIR/extra.txt'"
rm -rf "$EXTRA_DIR"
printf '\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x02\x00\x00\x00\x90wS\xde' > "$D/pixel.png"
printf '{"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"]}\n' > "$D/schema.json"
check "exec image + output-schema" "$BIN exec 'ECHO:structured' -i '$D/pixel.png' --output-schema '$D/schema.json' --ephemeral --format json 2>/dev/null | grep -q '\"completed\":true'"
check "review uncommitted"   "$BIN review --uncommitted --format json 2>/dev/null | grep -q 'review.completed'"
check "resume prints sid"    "$BIN resume --last | grep -q '^ses_'"
check "fork prints new sid"  "$BIN fork --last | grep -q '^ses_'"

echo "== 17. antigravity acp =="
AGY_MOCK="$D/mock-agy"
cat > "$AGY_MOCK" <<'PYEOF'
#!/usr/bin/env python3
import json, sys
for line in sys.stdin:
    msg = json.loads(line)
    m, i = msg.get("method"), msg.get("id")
    if m == "initialize":
        out = {"jsonrpc":"2.0","id":i,"result":{"protocolVersion":1,"agentInfo":{"name":"Antigravity ACP Server","version":"1.5.21"},"agentCapabilities":{"promptCapabilities":{"image":False}}}}
    elif m == "session/list":
        out = {"jsonrpc":"2.0","id":i,"result":{"sessions":[]}}
    elif m == "session/new":
        out = {"jsonrpc":"2.0","id":i,"result":{"sessionId":"agy-e2e-1","configOptions":[{"id":"model","options":[{"value":"gemini-4-neon"}]},{"id":"thought_level","options":[{"value":"low"},{"value":"medium"},{"value":"high"},{"value":"xhigh"}]},{"id":"mode","options":[{"value":"default"},{"value":"auto"},{"value":"plan"}]}]}}
    elif m in ("session/set_config_option", "session/set_model", "session/close"):
        out = {"jsonrpc":"2.0","id":i,"result":{}}
    elif m == "session/prompt":
        print(json.dumps({"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"agy-e2e-1","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"acp-e2e-ok"}}}}), flush=True)
        out = {"jsonrpc":"2.0","id":i,"result":{"stopReason":"end_turn","usage":{"inputTokens":5,"outputTokens":2}}}
    else:
        out = {"jsonrpc":"2.0","id":i,"result":{}}
    print(json.dumps(out), flush=True)
PYEOF
chmod 755 "$AGY_MOCK"
check "antigravity refuses api key" "! (printf 'sk-bogus\n' | $BIN login antigravity --with-api-key)"
check "antigravity acp login" "FREEDAS_AGY_BIN='$AGY_MOCK' $BIN providers login antigravity"
check "antigravity sentinel only" "grep -q '\"antigravity\": \"acp:agy\"' '$FREEDAS_DATA/credentials.json' && [ ! -e '$FREEDAS_DATA/oauth.json' ]"
check "antigravity models listed" "$BIN models | grep -q 'antigravity/gemini-4-neon'"
check "antigravity pinned run" "FREEDAS_AGY_BIN='$AGY_MOCK' $BIN -m antigravity/gemini-4-neon run 'hello' --format json | grep -q 'acp-e2e-ok'"
check "antigravity goal blocked" "! FREEDAS_AGY_BIN='$AGY_MOCK' $BIN -m antigravity/gemini-4-neon run 'hello' --goal 'loop' --format json"
check "antigravity logout" "$BIN logout antigravity && ! grep -q 'acp:agy' '$FREEDAS_DATA/credentials.json'"

echo
echo "PASS=$PASS FAIL=$FAIL"
exit $FAIL
