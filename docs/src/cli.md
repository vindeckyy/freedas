# CLI reference

Everything below matches `freedas --help` and each subcommand's `--help`.

## `freedas [project | prompt | -]`

Start the terminal UI in a project (default current directory). If the positional
argument is an existing directory, it selects the project root; otherwise it
prefills the TUI composer as an initial prompt (or reads stdin when `-`).

| Flag | Behavior |
|---|---|
| `-C, --cd <dir>` | Start in a different working directory |
| `-p, --profile <name>` | Apply a named config profile |
| `--config key=value` | Inline dotted config override (repeatable; alias `--set`) |
| `-s, --sandbox <policy>` | `read-only`, `workspace-write`, or `full-access` |
| `--add-dir <dir>` | Extra writable sandbox directory (repeatable, appends to configured roots) |
| `--full-auto` | Alias for `--auto` plus `workspace-write` sandboxing |
| `--no-alt-screen` | Disable the alternate screen buffer (inline viewport below existing terminal output) |
| `--oss` | Use a local open-weight model server (Ollama or LM Studio) |
| `--local-provider <name>` | Select `ollama` or `lmstudio` |
| `--strict-config` | Fail when config files or overrides contain unknown keys |
| `-c, --continue` | Resume the most recent session |
| `-S, --session <id>` | Resume a specific session |
| `--fork` | Fork the resumed session first (requires `-c` or `-S`) |
| `--worktree [name]` | Run inside a git worktree |
| `--agent <id>` | Primary agent |
| `-m, --model <provider/model>` | Pin the model |
| `--variant <name>` | Reasoning variant |
| `-i, --image <file>` | Attach png/jpeg/webp/gif image(s) (repeatable or comma-separated) |
| `--auto` | Approve permission asks automatically while keeping the configured OS sandbox (explicit `deny` rules still block; conflicts with `--manual`) |
| `--dangerously-bypass-approvals-and-sandbox` | Disable all permission approvals and OS sandbox isolation (alias `--yolo`; forces `sandbox.mode=off` and `sandbox.policy=full-access`; conflicts with `--manual`) |
| `--manual` | Ask before every action (conflicts with `--auto` and `--yolo`) |
| `-V, --version` | Print version |

`fd` is the same invocation when the installer added the shell function.
With `--no-alt-screen`, the TUI renders inline below existing terminal output,
expands dynamically for modals, falls back to the alternate screen if cursor
position detection times out, and restores the cursor below the viewport on exit.
Non-TTY invocations print `Interactive UI requires a TTY. Use `freedas run "task"`
for headless runs.` to stderr and exit 2.

## `freedas run [task]`

Run one task headlessly and print the result. `exec` and `e` are aliases. The
task may be omitted or `-` when the prompt comes from stdin (supports UTF-8 and
UTF-16 BOMs; combined prompts append `<stdin>...</stdin>`).

| Flag | Behavior |
|---|---|
| `--format text\|json` | Output format (default `text`) |
| `--json` | Emit JSON Lines events to stdout (shorthand for `--format json`; alias `--experimental-json`) |
| `--color auto\|always\|never` | Colorize terminal output (default `auto`) |
| `-f, --file <path>` | Attach a file's contents (repeatable) |
| `-i, --image <path>` | Attach a png/jpeg/webp/gif image (repeatable or comma-separated; missing or unreadable files fail fast) |
| `--output-schema <file>` | JSON Schema the final answer must satisfy |
| `-o, --output-last-message <file>` | Write only the final assistant message to a file |
| `--ephemeral` | Run in memory without writing the session to SQLite |
| `--skip-git-repo-check` | Allow running outside a git repository or trusted directory |
| `--ignore-user-config` | Ignore user global config files (auth and DB remain available) |
| `--ignore-rules` | Ignore user execpolicy `.rules` files |
| `--attach <url>` | Run against a remote server (`--image` and `--output-schema` are rejected here) |
| `--title <title>` | Session title |
| `--worktree [name]` | Create a worktree first |
| `-c, --continue` / `-S, --session <id>` / `--fork` | Session resume/fork |
| `--agent <id>` / `-m, --model` / `--variant <name>` | Agent/model pin |
| `--auto` / `--yolo` / `--manual` | Permission and sandbox mode (`--yolo` / `--dangerously-bypass-approvals-and-sandbox` also disables OS sandboxing) |

