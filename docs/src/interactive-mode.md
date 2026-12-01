# Interactive mode

Run `freedas` in a project directory to start the terminal UI. An optional
argument chooses the project (`freedas path/to/project`) if it is an existing
directory, or prefills the composer as an initial prompt (`freedas "fix bug"`
or `freedas -` from stdin); `fd` does the same when the installer added the
shell function. Pass `--no-alt-screen` (or set `tui.no_alt_screen: true`) to
render inline below existing terminal output instead of entering the alternate
screen, and `-i <path>` to attach images on launch. Inline mode clamps completion
popups inside the viewport, expands dynamically for modals, falls back cleanly
to the alternate screen if cursor-position detection times out, and leaves the
shell cursor below the last viewport row on exit.

## Onboarding and directory trust

On first launch in an undecided repository containing `.freedas/`, MCP server
definitions, or `AGENTS*` instruction files, Freedas opens an explicit directory
trust modal requiring `Enter` to trust or choose untrusted read-only mode
(persisted via `trust_project_code`). Once trust is resolved, if no provider
credentials are active (`!signed_in`), Freedas opens the provider sign-in picker
(`LoginPicker`) where you can sign in immediately or press `Esc` to skip for now.
Any initial positional or piped prompt stays deferred until onboarding modals
finish so masked API key entry never collides with the composer. Resuming or
forking a session recorded in a different working directory opens a
directory-mismatch chooser before loading (`Esc` cancels CLI `resume`/`fork`
cleanly).

## Layout

- **Header**: project, branch, agent, model, tokens, cost.
- **Transcript**: streamed assistant text, reasoning, tool cards, and diffs.
- **Composer**: a multiline input at the bottom (with shell-mode and plan-mode border indicators).
- **Status bar**: session id, collaboration/permission/sandbox mode, key hints.

## Composer

| Key | Action |
|---|---|
| `Enter` | Submit the prompt (or send a live steer message while a run is active) |
| `Shift+Enter`, `Alt+Enter`, `Ctrl+J` | Newline |
| `Up` / `Down` | Move across multiline lines, then cycle prompt history |
| `Ctrl+A` / `Home`, `Ctrl+E` / `End` | Line start / end |
| `Alt+Left` / `Alt+Right`, `Alt+B` / `Alt+F` | Move backward / forward by word |
| `Alt+Backspace`, `Ctrl+W` | Kill previous word |
| `Ctrl+U` | Kill to line start |
| `Ctrl+K` | Kill to end (opens the session picker when the composer is empty and idle) |
| `Ctrl+D` | Delete character forward (exits when composer is empty and no modal is open) |
| `Ctrl+Z` / `Alt+Z` | Undo / redo composer edit |
| `Ctrl+G` | Open `$VISUAL`/`$EDITOR` (shell-split commands supported) |
| `Ctrl+V` / `Alt+V` | Paste image from clipboard as an `[Image #N]` chip |
| `Ctrl+Y` | Copy the last assistant reply to the clipboard (with OSC 52 fallback) |
| `Ctrl+Home` / `Ctrl+End` | Scroll transcript to top / bottom |

`Ctrl+H` acts as Backspace. Pasting 1000+ characters collapses into a
`[Pasted Content N chars]` placeholder that expands on submit; fast paste bursts
suppress accidental `Enter` submission, and pasted or dragged image paths
attach as `[Image #N]` chips. Starting a draft with `!` enters Shell mode
(`!cmd` runs concurrently as a background job).

Type `/` for command and argument completion (`/model`, `/models`, `/variant`, `/theme`,
`/sandbox`, `/sessions`, `/mcp`, `/agent`, `/presets`, `/statusline`, `/warnings`,
`/memories`, `/plugins`, `/skills`, `/permissions`), `@` for ranked fuzzy project-file
completion (up to 10,000 files), and `$` for inline skill completion (expanded
on submit; uppercase `$ENV` variables and numeric `$1` parameters stay literal);
`Up`/`Down`/`Ctrl+N`/`Ctrl+P` moves, `Tab`/`Enter` completes, `Esc` dismisses.

## Run control

- `Esc` interrupts a running turn or clears the composer; pressed twice within 3 seconds (`Esc-Esc`) opens the backtrack prompt/undo choice.
- `Tab` cycles primary agents when idle; while a run is active, `Tab` stages the typed prompt (finalizing large pastes and attached images) in a live queue strip above the composer (`Alt+Up` pops the queued prompt back to edit without overwriting an existing non-empty draft).
- `Shift+Tab` toggles collaboration mode (`Default` <-> `Plan`) while keeping the current agent.
- `Ctrl+C` clears a non-empty composer draft (resetting shell mode, large pastes, and attached images), closes active overlays, or cancels a running turn (also rejects a pending permission ask). With an empty composer and no active overlay it arms quit: press again within 3 seconds to exit.
- `Ctrl+D` exits immediately when the composer is empty and no modal is open.

## Scrolling and overlays

