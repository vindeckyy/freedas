# Configuration

Freedas reads JSONC config files (comments and trailing commas allowed) from
several layers and merges them. `freedas debug paths` shows every path in
use.

## Precedence

Lowest to highest:

1. Built-in defaults.
2. System config: `/etc/freedas/freedas.json`, then `.jsonc`.
3. Global config: `~/.config/freedas/freedas.json`, then `.jsonc`.
4. Cached organization settings (`<cache>/org-settings.json`, written by `freedas workspace list|use` and `/org`).
5. Project config: `freedas.json`, then `freedas.jsonc`, then the `.freedas/` versions, in the project directory only. `FREEDAS_CONFIG_ANCESTORS=1` additionally walks every ancestor directory to `/` (farthest first, same order); it stays opt-in because a writable parent directory could otherwise plant config.
6. Environment overrides.
7. CLI flags.

`FREEDAS_DISABLE_PROJECT_CONFIG=1` skips step 5. `FREEDAS_CONFIG`
replaces steps 2-5 with one file. In an untrusted project layer,
`trust_project_code` (always), `server`, `sandbox`, `standards`, `skills`,
`providers`, `profiles`, `profile`, `hooks_enabled`, `ignore_rules`, `notify`,
`permission_mode: bypass`, and `{env:}`/`{file:}` under sensitive keys are
ignored until `trust_project_code` is set in a global layer. In particular, a
repository cannot choose an operator-defined profile or disable lifecycle
policy hooks.

Permission rules from an untrusted project layer may narrow the posture
(`ask`, `deny`) but never widen it: a repository cannot turn an ask into an
allow, and it cannot drop the operator's own rules.

Merge rules: objects deep-merge; arrays (such as `instructions`, `skills`,
`plugin`) concatenate; scalars replace; `permission` rules append so the last
match wins.

## Substitution

String values support two substitutions after parsing:

- `{env:VAR}` - replaced by the environment variable; a missing variable is a config error (`missing environment variable VAR`).
- `{file:path}` - reads a UTF-8 file relative to the config file's directory, trimmed. Absolute paths, `..`, and escapes outside the config directory are rejected; the file is capped at 1 MiB.

## Keys

Every top-level key, with its type and default:

