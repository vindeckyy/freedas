# Changelog

## Unreleased

### CLI and headless runs

- Added Codex-compatible CLI controls: global `-C/--cd`, `-p/--profile`,
  repeatable `--config`/`--set` dotted overrides (with null removal and JSONC
  comment preservation), `--strict-config`, `-s/--sandbox`, repeatable
  `--add-dir`, `--full-auto`, `--oss`, `--local-provider`,
  `--skip-git-repo-check`, `--ignore-user-config`, `--ignore-rules`,
  `--dangerously-bypass-approvals-and-sandbox` (`--yolo`), `--agent`,
  `--no-alt-screen`, `--color`, `--json` (`--experimental-json`), `-f/--file`,
  `-i/--image`, `--output-schema`, `-o/--output-last-message`, and `--ephemeral`.
- Added `exec` (`e`) as an alias for `run` with nested `exec resume`,
  `exec fork`, and `exec review` subcommands, plus top-level `archive`,
  `unarchive`, `delete`, `doctor` (checking `0600` config permissions and MCP
  binaries on `$PATH`), `sandbox`, `execpolicy check`, `hooks list|test`,
  `features list|enable|disable`, `apply --check`/`--3way`, `completion`
  (gzip-compressed scripts for bash, zsh, fish, PowerShell, elvish),
  `login status`, and `providers list|login|logout` (`--with-api-key`,
  `--device-auth`).
- Added fast pre-Tokio dispatch for synchronous CLI subcommands, UTF-8/UTF-16
  BOM prompt handling, bounded file/stdin reads, and `Ctrl-C` cancellation for
  headless runs.
- Expanded `--format json` / `--json` JSONL events with `session.started`,
  `instructions.loaded`, `collaboration_mode.changed`, `tool.started`,
  `session.marker`, `tool.result`, `permission.asked`/`replied`, `usage`, and
  `session.error`, while normalizing exit codes (`2` usage/non-TTY, `3` blocked
  permission, `4` budget or quota exceeded, `5` sandbox unavailable).
- Added `freedas stats --quota` and `--json` for rolling 5h/7d account usage
  windows, configured cap headroom, reset countdowns, and per-provider
  breakdowns while preserving default tab-separated output.
- Hardened `freedas attach`, `run --attach`, and `freedas upgrade`:
  cross-project/unknown `--session` preflight checks, keeping subagent child
  sessions out of `--continue`, parked permission route hints, usage totals,
  `server.lagged` / `server.gap` dropped-event alerts, idempotent HTTP read
  retries (never retrying prompts), cached no-redirect timeout clients, strict
  HTTPS/loopback endpoint and `session_id` path validation, pre-push `4 MiB`
  SSE byte-frame buffering and split multi-byte UTF-8 decoding in `attach`,
  in-process `freedas_skill::unpack_tar_gz_safe` binary extraction (`512 MiB`
  / `256`-entry caps, symlink/hardlink/traversal rejection) in `upgrade`
  instead of spawning external `tar`, bounded `freedas_git` / `pr` / `bench`
  process-group timeouts, `read_capped_utf8` `relay.json` reads, and
  control-character stripping across CLI listings.

### Terminal UI and Web UI

- Added inline viewport mode (`--no-alt-screen` / `tui.no_alt_screen`), onboarding
  `TrustDirectory`, `LoginPicker` (with masked input and `Esc` secret clear),
  and `CwdMismatch` modals, `PasteBurst` capture and `[Image #N]` chips, `!cmd`
  concurrent shell mode, `Shift+Tab` Default/Plan toggle, `Tab` prompt queuing
  (`Alt+Up` pop), `Esc-Esc` backtrack, Vim modal editing, Emacs `TextField`
  bindings, `/config` settings panel with search and `0600` JSONC save, and
  terminal notifications (`tui.notifications`, `tui.notification_method`).