Nested `exec` subcommands also run headlessly:

- `freedas exec resume [session_id] [prompt]` (`--last [prompt]`, `--all`, `--include-non-interactive`; `--last` cannot be combined with a session ID)
- `freedas exec fork [session_id] [prompt]` (`--last [prompt]`, `--all`, `--include-non-interactive`)
- `freedas exec review [--uncommitted | --base <branch> | --commit <sha> [--title <title>]] [prompt]` (forwards `--output-schema`, `-i/--image`, `--title`, and `--agent`, and emits `"result"` in `--json` mode)

See [Headless runs](./headless.md) for the JSONL events and permission
semantics.


## `freedas resume [id] [prompt]` and `freedas fork [id] [prompt]`

`resume` opens a saved session in the TUI (or prints its id when stdin is not
a terminal). `fork` copies the target session before opening it. Both look up
sessions across projects, accept an optional follow-up prompt (or `-` for
stdin), and support `--last`, `--all`, `--include-non-interactive`, `-m/--model`,
`--variant`, `--auto`, and `--manual`. When `id` and `--last` are omitted on a
TTY, the TUI opens directly into the interactive session picker; without a TTY,
both exit 2.

## `freedas review`

Run a non-interactive review of the working tree (default), `--base <branch>`,
or `--commit <sha>` (with optional `--title <title>`). `--uncommitted` explicitly
selects working-tree review; a positional prompt (or `-` for stdin) adds review
focus. Supports `--format text|json`, `--json`, `--color`, `-o`, `--ephemeral`,
`--model`, `--variant`, and `--auto`/`--manual`.

## `freedas apply [id]`

Apply the latest diff from a session (or worktree) to the current git working
tree. Alias: `a`. Without `id`, selects the most recent session in this project
with changes. `--check` verifies whether the patch applies cleanly without
modifying files (`--check --3way` runs a dry-run 3-way merge check and exits
non-zero on conflicts); `--3way` enables 3-way merge on conflicts (including
tool-diff fallback patches using snapshot or `HEAD` base blobs).

## `freedas login [provider]` and `freedas logout [provider]`

- `freedas login [provider]` - sign in via OAuth, control-plane device flow (`--device-auth`), official `agy acp --login` (`antigravity`, stores only a non-secret `acp:agy` link sentinel and zero Google tokens), or API key (`--with-api-key` reads piped stdin or prompts masked on a TTY; disallowed for `antigravity`).
- `freedas login status` - print active authenticated providers and masked previews; exits 1 when signed out.
- `freedas logout [provider]` - remove stored credentials and OAuth tokens for one provider, or all providers when omitted (`antigravity` removes only the `freedas` ACP link and leaves your standalone `agy` login intact).

## `freedas features <command>`

- `list [--json]` - list configuration feature flags, stages, and effective values.
- `enable <feature> [--project]` - enable a toggle in user config (or `.freedas/` with `--project`).
- `disable <feature> [--project]` - disable a toggle in config.

## `freedas archive|unarchive|delete <id>`

Top-level shortcuts for `freedas session archive|unarchive|delete`: `archive`
and `unarchive` toggle visibility without deleting history; `delete` removes a
session and its snapshot trees (`-y`/`--yes`/`--force` skips confirmation).

## `freedas doctor`

Read-only local health check for the binary, config layers, global config
permissions (`0600` advisory on `freedas.jsonc`/`freedas.json`), credentials and
pinned `model` credential readiness (never secret values), sandbox backend,
SQLite integrity, git state, hooks, rules, skills, and configured MCP server
binaries on `$PATH`. `--json` emits machine-readable output; `--summary`
prints only check names and statuses. Exits 1 when any check fails.

