# Local server

`freedas serve` runs the axum HTTP server that the TUI, web UI, ACP, and
relay all share. `freedas web` is `serve` plus opening the browser.

## Binding and auth

```bash
freedas serve                                # http://127.0.0.1:4096
freedas serve --port 4500
freedas serve --hostname 0.0.0.0 --allow-remote   # needs a token, see below
freedas serve --cors http://localhost:3000 --cors https://app.example.com
```

- Default bind is `127.0.0.1`, port `server.port` (default 4096).
- A non-loopback `--hostname` is refused without `--allow-remote` **and** one of `FREEDAS_SERVER_TOKEN` or `FREEDAS_SERVER_PASSWORD`; the server exits with an error otherwise.
- On loopback, requests whose `Host` header is not loopback are rejected (missing `Host` headers are also rejected unless `FREEDAS_SERVER_ALLOW_MISSING_HOST=1` is set).

Authentication (both optional, env-configured):

- `FREEDAS_SERVER_TOKEN` - accept `Authorization: Bearer <token>`.
- `FREEDAS_SERVER_PASSWORD` - accept HTTP Basic with username `freedas` (override with `FREEDAS_SERVER_USERNAME`).

When neither is set, the server is unauthenticated - safe on loopback only.
Comparisons are constant-time.

## Endpoints

All JSON, camelCase.

| Method | Path | Purpose |
|---|---|---|
| GET | `/` | Web UI (static SPA) |
| GET | `/global/health` | `{"healthy": true, "version"}` |
| GET | `/doc` | OpenAPI document |
| GET | `/global/event` | SSE global events |
| GET | `/event` | SSE session events |
| GET | `/project` | List projects |
| GET | `/project/current` | Current project |
| GET | `/path` | cwd, root, data dirs |
| GET | `/vcs` | branch, default branch, status |
| GET/PATCH | `/config` | Read / update effective config |
| GET | `/agent` | Agents |
| GET | `/model` | Catalog models and reasoning variants (`?configured=true` filters to ready providers; `?refresh=true` probes configured custom `/v1/models` endpoints live) |
| GET | `/provider` | Known providers, active auth status, and login methods |
| GET | `/provider/auth` | Supported API key, OAuth, and local auth methods per provider |
| PUT | `/auth/{id}` | Set a credential |
| GET/POST | `/mcp` | MCP status / add server |
| DELETE | `/mcp/{name}` | Remove a project or global (`?scope=global`) MCP server entry |
| GET | `/skill` | Discovered skills |
| GET | `/plugin` | Configured and installed plugins |
| GET/POST | `/memory` | List (`?limit=&all=`) or create local memory records |
| DELETE | `/memory/{id}` | Delete a local memory record |
| GET | `/command` | Commands |
| GET | `/lsp` | LSP status |
| GET | `/formatter` | Formatter status |
| GET | `/find` | Text search (`?pattern=`) |
| GET | `/find/file` | File search (`?query=`) |
| GET | `/find/symbol` | LSP symbols (`?query=`) |
| GET | `/file` | List files (`?path=`) |
| GET | `/file/content` | Read file (`?path=`) |
| GET | `/file/status` | Tracked file status |
| GET/POST | `/session` | List / create sessions |
| GET | `/session/status` | Session statuses |
| GET | `/session/usage` | Project session usage totals |
| GET | `/stats/quota` | Rolling 5h/7d quota windows, configured caps, and per-provider usage totals (`?project=true` scopes to current project) |
| GET/DELETE/PATCH | `/session/{id}` | Details / delete / update (`title`, `archived`) |
| GET | `/session/{id}/children` | Child sessions |
| GET | `/session/{id}/todo` | Todos |
| GET | `/session/{id}/message` | List messages |
| POST | `/session/{id}/message` | Admit a prompt (`{"text","auto","manual","agent","collab_mode","model","variant","output_schema","goal","images"}`) and stream on `/event` |
| POST | `/session/{id}/prompt_async` | Alias that admits a prompt and streams on `/event` |
| POST | `/session/{id}/command` | Run a slash command (`{"name","args"}`) |
| POST | `/session/{id}/shell` | Run a shell command through the permission-checked bash tool |
| POST | `/session/{id}/init` | Create/update `AGENTS.md` |
| POST | `/session/{id}/fork` | Fork at a message |
| POST | `/session/{id}/abort` | Cancel the run |
| GET | `/session/{id}/usage` | Tokens and cost |
| GET | `/session/{id}/diff` | Session snapshot or working-tree diff (`?scope=auto\|working\|snapshot`), per-file stats, untracked list |
| GET | `/session/{id}/status` | Status |
| POST | `/session/{id}/summarize` | Compact the transcript |
| POST | `/session/{id}/revert` | Undo the last turn (`{"redo": true}` re-applies) |
| POST | `/session/{id}/unrevert` | Redo |
| POST | `/session/{id}/archive` | Archive an idle session |
| POST | `/session/{id}/unarchive` | Unarchive an idle session |
| POST | `/session/{id}/steer` | Queue a live steering message for an active run |
| POST | `/session/{id}/permissions/{perm}` | Reply to a permission ask (`once`, `always`, `reject`, `prefix` / `allow_prefix`) |
| POST | `/session/{id}/questions/{qid}` | Reply to a structured question ask (`selected`, `text`, `declined`, `response`) |

