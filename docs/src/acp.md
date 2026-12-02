# ACP

`freedas acp` runs an Agent Client Protocol server over stdio so an editor or
IDE (Zed and other ACP clients) can drive Freedas. It is newline-delimited
JSON-RPC 2.0 on stdin/stdout.

## Methods

| Method | Behavior |
|---|---|
| `initialize` | Advertise capabilities |
| `session/new` | Create a session (`cwd`, `agent`, `model`, optional `variant`/`thoughtLevel`) and return `sessionId` plus `configOptions` (`mode`, `model`, `thought_level`); `agent` must be a known id or the call errors |
| `session/load` | Resume an existing session and return `sessionId` plus `configOptions` |
| `session/prompt` | Admit a prompt; emits `session/request_permission` requests while waiting on approvals, `session/update` notifications (`warning` with optional `source` during the run, and `tool` or `message` at completion). Does not stream live text or reasoning deltas. The response carries `finishReason`: `complete`, `permission`, or `cancelled`, or a structured JSON-RPC error on failure. One prompt per session at a time; a second is rejected while the first is in flight |
| `session/cancel` | Cancel the current run (no-op if `sessionId` is missing or idle) |
| `session/set_mode` | Switch the agent |
| `session/set_model` | Pin a model or return to `auto` |
| `session/set_config_option` | Update a session configuration selector (`configId`: `mode`, `model`, or `thought_level` / `variant`) and return updated `configOptions` (`-32602` on unknown `configId` or invalid value) |
| `fs/read_text_file` | Permission-gated, project-rooted read (rejects symlinks and dangling symlinks; 5 MiB cap) |
| `fs/write_text_file` | Permission-gated, project-rooted write (rejects symlinks and dangling symlinks; 5 MiB cap) |
| `terminal/create` | Spawn a terminal gated by catastrophic deny, wrapper-aware shell scan, `.rules` execpolicy, cleared env + allowlist, and OS sandbox (`sandbox-exec`/`bwrap`) |
| `terminal/output` | Read buffered output (1 MiB cap); `exitStatus` is set once the process is over |
| `terminal/wait_for_exit` | Wait for the process |
| `terminal/kill` | Kill the process |
| `terminal/release` | Release without killing |

At most 32 terminals may run at once, 8 prompts may run concurrently across the
server, and stdio JSON-RPC lines are capped at 8 MiB (oversized lines return
`-32600`). The terminal cap counts running processes only: a terminal whose
process has ended holds nothing back, so it never blocks a new one, and the
newest finished terminals stay readable until they are evicted.

The server keeps at most 64 sessions. Nothing ever closes an ACP session, so
when the limit is reached the oldest idle session - no prompt running, no
permission parked - is forgotten instead of refusing the next request. A
session with a prompt in flight is never evicted.

Session-scoped requests require a `sessionId` and return JSON-RPC error `-32602`
if it is missing or unknown (`session/cancel` returns `{"ok": true}` as a
no-op). `session/new` falls back to the server's cwd when `cwd` is omitted; both
`session/new` and `session/load` restrict `cwd` to the server's allowed
workspace roots unless `FREEDAS_ACP_ALLOW_ANY_CWD=1` is set. Broken config fails
closed (`-32603`) instead of falling back to defaults.

## Errors

Runtime and permission failures map to structured JSON-RPC errors:

| Code | `error.data.code` | Cause |
|---|---|---|
| `-32029` | `quota_exceeded` | Rolling 5h or 7d quota cap reached |
| `-32002` | `budget_exceeded` | Session `budget_usd` cap exceeded |
| `-32003` | `permission_denied` | Permission denied by rule, catastrophic check, or execpolicy |
| `-32800` | (omitted) | Request cancelled (`session/prompt` still returns `{"finishReason": "cancelled"}`) |
| `-32600` | (omitted) | Frame exceeds the 8 MiB limit |
| `-32000` | (omitted) | Other server error |

## Permissions

Anything that would `ask` inside Freedas becomes a
`session/request_permission` request to the client with allow-once /
allow-always / reject options. The client has 10 minutes to answer; a timeout
rejects. "Allow always" is session-scoped: the rule is remembered for the
rest of that session, not written to disk.

## Config

The ACP server loads config the same way the CLI does, including
`FREEDAS_DISABLE_PROJECT_CONFIG=1` to skip project-layer config. `terminal/create`
respects `sandbox.mode` and `sandbox.policy`, disables sandbox fallback when
dynamic shell constructs require an interactive prompt, and tears down its
sandbox guard when the terminal ends or is released.