## `freedas sandbox`

Run a command inside the same OS sandbox used for tools:

```sh
freedas sandbox --mode read-only --network deny -- cargo test
freedas sandbox --print-profile
```

`--mode` is `read-only`, `workspace-write`, or `full-access`; `--network` is
`deny` or `allow`. The command follows `--`. Exit 5 means no sandbox backend
was available.

## `freedas completion [shell]`

Generate a completion script for `bash`, `zsh`, `fish`, `powershell` (or `pwsh`), or `elvish`.

## `freedas hooks [list|test]`

List lifecycle hooks loaded from `<config>/hooks.json` and (for trusted
projects) `.freedas/hooks.json`. `hooks test <EVENT> [--target <name>]` runs
the matching hooks once with a dry-run payload. `--json` prints the parsed
entries.

## `freedas execpolicy check`

Evaluate a command against `.rules` files. User rules live in
`<config>/rules/*.rules`; trusted project rules live in
`.freedas/rules/*.rules`. Use `--rules <file>` for an explicit file and `--json`
for machine-readable output:

```sh
freedas execpolicy check --json -- git push --force
```

## `freedas attach [-c | -S <id>] <url>`

Stream live read-only session events from a running `freedas serve` to stdout
(this does not launch the TUI). `-c`/`--continue` selects the most recent root
session and `-S`/`--session <id>` selects a specific session ID (accepted either
before or after `attach <url>`), filtering SSE events strictly to that session;
`permission.asked` events print a `POST /session/{id}/permissions/{perm}` route
hint (while `freedas run --attach` handles permission prompts directly).

## `freedas pr <number>`

Check out a pull request (`gh pr checkout`, else `git fetch
pull/<n>/head:pr-<n>`) and start the TUI in the checkout.

## `freedas session <command>`

- `list [--all] [--archived] [--json]` - recent sessions in this project; `--all` includes archived rows, `--archived` shows only them, and `--json` emits JSON output.
- `archive <id>` / `unarchive <id>` - hide or restore a session without deleting history.
- `delete <id>` - delete a session and its snapshot trees.
- `fork <id> [--at <message>]` - fork a session at a message.
- `rename <id> <title>` - rename a session.

## `freedas export [id]`

Write a session as JSON to stdout (or `--output <path>`). Secret values and
home paths are sanitized by default; `--unsanitized` disables redaction for
raw backups. `freedas import <file>` imports a session JSON file, remapping
colliding ids.

## `freedas stats`

Local token and cost statistics. `--days <n>` filters by age, `--tools` lists
tool calls and durations, `--models` groups by recorded model (including
`freedas/auto`), `--project <path>` scopes to one project, `--quota` prints
rolling 5h and 7d usage windows with configured cap headroom and per-provider
breakdowns, and `--json` emits machine-readable JSON. See
[Stats](./stats.md).

## `freedas sync [apply]`

- `freedas sync` - print the import plan; `apply` writes it.
- `--json` - machine-readable plan/result.
- `--dir <path>` - scan another root.
- `--memory <file|->` - import memory records instead of a sync plan.
- `--global` - store `--memory` imports in global user scope instead of the current project.

See [Import and sync](./import-sync.md).

## `freedas agent <command>`

- `create` - interactive or flag-driven custom agent. Flags: `--global`, `--id`, `--description`, `--mode`, `--model`, `--permission "action:resource=effect"` (repeatable).
- `list` - every active agent with mode and description.

## `freedas skill <command>`

- `list [--local] [--auto]` - registry skills, local skills, or learned skills.
- `push <name> [--dir <path>]` - package and upload a skill.
- `pull <name> [--global] [--force]` - download and extract a skill.
- `forget <id>` - delete a local skill.

## `freedas mcp <command>`