- Added rolling 5h/7d quota surfaces across TUI `/usage` (`/quota`), `/status`,
  and `/config` (`router.budget_usd`, `router.window_5h_tokens`,
  `router.weekly_tokens`, `router.window_5h_turns`, `router.weekly_turns`),
  and fixed live `\u{1}warning: ` events to render as transcript warnings
  instead of stuck running tool cards.
- Added an opt-in cached `quota` statusline segment (with `5h` and
  `window_5h` aliases) to `tui.statusline` and `/statusline`, rendering a
  compact 5h/7d rolling usage summary from SQLite on startup, config
  reload, session switch, and turn updates with zero idle redraw overhead.
- Unified TUI modal and overlay layering across draw, key, bracketed paste,
  and mouse-wheel routing (`top_active_overlay` / `draw_overlay_stack`) so
  `ApprovalModal` and security prompts cannot be hidden behind overlays while
  capturing keys, background overlays never receive leaked pastes, and
  `ApprovalModal::handle_paste` works inside permission, question, and
  elicitation inputs.
- Added `/archive`, `/unarchive`, `/delete`, `/recap`, `/btw` (`/side`), `/goal`,
  `/ps`, `/stop` (`/clean`), `/theme`, `/vim`, `/raw`, `/status`,
  `/debug-config`, `/presets` (`/preset` persisted in `tui.presets`),
  `/statusline`, `/warnings`, `/memories` (`/memory`), `/plugins` (`/plugin`),
  `/skills` (`/skill`), `/mention`, `/image`, `/keymap` (`/shortcuts`),
  `/rename` (`/title`), `/usage` (`/cost`), `/variants` (`/variant`), `/mcp`
  (`/mcps`), `/models` (`/model`), and `/agents` (`/agent`), symlink-safe `1 MiB`
  custom command discovery, bounded symlink-safe `.git`/`HEAD` (`64 KiB`),
  `relay.json` (`256 KiB`), `AGENTS.md` (`2 MiB`, atomic write), and
  onboarding config (`4 MiB`) reads, plus `Ctrl+N`/`P`
  modal navigation, `$` skill completion, `@` fuzzy file completion, and `Ctrl+T`
  transcript / `Ctrl+F` find / `Ctrl+R` history / `/diff` overlays.
- Updated the static Web SPA (`freedas-web`, gzip-compressed): 15 hash routes
  plus `#/session/:id` and `#/relay/:id`, local slash command routing (including
  `/usage` and `/quota`), rolling 5h/7d quota windows and per-provider
  breakdowns on `#/usage` (`GET /stats/quota`), actionable `View usage` banners
  for `quota_exceeded` and `budget_exceeded` errors, archive and unarchive
  controls, mid-turn steering, model and reasoning variant pickers, diff drawer
  (`?scope=auto|working|snapshot`, untracked files, copy diff), `[p]`
  allow-prefix and structured `question` modals with keyboard shortcuts, safe
  DOM Markdown rendering, dark/light/auto themes, mobile layout with coarse
  touch targets, and authenticated streaming SSE with `Last-Event-ID` reconnect
  and resync on dropped events.

### Providers, catalog, and router

- Added OpenAI Responses API support (`openai-responses`, `openai-codex` ChatGPT
  backend with OAuth/device flow, automatic Codex Responses routing,
  `FREEDAS_OPENAI_WIRE_API=responses`, `max_completion_tokens`, reasoning replay,
  and thinking signatures).
- Added Terms-of-Service-compliant Google Antigravity OAuth integration
  (`antigravity`, aliases `google-antigravity` and `agy`) via unmodified official
  `agy acp` (`agy acp --login` and `agy acp --stdio`): stores only a non-secret
  `acp:agy` sentinel (never reading `~/.gemini/antigravity-cli` tokens or
  calling `cloudcode-pa.googleapis.com` directly), rejects API key pastes, runs
  pinned interactive turns cleanly as a thin ACP client with native
  `session/resume`, `thought_level` (`low`/`medium`/`high`/`xhigh`) and `mode`
  mapping plus `session/request_permission` approval bridging, reaps `agy`
  process groups cleanly via RAII `ChildGroupGuard` on timeouts/errors/drops
  while cancelling parked ACP permission waits immediately, and excludes
  consumer `antigravity/*` models from `freedas/auto`, subagent recursion,
  autonomous `/goal` loops, titling, compaction summaries, and stateless `/side`
  / `/recap` helpers.
