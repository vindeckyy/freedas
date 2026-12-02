# Slash commands

Every `/command` available inside a Freedas session. Custom commands, skills,
and MCP prompts register in the same namespace after these; a name that
collides with a built-in never registers. Commands defined under the project
root (`.freedas/commands/`) load only when the project layer is trusted (the
same `trust_project_code` gate as project agents), and `agent`/`model`
frontmatter fields in a project command are validated, not blindly honored.

## Session

- `/new` - Start a new session. Alias: `/clear`.
- `/sessions` - Switch, fork, rename, delete, or export a session. Aliases: `/resume`, `/continue`.
- `/rename` - Rename the current session. Alias: `/title`.
- `/fork` - Fork the current session.
- `/archive` - Archive the current session.
- `/unarchive [id]` - Restore an archived session (defaults to the active session id).
- `/delete [id]` - Delete the current or specified session.
- `/compact [focus]` - Compact the conversation (with optional focus instructions). Alias: `/summarize`.
- `/recap` - Summarize the current session without mutating history.
- `/btw <question>` - Ask an ephemeral side question without mutating history. Alias: `/side`.
- `/goal [text|clear]` - Set, view, or clear the persistent session goal.
- `/undo` / `/redo` - Revert the last message and its file edits, or reapply them.
- `/diff` - Inspect git diff and untracked files.
- `/mention` - Insert an `@` file mention into the composer.
- `/search <query>` - Search the current transcript.
- `/editor` - Compose the next message in `$VISUAL`/`$EDITOR`.
- `/image <path|clear>` - Attach an image path or clear pending image attachments.
- `/move` - Move the session to another project directory.
- `/cd <dir>` - Change the active working directory.
- `/pwd` - Show the active working directory and branch.
- `/worktree [name]` - Create and switch into a new git worktree.
- `/export [markdown|json] [--raw]` - Export the transcript to `~/.local/share/freedas/exports/` (sanitized by default; `--raw` skips redaction).
- `/copy [all|last|code]` - Copy the full transcript, last assistant answer, or last fenced code block to the clipboard.
- `/raw` - Toggle raw selectable view (disables mouse capture; same as `Alt+R`).
- `/presets [list|save <name> <body>|delete <name>|<name>]` - Save, list, delete, or load reusable prompt presets (`tui.presets`). Alias: `/preset`.
- `/timestamps` - Toggle message timestamps.
- `/thinking` - Collapse or expand reasoning parts.
- `/theme [dark|light|high-contrast|mono]` - Switch the TUI color theme.
- `/statusline [items|default|off]` - Inspect or configure footer statusline segments (including `quota`, aliased by `5h` and `window_5h`).
- `/vim` - Toggle Vim modal editing in the composer.
- `/status` - Session id, project, agent, mode, model, policy, usage, rolling quota summary (when configured or active), and auth status.
- `/warnings [clear]` - Inspect or clear retained session warnings and errors.
- `/debug` - Paths, providers, MCP, and the last error.
- `/debug-config` - Show loaded config layers, profile, overrides, sandbox, hooks, and rules.
- `/ps` - List running background shell processes.
- `/stop` - Stop all background shell processes. Alias: `/clean`.
- `/hooks` - List active lifecycle hooks.
- `/memories` - List, filter, or forget saved memories. Alias: `/memory`.
- `/plugins` - List configured and installed plugins. Alias: `/plugin`.
- `/skills` - Browse and insert available skills (`$`). Alias: `/skill`.
- `/keymap` - Show the keyboard shortcuts overlay. Alias: `/shortcuts`.
- `/changelog` - Read the changelog.
- `/help` - Commands, keybindings, version, paths.
- `/config` - Open the settings browser (grouped config rows including router quota caps, search, inline edit).
- `/exit` - Exit Freedas. Aliases: `/quit`, `/q`.

## Model, sandbox, and permissions

- `/model` - Open the model picker (`Tab`/`Shift+Tab` cycles reasoning variants). Alias: `/models`.
- `/variants` - Switch the model variant. Alias: `/variant`.
- `/permissions` - Choose how tool permissions ask: `bypass`, `auto`, or `ask`; the choice is saved to the global config. Alias: `/approvals`.
- `/sandbox [read-only|workspace-write|full-access]` - Inspect or change the session sandbox policy.

## Setup and account