- `list [--json]` - configured servers, state, tool/prompt counts.
- `get <name> [--json]` - details for one configured server (secret headers redacted).
- `add <name> --url <url> [--bearer-token-env-var <ENV_VAR>] [--global]` / `add <name> [--env KEY=VAL] [--global] -- <command...>` - write the config entry (runs OAuth discovery on `https://` URLs without `--bearer-token-env-var`).
- `remove <name> [--global]` - remove a server from project or global config (preserving JSONC comments) and clear its stored credentials.
- `auth <name>` (alias `login`) - OAuth or token credential (`--oauth-client-id`, `--oauth-client-secret`, `--scopes`, `--no-browser`, `--device-auth`).
- `logout <name>` - remove the credential.
- `debug <name>` - connect and list tools/prompts (exits non-zero when connection fails).

## `freedas plugin [module] [command]`

- `freedas plugin <module> [--global]` - install an npm package or local plugin file.
- `list` - configured specs.
- `remove <name>` - remove a spec and installed package.
- `update [name]` - refresh installed npm plugins.

## `freedas models [--json]`

List catalog models the current configuration and credentials can actually call
(active credentialed providers, configured `providers.<name>.models`, pinned
`model`/`small_model`, custom session-history models, and local Ollama/LM Studio
models).

## `freedas providers <command>`

- `login [provider] [--with-api-key] [--device-auth]` - masked interactive key prompt, piped stdin key, env fallback, OAuth flow, or the control-plane device flow for `freedas` when `FREEDAS_CONTROL_URL` is set.
- `list [--json]` - active provider auth status across env vars, `credentials.json`, `oauth.json`, and local endpoints (`--json` emits full status).
- `logout [provider]` - remove one credential, or all provider credentials when no name is given (MCP/relay/control entries are kept).

## `freedas workspace <command>`

- `list` - workspaces from the control plane (`slug`, `name`, `role`); also caches org settings for config precedence.
- `use <slug>` - set the billing workspace in global config.

## `freedas web [--port <n>]`

Serve the web UI at `http://127.0.0.1:<port>/` (default 4096) and open the
browser on a TTY.

## `freedas serve`

Start the headless HTTP server.

| Flag | Behavior |
|---|---|
| `--port <n>` | Default `server.port` (4096) |
| `--hostname <host>` | Default `server.hostname` (`127.0.0.1`) |
| `--cors <origin>` | Allowed origin (repeatable) |
| `--allow-remote` | Permit non-loopback bind; requires `FREEDAS_SERVER_TOKEN` or `FREEDAS_SERVER_PASSWORD` |

See [Local server](./server.md).

## `freedas acp`

Agent Client Protocol server over stdio. See [ACP](./acp.md).

## `freedas relay <command>`

- `start [--foreground]` - daemonize the outbound relay connection.
- `stop` - stop the daemon.
- `share <sessionID>` / `unshare <sessionID>` - expose or hide a session.
- `status` - connection state and shared sessions.

## `freedas router <command>`

- `explain --last` - the last router decision's inputs and choice.
- `stats` - per-class attempts, successes, failures, cost.

## `freedas memory <command>`

- `list [--global]` - recall up to 50 project (or global) records.
- `show <id> [--global]` / `forget <id> [--global]` - inspect or delete a record.
- `export` - write all records to stdout.

## `freedas rules`

Print the another-harness rule set verbatim. See
[Using Freedas from another harness](./another-harness.md).

## `freedas bench run`

Run a benchmark suite. Flags: `--suite <path>` (required), `--repeat <n>`
(default 1), `--router static|learned|off`, `--model <ref>` (must be a
catalog model), `--json`. Each task directory provides `task.yaml` with
`id` (`[A-Za-z0-9_-]`), `prompt`, `repo` (a local path or `https://` remote),
`base_branch`, and `tests/` exit-code checks; the runner checks out the repo,
runs the agent with bypassed permissions, and reports pass/fail plus a
summary. Task tests run under the OS sandbox; without a backend they fail
closed unless `FREEDAS_BENCH_ALLOW_UNSANDBOXED=1`, and unverified passes do
not count toward the summary.