- Added built-in `meta` (`META_MODEL_API_KEY`/`META_API_KEY`), `xai`/`xai-oauth`,
  `minimax-code`/`minimax-code-cn`, and local `vllm`, `llama.cpp`, and `litellm`
  endpoints, plus custom `providers.<name>` `wire_api` values (`chat`,
  `responses`, `anthropic`, `gemini`), `models`, `model_context_window`
  (`context_limit` alias), live `/v1/models` probing, strict loopback/HTTPS URL
  enforcement without userinfo across base URL overrides (`OPENAI_BASE_URL`,
  `ANTHROPIC_BASE_URL`, `GEMINI_BASE_URL`, `OPENAI_CODEX_BASE_URL`), shared
  same-host/no-downgrade HTTP redirects on `freedas_provider::http_client()`,
  symlink-safe capped `credentials.json` reads (`4 MiB`), strict browser-launch
  URI checks, strict OAuth/custom-endpoint HTTPS/loopback validation, safe browser launch and polling lifetime guards across OAuth flows, symlink-safe mode `0600` repaired `4 MiB` `oauth.json` reads, path-segment validation on Z.ai and Cloud Code Assist LRO polling, `4 MiB` capped control-plane/OAuth/`models`/provider error and retry reads, `SseSanitizedByteStream` (stripping split UTF-8 BOMs, failing fast on invalid UTF-8, and enforcing an `8 MiB` SSE event frame cap), and `.read_timeout` on `freedas-gateway` upstream requests so active streams stay alive past 300s.
- Switched the Meta Muse Spark catalog entry off the retiring
  `muse-spark-1.3-contributor` id onto standard `muse-spark-1.3` pricing
  (input 1.25, output 4.25, cache read 0.15 per 1M tokens, mid tier). Saved
  configs, session pins, and gateway requests that still name the contributor
  id resolve to `muse-spark-1.3`.
- Unified `auto`/`default` (`freedas/auto`) and `auto-cheap`
  (`freedas/auto-cheap`) normalization across config, CLI, TUI, and server, and
  retained active catalog/session-history/custom models with discovered
  reasoning variants.
- Added workspace budget enforcement (`router.budget_usd`, exit 4 headless),
  fail-closed checks for non-finite remaining budgets, and rolling 5h/7d account
  quota tracking and caps (`router.window_5h_tokens`, `router.weekly_tokens`,
  `router.window_5h_turns`, `router.weekly_turns`) backed by indexed SQLite
  `usage` window queries (`WINDOW_5H_MS`, `WINDOW_7D_MS`), pre-turn
  `QuotaExceeded` enforcement across standard turns, Antigravity ACP turns, and
  helper calls with reset countdowns and once-per-window `>=80%` soft warnings.

### Security, permissions, and OS sandbox

- Enforced repository trust gating (`trust_project_code`,
  `FREEDAS_TRUST_PROJECT_CODE=1`, `FREEDAS_DISABLE_PROJECT_CONFIG=1`, opt-in
  `FREEDAS_CONFIG_ANCESTORS=1`): untrusted project layers cannot set privileged
  keys, choose profiles, widen permissions, disable hooks, or load project
  agents, skills, commands, hooks, `.rules`, plugins, or MCP servers; project
  agents demote `primary` to `subagent`, top-level agent frontmatter ignores
  indented child overrides (`permission:`/`metadata:`), and custom non-deny rules
  cannot widen wildcard-action (`*`), suffix-glob (`*.env`), or built-in denies
  or downgrade catastrophic `Deny` rules.
