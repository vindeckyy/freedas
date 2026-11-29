# Troubleshooting

Symptom → cause → fix. Error strings below are the real ones; grep the code for
more with `grep -rn "your message" crates/`.

## Startup and config

- **``config: <path>: invalid `model` `<value>`: expected provider/model or freedas/auto``**
  The `model` (or `small_model`) key must be `freedas/auto`, `freedas/auto-cheap`,
  or `provider/model` with exactly one `/`. Fix the key or remove it.
- **`config: <path>: missing environment variables: <VAR>`**
  A `{env:VAR}` substitution could not resolve. Export the variable or replace
  the value with a literal.
- **`config: {file:<path>}: escapes the config directory`** / **``config: {file:<path>}: absolute paths and `..` are not allowed``**
  `{file:...}` operands must stay under the config file's directory.
- **`config: ...: <error>`** at startup
  The JSONC file failed to parse. Run `freedas debug paths` to see which file
  loaded and fix the JSON. Diagnostic commands still work; `run`/TUI refuse.
- **``Interactive UI requires a TTY. Use `freedas run "task"` for headless runs.``**
  You piped input or ran without a terminal (exits with code 2). Use
  `freedas run` or `freedas --help`.
- **A project `freedas.json` is ignored**
  `FREEDAS_DISABLE_PROJECT_CONFIG=1` is set, or `FREEDAS_CONFIG` points at one
  file (it replaces all layers). `export` the right variables.

## Sessions and tools

- **`auto-rejecting bash: <command>`** in a headless run
  The command matched an `ask` rule and `--auto`/`bypass` was not active, or
  you used `--manual`. Add a permission rule, run with `--auto`, or answer in
  the TUI. Exit code 3 means at least one action was blocked.
- **`stale read: <path> changed on disk`**
  Another writer touched the file after the model read it. Re-read the file,
  then retry the edit.
- **`permission denied: external_directory <path>`**
  The path escaped the project (or an allowed `external_directory` rule; ACP
  reports `outside project: <path>` and the HTTP server reports
  `path outside project`). Move the file or add a permission rule; a `deny`
  rule always fails.
- **`sandbox required but unavailable`** / **`sandbox unavailable: sandbox.mode = "on" but no sandbox backend (sandbox-exec/bwrap) is installed`** / exit code 5
  `sandbox.mode = "on"` requires `sandbox-exec` (macOS) or `bwrap` (Linux).
  Install a backend or switch to `auto`/`off`.
- **Headless run fails with `sandbox unavailable: no sandbox backend and no interactive approver; refusing unsandboxed exec`**
  Headless `bash` (and external `apply_patch` targets) require a sandbox
  backend because there is no interactive approver (exits with code 5).
  Install `sandbox-exec`/`bwrap`, set `sandbox.mode = "off"` or
  `sandbox.policy = "full-access"`, or set `FREEDAS_EXPERIMENTAL_SANDBOX=false`.
- **Project agents, skills, commands, plugins, or `mcp` servers are ignored**
  The project layer is untrusted. Set `trust_project_code` in a global
  config for that repo or export `FREEDAS_TRUST_PROJECT_CODE=1`.
- **A stored control-plane token stops working after ~30 days**
  Human API tokens carry a 30-day expiry since minting. Sign in again
  (`freedas providers login freedas`); sandbox-scoped tokens expire in one
  hour by design.
- **`workspace budget would be exceeded by this sandbox` (402)**
  The workspace budget is spent past its limit for the period. Raise the
  budget or wait for the next period; this is a hard gate, not a warning.
- **Bench task tests fail with `refusing untrusted bench tests`**
  No sandbox backend was available. Results without containment are
  unverified and do not count; `FREEDAS_BENCH_ALLOW_UNSANDBOXED=1` opts in
  on trusted suites.
- **`worktree: <git error>`** (for example `worktree: not a git repository`)
  `--worktree` needs a git checkout. Run inside a repo.
- **`freedas: cancelled`** (headless) or **`· interrupted`** (TUI transcript)
  The run was interrupted (Ctrl+C, Esc, abort). The session is kept; resume
  with `-c` or `freedas run -c`.
- **`/undo` says `undo failed: no snapshot for message` after a write run**
  The snapshot was skipped: the project root contains the Freedas data
  directory (for example you launched in `~`) or exceeds the file/size caps
  (`/undo` prints `nothing to undo` when there is no session or last message
  yet). The run itself completed; move the project or launch from a smaller root
  to get undo back. Snapshot `git` work is also bounded by a 120s timeout
  and the run's cancellation, so a slow tree can no longer freeze the TUI.

## Models and providers

- **`<ENV_VAR> is not set`** / **`no usable model: set OPENAI_API_KEY, ANTHROPIC_API_KEY, or GEMINI_API_KEY...`**
  Run `freedas login <provider>` (or `freedas providers login <provider>`), or
  set the provider's env var. `freedas models` shows what the current
  credentials can call.