- `PgUp`/`PgDn` and the mouse wheel scroll the transcript and active overlays (`help`, `config`, `diff`, `picker`, `shortcuts`).
- `Ctrl+T` opens the full transcript overlay with scroll `%` in the title (`j`/`k`/`Up`/`Down`/`PgUp`/`PgDn`/`g`/`G`, `]`/`[` or `Ctrl+N`/`Ctrl+P` turn jumps, `/` search, `q`/`Esc`/`Ctrl+T` close).
- `Ctrl+R` / `Ctrl+S` search prompt history with preview; `Ctrl+F` searches the transcript and steps through matches with `Up`/`Down` or `Ctrl+N`/`Ctrl+P` (`Enter` jumps and closes, `Esc` cancels).
- `Alt+R` (or `/raw`) toggles raw selectable view by disabling mouse capture for terminal text selection.
- `?` (when composer is empty) or `F1` (or `/keymap` / `/shortcuts`) opens the responsive shortcuts cheat sheet; `Ctrl+P` in composer mode or `/help` opens command help (`Ctrl+N`/`Ctrl+P` navigate rows inside popups and pickers).

## Pickers

- `Ctrl+K` (or `freedas resume` / `freedas fork` / `/sessions` / `/resume` / `/fork` with no arguments): `Cwd`/`Repo`/`All` scope cycling (`Tab`), active/archived view (`Ctrl+O`/`Ctrl+V`), sort toggle (`Ctrl+S`/`Alt+S`), live transcript preview (`Ctrl+T`), `[Alt+F]`/`[Ctrl+F]` fork, `[F2]`/`[Ctrl+R]`/`[Alt+R]` rename, `[Ctrl+A]`/`[Alt+A]` archive, `[Del]`/`[Ctrl+D]`/`[Alt+D]` delete.
- `Ctrl+L` models (or `/model` / `/models` with no arguments): pick a model; `Tab`/`Shift+Tab` inside the picker cycles reasoning variants.
- `Ctrl+O` agents (or `/agents` with no arguments): switch the primary agent (filters out `subagent`-only entries and marks the active agent).
- `Alt+M` MCP servers (or `/mcps` with no arguments): toggle each server for the session (shows pre-connect status before the first turn, or setup instructions when none are configured).
- `/login` opens an interactive provider/method picker with masked secret input; `/logout` removes stored provider credentials.
- `/config` opens the settings browser: grouped effective-config rows (`permission_mode`, `sandbox.mode`, `variant`, `trust_project_code`, `max_steps`, `notify`), search with `/`, cursor-edited JSONC save at mode `0600`.

## Approval, question, and elicitation dialogs

An `ask` opens a modal over the transcript. `a`/`1` allows once, `A`/`2`
allows always (written into the global config; disabled on unsandboxed bash asks),
`p`/`3` allows a safe suggested command prefix (stored in
`<config>/rules/default.rules`; unavailable when a command carries a danger
warning), `f`/`n`/`Tab` rejects with optional feedback, and `d`/`4`/`Esc`
denies. `Ctrl+C` cancels the whole run and fails the ask. Structured `question`
tool calls open an interactive choice/free-text modal, and MCP server
elicitations open a form or URL approval modal.

## Permission modes

The TUI starts in the mode from `permission_mode` in config (default
`auto`). `/permissions` opens a picker with three modes and saves the choice
to the global config:

- `bypass` - never ask; explicit deny rules still block.
- `auto` - ask only for risky actions.
- `ask` - prompt before every action.

`--auto` forces bypass for the session; `--manual` forces ask. See
[Permissions](./permissions.md).

## Sessions

- `/new` starts a session; `/sessions` or `Ctrl+K` switches, forks, renames, deletes, or exports.
- `/archive` and `/unarchive` hide or restore sessions without deleting history; `/delete` removes a session.
- `Enter` on plain text while a run is active queues a steer message at the next step boundary; `/goal` keeps a persistent session goal; `/recap` summarizes without compaction; `/btw` asks a side question without mutating history.
- `/status` prints session, project, agent, mode, model, policy, usage, and auth status; `/diff` opens the wrapped, colored working-tree diff with scroll `%` (`j`/`k`/`Up`/`Down`/`PgUp`/`PgDn`/`g`/`G`, `]`/`[` hunk/file jumps, `/` search, `q`/`Esc` close); `/copy` copies the last assistant reply by default (`/copy all` copies the full transcript, `/copy code` copies code blocks); `Ctrl+F` searches the transcript; `/ps` and `/stop` manage background shell processes; `/vim` toggles modal editing; `/theme` changes the color theme; `/statusline` inspects or sets footer segments; `/presets` saves or loads reusable prompt presets (`tui.presets`); `/warnings` inspects or clears session warnings; `/memories` lists or forgets memories; `/plugins` lists plugins; `/skills` browses skills (`$`); `/mention` inserts `@`; `/image` attaches or clears images; `/keymap` opens the shortcuts overlay; `/rename` (`/title`) renames the session; `/usage` (`/cost`) prints token and cost usage; `/sandbox` inspects or updates the session sandbox policy; `/models` aliases `/model`; `/plan` switches to the `plan` agent; `/review` runs a cancellable background review and displays its summary.
- `freedas --continue` resumes the most recent session; `freedas --session <id>` (`-S`) resumes a specific one; `--fork` with either creates a forked copy first.
- `/undo` and `/redo` restore files from shadow-git snapshots (supporting consecutive `/undo` calls and keeping transcript and context percentage in sync on `/redo`). The snapshot
  is taken just before the first file-mutating tool call of a message, so
  read-only messages create none. If the project root contains the Freedas
  data directory (for example launching in your home directory) or exceeds
  the size caps, the snapshot is skipped and `/undo` is unavailable for
  that message, though the run itself still proceeds.

## Non-interactive terminals

With no TTY, `freedas` prints
`Interactive UI requires a TTY. Use `freedas run "task"` for headless runs.` to
stderr and exits 2. See [Headless runs](./headless.md).