- Hardened permissions and `.rules` execpolicy: wrapper (`sudo`, `env` including
  `-S`/`--split-string`, `xargs`, `timeout`) and bare binary unwrapping for `prompt`/`forbidden`
  rules, depth-capped shell scanning (`MAX_SHELL_SCAN_DEPTH = 10`), tab/quoted/`<`
  input redirection, `dd if=`, `grep`/`rg` pattern-flag (`-e`/`--regexp`/`-f`),
  and `\r`-separated command scanning, shared lexical root/home/`chmod` operand
  checks, safe symlink/size-bounded project `.rules` loading (`512 KiB`) with fallback to user rules on warning, danger warnings
  downgrading persistent/prefix approvals to once, wrapper/escalator blocking
  on `[p]` prefix suggestions, MCP action globs
  (`mcp_<server>__*`), and atomic `bash` `apply_patch` interception under both
  `bash` and `edit` rules.
- Expanded OS sandbox containment (`freedas-sandbox`): `read-only`,
  `workspace-write`, and `full-access` postures, `--add-dir` /
  `sandbox.writable_roots`, `.git` write protection with bounded non-symlink
  `gitdir`/`commondir` resolution (`64 KiB`), canonicalized `--chdir` root
  matching, cleared env allowlist,
  process-group kill on cancel/timeout, `ProcessGroupGuard` kill/reap bounds
  (`policy.timeout_ms`, `1 MiB` pipe caps, and bounded `5s` `/usr/bin/log show`
  collection) in `run_with_denial_logging`, zombie-free timeout reaping in
  `bwrap_works`, and fail-closed headless enforcement
  when no working backend is installed.
- Replaced `html2md` with a pure-Rust `html_md` converter, hardened `webfetch`
  trailing-dot/IPv4-mapped IPv6/redirect SSRF checks, unified
  `write_atomic_0600` / `write_atomic_file` and `credentials.json` mode `0600`
  repair on read, centralized `read_capped_*`
  and `BUILTIN_COMMANDS` in `freedas-core`, isolated `freedas-git` environment
  variables and worktree/untracked paths with bounded sync and async git calls,
  `ProcessGroupGuard` process-group/lock cleanup, and `32 MiB` pipe caps
  (`branch()`, `git()`, `SnapshotStore`, and `shadow_diff_against_worktree`),
  closed background-shell, CDP, and multi-op patch conflicts, and added
  `ProcessGroupGuard` / pipe-read bounds across `Bash::execute_inner`,
  `LiveBrowser`/`spawn_devtools`, and `run_patch` in `freedas-tools`.

### Sessions, memory, sync, MCP, and plugins

- Added prepared-statement caching (`64`) and DB-scoped snapshot directories in
  `freedas-db`, bounded `O(1)` part queries for session history/compaction/
  backtrack/resume/picker/export, overflow and single-turn compaction with
  tail retention, non-mutating `/undo`/`/redo` snapshots, `ChildGroupGuard`
  process-group cleanup on `prune_snapshot_history` git compaction timeouts/
  drops, cancellable `run_hook_cancellable` hooks and non-blocking
  skill-learner approval prompts (`ask_approval_blocking`), unknown-agent
  rejection on subagent spawns, and symlink-safe atomic `hooks.json` /
  learned-skill handling in `freedas-session`.
- Enforced `freedas memory forget` tombstones across recall, distillation,
  import, and the agent `memory` tool, alongside secret-redacted writes.
- Hardened `freedas-sync` and `freedas-skill`: shared `globset`/`ignore`
  instruction discovery with canonical symlink checks and capped global
  instruction reads, symlink rejection and
  `2 MiB` caps in `freedas-sync`, streaming SHA-256/file equality checks,
  unified `BUILTIN_COMMANDS` collision skips, bounded `1 MiB` skill/command
  reads with standalone `---` closing fences and non-overwriting nested metadata
  flattening, root deduplication and symlink-safe `forget` in `freedas-skill`, and
  `FREEDAS_SKILL_SHA256_<NAME>`, strict loopback/redirect-safe registry HTTP
  with `list_skills` endpoint/size checks, `BoundedReader` gzip decompression
  caps (`256 MiB`), and staged symlink-safe archive unpack on `skill pull`.
