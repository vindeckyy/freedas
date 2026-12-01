# Relay and remote control

The relay streams session events to a dashboard over an outbound WebSocket:
your machine dials out, so no inbound port opens on your side.

## Client

```bash
freedas relay start              # daemonize
freedas relay start --foreground
freedas relay stop
freedas relay share <sessionID>  # expose a session to the dashboard
freedas relay unshare <sessionID>
freedas relay status
```

`/remote` (alias `/rc`) inside the TUI starts the daemon if needed and shares
the current session.

`relay start` re-executes itself with `--foreground` and writes logs to
`<state>/relay.log`; `share`/`unshare` update `<state>/relay.json`, which the
daemon polls every 2 seconds. `relay status` reads `running` and `shared` from
`<state>/relay.json` (the daemon writes its PID to `<state>/relay.pid`).

Connection details:

- URL: `FREEDAS_RELAY_URL`, default `ws://127.0.0.1:4098/ws`. Non-loopback endpoints require `wss://`; plain `ws://` is restricted strictly to `localhost` and verified loopback IP addresses (`127.0.0.1`, `::1`).
- Token: `FREEDAS_RELAY_TOKEN`, else the stored `relay` credential.
- Machine id: generated once into `<state>/machine-id` (mode 0600, validated `1..=128` `[A-Za-z0-9_-]`) by the daemon (`<config>/machine-id` via `freedas_relay::machine_id()`).

Connections apply a `15 s` connect and `hello` handshake timeout and cap
WebSocket frames at `1 MiB`. Both `relay.json` share state (`256 KiB` cap) and
session configs fail closed on symlinks, unreadable files, or invalid values
(`relay.json` drops to `session` scope; config errors emit `session.error`),
and `relay stop` validates a PID > 1 before sending `SIGTERM`.

## Frames

JSON frames tagged `type`:

- Client → server: `hello` (`machine_id`, `version`, `scope`, `token`), `heartbeat` (`ts`) every 15 s, `event` (`session_id`, monotonic `seq`, event payload), `share`/`unshare` (`session_id`), `permission` (`session_id`, `permission_id`, `action`, `resource`).
- Server → client: `prompt` (`session_id`, `text`), `abort` (`session_id`), `permission_reply` (`session_id`, `permission_id`, `response`), `error`.

Frames over 1 MiB are replaced by a marker event. The daemon polls the local
SQLite database (`messages`, `parts`, and `usage`) every 2 seconds to emit
`event` frames, runs incoming `prompt` and `abort` frames via the session
runner, and emits `permission` frames on asks until `permission_reply` arrives
(or times out after 300 s).

## Relay server

`freedas-relay-server` is the self-hosted counterpart:

```bash
freedas-relay-server --token <token>           # ws://127.0.0.1:8082/ws
freedas-relay-server --host 0.0.0.0 --token <token>
```

Refuses to bind a non-loopback host without `--token` (env
`FREEDAS_RELAY_TOKEN`; library callers also fall back to `RELAY_TOKEN`).
Per-machine credentials can be layered on with `RELAY_MACHINE_TOKENS`
(`id=token,id=token`) and scope allowlists with `RELAY_MACHINE_SCOPES`; failed
authentication backs off. The server validates machine and session identifiers,
blocks cross-machine session spoofing, assigns event sequence numbers itself
(client-supplied `seq` values are ignored), and discards exact replayed
payloads. Machine-originated events go to the dashboard channel only, never to
peer machine sockets, and history, tracked sessions (`4,096` total / `512` per
machine), and one-time SSE tickets (`1,024`) use bounded deterministic FIFO
eviction. The dashboard API needs the same bearer token as the `hello` frame;
for browser `EventSource` clients, `POST /events/ticket` first mints a
short-lived one-time ticket accepted as `/events?ticket=`:

| Method | Path | Purpose |
|---|---|---|
| GET | `/` | Dashboard SPA |
| GET | `/health` | Health |
| GET | `/ws` | Machine WebSocket upgrade |
| GET | `/events` | SSE fan-out to dashboards (`Authorization`, `?ticket=`, or `?token=`) |
| POST | `/events/ticket` | Mint a one-time SSE ticket (30 s TTL) for `/events?ticket=` |
| GET | `/machines` | Connected machines and exposed session counts |
| GET | `/sessions` | Every exposed session |
| GET | `/sessions/{id}/summary` | Latest usage totals |
| POST | `/sessions/{id}/prompt` | Forward a prompt to the owning machine |
| POST | `/sessions/{id}/abort` | Interrupt the run |
| POST | `/sessions/{id}/permission` | Answer a permission ask |

Stopping the daemon (`relay stop`) removes the machine from the dashboard and
closes the socket.