| Key | Type | Default | Meaning |
|---|---|---|---|
| `$schema` | string | none | Schema URL; ignored |
| `model` | string | `freedas/auto` | `freedas/auto`, `freedas/auto-cheap`, or `provider/model` |
| `small_model` | string | `freedas/auto-cheap` | Model for titles, compaction, distillation |
| `variant` | string | none | Reasoning variant |
| `permission_mode` | `bypass\|auto\|ask` | `auto` | How asks resolve (see [Permissions](./permissions.md)) |
| `default_agent` | string | `build` | Initial primary agent |
| `subagent_depth` | number | `1` | `task` nesting limit |
| `disabled_providers` | array | `[]` | Providers hidden from the catalog and router |
| `instructions` | array | `[]` | Extra instruction files, globs, or URLs |
| `skills` | array | `[]` | Extra skill directories |
| `permission` | object | built-in rules | `{"rules": [...]}` or per-tool shape `{ "edit": "allow", "bash": { "git push": "ask" } }`; effects `allow`/`ask`/`deny` |
| `memory.enabled` | bool | `true` | Recall + writes |
| `memory.profile` | bool | `true` | Standing profile block |
| `memory.recall.limit` | number | `8` | Max recalled records per turn |
| `memory.distill.enabled` | bool | `true` | Distill records at session end |
| `router.mode` | `auto\|static\|off` | `auto` | `static` routes without learned priors; `off` bypasses the router |
| `router.quality_floor` | number | `0.80` | Base quality floor |
| `router.max_escalations` | number | `2` | Floor raises on consecutive failures |
| `router.learn` | bool | `true` | Blend learned outcomes, allow exploration |
| `router.budget_usd` | number | none | Optional workspace USD spend cap; negative or non-finite values fail config load, and exceeding it exits 4 headless |
| `router.window_5h_tokens` | number | none | Optional rolling 5-hour non-cached token cap (`input + output`) across all sessions; `0` pauses turns, >=80% warns, and exceeding it exits 4 headless |
| `router.weekly_tokens` | number | none | Optional rolling 7-day non-cached token cap (`input + output`) across all sessions; `0` pauses turns, >=80% warns, and exceeding it exits 4 headless |
| `router.window_5h_turns` | number | none | Optional rolling 5-hour turn cap across all sessions; `0` pauses turns, >=80% warns, and exceeding it exits 4 headless |
| `router.weekly_turns` | number | none | Optional rolling 7-day turn cap across all sessions; `0` pauses turns, >=80% warns, and exceeding it exits 4 headless |
| `standards.enabled` | bool | `true` | Run the gate after edit batches |
| `standards.commands` | array | detected | Gate commands; read only from system/global config so a repo cannot inject them |
| `standards.max_attempts` | number | `3` | Gate retry cap |
| `standards.block_on_failure` | bool | `true` | Feed failures back to the agent |
| `standards.review` | bool | `false` | Reserved |
| `sandbox.mode` | `auto\|on\|off` | `auto` | `auto` sandboxes interactive and headless runs when a backend is available |
| `sandbox.policy` | `read-only\|workspace-write\|full-access` | `workspace-write` | Filesystem posture for tool subprocesses |
| `sandbox.writable_roots` | array | `[]` | Extra directories treated as writable roots |
| `sandbox.network` | `deny\|allow` | `deny` | Only exactly `allow` opens the network; anything else errors |
| `snapshots` | bool | `true` | Shadow-git snapshots for undo/redo |
| `trust_project_code` | bool | `false` | Trust project config, agents, skills, commands, plugins, hooks, rules, and MCP |
| `project_doc_max_bytes` | number | `32768` | Byte cap for collected project instruction files (`0` disables) |
| `project_doc_fallback_filenames` | array | `["CLAUDE.md", "CONTEXT.md"]` | Fallback filenames checked after `AGENTS.override.md` and `AGENTS.md` |
| `project_root_markers` | array | `[".git"]` | Markers locating the top of the project instruction walk |
| `tui.no_alt_screen` | bool | `false` | Disable alternate screen for inline scrollback |
| `tui.statusline` | array | built-in defaults | Ordered statusline segments (`session`, `collab`, `mode`, `sandbox`, `relay`, `ctx`, `model`, `agent`, `branch`, `project`, `usage`, `cost`, `quota` with `5h`/`window_5h` aliases; `status_line` alias; `[]` hides) |
| `tui.collaboration_mode` | string | none | Preferred collaboration mode (`default` or `plan`) |
| `tui.notifications` | bool\|array | `true` | Desktop notification filter: `true`, `false`, or event names (`"agent-turn-complete"`, `"approval-requested"`) |
| `tui.notification_method` | `auto\|osc9\|bel\|off` | `auto` | Terminal notification transport (`auto` chooses `osc9` when supported, else `bel`; trimmed and lowercased, invalid values fail config load) |
| `tui.presets` | object | `{}` | Named reusable prompts invoked with `/presets <name>` |
| `mcp` | object | `{}` | MCP server map (see [MCP](./mcp.md)) |
| `mcp_defer_threshold` | number | `8` | Defer MCP schemas behind `tool_search` above this count; `0` disables deferral |
| `model_context_window` | number | none | Positive integer context-window override in tokens (`context_limit` alias) |
| `providers` | object | `{}` | Custom providers: `base_url`, `wire_api` (`chat`/`responses`/`anthropic`/`gemini`), optional `env_key`, `headers`, `models`, `model_context_window` (`context_limit` alias) |
| `profiles` | object | `{}` | Named config objects applied by `--profile`, `FREEDAS_PROFILE`, or trusted config |
| `profile` | string | none | Default profile name (project layers cannot select it unless trusted) |
| `hooks_enabled` | bool | `true` | Enable lifecycle hooks |
| `ignore_rules` | bool | `false` | Ignore user execpolicy `.rules` files in `~/.config/freedas/rules/*.rules` (project `.freedas/rules/*.rules` still apply; ignored in untrusted project config; also toggled per run by `--ignore-rules`) |
| `notify` | array | none | Command run after a completed turn; receives a compact JSON summary argument |
| `vim_mode` | bool | `false` | Start the TUI composer in Vim key mode |
| `plugin` | array | `[]` | Plugin specs (see [Plugins](./plugins.md)) |
| `server.hostname` | string | `127.0.0.1` | `serve` bind address |
| `server.port` | number | `4096` | `serve`/`web` port |
| `websearch.provider` | string | `duckduckgo` | Web search backend |
| `telemetry` | bool | `false` | Unused placeholder; there is no telemetry |
| `workspace` | string | none | Billing workspace slug |
| `theme` | string | none | UI theme |
| `max_steps` | number | `50` | Model steps per turn |
| other keys | any | - | Unknown keys are preserved in config files, warn with typo suggestions (`did you mean '...'?`), and fail config load under `--strict-config` |