## `freedas debug [what] [prompt]`

Print resolved paths (`config`, `data`, `state`, `cache`, `bin`, `project`, `db`,
`logs`, `snapshots`, `worktrees`, `plans`) and `sandbox` backend status.
Sub-targets: `debug db` prints the SQLite path even on broken config;
`debug config`, `debug layers`, and `debug prompt [prompt]` enforce config
validation (exiting 1 on broken JSONC or `--strict-config` errors) and support
global flags such as `--agent <id>`.

## `freedas upgrade [version]`

Download and install a release (default `latest`); verifies SHA-256 and keeps
`freedas.previous`. `FREEDAS_RELEASE_BASE` points at a mirror.

## `freedas uninstall`

Remove the binary, PATH line, and data/state/cache after confirmation.
`--keep-config`, `--keep-data`, `--yes`.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Runtime error |
| 2 | Usage error (bad flag combination or non-TTY interactive launch) |
| 3 | Permission blocked without an answer (`freedas run`) |
| 4 | Budget or quota exceeded |
| 5 | `sandbox.mode = "on"`, `freedas sandbox`, or headless `bash`/external `apply_patch` with no sandbox backend available |

## Environment variables

| Variable | Effect |
|---|---|
| `FREEDAS_HOME` | Relocate the home reference (`~`) |
| `FREEDAS_CONFIG` | One config file replaces system/global/org/project layers |
| `FREEDAS_CONFIG_DIR` | Config directory (default `~/.config/freedas`) |
| `FREEDAS_DATA` | Data directory (default `~/.local/share/freedas`) |
| `FREEDAS_STATE` | State directory (default `~/.local/state/freedas`) |
| `FREEDAS_CACHE` | Cache directory (default `~/.cache/freedas`) |
| `FREEDAS_DB` | Session database path |
| `FREEDAS_PROFILE` | Named configuration profile override |
| `FREEDAS_DISABLE_PROJECT_CONFIG=1` | Skip project-layer config |
| `FREEDAS_MODEL` | Override `model` for one run |
| `FREEDAS_EXPERIMENTAL_SANDBOX=false` | Opt out of the OS sandbox |
| `FREEDAS_CONFIG_ANCESTORS=1` | Also load config from every ancestor directory |
| `FREEDAS_TRUST_PROJECT_CODE=1` | Trust project-sourced agents, skills, commands, plugins, hooks, rules, and MCP for this repo |
| `FREEDAS_MCP_TRUST=1` | Trust configured project MCP servers |
| `FREEDAS_ACP_ALLOW_ANY_CWD=1` | Allow `freedas acp` `session/new` and `session/load` to open directories outside the server's allowed workspace roots |
| `FREEDAS_BENCH_ALLOW_UNSANDBOXED=1` | Allow bench task tests to run without an OS sandbox (results are unverified) |
| `FREEDAS_SANDBOX_ALLOW_ALL_READS=1` | macOS sandbox: allow all reads |
| `FREEDAS_SANDBOX_ID` | Cloud sandbox identifier forwarded on provider requests |
| `FREEDAS_OPENAI_WIRE_API` | Set `responses` to force the OpenAI Responses API on the `openai` provider |
| `OPENAI_CODEX_BASE_URL` | Override base URL for the `openai-codex` ChatGPT backend |
| `OPENAI_BASE_URL`, `ANTHROPIC_BASE_URL`, `GEMINI_BASE_URL` | Override base URLs for OpenAI, Anthropic, and Google Gemini (HTTPS or loopback HTTP) |
| `OLLAMA_HOST`, `LMSTUDIO_BASE_URL`, `VLLM_BASE_URL`, `LLAMA_CPP_BASE_URL`, `LITELLM_BASE_URL` | Local OpenAI-compatible endpoint URLs (`LM_STUDIO_BASE_URL` alias supported) |
| `FREEDAS_SERVER_TOKEN` / `FREEDAS_SERVER_PASSWORD` / `FREEDAS_SERVER_USERNAME` | Server auth |
| `FREEDAS_SERVER_ALLOW_MISSING_HOST=1` | Accept loopback requests with no `Host` header |
| `FREEDAS_CONTROL_URL` | Control-plane base URL for device login, workspaces, and the skill registry |
| `FREEDAS_API_URL` | Control-plane fallback for the skill registry |
| `FREEDAS_BASE_URL` | Public control-plane base URL (`freedas-control` / `freedas-review` flags) |
| `FREEDAS_RUNNER_TOKEN`, `FREEDAS_SCIM_TOKEN`, `FREEDAS_OIDC_ISSUER`, `FREEDAS_OIDC_CLIENT_ID`, `FREEDAS_OIDC_CLIENT_SECRET` | Self-hosted `freedas-control` and `freedas-sandbox-runner` auth/OIDC settings |
| `FREEDAS_GATEWAY_URL` | `freedas` provider's gateway base URL (default `http://127.0.0.1:8081/v1`) |
| `FREEDAS_GATEWAY_TOKEN`, `FREEDAS_TOKEN` | Bearer token used by `freedas-review` when calling the gateway |
| `FREEDAS_GATEWAY_UPSTREAM` | Gateway's upstream OpenAI-compatible base (canonical; `FREEDAS_UPSTREAM_URL` is the deprecated alias) |
| `FREEDAS_GATEWAY_INSECURE_NO_AUTH=1` | Gateway library mode: accept any bearer, no metering |
| `FREEDAS_GITHUB_API_BASE`, `FREEDAS_GITHUB_APP_ID`, `FREEDAS_GITHUB_PRIVATE_KEY_PATH`, `FREEDAS_GITHUB_WEBHOOK_SECRET`, `FREEDAS_GITHUB_TOKEN` | GitHub App, webhook verification, and sandbox/review PR settings |
| `FREEDAS_REVIEW_CONCURRENCY`, `FREEDAS_REVIEW_CHECKOUT_DIR`, `FREEDAS_REVIEW_MODEL` | `freedas-review` worker concurrency, checkout dir, and model |
| `FREEDAS_RELAY_URL` / `FREEDAS_RELAY_TOKEN` | Relay WebSocket and token |
| `RELAY_TOKEN` | Relay-server bearer token (required for non-loopback bind) |
| `RELAY_MACHINE_TOKENS` / `RELAY_MACHINE_SCOPES` | Relay-server per-machine credentials and scope allowlists |
| `FREEDAS_REGISTRY` | Skill registry override |
| `FREEDAS_SKILL_SHA256_<NAME>` | Optional out-of-band SHA-256 digest pin for `freedas skill pull <name>` |
| `FREEDAS_NPM_REGISTRY` | npm registry mirror for plugin install |
| `FREEDAS_PLUGIN_TRUST=1` | Record a process plugin's hash (first load or after change) |
| `FREEDAS_PLUGIN_TRUST_FILE` | Override the trusted-plugins hash file (CI/test isolation) |
| `FREEDAS_RELEASE_BASE` | Release mirror for install/upgrade |
| `FREEDAS_TEST_PROVIDER=fake` | Offline fake provider for tests (debug builds only) |
| `FREEDAS_TUI_TIMING=1` | Print TUI startup stage timings to stderr |
| `FREEDAS_DUMP_REQUEST=1` | Fake provider: print system/message/tool byte sizes per request |
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `OPENAI_CODEX_API_KEY`, `GEMINI_API_KEY`/`GOOGLE_API_KEY`, `OPENROUTER_API_KEY`, `DEEPSEEK_API_KEY`, `META_MODEL_API_KEY`/`META_API_KEY`, `XAI_API_KEY`, `OPENCODE_API_KEY` | Provider credentials |