- `/init` - Create or update `AGENTS.md` for this project.
- `/sync` - Import instruction and skill files from other agents. Alias: `/adopt`.
- `/agents` - Switch the active agent. Alias: `/agent`.
- `/mcps` - Toggle MCP servers for this session. Alias: `/mcp`.
- `/login [provider]` - Open the interactive provider/method picker (or sign in to a named provider).
- `/logout [provider|all]` - Remove stored credentials and OAuth tokens for a provider or all providers.
- `/credits` - Show the workspace credit balance.
- `/usage` - Tokens, cost, and rolling 5h/7d quota windows. Aliases: `/cost`, `/quota`.
- `/workspace` - Choose which workspace new requests bill. Alias: `/billing`.
- `/org` - Switch organization. Aliases: `/orgs`, `/switch-org`.
- `/remote` - Share this session for remote control. Alias: `/rc`.
- `/update` - Check for and install an update.

## Review and planning

- `/plan [task]` - Switch to the `plan` agent, optionally sending an inline task.
- `/review` - Review uncommitted changes, a commit, a branch, or a pull request (opens an interactive target picker when invoked without arguments).
- `/standards-review` - Review the current changes for over-engineering; return a delete list.
- `/standards-audit` - Audit the whole repository for over-engineering.
- `/ui-review` - Review the current changes for UI and UX issues.
- `/ui-audit` - Audit the whole repository for UI and UX issues.
- `/code-standards` - Review the current changes against the code standards.
- `/ui-standards` - Review the current changes against the UI standards.
- `/quick-plan` - Draft a plan with `plan-quick` on the cheap tier. Alias: `/plan-quick`.
- `/deep-plan` - Draft a plan with `plan` on the strong tier. Alias: `/plan-deep`.

## Notes

- `/editor` opens `$VISUAL`/`$EDITOR`; an empty buffer aborts.
- `/sessions`, `/agents`, `/model`, `/mcps` accept an argument or open a picker.
- `/credits`, `/usage`, `/org`, `/workspace`, and `/remote` use the control plane and relay when reachable; without them they print the stored state or an error.
- `/mcps <name>` toggles one server without editing config.
- `/sync` lists the detected sources and applies them on Enter; the first session in a workspace offers the import once.
- While a turn is running, `Enter` on plain text queues a steer message for the next step boundary; `/diff`, `/ps`, `/stop`, `/clean`, `/status`, `/usage`, `/cost`, `/quota`, `/pwd`, `/hooks`, `/memories`, `/memory`, `/plugins`, `/plugin`, `/keymap`, `/shortcuts`, `/debug`, `/debug-config`, `/copy`, `/raw`, `/theme`, `/statusline`, `/presets`, `/preset`, `/warnings`, `/vim`, `/goal`, `/search`, `/help`, `/timestamps`, `/thinking`, `/btw`, `/side`, and `/image` still run immediately.

Built-in commands reserve these names in `BUILTIN_COMMANDS`, so custom
definitions or skills with the same name are ignored: `new`, `clear`,
`sessions`, `resume`, `continue`, `rename`, `fork`, `archive`, `unarchive`,
`delete`, `compact`, `summarize`, `recap`, `btw`, `side`, `goal`, `undo`,
`redo`, `diff`, `search`, `editor`, `move`, `cd`, `pwd`, `worktree`, `export`,
`copy`, `timestamps`, `thinking`, `theme`, `vim`, `raw`, `status`, `statusline`,
`presets`, `preset`, `debug`, `debug-config`, `changelog`, `help`, `exit`,
`quit`, `q`, `init`, `sync`, `adopt`, `config`, `agents`, `plan`, `model`,
`models`, `variants`, `permissions`, `approvals`, `sandbox`, `mcps`, `hooks`, `ps`, `stop`, `clean`, `login`,
`logout`, `credits`, `usage`, `workspace`, `billing`, `org`, `orgs`,
`switch-org`, `remote`, `rc`, `update`, `code-standards`, `ui-standards`,
`review`, `standards-review`, `standards-audit`, `ui-review`, `ui-audit`,
`quick-plan`, `plan-quick`, `deep-plan`, `plan-deep`. Additional TUI built-in
aliases and overlays (`/title`, `/mention`, `/image`, `/warnings`, `/memories`,
`/memory`, `/plugins`, `/plugin`, `/skills`, `/skill`, `/keymap`, `/shortcuts`,
`/agent`, `/variant`, `/mcp`, `/cost`, `/quota`) also resolve inside the TUI command
handler before custom commands or skills.
