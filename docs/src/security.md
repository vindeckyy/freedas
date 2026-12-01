# Security and privacy

## Local first

Sessions, config, memory, credentials, snapshots, and usage live on your
machine under the data/state/config dirs (`freedas debug paths`). There is no
telemetry (`telemetry` defaults to `false` and has no implementation). Code
leaves the machine only inside the prompt sent to the selected model provider,
or to a control plane/gateway you configured.

## Credentials

- Stored in `<data>/credentials.json`, mode 0600, never printed by `mcp debug` or `providers list`.
- Environment variables (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, …) are read first; stored keys are the fallback.
- Antigravity (`antigravity`) never reads, copies, refreshes, or transmits Antigravity OAuth tokens (`~/.gemini/antigravity-cli`); `freedas login antigravity` stores only a non-secret `acp:agy` link sentinel after verifying official `agy acp`, delegates interactive single-user turns cleanly over `agy acp --stdio` without injecting custom system prompts or replaying transcripts, and excludes consumer `antigravity/*` models from `freedas/auto`, subagents, autonomous `/goal` loops, titling, compaction summaries, and stateless helpers (`/side`, `/recap`).
- The `bash` tool clears the environment for every command and re-adds only an allowlist; provider keys and tokens can never reach a shell the model wrote.
- Sensitive reads (`.env`, `*.env.*`, `*.pem`, `*.key`, `id_rsa`, `credentials.json`, `.aws/credentials`) ask by default.
- `freedas export` redacts secrets, home paths, and env values from a session export by default (`--unsanitized` disables redaction).
- Logs and memory records pass through the redactor before storing.

## Path and write safety

- Paths resolve with `canonicalize`; `..` escapes and symlinks that leave the project are rejected unless an `external_directory` rule allows them.
- Writes go to a temp file in the same directory, fsync, atomic rename, fsync on the directory; permissions are preserved.
- Before `write`/`edit`, the file's content hash must match the last read; a changed file returns a stale-read error until you re-read it.
- Shadow-git snapshots exclude `.git`, build outputs, and `.freedas` internals and never touch the real index or HEAD.

## Shell and network

- The shell scanner is fail-closed: unresolvable dynamic constructs ask. See [Permissions](./permissions.md).
- The catastrophic deny list (`rm -rf /`, `mkfs`, `dd of=/dev/*`, fork bombs, power commands, `kill -9 1`, `chown -R /`) denies in every mode; only an explicit non-`*` bash allow rule overrides.
- `webfetch` rejects private/loopback/link-local IPs, cloud metadata endpoints (`169.254.169.254`, `fd00:ec2::254`, `metadata.google.internal`), and IPv4-mapped IPv6 forms; redirects re-check the target; response is capped at 5 MiB.
- `webfetch` and `websearch` have their own permission actions.

## OS sandbox

When active, `bash` runs inside `sandbox-exec` (macOS) or `bubblewrap` (Linux): writes limited by `sandbox.policy` (`read-only`, `workspace-write`, or `full-access`) to the project, approved writable roots, and per-run temp dirs; reads limited to the project plus system/toolchain paths; no network unless `sandbox.network = "allow"`; cleared environment; process-group kill on cancel. `.git` inside writable roots is denied to block hook forgery. Details and flags in [Permissions](./permissions.md#os-sandbox-layering) and [Configuration](./configuration.md).

`FREEDAS_EXPERIMENTAL_SANDBOX=false` opts out; `FREEDAS_SANDBOX_ALLOW_ALL_READS=1` relaxes read filtering on macOS where `sandbox-exec` rejects filtered profiles.

## Server and remote surfaces

- `freedas serve` binds loopback; non-loopback requires `--allow-remote` plus `FREEDAS_SERVER_TOKEN` or `FREEDAS_SERVER_PASSWORD`; non-loopback `Host` headers (and missing `Host`, unless `FREEDAS_SERVER_ALLOW_MISSING_HOST=1`) are rejected on a loopback bind.
- The default loopback server is unauthenticated by design: any local process can drive the agent. Set `FREEDAS_SERVER_TOKEN` (or `FREEDAS_SERVER_PASSWORD`) to require credentials on loopback too. Non-loopback binds are plain HTTP; terminate TLS in a proxy or use an SSH tunnel.
- `freedas-relay-server` refuses a non-loopback bind without `--token`; the relay is outbound-only.
- `freedas-control`, `freedas-gateway`, `freedas-review`, `freedas-relay-server`, and `freedas-sandbox-runner` all run on your own infrastructure; provider credentials never leave them to the CLI.
- GitHub webhooks verify `X-Hub-Signature-256` and record delivery ids against replay.
- Tokens: CLI login tokens are hashed (SHA-256), revocable, and expire after 30 days; sandbox and GitHub tokens are short-lived and scoped. A user token's bound workspace is re-checked against live membership on every request.
- The relay server accepts per-machine credentials (`RELAY_MACHINE_TOKENS`) and scope allowlists (`RELAY_MACHINE_SCOPES`), stamps server-side sequence numbers, drops replayed events, and never fans machine events out to peer machines; dashboard SSE uses one-time tickets (`/events/ticket`).

## Plugins and MCP

- WASM plugins have no WASI or host imports; JS plugins run in QuickJS under memory and time caps with only the `freedas` global; process plugins are trusted executables requiring `FREEDAS_PLUGIN_TRUST=1` and a cleared environment allowlist. All runtimes verify entry file hashes from a single bounded in-memory read (avoiding check-to-use races) before execution, reject symlinks, and use component-safe trust pruning.
- MCP servers get the same permission rules as built-in tools (the provider-safe `mcp_<server>__<tool>` bridge action), a 200 KB fenced untrusted-output cap and per-server timeout budget, and OAuth tokens stored like provider credentials. Remote HTTP URLs and OAuth authorization/device endpoints require HTTPS (`http://` is allowed only for loopback hosts `127.0.0.1`, `[::1]`/`::1`, and `localhost`), OAuth discovery/token/callback HTTP reads are bounded (`1 MiB` / `8 KiB` callback request), OAuth callbacks enforce CSRF `state` validation across both loopback and manual flows, and project-layer servers fail closed unless approved by config hash (`<data>/trusted_mcp.json`, `FREEDAS_MCP_TRUST=1`) or `trust_project_code`.
- Project-supplied agents, skills, slash commands, plugins, hooks, exec rules, and config execute only when the project is trusted (`trust_project_code` or `FREEDAS_TRUST_PROJECT_CODE=1`); untrusted layers are skipped and privileged keys are stripped. Untrusted projects also cannot select a config profile or disable lifecycle hooks.
- Permission rules from an untrusted project layer (or custom agent overrides) can only narrow the posture (`ask`, `deny`) and never downgrade catastrophic denies. Shell scan recursion caps at depth 10, `.rules` execpolicy unwraps command wrappers and bare binary paths for deny/prompt checks, and `freedas-lsp` clamps external workspace roots and rejects path-qualified server names.
- Untrusted content (instructions, agent files, skills, stored memories, MCP outputs) is fenced, and the fence cannot be closed by the content itself.

## Audit and retention

- The control plane writes an `audit_log` for auth, token create/revoke, workspace changes, review posts, and sandbox start/stop.
- `freedas session delete` removes the session, messages, parts, snapshots, and local usage rows.
- Review records keep findings (they are posted to GitHub) but not the diff or transcript; sandbox rows keep identifiers, status, timing, and a bounded failure reason.