- **`budget exceeded`** / exit code 4
  The workspace wallet or budget rejected the call at the gateway. Top up or
  switch `freedas workspace use` to a funded workspace.
- **`model is required`**
  The request reached the gateway with an empty `model`. Set `model` in
  config or pass `-m`.
- **`no upstream credential configured for provider <provider>`**
  The gateway has no key for the routed provider; pass `--provider-key
  provider=key` or the provider's env var on the gateway host.
- **``unknown_provider: unknown provider `<id>`: configure a provider/model in freedas.json``** / gateway connection refused
  The provider id is not built in and not configured under `providers`. For
  `freedas/...` models, calls go to `FREEDAS_GATEWAY_URL` (default
  `http://127.0.0.1:8081/v1`); start `freedas-gateway` or choose another
  provider.

## Permissions and MCP

- **A command denies no matter what**
  Check your `permission` rules in `freedas.json` (and for `.rules` files, run
  `freedas execpolicy check -- <command>`). The catastrophic deny list wins
  everywhere except an explicit non-`*` bash allow.
- **`connect failed: <error>`** in `freedas mcp debug <name>` (or `mcp <name>: <error>`)
  The server failed to connect or authenticate (`freedas mcp list` only prints
  `disabled`, `connected`, or `unknown`; untrusted servers report
  `mcp server <name> is not trusted ...`). Run `freedas mcp debug <name>`,
  re-auth with `freedas mcp auth <name>`, or fix the command/URL in config.
- **A skill or command does not appear**
  Its name collides with a built-in, or the file was not discovered. See the
  discovery order in [Skills](./skills.md) and the reserved list in
  [Slash commands](./slash-commands.md).
- **`<label> <path> is not trusted (sha256 <hash>); re-run with FREEDAS_PLUGIN_TRUST=1 to approve it`**
  A plugin changed or is new. Re-run with `FREEDAS_PLUGIN_TRUST=1` to trust
  the shown hash.
- **`invalid plugin manifest: <path>`** / **`plugin entry <entry> is missing or escapes the plugin directory`**
  The spec points at a directory without a valid `freedas-plugin.json` (`id`,
  `kind`, `entry`) or `package.json` `freedas` object (`wasm`, `js`, or
  `process`), or the configured entry file is missing or escapes the directory.

## Server, web, relay

- **`refusing to bind <hostname>; pass --allow-remote and set FREEDAS_SERVER_TOKEN`** / **`refusing to bind <hostname> without auth; set FREEDAS_SERVER_TOKEN or FREEDAS_SERVER_PASSWORD`**
  You passed a non-loopback `--hostname` without `--allow-remote` or auth
  credentials. Bind `127.0.0.1`, or pass `--allow-remote` with
  `FREEDAS_SERVER_TOKEN` (or `FREEDAS_SERVER_PASSWORD`) set.
- **Browser did not open on `freedas web`**
  It only opens on a TTY. Copy the printed URL (`http://127.0.0.1:<port>/`)
  manually.
- **`relay requires wss:// for non-loopback hosts`**
  `ws://` is allowed only for loopback hosts (`127.0.0.1`, `localhost`, `::1`);
  use `wss://` for remote relays.
- **Relay shows `stopped` or keeps reconnecting**
  `freedas relay status` prints `relay: running|stopped` and shared session IDs.
  Check `<state_dir>/relay.log` (or run `freedas relay start --foreground`) for
  connection or auth errors; a revoked token needs re-login.

## Headless and exit codes

- **Exit 2** - non-TTY interactive launch, CLI argument/session lookup error, or flag conflict such as `--auto` with `--manual` or `--fork` without `--continue`/`--session`.
- **Exit 3** - a permission was blocked without an answer; see `auto-rejecting` on stderr.
- **Exit 4** - gateway or router returned `budget exceeded`.
- **Exit 5** - `sandbox.mode = "on"` with no backend installed, or headless `bash`/`apply_patch` without a sandbox backend.
- **`--fork requires --continue or --session`**
  You passed `--fork` without resuming anything.

## Where to look

- `freedas debug paths` - every directory in use (config, data, state, cache, logs).
- `/debug` in the TUI - version, project root, DB path, global config path, active agent/model/session, and MCP status (`/debug-config` prints config layers, sandbox mode/policy, hooks, and execpolicy rule count).
- `RUST_LOG=freedas=debug` - session runner logs to stderr.
- `FREEDAS_TUI_TIMING=1` - per-stage startup timings (paths, db, config, discovery) on stderr.
- `FREEDAS_DUMP_REQUEST=1` - with `FREEDAS_TEST_PROVIDER=fake`, prints each request's system/message/tool byte sizes.
- `~/.local/share/freedas/freedas.db` - sessions, messages, parts, usage; inspect with `sqlite3`.
