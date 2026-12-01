# Architecture

Freedas is a Rust workspace of 31 crates. One `freedas` binary plus five
service binaries (`freedas-control`, `freedas-gateway`, `freedas-review`,
`freedas-sandbox-runner`, `freedas-relay-server`). Both `freedas` (TUI) and
`freedas run` drive `freedas-session::Runner` directly in-process over SQLite.
`freedas serve` and `freedas web` run `freedas-server`, `freedas attach`
connects to a running server's event stream, and `freedas run --attach` drives
a running server over HTTP/SSE.

For the crate map, data flow, module responsibilities, and the session
runner's step loop, read [ARCHITECTURE.md](https://github.com/vindeckyy/freedas/blob/main/ARCHITECTURE.md)
at the repository root. It is the authoritative document; this page only
summarizes.

## Key crates

| Crate | Role |
|---|---|
| `freedas` | CLI dispatch |
| `freedas-core` | Config, paths, ids, redaction, `PermissionMode` |
| `freedas-db` | SQLite (sessions, messages, parts, usage, memory, …) |
| `freedas-tools` | Built-in tool registry (`read`, `write`, `edit`, `bash`, `glob`, `grep`, `skill`, `todo`, `memory`, `question`, `task`, `webfetch`, `websearch`, `lsp`, `patch`, `apply_patch`, `browser`; plus deferred `tool_search` and MCP resource tools; MCP server tools appear as `mcp_<server>__<tool>`) |
| `freedas-permission` | Rule engine, shell scanner, catastrophic deny list |
| `freedas-sandbox` | `sandbox-exec` / `bwrap` profiles |
| `freedas-provider` | Provider adapters (`openai`, `openai-responses`, `openai-codex`, `anthropic`, `google`, `openrouter`, `freedas`, `opencode-zen`/`opencode-go`, `ollama`/`lmstudio`/`vllm`/`llama.cpp`/`litellm`, `meta`, `deepseek`, `xai`, …) |
| `freedas-router` | Step classification, scoring, selection, escalation, learned stats |
| `freedas-catalog` | Model catalog and variants |
| `freedas-agent` | Built-in/custom agents, frontmatter merge |
| `freedas-skill` | Skill/command discovery, learner, registry packaging |
| `freedas-mcp` | rmcp client, OAuth, tool/prompt bridging |
| `freedas-plugin` | WASM (wasmtime), JS (QuickJS), process sidecars |
| `freedas-memory` | FTS5 recall, distillation |
| `freedas-sync` | Import sources, AGENTS.md markers, sync state |
| `freedas-server` | axum API, SSE bus, SPA assets |
| `freedas-tui` | ratatui app, pickers, permission dialog, config panel |
| `freedas-acp` | Agent Client Protocol server |
| `freedas-relay` | Outbound WSS client/daemon; `freedas-relay-server` the dashboard side |
| `freedas-standards` | Gate runner, review prompts |
| `freedas-git` | git CLI wrapper, worktrees |
| `freedas-lsp` | LSP diagnostics |
| `freedas-web` | Static SPA assets |
| `freedas-bench` | Benchmark task loading/running |
| `freedas-test-support` | Fake provider, fixtures |

Service crates: `freedas-control` (accounts, workspaces, wallet, reviews
queue, sandbox lifecycle, SCIM/OIDC, registry), `freedas-gateway`
(OpenAI-compatible proxy, metering, budgets, routing), `freedas-review`
(webhook worker, GitHub App), `freedas-sandbox-runner` (Docker/Kubernetes
jobs), `freedas-relay-server` (dashboard fanout).

## Boundaries

- The runner owns sessions; the server owns transport; the TUI/web/ACP/relay are views.
- Model calls go through `freedas-provider` directly, or to `freedas-gateway` when using the `freedas` provider; tool subprocesses go through `freedas-sandbox`.
- The shell scanner (`freedas-permission`) is the security boundary for `bash`; the sandbox profile is the second layer.
- Control-plane state lives in Postgres; the CLI's own state lives in SQLite.