- Hardened `freedas-mcp` (`rmcp 3.12`): length-capped provider-safe bridge
  names, deferred tool loading (`tool_search`), MCP resource tools and
  elicitation forms, SHA-256 project server approval with atomic `0600`
  symlink-safe `trusted_mcp.json` persistence, parallelized server discovery,
  `kill_on_drop(true)` and Unix `process_group(0)`/`ProcessGroupGuard` `killpg`
  cleanup across stdio handshakes/calls/eviction/drop, `DEFAULT_HTTP_CONNECT_TIMEOUT_MS`
  (`15s`) bounds on zero-timeout HTTP transports, `LOOPBACK_READ_TIMEOUT` (`5s`)
  guards against stalled zero-byte OAuth preconnects, strict OAuth CSRF `state`
  checks on loopback and manual callbacks, HTTPS/no-userinfo checks on discovery/auth/
  device/HTTP endpoints, non-blocking validated browser open, no-redirect
  timeout OAuth HTTP client, unified IPv6/IPv4 loopback validation, `1 MiB`
  capped OAuth HTTP reads, and `/favicon.ico` tolerance in loopback callbacks.
- Hardened `freedas-plugin`: cached `wasmtime 51` engine (`32 MiB` module cap),
  `rquickjs 0.15` (`4 MiB` cap), process sidecars (`128 MiB` binary / `4 MiB`
  response cap, cleared env allowlist, Unix process groups), single-read
  hash-to-execution verification eliminating entry TOCTOU, symlink skipping,
  npm segment validation, bounded tarball (`32 MiB`) and unpack (`64 MiB` /
  `4,096` entries), component-safe trust pruning, end-to-end
  `trust_project_code` plumbing for sandboxed JS/WASM plugins (keeping
  `Process` sidecars fail-closed), canonical root containment for relative
  config plugin paths, shared npm HTTP client (`10s` connect / `30s` timeout,
  same-host redirects without HTTPS downgrade, userinfo rejection, atomic
  `freedas-install.json` staging, and trust pinning for `package.json` `freedas`
  entries), single-fetch npm updates with version/integrity trust gates,
  `ChildGroupGuard` `killpg` cleanup on timeout/error/drop so plugin grandchild
  processes cannot leak or stall stdout readers, and scoped `@scope/pkg` CLI
  `plugin remove` and `plugin update` handling.

### Local server, ACP, and relay

- Hardened `freedas-server`: duplicate/loopback `Host` header validation
  (`FREEDAS_SERVER_ALLOW_MISSING_HOST=1`), graceful `SIGINT`/`SIGTERM` shutdown,
  non-blocking parked permissions and questions with deduplicated SSE replay,
  `server.lagged`/`server.gap` notifications, `409` on transcript mutations
  during live runs, run cancellation on session deletion, project scoping across
  session endpoints including `GET /session/{id}/todo`, `32 MiB` body limits on
  prompt/steer routes, symlink-safe `4 MiB` config reads and atomic `0600`
  config updates (`freedas-core` and `read_jsonc_object`), symlink-safe bounded
  `AGENTS.md` initialization (`2 MiB` read with `create_new` staging),
  deduplicated symlink-safe `1 MiB` custom command discovery, strict no-userinfo
  and IPv6-mapped/bracketed SSRF checks for remote MCP URLs, regular-file
  bounded reads on `/find` and `/file/content`, byte-buffered SSE client framing
  (`MAX_SSE_BUFFER_BYTES` pre-append cap, CRLF/LF delimiter detection, strict
  `std::str::from_utf8` across split multi-byte chunks, and `45s`
  `SSE_CHUNK_IDLE_TIMEOUT`), and added
  `/session/usage`, `/stats/quota` (rolling 5h/7d quota windows and caps),
  `DELETE /mcp/{name}`, `/skill`, `/plugin`, `/memory`, `/memory/{id}`,
  `/session/{id}/archive|unarchive|steer`, and `/session/{id}/questions/{qid}`,
  along with structured `session.error` codes (`quota_exceeded`,
  `budget_exceeded`) and quota warning `session.marker` forwarding.