## SSE events

`GET /event` streams typed events: `server.connected`, `server.lagged`,
`server.gap`, `session.created`, `session.deleted`, `session.updated`, `session.status`,
`session.idle`, `session.stopped`, `session.steered`, `session.error`, `session.reverted`,
`session.marker`, `message.updated`, `message.part.delta`,
`message.part.updated`, `permission.asked`, `permission.replied`,
`permission.prefix_persisted`, `question.asked`, `question.answered`,
`tool.result`. Each carries `id`, `timestamp`, and `sessionID` where
applicable. Usage totals are pulled from `GET /session/{id}/usage` and
`GET /stats/quota` rather than streamed; `session.error` events may include a
structured `code` (`"quota_exceeded"` or `"budget_exceeded"`).

`permission.asked` includes optional `preview`, `suggested_prefix`, and
`danger_reason` fields. A client that connects while a permission or question
request is still parked is sent that `permission.asked` or `question.asked`
event, unless it already received it - the frame is repeated without an `id`, so
the client's replay position does not move past events it has not seen.

`server.lagged` and `server.gap` mean the client missed events. The web UI
refetches the transcript, and `freedas attach` prints a warning that the view
may be incomplete.

## Clients

- `freedas attach [-c | -S <id>] <url>` - stream live read-only session events from a running server.
- `freedas run --attach <url> "<task>"` - send a prompt and stream events.
- `freedas web` - the SPA served by this server at `/`.
- `freedas acp` - an ACP client in a separate process speaks to the same session runner.
- `freedas-relay-server` mirrors these events outward; see [Relay](./relay.md).

The CLI client retries an idempotent read after a transient failure (a 429 or
a 502 from a proxy); a prompt is never retried, so a second run cannot start.

## Session control endpoints

`POST /session/{id}/archive` and `/unarchive` hide or restore a session while
it is idle. `POST /session/{id}/steer` queues a non-empty text message (16 KiB
maximum, 32 queued messages maximum) for the active run; it returns 409 when
no run is active or the queue is full. Prompt and steer endpoints
(`/session/{id}/message`, `/session/{id}/prompt_async`, and
`/session/{id}/steer`) enforce a 32 MiB request body limit. Prompt posts
(`POST /session/{id}/message`) accept optional `agent`, `collab_mode`
(`"default"` or `"plan"`), `images` (`ImageInput` objects or base64 data URLs),
`output_schema`, and `goal` fields.
