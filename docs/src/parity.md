# Feature parity

Freedas is free, self-hosted software. "Parity" in this table means a
user-visible capability exists and behaves as documented, with self-hosted
replacements where a hosted service would otherwise be required.

Status source of truth is `ROADMAP.md` at the repository root. "Partial"
below means the documented surface exists with a named limit; "not a target"
means the product deliberately does not implement it.

| Capability | Freedas implementation | Status |
|---|---|---|
| One-command install, no sudo, macOS/Linux/WSL | `install.sh`, `~/.freedas/bin/freedas`, `freedas upgrade`/`uninstall` | Partial: `install.sh` and upgrade path are in; release artifacts (cargo-dist builds, `latest.json` hosting) are not wired up |
| Interactive terminal UI | `freedas-tui` (ratatui/crossterm): cached markdown/diff transcript, `--no-alt-screen` inline viewport, `Shift+Tab` Default/Plan toggle, `!` shell mode, `[Image #N]` chips, `QuestionTool`/`Elicitation`/`[p]` prefix modals, `TrustDirectory` onboarding, shortcuts sheet | Implemented |
| Sessions, resume, fork, rename, delete, export, import | SQLite store, `freedas resume`/`fork`/`apply`/`archive`/`unarchive`/`delete`, `/new`/`/sessions`/`/rename`/`/fork`/`/archive`/`/unarchive`/`/delete`/`/export`/`/move`, `session fork/rename/delete/archive/unarchive`, JSON export/import sanitized by default (`--unsanitized` opts out) | Implemented |
| Undo/redo file edits | Lazy shadow-git snapshots (before a message's first mutation); `/undo`, `/redo` | Implemented |
| Context compaction | Compaction on `small_model` at ~80% context and `/compact`; `compaction` parts, `kind=compaction` usage | Implemented |
| Plan modes | `plan`, `plan-quick` read-only agents; `/plan`, `/deep-plan`, `/quick-plan`; `tui.collaboration_mode`; plan artifact writes under `plans/` | Implemented |
| Permissions | `freedas-permission` engine: allow/ask/deny, globs, `.rules` execpolicy prefix rules, remembered rules, agent rules, shell scanner, catastrophic deny list | Implemented |
| Local OS sandbox | `freedas-sandbox`: macOS `sandbox-exec`, Linux `bwrap`; `auto` enabled for both interactive and headless runs when backend available | Implemented (deprecated `sandbox-exec` noted) |
| Local memory | `freedas-memory`: FTS5 recall, distillation, `memory list/show/forget/export`, sync import | Implemented |
| Memory embeddings | Vector similarity | Not a target yet (FTS5 BM25 scoring only) |
| Agents and subagents | `freedas-agent`: `build`, `plan`, `plan-quick`, `explore`, `general`, custom frontmatter agents, `task` child sessions, merge/disable | Implemented |
| Skills and commands | `freedas-skill`: `SKILL.md` discovery in all documented dirs, `/skill-name`, `$ARGUMENTS`/`$1`..`$9`, `agent`/`model`/`subtask` frontmatter | Implemented |
| Team skill registry | `freedas skill push|pull|list` against `freedas-control` | Implemented |
| MCP | `freedas-mcp` (`rmcp`): stdio + HTTP servers, OAuth (CSRF `state` check, HTTPS checks, IPv6 loopback, `1 MiB` read caps), tools as `mcp_<server>__<tool>`, prompts as `/<server>:<prompt>`, resource tools, elicitation, per-server hash trust, `mcp list/get/add/remove/auth/login/logout/debug` | Implemented |
| Plugins | `freedas-plugin`: WASM (wasmtime, no WASI, fuel/memory bounded), JS/TS (QuickJS), process sidecars (hash trust) | Implemented |
| Import/sync | `freedas-sync`: `AGENTS.override.md`/`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.cursorrules`, `.cursor/rules/`, `.windsurfrules`, `.clinerules`, copilot instructions, `.claude/skills`, `.agents/skills`; markers, hashes, dry-run | Implemented |
| Git worktrees | `--worktree`, `freedas run --worktree`, `freedas pr <n>` | Implemented |
| Headless `run` | `freedas run`: JSONL/text, stdin/file attachments, auto-reject, exit codes, `--attach`, `--worktree` | Implemented |
| Another-harness rule set | `freedas rules`, docs/another-harness.md | Implemented |
| Remote control relay | `freedas relay` daemon + `freedas-relay-server`: outbound WSS, `share`/`unshare`/`status`, dashboard prompt/interrupt/permission | Implemented |
| Cloud sandboxes | `freedas-sandbox-runner` (Docker and Kubernetes Job) + control-plane lifecycle/billing | Implemented |
| GitHub PR reviews | `freedas-review` + control plane: HMAC webhook, install tokens, inline comments, check run, dedupe by head SHA | Implemented |
| Workspaces, wallet, budgets, roles, teams | `freedas-control`: Postgres schema, ledger, budgets, memberships/teams | Implemented |
| SSO and SCIM | OIDC (`/auth/oidc/*`) and SCIM (`/scim/v2/Users`, `/Groups`) | Partial: endpoints exist; not conformance-tested against a live IdP |
| Payments | Manual credits in `wallet_ledger`; invoices generated from the ledger (`/invoices/generate`) | Partial: no card processor integration |
| CLI reference | Full `freedas --help` tree, `login`/`logout`, `features`, `apply`, `exec resume/fork/review`, dynamic shell completions | Implemented |
| Slash commands | Documented TUI commands including `/plan`, `/sandbox`, `/archive`, `/unarchive`, `/delete`, `/recap`, `/btw`, `/goal`, `/diff`, `/search`, `/ps`, `/stop`, `/theme`, `/statusline`, `/presets`, `/warnings`, `/memories`, `/plugins`, `/skills`, `/mention`, `/image`, `/keymap`, `/vim`, `/raw`, `/status`, `/login`, `/logout`, `/hooks`, `/debug-config`, `/model`, `/permissions`, `/config` | Implemented |
| Configuration | JSONC, `{env:}`/`{file:}`, documented precedence, `FREEDAS_DISABLE_PROJECT_CONFIG`, `FREEDAS_CONFIG` | Implemented |
| Security and data | Local-first, no telemetry, redaction, scoped tokens, sandbox egress deny | Implemented |
| Local web UI | `freedas web`: static SPA served by `freedas-server` (diff drawer, archive/unarchive, local slash routing, model+variant pickers, mid-turn steer, question and `[p]` prefix modals, dark/light themes) | Partial: zero-build static app, not the Leptos WASM app; same JSON/SSE routes |
| ACP | `freedas acp` over stdio: initialize, session new/load/prompt/cancel, set_mode/set_model, rooted `fs/*`, OS-sandboxed `terminal/*` | Implemented |
| Stats | `freedas stats` + `/usage`: days, tools, models, project filters | Implemented |
| Benchmark harness | `freedas bench run --suite` with repeat, `--router`, `--model`, `--json` | Implemented; no adapter suites bundled |
| Standards gate | `freedas-standards`: detected or configured commands, fix loop via synthetic messages, `gate.passed`/`gate.failed` | Implemented |
| Self-improvement | Skill learner (`auto-*` skills), router learned-quality stats | Implemented |
| Native Windows | - | Not a target; WSL only |
| OpenAI Responses API adapter | `freedas-provider`: `/v1/responses` and ChatGPT Codex backend (`openai-responses`, `openai-codex`, `*codex*` on `openai`, `FREEDAS_OPENAI_WIRE_API=responses`, custom `wire_api: "responses"`) | Implemented |
| `freedas models update` remote catalog refresh | - | Not yet; catalog ships embedded |

## By area

- **Complete:** session lifecycle, TUI, permissions, sandbox, headless, agents, skills, commands, memory, sync, worktrees, MCP, plugins, server API/SSE, ACP, relay, local reviews, standards gate, OpenAI Responses API provider, control plane core (auth, workspaces, wallet, budgets, teams, invoices, registry, reviews queue, sandboxes lifecycle, relay presence), gateway, review service, sandbox runners.
- **Partial:** install packaging (no release pipeline yet), web UI rendering (static SPA), SSO/SCIM (untested against an IdP), payments (manual credits only).
- **Not a target:** native Windows. **Not yet:** memory embeddings, remote catalog refresh.