- Hardened `freedas-acp`: `terminal/create` now enforces catastrophic deny,
  wrapper-aware shell scanning, `.rules` execpolicy, cleared env + allowlist,
  per-run private temp dirs, and OS sandboxing (`sandbox-exec`/`bwrap`);
  `fs/read_text_file` and `fs/write_text_file` reject symlinks and dangling
  symlinks (`rooted()`); `session/new`/`load` enforce allowed workspace roots
  (`FREEDAS_ACP_ALLOW_ANY_CWD=1` overrides) and known agents; broken configs fail
  closed (`-32603`); idle sessions evict at `64`, finished terminals no longer
  consume the `32`-terminal cap, concurrent prompts cap at `8` with per-session
  serialization, waits are event-driven, terminals clean up process groups
  and sandbox mounts on drop/release, `session/new`/`session/load` and
  `session/set_config_option` track `mode`/`model`/`thought_level` (`variant`),
  oversized stdio frames return `-32600` (`Invalid Request`), `prompt` forwards
  soft quota/permission warnings via `session/update`, and `QuotaExceeded` /
  `BudgetExceeded` / `PermissionDenied` map to `-32029` / `-32002` / `-32003`
  with structured `error.data.code`.
- Hardened `freedas-relay` and `freedas-relay-server`: strict no-userinfo
  `wss://` vs verified-loopback `ws://` URL validation, `15s` connect/handshake timeout,
  `1 MiB` frame cap, abort-on-drop socket tasks, validated `machine-id`,
  fail-closed `relay.json` share state and session config loading, PID-guarded
  `relay stop` (`pid_is_freedas`), cancellable `RelayApprover::ask` and
  `DaemonCleanupGuard` / `Abort` approval draining, cached `poll_db` queries,
  stamping, cross-machine session spoofing blocks, graceful `SIGINT`/`SIGTERM`
  shutdown, one-time SSE tickets (`/events/ticket`), and bounded FIFO eviction
  (`4,096` sessions / `512` per machine / `1,024` tickets).

### Self-hosted services, LSP, standards gate, and benchmarks

- `freedas-control`: Postgres schema lock on migrations, nullable sandbox branch
  handling, `argon2 0.6`, transactional webhook delivery dedupe, `sqlx::Executor`
  transaction reuse across `balance_of`, `budget_spend`, `webhook_policy`, and
  `github_webhook` lookups (eliminating `PgPool` self-deadlocks under open
  transactions), atomic
  single-use device-flow `device/approve` (`409`) and `device/token` (`410`)
  state transitions, bounded throttle and OIDC state maps (`10,000` entries),
  `1 MiB` OIDC HTTP & `128 KiB` non-symlink key PEM caps, shared client timeouts
  with disabled automatic HTTP redirects (`Policy::none()`) on token-bearing
  clients (failing closed on 3xx OIDC exchanges), and monetary limit / sandbox
  repo-and-branch validation.
- `freedas-gateway`: per-model embedding pricing, `10s` connect / `300s` request
  timeouts, disabled upstream HTTP redirects, `16 MiB` upstream body / `1 MiB`
  error caps, `ReservationGuard`
  wallet release on upstream error or drop, recursive JSON schema char
  counting, and in-place SSE line scanning.
- `freedas-review`: symlink rejection, disabled HTTP redirects (`Policy::none()`)
  across async and blocking GitHub/review model clients, capped subprocess pipes
  (`run_command_timeout_capped` for `8 MiB` diff / bounded stderr) and bounded
  HTTP reads (`2 MiB` JSON) with timeouts and `killpg`/reap cleanup, safe clone
  GitHub repo URL validation, `u64` diff-line bounds, blocking-pool model calls,
  and redacted inline and 422 fallback PR review comments.