`model`/`small_model` validation accepts `freedas/auto`, `freedas/auto-cheap`,
or a string with exactly one `/`. Anything else fails config load with
`invalid model ...: expected provider/model or freedas/auto`.
`meta/muse-spark-1.3-contributor` (retired 2026-12-16) loads as
`meta/muse-spark-1.3`.


## Lifecycle hooks

`hooks.json` in the config directory (and `.freedas/hooks.json` in a trusted
project) registers command hooks for `SessionStart`, `SessionEnd`,
`UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `PermissionRequest`,
`PreCompact`, `PostCompact`, `SubagentStart`, `SubagentStop`, `Stop`, and
`Interrupt`:

```json
{
  "hooks": {
    "PreToolUse": [{
      "matcher": "bash",
      "hooks": [{ "type": "command", "command": "./scripts/check-tool", "timeout": 10 }]
    }]
  }
}
```

The hook receives JSON on stdin. Exit 2 blocks; JSON output may set
`decision`, `hookSpecificOutput.permissionDecision`, `additionalContext`, or
`updatedInput`. Hook commands run with a cleared environment except basic
runtime variables, a 10 second default timeout (capped at 60), and 64 KiB
output caps. Project hooks are loaded but inactive unless the project is
trusted. `freedas hooks list` and `freedas hooks test` inspect them.

## Profiles and custom providers

`profiles` are objects merged after config layers. `--profile`,
`FREEDAS_PROFILE`, or a trusted `profile` key selects one; explicit selection
of an unknown profile is an error. A profile cannot recursively select another
profile.

A custom provider entry makes `provider/model` available when the model is in
the configured `models` array, pinned as active `model`/`small_model`, seen in
session history, or discovered from `/v1/models`:

```jsonc
{
  "model_context_window": 250000, // alias: "context_limit"
  "providers": {
    "local": {
      "base_url": "http://127.0.0.1:11434/v1",
      "wire_api": "chat",
      "env_key": "LOCAL_API_KEY",
      "models": ["qwen2.5-coder:14b"]
    },
    "corp": {
      "base_url": "https://llm.example.com/v1",
      "wire_api": "responses",
      "headers": { "x-team": "platform" },
      "models": ["corp-coder-large"]
    },
    "anthproxy": {
      "base_url": "https://anthropic-proxy.example.com/v1",
      "wire_api": "anthropic",
      "env_key": "ANTHPROXY_API_KEY",
      "model_context_window": 200000,
      "models": ["claude-sonnet-proxy"]
    }
  }
}
```

Remote plain-HTTP endpoints are rejected; HTTPS and loopback HTTP are allowed.
`wire_api` accepts `"chat"` (default; `"chat-completions"` alias), `"responses"`,
`"anthropic"` (`"anthropic-messages"` alias, using `x-api-key` and
`anthropic-version` headers on `/v1/models` and `/v1/messages`), or `"gemini"`.
`model_context_window` (aliased as `context_limit`) sets a positive integer
context window in tokens for custom/discovered models instead of the default
`128000`; a per-provider value overrides the top-level setting. The built-in
`anthropic` provider honors `ANTHROPIC_BASE_URL`, `openai` and
`openai-responses` honor `OPENAI_BASE_URL`, `openai-codex` honors
`OPENAI_CODEX_BASE_URL`, `google` honors `GEMINI_BASE_URL`, and local providers
default to loopback endpoints while honoring `OLLAMA_HOST`, `LMSTUDIO_BASE_URL`
(`LM_STUDIO_BASE_URL`), `VLLM_BASE_URL`, `LLAMA_CPP_BASE_URL`, and
`LITELLM_BASE_URL` (base URL overrides enforce HTTPS or loopback HTTP). OpenAI
Codex models use the Responses API automatically; `openai-responses`,
`openai-codex`, or `FREEDAS_OPENAI_WIRE_API=responses` also use that wire
protocol.

## Instructions

Order:

1. Project instruction walk: finds the nearest ancestor of the working directory containing a marker in `project_root_markers` (default `[".git"]`, or just the working directory if none is found) and walks top-down to the working directory. In each directory it picks the first regular file matching `AGENTS.override.md`, `AGENTS.md`, `CLAUDE.md`, `CONTEXT.md`, or `project_doc_fallback_filenames` (ignoring symlinks outside the project base), capped at `project_doc_max_bytes` total (default `32768`; `0` disables). Loading follows project trust: trusted projects use a trusted fence, undecided projects load fenced as untrusted, and explicitly untrusted projects skip project instruction files.
2. Global instructions: first existing file among `~/.config/freedas/AGENTS.override.md`, `~/.config/freedas/AGENTS.md`, and `~/.claude/CLAUDE.md`.
3. `instructions` entries: files and globs relative to the project root, or `http(s)` URLs fetched through the `webfetch` tool's SSRF guard and size cap.

Missing files are skipped silently.

## Environment overrides

`FREEDAS_MODEL` sets `model` for one run. `FREEDAS_DISABLE_PROJECT_CONFIG=1`
skips the project layer. Path variables relocate directories; see
[CLI reference](./cli.md#environment-variables).

## Example

```jsonc
{
  // Router picks the model per step; pin a cheap model for titles.
  "model": "freedas/auto",
  "small_model": "freedas/auto-cheap",
  "default_agent": "build",
  "permission_mode": "auto",
  "disabled_providers": ["openrouter"],
  "instructions": ["docs/conventions.md", ".cursor/rules/**/*.mdc"],
  "skills": ["./team-skills"],
  "permission": {
    "edit": "allow",
    "bash": { "git push *": "ask", "*": "allow" },
    "read": { "*.env": "ask", "*": "allow" }
  },
  "memory": { "recall": { "limit": 8 } },
  "router": { "learn": true, "max_escalations": 2 },
  "standards": {
    "commands": ["cargo fmt --check", "cargo clippy --workspace --all-targets -- -D warnings", "cargo test --workspace"],
    "max_attempts": 3
  },
  "sandbox": { "mode": "auto", "network": "deny" },
  "mcp": {
    "linear": { "type": "remote", "url": "https://mcp.linear.app/mcp", "oauth": true }
  },
  "plugin": ["./plugins/company-auth.wasm"],
  "server": { "hostname": "127.0.0.1", "port": 4096 },
  "telemetry": false
}
```

## Editing config safely

The `/config` TUI panel edits values inline and writes back to the loaded
file. `freedas workspace use <slug>` writes `workspace` to the global config,
`freedas mcp add|remove <name>` updates config without stripping JSONC
comments, `PATCH /config` (`#/settings`) patches changed keys into the global
config while keeping JSONC comments intact, and `POST /mcp` (`#/mcp`) validates
entries against `McpServerConfig` and patches the project config with JSONC
comment preservation and `0600` permissions. Answering "allow always" on a
permission ask appends a rule. A broken JSONC file or `--strict-config` error
fails `run`, TUI, `debug config`, `debug layers`, and `debug prompt` (exit 1)
with `config: <error>`; read-only `doctor`, `debug`, `debug paths`, and
`debug db` still run so you can inspect the file.
