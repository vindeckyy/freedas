# Changelog

## Unreleased

Fixes and hardening since 0.1.0:

- Codex-compatible operator controls: named config profiles, `-c key=value`
  overrides, custom OpenAI-compatible/Responses providers, lifecycle hooks,
  `.rules` prefix policies, `doctor`, shell completions, sandbox inspection,
  and non-interactive `review`.
- Headless runs accept stdin-only prompts, image attachments, structured-output
  schemas, `--ephemeral`, and `--output-last-message`; `exec` is an alias for
  `run`.
- Sessions can be archived without deletion, resumed or forked through dedicated
  commands, steered while running through the server/TUI, summarized with
  `/recap`, and questioned ephemerally with `/btw`.
- Tool subprocesses support read-only/workspace-write/full-access filesystem
  postures, extra writable roots, background shell sessions, and `.git` write
  protection inside the OS sandbox.
- The TUI adds Vim mode, themes, fuzzy file completion, transcript search and
  diff overlays, background-process management, config provenance, and live
  steering.
- MCP bridge names are provider-safe, collision-resistant, and length-capped;
  permission actions support globs such as `mcp_linear__*`, and large MCP
  catalogs can be loaded on demand through `tool_search`.
- Image attachments are count- and byte-capped and initial attachments survive
  session resume instead of silently disappearing.
- Local review rejects option-looking revisions and includes untracked file
  contents rather than only their names.
- Security hardening: untrusted projects cannot select profiles or disable
  hooks; execpolicy allows satisfy only the shell subcommand they match and
  cannot erase unrelated file permission asks; background shells are bound to
  their owning session; patch moves/adds no longer overwrite existing files;
  server steering is size- and queue-limited; cross-project resume corruption
  and silently ignored attach options are rejected.
- The local server keeps answering while a permission prompt is parked. A
  parked ask no longer freezes every request, a client that connects while
  one is parked is told about it, and `SIGTERM` ends the run instead of
  waiting out the ten-minute timeout.
- `freedas memory forget` sticks: the agent's `memory` tool can no longer
  re-add a forgotten record.
- ACP: a terminal whose process has ended no longer occupies a terminal
  slot, and the oldest idle session is evicted instead of the server
  refusing new sessions for the life of the process.
- The web UI and `freedas attach` report that the server dropped events and
  refetch, instead of showing a transcript that silently lost a turn.
- The CLI retries an idempotent read after a transient failure. A prompt is
  never retried, so a second run cannot start.
- The control plane applies its schema under a database lock, so two
  instances starting at once no longer race, and a sandbox without a branch
  no longer answers `500`.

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