- `freedas-sandbox-runner`: repo/branch validation, `-c core.symlinks=false` and
  `-c protocol.file.allow=never` clones with post-clone `origin` token removal,
  non-symlink `work_dir` (`0700` on Unix), `--fixture-root` enforcement
  (rejected on `k8s`), guaranteed `k8s` Job/Secret/NetworkPolicy teardown on
  cancellation/errors, `1 MiB` HTTP caps with timeouts and `Policy::none()`
  no-redirect clients, redacted error URLs, and `SIGINT`/`SIGTERM` shutdown.
- `freedas-lsp`, `freedas-standards`, `freedas-bench`: `freedas-lsp` clamps
  external workspace roots, rejects path-qualified servers, bounds file (`1 MiB`)
  and framed (`8 MiB`) reads, and kills process groups on cancel/drop;
  `freedas-standards` bounds `package.json` reads (`256 KiB`) and cleans up
  process groups via `ChildGroupGuard`; `freedas-bench` rejects symlinked
  `task.yaml` (`128 KiB`) and escaping/dangling test scripts, dedents UTF-8
  block scalars cleanly by character count, sandboxes task
  tests (`FREEDAS_BENCH_ALLOW_UNSANDBOXED=1` opts in unverified runs), and
  kills process groups on timeout/drop.

### Performance and reliability

- Eliminated hot-path allocations across `freedas-provider` (owned `ChatRequest`
  consumption across adapters), `freedas-tools` (fast `Edit` scan, streaming
  `Read` formatting, binary/regex `Grep` prefilter, zero-alloc punct fold, no
  per-file `ToolContext` clones), `freedas-tui` (`PopupRankCache`,
  `SlashArgCache`, DP popup scoring, bounded row highlighting, zero-alloc
  streaming Markdown/query matching), `freedas-catalog`, `freedas-core`,
  `freedas-db`, `freedas-git`, `freedas-permission`, and `freedas-router`,
  paired with `panic=abort` release builds and updated workspace dependencies
  (`rusqlite 0.43`, `kube 5.2`, `curve25519-dalek 5.1`, `jsonwebtoken 12`,
  `url 2.5.9`).

## 0.1.0

First public build of the free, self-hosted coding agent.

- Terminal UI with streaming transcript, tool output, permission prompts, and
  every documented slash command.
- `fd` shell keyword that opens the terminal UI (`install.sh` adds it).
- Sessions: new, resume, fork, rename, move, compact, undo/redo, export/import,
  Markdown export, clipboard copy, timestamps, reasoning toggle.
- Headless `freedas run` with JSONL output, attached files, piped stdin, and
  `auto-rejecting` reporting for blocked permissions.
- Providers: OpenAI-compatible, Anthropic, and Gemini, plus the self-hosted
  gateway; API-key credentials stored with mode 0600.
- Per-step router: task classification, cost/quality selection, escalation, and
  learned outcomes recorded per assistant message.
- Agents: `build`, `plan`, `plan-quick`, `explore`, `general`, plus custom
  Markdown agents that merge into or disable a built-in.
- Skills, commands, MCP servers, plugins, and local memory.
- Import from CLAUDE.md, GEMINI.md, Cursor, Windsurf, Cline, and Copilot, with
  managed AGENTS.md sections and per-source skip state.
- Git worktrees, PR checkout, and local diff review.
- Local server, web UI (sessions, streaming transcript, diff review including
  agent-created files, undo/redo), ACP server, and the outbound remote-control
  relay.
- OpenCode Zen and OpenCode Go providers: `freedas providers login opencode-zen`
  / `opencode-go`, model ids like `opencode-go/deepseek-v4.1-flash`; OpenAI-compatible
  streaming accumulates tool-call arguments across chunks.
- Self-hosted control plane: workspaces, wallet, budgets, sandbox lifecycle,
  and PR review records.
