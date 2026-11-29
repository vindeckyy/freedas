# ACP

`freedas acp` runs an Agent Client Protocol server over stdio so an editor or
IDE (Zed and other ACP clients) can drive Freedas. It is newline-delimited
JSON-RPC 2.0 on stdin/stdout.

## Methods

| Method | Behavior |
|---|---|
| `initialize` | Advertise capabilities |
| `session/new` | Create a session (`cwd`, `agent`, `model`); `agent` must be a known id or the call errors |
| `session/load` | Resume an existing session |
| `session/prompt` | Admit a prompt; emits `session/request_permission` requests while waiting on approvals, and `session/update` notifications (`tool` or `message`) at completion. Does not stream live text, reasoning, or tool deltas. The response carries `finishReason`: `complete`, `permission`, or `cancelled`. One prompt per session at a time; a second is rejected while the first is in flight |
| `session/cancel` | Cancel the current run (no-op if `sessionId` is missing or idle) |
| `session/set_mode` | Switch the agent |
| `session/set_model` | Pin a model or return to `auto` |
| `fs/read_text_file` | Permission-gated read |
| `fs/write_text_file` | Permission-gated write |
| `terminal/create` | Spawn a terminal (permission-gated, not OS-sandboxed) |
| `terminal/output` | Read buffered output; `exitStatus` is set once the process is over |
| `terminal/wait_for_exit` | Wait for the process |
| `terminal/kill` | Kill the process |
| `terminal/release` | Release without killing |

At most 32 terminals may run at once. The cap counts running processes only:
a terminal whose process has ended holds nothing back, so it never blocks a
new one, and the newest finished terminals stay readable until they are
evicted.

The server keeps at most 64 sessions. Nothing ever closes an ACP session, so
when the limit is reached the oldest idle session - no prompt running, no
permission parked - is forgotten instead of refusing the next request. A
session with a prompt in flight is never evicted.

Session-scoped requests require a `sessionId` and return JSON-RPC error `-32602`
if it is missing or unknown (`session/cancel` returns `{"ok": true}` as a
no-op). `session/new` falls back to the server's cwd when `cwd` is omitted.

## Permissions

Anything that would `ask` inside Freedas becomes a
`session/request_permission` request to the client with allow-once /
allow-always / reject options. The client has 10 minutes to answer; a timeout
rejects. "Allow always" is session-scoped: the rule is remembered for the
rest of that session, not written to disk.

## Config

The ACP server loads config the same way the CLI does, including
`FREEDAS_DISABLE_PROJECT_CONFIG=1` to skip project-layer config.
