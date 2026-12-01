mod cmd;
mod codex_cmds;
mod completion;

use std::path::{Path, PathBuf};

use clap::{CommandFactory, Parser, Subcommand};

const ROOT_AFTER_HELP: &str = "\
Examples:
  freedas                          Start the interactive terminal UI
  freedas \"fix the failing test\"   Start the UI with an initial prompt
  freedas run \"summarize git log\"  Run a single task headlessly
  freedas exec --json - < task     Stream JSONL events from stdin
  freedas resume --last            Resume the most recent session
  freedas login                    Configure provider credentials";

#[derive(Parser, Debug, Clone, Default)]
#[command(
    name = "freedas",
    version,
    about = "Freedas - open-source coding agent",
    after_help = ROOT_AFTER_HELP
)]
pub(crate) struct Cli {
    /// Project directory, initial prompt, or `-` to read prompt from stdin
    pub project: Option<String>,
    #[command(subcommand)]
    pub command: Option<Commands>,
    /// Working directory override
    #[arg(long = "cd", short = 'C', global = true, value_name = "DIR")]
    pub cd: Option<String>,
    /// Named configuration profile from freedas.jsonc
    #[arg(
        long,
        short = 'p',
        global = true,
        value_name = "PROFILE",
        value_hint = clap::ValueHint::Other
    )]
    pub profile: Option<String>,
    /// Inline config override as `key=value` (repeatable, dot-separated paths)
    #[arg(
        long = "config",
        visible_alias = "set",
        global = true,
        value_name = "KEY=VALUE",
        value_hint = clap::ValueHint::Other
    )]
    pub config_overrides: Vec<String>,
    /// Sandbox filesystem posture: read-only, workspace-write, or full-access
    #[arg(
        long,
        short = 's',
        global = true,
        value_name = "POLICY",
        value_parser = ["read-only", "workspace-write", "full-access"]
    )]
    pub sandbox: Option<String>,
    /// Extra writable directory for the sandbox (repeatable)
    #[arg(long = "add-dir", global = true, value_name = "DIR")]
    pub add_dir: Vec<String>,
    /// Convenience alias for `--auto --sandbox workspace-write`
    #[arg(long = "full-auto", global = true)]
    pub full_auto: bool,
    /// Disable alternate screen buffer in the TUI (inline viewport)
    #[arg(long = "no-alt-screen", global = true)]
    pub no_alt_screen: bool,
    /// Use a local open-weight model server (Ollama or LM Studio)
    #[arg(long = "oss", global = true)]
    pub oss: bool,
    /// Select local open-weight provider (`ollama` or `lmstudio`)
    #[arg(
        long = "local-provider",
        global = true,
        value_name = "PROVIDER",
        value_parser = ["ollama", "lmstudio", "lm-studio"]
    )]
    pub local_provider: Option<String>,
    /// Fail when config files or overrides contain unknown keys
    #[arg(long = "strict-config", global = true)]
    pub strict_config: bool,
    /// Continue the most recent session in this project
    #[arg(long, short = 'c')]
    pub continue_: bool,
    /// Resume a specific session ID
    #[arg(long, short = 'S', value_name = "ID", value_hint = clap::ValueHint::Other)]
    pub session: Option<String>,
    /// Fork the target session before launching the TUI
    #[arg(long)]
    pub fork: bool,
    /// Run inside a git worktree
    #[arg(long, value_hint = clap::ValueHint::Other)]
    pub worktree: Option<Option<String>>,
    /// Primary agent for the session
    #[arg(long, global = true, value_hint = clap::ValueHint::Other)]
    pub agent: Option<String>,
    /// Pin the model as `provider/model`
    #[arg(long, short = 'm', value_hint = clap::ValueHint::Other)]
    pub model: Option<String>,
    /// Reasoning variant for the model
    #[arg(long, value_hint = clap::ValueHint::Other)]
    pub variant: Option<String>,
    /// Image(s) to attach to the initial prompt (png, jpeg, webp, gif)
    #[arg(
        long = "image",
        short = 'i',
        value_delimiter = ',',
        value_name = "FILE"
    )]
    pub image: Vec<String>,
    /// Approve permission asks automatically (excludes explicit deny rules)
    #[arg(long, conflicts_with = "manual")]
    pub auto: bool,
    /// Disable all permission approvals and OS sandbox isolation
    #[arg(
        long = "dangerously-bypass-approvals-and-sandbox",
        visible_alias = "yolo",
        conflicts_with = "manual"
    )]
    pub dangerously_bypass_approvals_and_sandbox: bool,
    /// Prompt before every permissioned action
    #[arg(long, conflicts_with_all = ["auto", "dangerously_bypass_approvals_and_sandbox", "full_auto"])]
    pub manual: bool,
}

#[derive(clap::Args, Debug, Clone)]
pub(crate) struct ResumeForkArgs {
    /// Session ID or unique title to open (omit to select interactively or use --last)
    #[arg(value_name = "SESSION_ID")]
    pub session_id: Option<String>,
    /// Select the most recent session without opening the picker
    #[arg(long)]
    pub last: bool,
    /// Include sessions across all projects
    #[arg(long)]
    pub all: bool,
    /// Include non-interactive and subagent sessions
    #[arg(long = "include-non-interactive")]
    pub include_non_interactive: bool,
    /// Pin the model as `provider/model`
    #[arg(long, short = 'm', value_hint = clap::ValueHint::Other)]
    pub model: Option<String>,
    /// Reasoning variant for the model
    #[arg(long, value_hint = clap::ValueHint::Other)]
    pub variant: Option<String>,
    /// Image(s) to attach to the initial prompt (png, jpeg, webp, gif)
    #[arg(
        long = "image",
        short = 'i',
        value_delimiter = ',',
        value_name = "FILE"
    )]
    pub image: Vec<String>,
    /// Approve permission asks automatically
    #[arg(long, conflicts_with = "manual")]
    pub auto: bool,
    /// Disable all permission approvals and OS sandbox isolation
    #[arg(
        long = "dangerously-bypass-approvals-and-sandbox",
        visible_alias = "yolo",
        conflicts_with = "manual"
    )]
    pub dangerously_bypass_approvals_and_sandbox: bool,
    /// Prompt before every permissioned action
    #[arg(long, conflicts_with_all = ["auto", "dangerously_bypass_approvals_and_sandbox", "full_auto"])]
    pub manual: bool,
    /// Optional prompt to send after opening (reads stdin when `-`)
    #[arg(value_name = "PROMPT")]
    pub prompt: Option<String>,
}

#[derive(clap::Args, Debug, Clone)]
pub(crate) struct ReviewTargetArgs {
    /// Review staged, unstaged, and untracked changes
    #[arg(long, conflicts_with_all = ["base", "commit"])]
    pub uncommitted: bool,
    /// Review changes against the given base branch
    #[arg(long, value_name = "BRANCH", conflicts_with_all = ["uncommitted", "commit"])]
    pub base: Option<String>,
    /// Review the changes introduced by a commit SHA
    #[arg(long, value_name = "SHA", conflicts_with_all = ["uncommitted", "base"])]
    pub commit: Option<String>,
    /// Optional commit title for context
    #[arg(long, value_name = "TITLE", requires = "commit", value_hint = clap::ValueHint::Other)]
    pub title: Option<String>,
    /// Optional custom review focus instructions (reads stdin when `-`)
    #[arg(value_name = "PROMPT")]
    pub prompt: Option<String>,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum ExecCommands {
    /// Resume a previous session headlessly with a prompt
    Resume {
        /// Session ID to resume (omit when using --last)
        #[arg(value_name = "SESSION_ID")]
        session_id: Option<String>,
        /// Resume the most recent session
        #[arg(long)]
        last: bool,
        /// Search across all projects when selecting --last
        #[arg(long)]
        all: bool,
        /// Include non-interactive and subagent sessions
        #[arg(long = "include-non-interactive")]
        include_non_interactive: bool,
        /// Prompt to send (reads stdin when `-` or piped)
        #[arg(value_name = "PROMPT")]
        prompt: Option<String>,
    },
    /// Fork a previous session and send a prompt headlessly
    Fork {
        /// Session ID to fork (omit when using --last)
        #[arg(value_name = "SESSION_ID")]
        session_id: Option<String>,
        /// Fork the most recent session
        #[arg(long)]
        last: bool,
        /// Search across all projects when selecting --last
        #[arg(long)]
        all: bool,
        /// Include non-interactive and subagent sessions
        #[arg(long = "include-non-interactive")]
        include_non_interactive: bool,
        /// Prompt to send (reads stdin when `-` or piped)
        #[arg(value_name = "PROMPT")]
        prompt: Option<String>,
    },
    /// Run a non-interactive code review
    Review(ReviewTargetArgs),
}

#[derive(clap::Args, Debug, Clone)]
pub(crate) struct RunArgs {
    #[command(subcommand)]
    pub command: Option<ExecCommands>,
    /// Task prompt (reads stdin when omitted or `-`)
    pub task: Option<String>,
    /// Output format (`text` or `json`)
    #[arg(long, global = true, default_value = "text", value_parser = ["json", "text"])]
    pub format: String,
    /// Emit JSON Lines events to stdout (shorthand for `--format json`)
    #[arg(long = "json", alias = "experimental-json", global = true)]
    pub json: bool,
    /// Colorize terminal output (`auto`, `always`, `never`)
    #[arg(long = "color", global = true, default_value = "auto", value_parser = ["auto", "always", "never"])]
    pub color: String,
    /// File(s) to append to the prompt (repeatable)
    #[arg(long, short = 'f', value_name = "FILE")]
    pub file: Vec<String>,
    /// Image(s) to attach to the prompt (png, jpeg, webp, gif)
    #[arg(
        id = "run_image",
        long = "image",
        short = 'i',
        global = true,
        value_delimiter = ',',
        value_name = "IMAGE"
    )]
    pub image: Vec<String>,
    /// Path to a JSON Schema file enforcing the final response shape
    #[arg(long = "output-schema", global = true, value_name = "FILE")]
    pub output_schema: Option<String>,
    /// Write the final assistant message to a file
    #[arg(
        long = "output-last-message",
        short = 'o',
        global = true,
        value_name = "FILE"
    )]
    pub output_last_message: Option<String>,
    /// Run in memory without persisting session files to SQLite
    #[arg(long, global = true)]
    pub ephemeral: bool,
    /// Allow running outside a git repository or trusted directory
    #[arg(long = "skip-git-repo-check", global = true)]
    pub skip_git_repo_check: bool,
    /// Ignore user global config files (auth and DB remain available)
    #[arg(long = "ignore-user-config", global = true)]
    pub ignore_user_config: bool,
    /// Ignore user execpolicy `.rules` files
    #[arg(long = "ignore-rules", global = true)]
    pub ignore_rules: bool,
    /// Attach to a running Freedas server URL instead of running locally
    #[arg(long, value_name = "URL", value_hint = clap::ValueHint::Other)]
    pub attach: Option<String>,
    /// Custom title for the session
    #[arg(long, global = true, value_name = "TITLE", value_hint = clap::ValueHint::Other)]
    pub title: Option<String>,
    /// Run inside a git worktree (optional branch/worktree name)
    #[arg(
        id = "run_worktree",
        long = "worktree",
        global = true,
        value_name = "NAME",
        value_hint = clap::ValueHint::Other
    )]
    pub worktree: Option<Option<String>>,
    /// Continue the most recent session in this project
    #[arg(long, short = 'c')]
    pub continue_: bool,
    /// Resume a specific session ID
    #[arg(long, short = 'S', value_name = "ID", value_hint = clap::ValueHint::Other)]
    pub session: Option<String>,
    /// Fork the target session before running
    #[arg(long)]
    pub fork: bool,
    /// Pin the model as `provider/model`
    #[arg(
        id = "run_model",
        long = "model",
        short = 'm',
        global = true,
        value_name = "MODEL",
        value_hint = clap::ValueHint::Other
    )]
    pub model: Option<String>,
    /// Reasoning variant for the model
    #[arg(
        id = "run_variant",
        long = "variant",
        global = true,
        value_name = "VARIANT",
        value_hint = clap::ValueHint::Other
    )]
    pub variant: Option<String>,
    /// Approve permission asks automatically (excludes explicit deny rules)
    #[arg(
        id = "run_auto",
        long = "auto",
        global = true,
        conflicts_with = "run_manual"
    )]
    pub auto: bool,
    /// Disable all permission approvals and OS sandbox isolation
    #[arg(
        id = "run_dangerously_bypass_approvals_and_sandbox",
        long = "dangerously-bypass-approvals-and-sandbox",
        visible_alias = "yolo",
        global = true,
        conflicts_with = "run_manual"
    )]
    pub dangerously_bypass_approvals_and_sandbox: bool,
    /// Prompt before every permissioned action
    #[arg(
        id = "run_manual",
        long = "manual",
        global = true,
        conflicts_with_all = ["run_auto", "run_dangerously_bypass_approvals_and_sandbox", "full_auto"]
    )]
    pub manual: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum Commands {
    /// Run one task headlessly
    #[command(visible_aliases = ["exec", "e"])]
    Run(Box<RunArgs>),
    /// Run a non-interactive code review against uncommitted changes, a branch, or a commit
    Review {
        #[command(flatten)]
        target: ReviewTargetArgs,
        /// Output format (`text` or `json`)
        #[arg(long, default_value = "text", value_parser = ["json", "text"])]
        format: String,
        /// Emit JSON Lines events to stdout (shorthand for `--format json`)
        #[arg(long = "json", alias = "experimental-json")]
        json: bool,
        /// Colorize terminal output (`auto`, `always`, `never`)
        #[arg(long = "color", default_value = "auto", value_parser = ["auto", "always", "never"])]
        color: String,
        /// Write the final review output to a file
        #[arg(long = "output-last-message", short = 'o', value_name = "FILE")]
        output_last_message: Option<String>,
        /// Run in memory without persisting session files to SQLite
        #[arg(long)]
        ephemeral: bool,
        /// Pin the model as `provider/model`
        #[arg(long, short = 'm', value_name = "MODEL", value_hint = clap::ValueHint::Other)]
        model: Option<String>,
        /// Reasoning variant for the model
        #[arg(long, value_name = "VARIANT", value_hint = clap::ValueHint::Other)]
        variant: Option<String>,
        /// Approve permission asks automatically (excludes explicit deny rules)
        #[arg(long, conflicts_with = "manual")]
        auto: bool,
        /// Disable all permission approvals and OS sandbox isolation
        #[arg(
            long = "dangerously-bypass-approvals-and-sandbox",
            visible_alias = "yolo",
            conflicts_with = "manual"
        )]
        dangerously_bypass_approvals_and_sandbox: bool,
        /// Prompt before every permissioned action
        #[arg(long, conflicts_with_all = ["auto", "dangerously_bypass_approvals_and_sandbox", "full_auto"])]
        manual: bool,
    },
    /// Resume a previous interactive session
    Resume(ResumeForkArgs),
    /// Fork a previous session and open it interactively
    Fork(ResumeForkArgs),
    /// Apply the latest diff from a session to the working tree
    #[command(visible_alias = "a")]
    Apply {
        /// Session ID (defaults to the most recent session with changes)
        session_id: Option<String>,
        /// Check whether the diff applies cleanly without modifying files
        #[arg(long)]
        check: bool,
        /// Allow 3-way merge when applying conflicting hunks
        #[arg(long = "3way")]
        three_way: bool,
    },
    /// Authenticate with a provider or check login status
    Login {
        /// Provider ID (e.g. openai, anthropic, google, openai-codex, freedas)
        provider: Option<String>,
        /// Read API key from stdin when piped, or prompt masked on a TTY
        #[arg(long = "with-api-key")]
        with_api_key: bool,
        /// Use OAuth device-code authorization flow when supported
        #[arg(long = "device-auth")]
        device_auth: bool,
        #[command(subcommand)]
        action: Option<LoginCommands>,
    },
    /// Remove stored provider credentials
    Logout {
        /// Provider ID to log out of (omit to clear all stored provider credentials)
        provider: Option<String>,
    },
    /// Inspect or toggle configuration feature flags
    Features {
        #[command(subcommand)]
        command: FeaturesCommands,
    },
    /// Archive a saved session by ID
    Archive { id: String },
    /// Unarchive a saved session by ID
    Unarchive { id: String },
    /// Delete a saved session by ID
    Delete {
        id: String,
        /// Skip interactive confirmation
        #[arg(long, short = 'y', alias = "force")]
        yes: bool,
    },
    /// Diagnose local installation, config, credentials, sandbox, and storage health
    Doctor {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        summary: bool,
    },
    /// Run a command inside Freedas's OS sandbox
    Sandbox {
        /// Sandbox posture: read-only, workspace-write, or full-access
        #[arg(long, value_parser = ["read-only", "workspace-write", "full-access"])]
        mode: Option<String>,
        /// Network posture: deny or allow
        #[arg(long)]
        network: Option<String>,
        /// Print the generated sandbox policy instead of executing
        #[arg(long = "print-profile")]
        print_profile: bool,
        /// Command to run inside the sandbox (after `--`)
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
    /// Generate shell completion scripts (bash, zsh, fish, powershell, elvish)
    Completion {
        /// Target shell (`bash`, `zsh`, `fish`, `powershell`, or `elvish`)
        #[arg(default_value = "bash")]
        shell: String,
        /// Binary name(s) to register completions for (defaults to `freedas`)
        #[arg(long = "bin-name", value_name = "NAME", value_delimiter = ',')]
        bin_name: Vec<String>,
    },
    /// Inspect or test lifecycle hooks (`hooks.json`)
    Hooks {
        #[arg(default_value = "list")]
        action: String,
        event: Option<String>,
        #[arg(long)]
        target: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Evaluate prefix execution policy rules (`.rules`)
    Execpolicy {
        #[command(subcommand)]
        command: ExecpolicyCommands,
    },
    /// Stream live events from a running server
    Attach {
        /// Server base URL (for example `http://127.0.0.1:4096`)
        url: String,
        /// Continue the most recent root session on the server
        #[arg(long, short = 'c')]
        continue_: bool,
        /// Filter events to a specific session ID on the server
        #[arg(long, short = 'S', value_name = "ID", value_hint = clap::ValueHint::Other)]
        session: Option<String>,
    },
    /// Check out a pull request and start
    Pr { number: u64 },
    /// Session management
    Session {
        #[command(subcommand)]
        command: SessionCommands,
    },
    /// Export a session as JSON
    Export {
        id: Option<String>,
        /// Disable secret/home-path redaction (raw backup; default sanitizes)
        #[arg(long)]
        unsanitized: bool,
        #[arg(long)]
        output: Option<String>,
    },
    /// Import a session JSON file
    Import { file: String },
    /// Token and cost statistics
    Stats {
        /// Filter to usage within the last N days
        #[arg(long)]
        days: Option<i64>,
        /// List tool call counts and cumulative duration
        #[arg(long)]
        tools: bool,
        /// Group by recorded model with 6-decimal cost
        #[arg(long)]
        models: bool,
        /// Filter to one project path or directory
        #[arg(long)]
        project: Option<String>,
        /// Show rolling 5h and 7d quota windows and configured caps
        #[arg(long)]
        quota: bool,
        /// Emit machine-readable JSON output
        #[arg(long)]
        json: bool,
    },
    /// Preview or apply import of instruction/skill files
    Sync {
        #[arg(default_value = "")]
        action: String,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        dir: Option<String>,
        #[arg(long)]
        memory: Option<String>,
        /// Store imported memories globally (user scope) instead of the current project.
        #[arg(long)]
        global: bool,
    },
    /// Agent management
    Agent {
        #[command(subcommand)]
        command: AgentCommands,
    },
    /// Skill registry
    Skill {
        #[command(subcommand)]
        command: SkillCommands,
    },
    /// MCP server management
    Mcp {
        #[command(subcommand)]
        command: McpCommands,
    },
    /// Plugins
    Plugin {
        module: Option<String>,
        #[arg(long)]
        global: bool,
        #[command(subcommand)]
        command: Option<PluginCommands>,
    },
    /// List models
    Models {
        #[arg(long)]
        json: bool,
    },
    /// Provider credentials
    Providers {
        #[command(subcommand)]
        command: ProvidersCommands,
    },
    /// Workspace selection
    Workspace {
        #[command(subcommand)]
        command: WorkspaceCommands,
    },
    /// Start the local web interface
    Web {
        #[arg(long)]
        port: Option<u16>,
    },
    /// Start the headless server
    Serve {
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        hostname: Option<String>,
        #[arg(long)]
        cors: Vec<String>,
        /// Bind a non-loopback address. Requires FREEDAS_SERVER_TOKEN.
        #[arg(long)]
        allow_remote: bool,
    },
    /// Agent Client Protocol server over stdio
    Acp,
    /// Remote control relay
    Relay {
        #[command(subcommand)]
        command: RelayCommands,
    },
    /// Router diagnostics
    Router {
        #[command(subcommand)]
        command: RouterCommands,
    },
    /// Memory management
    Memory {
        #[command(subcommand)]
        command: MemoryCommands,
    },
    /// Print instructions for external coding agents invoking freedas
    Rules,
    /// Benchmark harness
    Bench {
        #[command(subcommand)]
        command: BenchCommands,
    },
    /// Print data/config/state paths, config layers, or prompt preview
    Debug {
        #[arg(value_name = "WHAT", value_parser = ["paths", "config", "prompt", "layers", "db"])]
        what: Option<String>,
        /// Optional prompt text for `debug prompt`
        prompt: Option<String>,
    },
    /// Upgrade to the latest version
    Upgrade { version: Option<String> },
    /// Uninstall
    Uninstall {
        #[arg(long)]
        keep_config: bool,
        #[arg(long)]
        keep_data: bool,
        /// Delete without the interactive confirmation.
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum LoginCommands {
    /// Show current authentication status
    Status,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum FeaturesCommands {
    /// List known feature toggles and their effective state
    List {
        #[arg(long)]
        json: bool,
    },
    /// Enable a feature toggle in config
    Enable {
        feature: String,
        /// Update project config instead of global user config
        #[arg(long)]
        project: bool,
    },
    /// Disable a feature toggle in config
    Disable {
        feature: String,
        /// Update project config instead of global user config
        #[arg(long)]
        project: bool,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum ExecpolicyCommands {
    /// Check how loaded `.rules` evaluate a command
    Check {
        /// Additional `.rules` file(s) to evaluate (repeatable; skips default project/user rules if supplied)
        #[arg(long = "rules", short = 'r', value_name = "PATH")]
        rules: Vec<String>,
        #[arg(long, alias = "pretty")]
        json: bool,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum SessionCommands {
    /// List saved sessions for the current project
    List {
        /// Include archived sessions
        #[arg(long)]
        all: bool,
        /// Show only archived sessions
        #[arg(long)]
        archived: bool,
        /// Emit sessions as JSON
        #[arg(long)]
        json: bool,
    },
    /// Permanently delete a session by ID
    Delete {
        /// Session ID to delete
        id: String,
    },
    /// Archive a session by ID
    Archive {
        /// Session ID to archive
        id: String,
    },
    /// Unarchive a session by ID
    Unarchive {
        /// Session ID to unarchive
        id: String,
    },
    /// Fork an existing session into a new session
    Fork {
        /// Session ID to fork
        id: String,
        /// Optional message ID to fork at
        #[arg(long)]
        at: Option<String>,
    },
    /// Rename a session's title
    Rename {
        /// Session ID to rename
        id: String,
        /// New session title
        title: String,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum AgentCommands {
    Create {
        #[arg(long)]
        global: bool,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long, value_parser = ["primary", "subagent", "all"])]
        mode: Option<String>,
        #[arg(long, value_hint = clap::ValueHint::Other)]
        model: Option<String>,
        /// Extra rule as `action:resource=effect` (repeatable).
        #[arg(long)]
        permission: Vec<String>,
    },
    List,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum SkillCommands {
    List {
        #[arg(long)]
        local: bool,
        #[arg(long)]
        auto: bool,
    },
    Push {
        name: String,
        #[arg(long)]
        dir: Option<String>,
    },
    Pull {
        name: String,
        #[arg(long)]
        global: bool,
        #[arg(long)]
        force: bool,
    },
    Forget {
        id: String,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum PluginCommands {
    List,
    Remove { name: String },
    Update { name: Option<String> },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum McpCommands {
    /// List configured MCP servers
    List {
        #[arg(long)]
        json: bool,
    },
    /// Show details for one configured MCP server
    Get {
        name: String,
        #[arg(long)]
        json: bool,
    },
    /// Add an MCP server entry to config
    Add {
        name: String,
        #[arg(long)]
        url: Option<String>,
        /// Environment variables for stdio servers (`KEY=VAL`, repeatable)
        #[arg(long = "env", value_name = "KEY=VAL")]
        env: Vec<String>,
        /// Env var holding a bearer token for HTTP servers
        #[arg(long = "bearer-token-env-var", value_name = "ENV_VAR")]
        bearer_token_env_var: Option<String>,
        /// Write to user global config instead of project config
        #[arg(long)]
        global: bool,
        /// Local server command: everything after `--`.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
    /// Remove an MCP server entry from config
    Remove {
        name: String,
        /// Remove from user global config instead of project config
        #[arg(long)]
        global: bool,
    },
    /// Authenticate with an MCP server
    #[command(visible_alias = "login")]
    Auth {
        name: String,
        #[arg(long = "oauth-client-id", value_name = "CLIENT_ID")]
        oauth_client_id: Option<String>,
        #[arg(long = "oauth-client-secret", value_name = "CLIENT_SECRET")]
        oauth_client_secret: Option<String>,
        #[arg(long = "scopes", value_delimiter = ',', value_name = "SCOPE,SCOPE")]
        scopes: Vec<String>,
        #[arg(long = "no-browser")]
        no_browser: bool,
        #[arg(long = "device-auth")]
        device_auth: bool,
    },
    /// Remove stored credentials for an MCP server
    Logout { name: String },
    /// Connect to an MCP server and list its tools and prompts
    Debug { name: String },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum ProvidersCommands {
    Login {
        provider: Option<String>,
        /// Read API key from stdin when piped, or prompt masked on a TTY
        #[arg(long = "with-api-key")]
        with_api_key: bool,
        /// Use OAuth device-code authorization flow when supported
        #[arg(long = "device-auth")]
        device_auth: bool,
    },
    List {
        #[arg(long)]
        json: bool,
    },
    Logout {
        provider: Option<String>,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum WorkspaceCommands {
    List,
    Use { slug: String },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum RelayCommands {
    Start {
        #[arg(long)]
        foreground: bool,
    },
    Stop,
    Share {
        id: String,
    },
    Unshare {
        id: String,
    },
    Status,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum RouterCommands {
    Explain {
        #[arg(long)]
        last: bool,
    },
    Stats,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum MemoryCommands {
    List {
        /// Include every project's memories, not just this project's.
        #[arg(long)]
        global: bool,
    },
    Show {
        id: String,
        #[arg(long)]
        global: bool,
    },
    Forget {
        id: String,
        #[arg(long)]
        global: bool,
    },
    Export,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum BenchCommands {
    Run {
        #[arg(long)]
        suite: String,
        #[arg(long)]
        repeat: Option<u32>,
        #[arg(long, value_parser = ["static", "learned", "off"])]
        router: Option<String>,
        #[arg(long, value_hint = clap::ValueHint::Other)]
        model: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

/// Resolve the project directory and optional TUI initial prompt argument
/// without passing non-directory prompt text to `find_project_root` or SQLite.
pub(crate) fn resolve_project_and_prompt(
    cli: &Cli,
) -> Result<(PathBuf, Option<String>), (i32, String)> {
    if let Some(cd_dir) = &cli.cd {
        if !Path::new(cd_dir).is_dir() {
            return Err((
                2,
                format!("--cd path is not an existing directory: {cd_dir}"),
            ));
        }
        let project_root = freedas_core::paths::find_project_root(Path::new(cd_dir));
        let prompt = if cli.command.is_none() {
            cli.project.clone().filter(|p| !p.trim().is_empty())
        } else {
            None
        };
        return Ok((project_root, prompt));
    }

    if let Some(arg) = &cli.project {
        if cli.command.is_none() {
            if arg != "-" && Path::new(arg).is_dir() {
                let project_root = freedas_core::paths::find_project_root(Path::new(arg));
                return Ok((project_root, None));
            }
            let project_root = freedas_core::paths::find_project_root(Path::new("."));
            let prompt = if arg.trim().is_empty() {
                None
            } else {
                Some(arg.clone())
            };
            return Ok((project_root, prompt));
        }
        if !Path::new(arg).is_dir() {
            return Err((
                2,
                format!("project path is not an existing directory: {arg}"),
            ));
        }
        return Ok((freedas_core::paths::find_project_root(Path::new(arg)), None));
    }

    Ok((freedas_core::paths::find_project_root(Path::new(".")), None))
}

const STATIC_VERSION: &str = concat!("freedas ", env!("CARGO_PKG_VERSION"), "\n");

const STATIC_COMPLETION_BASH_GZ: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/freedas.bash.gz"));
const STATIC_COMPLETION_ZSH_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/freedas.zsh.gz"));
const STATIC_COMPLETION_FISH_GZ: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/freedas.fish.gz"));
const STATIC_COMPLETION_POWERSHELL_GZ: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/freedas.ps1.gz"));
const STATIC_COMPLETION_ELVISH_GZ: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/freedas.elv.gz"));

const STATIC_ROOT_HELP_SHORT: &str = "\
Freedas - open-source coding agent

Usage: freedas [OPTIONS] [PROJECT] [COMMAND]

Commands:
  run         Run one task headlessly [aliases: exec, e]
  review      Run a non-interactive code review against uncommitted changes, a branch, or a commit
  resume      Resume a previous interactive session
  fork        Fork a previous session and open it interactively
  apply       Apply the latest diff from a session to the working tree [alias: a]
  login       Authenticate with a provider or check login status
  logout      Remove stored provider credentials
  features    Inspect or toggle configuration feature flags
  archive     Archive a saved session by ID
  unarchive   Unarchive a saved session by ID
  delete      Delete a saved session by ID
  doctor      Diagnose local installation, config, credentials, sandbox, and storage health
  sandbox     Run a command inside Freedas's OS sandbox
  completion  Generate shell completion scripts (bash, zsh, fish, powershell, elvish)
  hooks       Inspect or test lifecycle hooks (`hooks.json`)
  execpolicy  Evaluate prefix execution policy rules (`.rules`)
  attach      Stream live events from a running server
  pr          Check out a pull request and start
  session     Session management
  export      Export a session as JSON
  import      Import a session JSON file
  stats       Token and cost statistics
  sync        Preview or apply import of instruction/skill files
  agent       Agent management
  skill       Skill registry
  mcp         MCP server management
  plugin      Plugins
  models      List models
  providers   Provider credentials
  workspace   Workspace selection
  web         Start the local web interface
  serve       Start the headless server
  acp         Agent Client Protocol server over stdio
  relay       Remote control relay
  router      Router diagnostics
  memory      Memory management
  rules       Print instructions for external coding agents invoking freedas
  bench       Benchmark harness
  debug       Print data/config/state paths, config layers, or prompt preview
  upgrade     Upgrade to the latest version
  uninstall   Uninstall
  help        Print this message or the help of the given subcommand(s)

Arguments:
  [PROJECT]  Project directory, initial prompt, or `-` to read prompt from stdin

Options:
  -C, --cd <DIR>
          Working directory override
  -p, --profile <PROFILE>
          Named configuration profile from freedas.jsonc
      --config <KEY=VALUE>
          Inline config override as `key=value` (repeatable, dot-separated paths) [alias: --set]
  -s, --sandbox <POLICY>
          Sandbox filesystem posture: read-only, workspace-write, or full-access [possible values: read-only, workspace-write, full-access]
      --add-dir <DIR>
          Extra writable directory for the sandbox (repeatable)
      --full-auto
          Convenience alias for `--auto --sandbox workspace-write`
      --no-alt-screen
          Disable alternate screen buffer in the TUI (inline viewport)
      --oss
          Use a local open-weight model server (Ollama or LM Studio)
      --local-provider <PROVIDER>
          Select local open-weight provider (`ollama` or `lmstudio`) [possible values: ollama, lmstudio, lm-studio]
      --strict-config
          Fail when config files or overrides contain unknown keys
  -c, --continue
          Continue the most recent session in this project
  -S, --session <ID>
          Resume a specific session ID
      --fork
          Fork the target session before launching the TUI
      --worktree [<WORKTREE>]
          Run inside a git worktree
      --agent <AGENT>
          Primary agent for the session
  -m, --model <MODEL>
          Pin the model as `provider/model`
      --variant <VARIANT>
          Reasoning variant for the model
  -i, --image <FILE>
          Image(s) to attach to the initial prompt (png, jpeg, webp, gif)
      --auto
          Approve permission asks automatically (excludes explicit deny rules)
      --dangerously-bypass-approvals-and-sandbox
          Disable all permission approvals and OS sandbox isolation [alias: --yolo]
      --manual
          Prompt before every permissioned action
  -h, --help
          Print help
  -V, --version
          Print version

Examples:
  freedas                          Start the interactive terminal UI
  freedas \"fix the failing test\"   Start the UI with an initial prompt
  freedas run \"summarize git log\"  Run a single task headlessly
  freedas exec --json - < task     Stream JSONL events from stdin
  freedas resume --last            Resume the most recent session
  freedas login                    Configure provider credentials
";

const STATIC_ROOT_HELP_LONG: &str = "\
Freedas - open-source coding agent

Usage: freedas [OPTIONS] [PROJECT] [COMMAND]

Commands:
  run         Run one task headlessly [aliases: exec, e]
  review      Run a non-interactive code review against uncommitted changes, a branch, or a commit
  resume      Resume a previous interactive session
  fork        Fork a previous session and open it interactively
  apply       Apply the latest diff from a session to the working tree [alias: a]
  login       Authenticate with a provider or check login status
  logout      Remove stored provider credentials
  features    Inspect or toggle configuration feature flags
  archive     Archive a saved session by ID
  unarchive   Unarchive a saved session by ID
  delete      Delete a saved session by ID
  doctor      Diagnose local installation, config, credentials, sandbox, and storage health
  sandbox     Run a command inside Freedas's OS sandbox
  completion  Generate shell completion scripts (bash, zsh, fish, powershell, elvish)
  hooks       Inspect or test lifecycle hooks (`hooks.json`)
  execpolicy  Evaluate prefix execution policy rules (`.rules`)
  attach      Stream live events from a running server
  pr          Check out a pull request and start
  session     Session management
  export      Export a session as JSON
  import      Import a session JSON file
  stats       Token and cost statistics
  sync        Preview or apply import of instruction/skill files
  agent       Agent management
  skill       Skill registry
  mcp         MCP server management
  plugin      Plugins
  models      List models
  providers   Provider credentials
  workspace   Workspace selection
  web         Start the local web interface
  serve       Start the headless server
  acp         Agent Client Protocol server over stdio
  relay       Remote control relay
  router      Router diagnostics
  memory      Memory management
  rules       Print instructions for external coding agents invoking freedas
  bench       Benchmark harness
  debug       Print data/config/state paths, config layers, or prompt preview
  upgrade     Upgrade to the latest version
  uninstall   Uninstall
  help        Print this message or the help of the given subcommand(s)

Arguments:
  [PROJECT]
          Project directory, initial prompt, or `-` to read prompt from stdin

Options:
  -C, --cd <DIR>
          Working directory override

  -p, --profile <PROFILE>
          Named configuration profile from freedas.jsonc

      --config <KEY=VALUE>
          Inline config override as `key=value` (repeatable, dot-separated paths)\n          \n          [alias: --set]

  -s, --sandbox <POLICY>
          Sandbox filesystem posture: read-only, workspace-write, or full-access\n          \n          [possible values: read-only, workspace-write, full-access]

      --add-dir <DIR>
          Extra writable directory for the sandbox (repeatable)

      --full-auto
          Convenience alias for `--auto --sandbox workspace-write`

      --no-alt-screen
          Disable alternate screen buffer in the TUI (inline viewport)

      --oss
          Use a local open-weight model server (Ollama or LM Studio)

      --local-provider <PROVIDER>
          Select local open-weight provider (`ollama` or `lmstudio`)\n          \n          [possible values: ollama, lmstudio, lm-studio]

      --strict-config
          Fail when config files or overrides contain unknown keys

  -c, --continue
          Continue the most recent session in this project

  -S, --session <ID>
          Resume a specific session ID

      --fork
          Fork the target session before launching the TUI

      --worktree [<WORKTREE>]
          Run inside a git worktree

      --agent <AGENT>
          Primary agent for the session

  -m, --model <MODEL>
          Pin the model as `provider/model`

      --variant <VARIANT>
          Reasoning variant for the model

  -i, --image <FILE>
          Image(s) to attach to the initial prompt (png, jpeg, webp, gif)

      --auto
          Approve permission asks automatically (excludes explicit deny rules)

      --dangerously-bypass-approvals-and-sandbox
          Disable all permission approvals and OS sandbox isolation\n          \n          [alias: --yolo]

      --manual
          Prompt before every permissioned action

  -h, --help
          Print help

  -V, --version
          Print version

Examples:
  freedas                          Start the interactive terminal UI
  freedas \"fix the failing test\"   Start the UI with an initial prompt
  freedas run \"summarize git log\"  Run a single task headlessly
  freedas exec --json - < task     Stream JSONL events from stdin
  freedas resume --last            Resume the most recent session
  freedas login                    Configure provider credentials
";

const ROOT_SUBCOMMANDS: &[&str] = &[
    "run",
    "exec",
    "e",
    "review",
    "resume",
    "fork",
    "apply",
    "a",
    "login",
    "logout",
    "features",
    "archive",
    "unarchive",
    "delete",
    "doctor",
    "sandbox",
    "completion",
    "hooks",
    "execpolicy",
    "attach",
    "pr",
    "session",
    "export",
    "import",
    "stats",
    "sync",
    "agent",
    "skill",
    "mcp",
    "plugin",
    "models",
    "providers",
    "workspace",
    "web",
    "serve",
    "acp",
    "relay",
    "router",
    "memory",
    "rules",
    "bench",
    "debug",
    "upgrade",
    "uninstall",
    "help",
];

enum FastPath {
    Print(&'static str),
    PrintGz(&'static [u8]),
    Cli(Box<Cli>),
    Fallback,
}

pub(crate) fn write_static_completion(gz: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let stdout = std::io::stdout();
    let mut writer = std::io::BufWriter::new(stdout.lock());
    let mut decoder = flate2::read::GzDecoder::new(gz);
    std::io::copy(&mut decoder, &mut writer)?;
    writer.flush()
}

#[cfg(test)]
fn decompress_static_completion(gz: &[u8]) -> String {
    use std::io::Read;
    let mut decoder = flate2::read::GzDecoder::new(gz);
    let mut out = String::new();
    decoder
        .read_to_string(&mut out)
        .expect("embedded completion .gz is valid gzipped UTF-8");
    out
}

pub(crate) fn static_completion_gz_for(shell: &str) -> Option<&'static [u8]> {
    match completion::ShellKind::parse(shell).ok()? {
        completion::ShellKind::Bash => Some(STATIC_COMPLETION_BASH_GZ),
        completion::ShellKind::Zsh => Some(STATIC_COMPLETION_ZSH_GZ),
        completion::ShellKind::Fish => Some(STATIC_COMPLETION_FISH_GZ),
        completion::ShellKind::PowerShell => Some(STATIC_COMPLETION_POWERSHELL_GZ),
        completion::ShellKind::Elvish => Some(STATIC_COMPLETION_ELVISH_GZ),
    }
}

#[cfg(test)]
pub(crate) fn static_completion_for(shell: &str) -> Option<String> {
    static_completion_gz_for(shell).map(decompress_static_completion)
}

fn try_fast_path(mut args: impl Iterator<Item = std::ffi::OsString>) -> FastPath {
    let _prog = args.next();
    let Some(arg1) = args.next() else {
        return FastPath::Cli(Box::default());
    };
    let Some(s) = arg1.to_str() else {
        return FastPath::Fallback;
    };
    if s == "completion" {
        let Some(arg2) = args.next() else {
            return FastPath::PrintGz(STATIC_COMPLETION_BASH_GZ);
        };
        if args.next().is_some() {
            return FastPath::Fallback;
        }
        return match arg2.to_str().and_then(static_completion_gz_for) {
            Some(gz) => FastPath::PrintGz(gz),
            None => FastPath::Fallback,
        };
    }
    if args.next().is_some() {
        return FastPath::Fallback;
    }
    match s {
        "--version" | "-V" => FastPath::Print(STATIC_VERSION),
        "-h" | "help" => FastPath::Print(STATIC_ROOT_HELP_SHORT),
        "--help" => FastPath::Print(STATIC_ROOT_HELP_LONG),
        "-" => FastPath::Cli(Box::new(Cli {
            project: Some("-".to_string()),
            ..Cli::default()
        })),
        _ if s.starts_with('-') || ROOT_SUBCOMMANDS.contains(&s) => FastPath::Fallback,
        _ => FastPath::Cli(Box::new(Cli {
            project: Some(s.to_string()),
            ..Cli::default()
        })),
    }
}

const CONFLICT_GLOBAL_ARGS: &[(&str, &str)] = &[
    ("cd", "--cd"),
    ("profile", "--profile"),
    ("sandbox", "--sandbox"),
    ("agent", "--agent"),
];

#[derive(Debug)]
pub(crate) enum CliParseError {
    Clap(clap::Error),
    Conflict { message: String, json: bool },
}

impl CliParseError {
    fn exit(&self) -> ! {
        match self {
            Self::Clap(err) => err.exit(),
            Self::Conflict { message, json } => {
                if *json {
                    println!(
                        "{}",
                        serde_json::json!({
                            "type": "session.error",
                            "sessionID": "",
                            "error": message,
                        })
                    );
                }
                eprintln!("{message}");
                std::process::exit(2);
            }
        }
    }
}

fn conflict_flag_index(long: Option<&str>, short: Option<char>) -> Option<usize> {
    match (long, short) {
        (Some("cd"), _) | (_, Some('C')) => Some(0),
        (Some("profile"), _) | (_, Some('p')) => Some(1),
        (Some("sandbox"), _) | (_, Some('s')) => Some(2),
        (Some("agent"), _) => Some(3),
        _ => None,
    }
}

fn find_option_arg<'a>(
    cmd_stack: &[&'a clap::Command],
    long: Option<&str>,
    short: Option<char>,
) -> Option<&'a clap::Arg> {
    for (idx, cmd) in cmd_stack.iter().rev().enumerate() {
        for arg in cmd.get_arguments() {
            if idx > 0 && !arg.is_global_set() {
                continue;
            }
            if let Some(name) = long
                && arg.get_long() == Some(name)
            {
                return Some(arg);
            }
            if let Some(ch) = short
                && arg.get_short() == Some(ch)
            {
                return Some(arg);
            }
        }
    }
    None
}

fn record_conflict_flag<'a>(
    seen: &mut [Option<(usize, &'a std::ffi::OsStr)>; 4],
    idx: usize,
    scope: usize,
    val: &'a std::ffi::OsStr,
    json: bool,
) -> Result<(), CliParseError> {
    if let Some((prev_scope, prev_val)) = &seen[idx]
        && *prev_scope != scope
        && *prev_val != val
    {
        let label = CONFLICT_GLOBAL_ARGS[idx].1;
        return Err(CliParseError::Conflict {
            message: format!(
                "conflicting {label} values before and after subcommand: `{}` vs `{}`",
                prev_val.to_string_lossy(),
                val.to_string_lossy()
            ),
            json,
        });
    }
    seen[idx] = Some((scope, val));
    Ok(())
}

fn check_global_flag_conflicts(
    args: &[std::ffi::OsString],
    cli: &Cli,
) -> Result<(), CliParseError> {
    let root_cmd = Cli::command();
    let mut cmd_stack: Vec<&clap::Command> = vec![&root_cmd];
    let mut seen: [Option<(usize, &std::ffi::OsStr)>; 4] = Default::default();
    let json = match &cli.command {
        Some(Commands::Run(r)) => r.json || r.format == "json",
        Some(Commands::Review { json, format, .. }) => *json || format == "json",
        _ => false,
    };

    let mut i = 1usize;
    while i < args.len() {
        let cur_cmd = *cmd_stack.last().unwrap_or(&&root_cmd);
        let tok = args[i].to_string_lossy();
        if tok == "--" {
            break;
        }
        if let Some(rest) = tok.strip_prefix("--") {
            if let Some((name, _)) = rest.split_once('=') {
                if let Some(idx) = conflict_flag_index(Some(name), None)
                    && let Some(raw_str) = args[i].to_str()
                    && let Some((_, val_str)) = raw_str.split_once('=')
                {
                    record_conflict_flag(
                        &mut seen,
                        idx,
                        cmd_stack.len() - 1,
                        std::ffi::OsStr::new(val_str),
                        json,
                    )?;
                }
            } else if let Some(idx) = conflict_flag_index(Some(rest), None) {
                if i + 1 < args.len() {
                    i += 1;
                    record_conflict_flag(&mut seen, idx, cmd_stack.len() - 1, &args[i], json)?;
                }
            } else if let Some(arg) = find_option_arg(&cmd_stack, Some(rest), None)
                && arg.get_action().takes_values()
            {
                let optional = arg.get_num_args().is_some_and(|r| r.min_values() == 0);
                if i + 1 < args.len()
                    && (!optional || !args[i + 1].to_string_lossy().starts_with('-'))
                {
                    i += 1;
                }
            }
        } else if let Some(rest) = tok.strip_prefix('-').filter(|s| !s.is_empty()) {
            for (pos, ch) in rest.char_indices() {
                if let Some(idx) = conflict_flag_index(None, Some(ch)) {
                    let val: &std::ffi::OsStr = if pos + ch.len_utf8() < rest.len() {
                        if let Some(s) = args[i].to_str() {
                            std::ffi::OsStr::new(&s[1 + pos + ch.len_utf8()..])
                        } else {
                            args[i].as_os_str()
                        }
                    } else if i + 1 < args.len() {
                        i += 1;
                        args[i].as_os_str()
                    } else {
                        break;
                    };
                    record_conflict_flag(&mut seen, idx, cmd_stack.len() - 1, val, json)?;
                    break;
                }
                if let Some(arg) = find_option_arg(&cmd_stack, None, Some(ch))
                    && arg.get_action().takes_values()
                {
                    let optional = arg.get_num_args().is_some_and(|r| r.min_values() == 0);
                    if pos + ch.len_utf8() == rest.len()
                        && i + 1 < args.len()
                        && (!optional || !args[i + 1].to_string_lossy().starts_with('-'))
                    {
                        i += 1;
                    }
                    break;
                }
            }
        } else if let Some(sub) = cur_cmd.find_subcommand(&*tok) {
            cmd_stack.push(sub);
        }
        i += 1;
    }
    Ok(())
}

/// Parse CLI args and reject conflicting global flag values before vs after a subcommand.
pub(crate) fn parse_cli_from<I, T>(itr: I) -> Result<Cli, CliParseError>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let args: Vec<std::ffi::OsString> = itr.into_iter().map(Into::into).collect();
    let cli = Cli::try_parse_from(&args).map_err(CliParseError::Clap)?;
    let json = match &cli.command {
        Some(Commands::Run(r)) => r.json || r.format == "json",
        Some(Commands::Review { json, format, .. }) => *json || format == "json",
        _ => false,
    };
    let has_continue = cli.continue_
        || matches!(&cli.command, Some(Commands::Run(r)) if r.continue_)
        || matches!(
            &cli.command,
            Some(Commands::Attach {
                continue_: true,
                ..
            })
        );
    let has_session = cli.session.is_some()
        || matches!(&cli.command, Some(Commands::Run(r)) if r.session.is_some())
        || matches!(
            &cli.command,
            Some(Commands::Attach {
                session: Some(_),
                ..
            })
        );
    if has_continue && has_session {
        return Err(CliParseError::Conflict {
            message: "freedas: cannot combine -c/--continue with -S/--session".to_string(),
            json,
        });
    }
    let has_auto = cli.auto
        || cli.full_auto
        || cli.dangerously_bypass_approvals_and_sandbox
        || match &cli.command {
            Some(Commands::Run(r)) => r.auto || r.dangerously_bypass_approvals_and_sandbox,
            Some(Commands::Resume(a) | Commands::Fork(a)) => {
                a.auto || a.dangerously_bypass_approvals_and_sandbox
            }
            Some(Commands::Review {
                auto,
                dangerously_bypass_approvals_and_sandbox,
                ..
            }) => *auto || *dangerously_bypass_approvals_and_sandbox,
            _ => false,
        };
    let has_manual = cli.manual
        || match &cli.command {
            Some(Commands::Run(r)) => r.manual,
            Some(Commands::Resume(a) | Commands::Fork(a)) => a.manual,
            Some(Commands::Review { manual, .. }) => *manual,
            _ => false,
        };
    if has_auto && has_manual {
        return Err(CliParseError::Conflict {
            message: "freedas: cannot combine --manual with --auto, --full-auto, or --dangerously-bypass-approvals-and-sandbox".to_string(),
            json,
        });
    }
    if cli.command.is_some()
        && (cli.cd.is_some()
            || cli.profile.is_some()
            || cli.sandbox.is_some()
            || cli.agent.is_some())
    {
        check_global_flag_conflicts(&args, &cli)?;
    }
    Ok(cli)
}

fn main() {
    // Unix pipes should terminate output-producing commands quietly when the
    // consumer closes them, not turn `println!` into a panic. Rust ignores
    // SIGPIPE at startup; restoring the default is standard CLI behavior.
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    // Zero-overhead fast path before Clap command-tree construction.
    let cli = match try_fast_path(std::env::args_os()) {
        FastPath::Print(text) => {
            print!("{text}");
            return;
        }
        FastPath::PrintGz(gz) => {
            if let Err(e) = write_static_completion(gz) {
                eprintln!("freedas completion: {e}");
                std::process::exit(1);
            }
            return;
        }
        FastPath::Cli(cli) => *cli,
        // Parse CLI before starting Tokio or initializing tracing so subcommands
        // and `--help` on subcommands exit quickly with minimal RSS.
        FastPath::Fallback => match parse_cli_from(std::env::args_os()) {
            Ok(cli) => cli,
            Err(err) => err.exit(),
        },
    };

    if let Some(Commands::Completion {
        ref shell,
        ref bin_name,
    }) = cli.command
    {
        match codex_cmds::run_completion(shell, bin_name) {
            Ok(0) => return,
            Ok(code) => std::process::exit(code),
            Err(e) => {
                eprintln!("freedas: {e:#}");
                std::process::exit(1);
            }
        }
    }

    if std::env::var_os("RUST_LOG").is_some_and(|v| !v.is_empty()) {
        tracing_subscriber::fmt()
            .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
            .try_init()
            .ok();
    }
    let (project_root, root_prompt) = match resolve_project_and_prompt(&cli) {
        Ok(pair) => pair,
        Err((code, msg)) => {
            eprintln!("freedas: {msg}");
            std::process::exit(code);
        }
    };

    if let Some(res) = cmd::try_run_cli_sync(&cli, project_root.clone(), root_prompt.clone()) {
        match res {
            Ok(0) => return,
            Ok(code) => std::process::exit(code),
            Err(e) => {
                eprintln!("freedas: {e:#}");
                std::process::exit(1);
            }
        }
    }

    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("freedas: runtime init failed: {e}");
            std::process::exit(1);
        }
    };

    match rt.block_on(cmd::run(cli, project_root, root_prompt)) {
        Ok(0) => {}
        // Distinct exit codes: 2 usage, 3 permission-blocked, 4 budget, 5 sandbox.
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("freedas: {e:#}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn version_fast_path_matches_clap_output() {
        let cmd = Cli::command();
        let clap_ver = cmd.render_version().to_string();
        assert_eq!(STATIC_VERSION, clap_ver);
    }

    #[test]
    fn help_fast_path_matches_clap_output() {
        let mut cmd = Cli::command();
        assert_eq!(STATIC_ROOT_HELP_SHORT, cmd.render_help().to_string());
        assert_eq!(STATIC_ROOT_HELP_LONG, cmd.render_long_help().to_string());

        assert!(matches!(
            try_fast_path(["freedas", "-h"].into_iter().map(std::ffi::OsString::from)),
            FastPath::Print(text) if text == STATIC_ROOT_HELP_SHORT
        ));
        assert!(matches!(
            try_fast_path(["freedas", "help"].into_iter().map(std::ffi::OsString::from)),
            FastPath::Print(text) if text == STATIC_ROOT_HELP_SHORT
        ));
        assert!(matches!(
            try_fast_path(["freedas", "--help"].into_iter().map(std::ffi::OsString::from)),
            FastPath::Print(text) if text == STATIC_ROOT_HELP_LONG
        ));
        assert!(matches!(
            try_fast_path(
                ["freedas", "help", "run"]
                    .into_iter()
                    .map(std::ffi::OsString::from)
            ),
            FastPath::Fallback
        ));
    }

    #[test]
    fn fast_path_matches_clap_parse_and_guards_subcommands() {
        let cmd = Cli::command();
        for sub in cmd.get_subcommands() {
            assert!(
                ROOT_SUBCOMMANDS.contains(&sub.get_name()),
                "missing subcommand `{}` in ROOT_SUBCOMMANDS",
                sub.get_name()
            );
            for alias in sub.get_all_aliases() {
                assert!(
                    ROOT_SUBCOMMANDS.contains(&alias),
                    "missing alias `{alias}` in ROOT_SUBCOMMANDS"
                );
                assert!(matches!(
                    try_fast_path(["freedas", alias].into_iter().map(std::ffi::OsString::from)),
                    FastPath::Fallback
                ));
            }
            assert!(matches!(
                try_fast_path(
                    ["freedas", sub.get_name()]
                        .into_iter()
                        .map(std::ffi::OsString::from)
                ),
                FastPath::Fallback | FastPath::Print(_) | FastPath::PrintGz(_)
            ));
        }

        for argv in [
            vec!["freedas"],
            vec!["freedas", "-"],
            vec!["freedas", "fix the bug"],
            vec!["freedas", "."],
            vec!["freedas", "./run"],
            vec!["freedas", ""],
        ] {
            let FastPath::Cli(fast) =
                try_fast_path(argv.iter().copied().map(std::ffi::OsString::from))
            else {
                panic!("expected FastPath::Cli for {argv:?}");
            };
            let parsed = Cli::parse_from(argv);
            assert_eq!(format!("{fast:?}"), format!("{parsed:?}"));
        }

        for argv in [
            vec!["freedas", "--auto"],
            vec!["freedas", "--unknown-flag"],
            vec!["freedas", "run", "--help"],
            vec!["freedas", "fix", "bug"],
        ] {
            assert!(matches!(
                try_fast_path(argv.iter().copied().map(std::ffi::OsString::from)),
                FastPath::Fallback
            ));
        }

        let session_cli = Cli::parse_from(["freedas", "session", "list", "--json"]);
        assert!(matches!(
            session_cli.command,
            Some(Commands::Session {
                command: SessionCommands::List {
                    all: false,
                    archived: false,
                    json: true,
                }
            })
        ));
    }

    #[test]
    fn exec_review_and_completion_flags_all_have_descriptions() {
        let mut root = Cli::command();
        root.build();
        for path in [
            vec!["run"],
            vec!["review"],
            vec!["run", "review"],
            vec!["run", "resume"],
            vec!["run", "fork"],
            vec!["completion"],
            vec!["attach"],
        ] {
            let mut cur = &root;
            for seg in &path {
                cur = cur
                    .get_subcommands()
                    .find(|s| s.get_name() == *seg)
                    .unwrap_or_else(|| panic!("missing subcommand {seg} in {path:?}"));
            }
            for arg in cur.get_arguments() {
                if arg.is_hide_set() {
                    continue;
                }
                let help = arg
                    .get_help()
                    .or_else(|| arg.get_long_help())
                    .map(|s| s.to_string())
                    .unwrap_or_default();
                assert!(
                    !help.trim().is_empty(),
                    "missing help text for {:?} on {path:?}",
                    arg.get_id()
                );
            }
        }
    }

    #[test]
    fn completion_fast_path_matches_dynamic_output() {
        let cmd = Cli::command();
        for (shell, gz_bytes) in [
            ("bash", STATIC_COMPLETION_BASH_GZ),
            ("zsh", STATIC_COMPLETION_ZSH_GZ),
            ("fish", STATIC_COMPLETION_FISH_GZ),
            ("powershell", STATIC_COMPLETION_POWERSHELL_GZ),
            ("pwsh", STATIC_COMPLETION_POWERSHELL_GZ),
            ("elvish", STATIC_COMPLETION_ELVISH_GZ),
        ] {
            let dynamic = completion::generate(&cmd, shell, &["freedas"])
                .unwrap_or_else(|e| panic!("generate {shell}: {e}"));
            assert!(
                gz_bytes.len() * 2 < dynamic.len(),
                "expected gzipped completion for {shell} ({}) to be under half of raw ({})",
                gz_bytes.len(),
                dynamic.len()
            );
            let static_script = static_completion_for(shell)
                .unwrap_or_else(|| panic!("missing static completion for {shell}"));
            assert_eq!(
                static_script, dynamic,
                "static completion snapshot for {shell} drifted from Cli::command()"
            );
            assert!(matches!(
                try_fast_path(
                    ["freedas", "completion", shell]
                        .into_iter()
                        .map(std::ffi::OsString::from)
                ),
                FastPath::PrintGz(gz) if gz == gz_bytes
            ));
            assert_eq!(
                codex_cmds::resolve_completion_script(shell, &[]).unwrap(),
                static_script
            );
        }
        assert!(matches!(
            try_fast_path(
                ["freedas", "completion"]
                    .into_iter()
                    .map(std::ffi::OsString::from)
            ),
            FastPath::PrintGz(gz) if gz == STATIC_COMPLETION_BASH_GZ
        ));
        assert_eq!(
            codex_cmds::resolve_completion_script("zsh", &["freedas".to_string()]).unwrap(),
            decompress_static_completion(STATIC_COMPLETION_ZSH_GZ)
        );
        assert!(matches!(
            try_fast_path(
                ["freedas", "completion", "zsh", "--bin-name", "fd"]
                    .into_iter()
                    .map(std::ffi::OsString::from)
            ),
            FastPath::Fallback
        ));
        assert!(matches!(
            try_fast_path(
                ["freedas", "completion", "--help"]
                    .into_iter()
                    .map(std::ffi::OsString::from)
            ),
            FastPath::Fallback
        ));
    }

    #[test]
    fn completion_parses_optional_bin_name() {
        let def = Cli::parse_from(["freedas", "completion", "zsh"]);
        assert!(matches!(
            def.command,
            Some(Commands::Completion { shell, bin_name }) if shell == "zsh" && bin_name.is_empty()
        ));

        let custom = Cli::parse_from(["freedas", "completion", "zsh", "--bin-name", "fd"]);
        assert!(matches!(
            custom.command,
            Some(Commands::Completion { shell, bin_name }) if shell == "zsh" && bin_name == vec!["fd"]
        ));

        let multi = Cli::parse_from([
            "freedas",
            "completion",
            "bash",
            "--bin-name",
            "freedas",
            "--bin-name",
            "fd",
        ]);
        assert!(matches!(
            multi.command,
            Some(Commands::Completion { shell, bin_name })
                if shell == "bash" && bin_name == vec!["freedas", "fd"]
        ));
    }

    #[test]
    fn completion_profile_config_and_sandbox_mode_hints() {
        let zsh = static_completion_for("zsh").unwrap();
        assert!(
            zsh.contains("--profile=[Named configuration profile from freedas.jsonc]:PROFILE: "),
            "expected --profile to suppress _files in zsh"
        );
        assert!(
            zsh.contains("*--config=[Inline config override as `key=value` (repeatable, dot-separated paths)]:KEY=VALUE: "),
            "expected --config to suppress _files in zsh"
        );
        assert!(
            zsh.contains("--mode=[Sandbox posture: read-only, workspace-write, or full-access]:MODE:(read-only workspace-write full-access)"),
            "expected sandbox --mode possible values in zsh"
        );
        assert!(
            zsh.contains("--mode=:MODE:(primary subagent all)"),
            "expected agent create --mode possible values in zsh"
        );

        let fish = static_completion_for("fish").unwrap();
        assert!(
            fish.contains("sandbox; and not __fish_seen_subcommand_from help' -l mode -d 'Sandbox posture: read-only, workspace-write, or full-access' -xa 'read-only workspace-write full-access'"),
            "expected sandbox --mode values in fish"
        );
    }

    #[test]
    fn global_agent_parses_across_subcommands_without_conflicts() {
        Cli::command().debug_assert();

        let dbg_after = Cli::parse_from(["freedas", "debug", "prompt", "--agent", "plan"]);
        assert_eq!(dbg_after.agent.as_deref(), Some("plan"));
        assert!(matches!(
            dbg_after.command,
            Some(Commands::Debug {
                what: Some(ref w),
                prompt: None,
            }) if w == "prompt"
        ));

        let dbg_before =
            Cli::parse_from(["freedas", "--agent", "explore", "debug", "prompt", "hi"]);
        assert_eq!(dbg_before.agent.as_deref(), Some("explore"));

        let run_after = Cli::parse_from(["freedas", "run", "--agent", "plan", "hi"]);
        assert_eq!(run_after.agent.as_deref(), Some("plan"));

        let run_before = Cli::parse_from(["freedas", "--agent", "plan", "run", "hi"]);
        assert_eq!(run_before.agent.as_deref(), Some("plan"));

        let review_after =
            Cli::parse_from(["freedas", "review", "--uncommitted", "--agent", "plan"]);
        assert_eq!(review_after.agent.as_deref(), Some("plan"));
    }

    #[test]
    fn attach_supports_session_and_continue_flags_before_or_after_subcommand() {
        Cli::command().debug_assert();

        let attach_s_before_url = Cli::parse_from([
            "freedas",
            "attach",
            "-S",
            "ses_123",
            "http://127.0.0.1:4096",
        ]);
        assert!(matches!(
            attach_s_before_url.command,
            Some(Commands::Attach {
                ref url,
                continue_: false,
                session: Some(ref sid),
            }) if url == "http://127.0.0.1:4096" && sid == "ses_123"
        ));

        let attach_s_after_url = Cli::parse_from([
            "freedas",
            "attach",
            "http://127.0.0.1:4096",
            "-S",
            "ses_456",
        ]);
        assert!(matches!(
            attach_s_after_url.command,
            Some(Commands::Attach {
                ref url,
                continue_: false,
                session: Some(ref sid),
            }) if url == "http://127.0.0.1:4096" && sid == "ses_456"
        ));

        let attach_c = Cli::parse_from(["freedas", "attach", "-c", "http://127.0.0.1:4096"]);
        assert!(matches!(
            attach_c.command,
            Some(Commands::Attach {
                ref url,
                continue_: true,
                session: None,
            }) if url == "http://127.0.0.1:4096"
        ));

        let root_s_before_attach = Cli::parse_from([
            "freedas",
            "-S",
            "ses_root",
            "attach",
            "http://127.0.0.1:4096",
        ]);
        assert_eq!(root_s_before_attach.session.as_deref(), Some("ses_root"));
        assert!(matches!(
            root_s_before_attach.command,
            Some(Commands::Attach {
                ref url,
                continue_: false,
                session: None,
            }) if url == "http://127.0.0.1:4096"
        ));

        assert!(!STATIC_ROOT_HELP_SHORT.contains("Connect the TUI"));
        assert!(!STATIC_ROOT_HELP_LONG.contains("Connect the TUI"));
        assert!(STATIC_ROOT_HELP_SHORT.contains("Stream live events from a running server"));
    }

    #[test]
    fn global_flags_reject_pre_post_conflicts_and_preserve_valid_placements() {
        for conflict_argv in [
            vec![
                "freedas",
                "-s",
                "read-only",
                "exec",
                "-s",
                "workspace-write",
                "hi",
            ],
            vec![
                "freedas",
                "--sandbox",
                "full-access",
                "review",
                "--uncommitted",
                "-s",
                "read-only",
            ],
            vec![
                "freedas",
                "-s",
                "read-only",
                "exec",
                "resume",
                "--last",
                "--sandbox",
                "workspace-write",
            ],
            vec![
                "freedas", "--agent", "plan", "exec", "--agent", "build", "hi",
            ],
            vec![
                "freedas",
                "--agent",
                "explore",
                "review",
                "--uncommitted",
                "--agent",
                "plan",
            ],
            vec!["freedas", "-p", "fast", "exec", "--profile", "strict", "hi"],
            vec![
                "freedas",
                "--profile",
                "dev",
                "review",
                "--uncommitted",
                "-p",
                "prod",
            ],
            vec!["freedas", "-C", "/tmp/a", "exec", "--cd", "/tmp/b", "hi"],
            vec![
                "freedas", "--cd", "/tmp/a", "debug", "prompt", "-C", "/tmp/b",
            ],
        ] {
            let err = parse_cli_from(&conflict_argv).expect_err("expected conflict");
            assert!(
                matches!(err, CliParseError::Conflict { .. }),
                "expected Conflict error for {conflict_argv:?}, got {err:?}"
            );
        }

        // Identical values and single-side pre/post placements succeed.
        for valid_argv in [
            vec!["freedas", "-s", "read-only", "exec", "hi"],
            vec!["freedas", "exec", "-s", "read-only", "hi"],
            vec![
                "freedas",
                "-s",
                "read-only",
                "exec",
                "-s",
                "read-only",
                "hi",
            ],
            vec!["freedas", "--agent", "plan", "review", "--uncommitted"],
            vec!["freedas", "review", "--uncommitted", "--agent", "plan"],
            vec!["freedas", "-p", "fast", "exec", "hi"],
            vec!["freedas", "exec", "-p", "fast", "hi"],
            vec!["freedas", "-C", ".", "exec", "hi"],
            vec!["freedas", "exec", "-C", ".", "hi"],
            vec!["freedas", "debug", "prompt", "--agent", "plan"],
            vec![
                "freedas",
                "-s",
                "read-only",
                "sandbox",
                "--",
                "echo",
                "-s",
                "x",
            ],
        ] {
            parse_cli_from(&valid_argv)
                .unwrap_or_else(|e| panic!("expected valid parse for {valid_argv:?}: {e:?}"));
        }
    }

    #[test]
    fn continue_and_session_flags_reject_all_combinations() {
        for argv in [
            vec!["freedas", "-c", "-S", "ses_x"],
            vec!["freedas", "--continue", "--session", "ses_x"],
            vec!["freedas", "-c", "exec", "-S", "ses_x", "hi"],
            vec!["freedas", "-S", "ses_x", "exec", "-c", "hi"],
            vec!["freedas", "exec", "-c", "-S", "ses_x", "hi"],
            vec!["freedas", "-c", "e", "-S", "ses_x", "hi"],
            vec!["freedas", "e", "-c", "-S", "ses_x", "hi"],
            vec![
                "freedas",
                "-c",
                "attach",
                "-S",
                "ses_x",
                "http://127.0.0.1:4096",
            ],
            vec![
                "freedas",
                "-S",
                "ses_x",
                "attach",
                "-c",
                "http://127.0.0.1:4096",
            ],
            vec![
                "freedas",
                "attach",
                "-c",
                "-S",
                "ses_x",
                "http://127.0.0.1:4096",
            ],
        ] {
            let err = parse_cli_from(&argv).expect_err("expected -c + -S conflict");
            assert!(
                matches!(err, CliParseError::Conflict { json: false, .. }),
                "expected Conflict error for {argv:?}, got {err:?}"
            );
        }

        let json_err = parse_cli_from(["freedas", "-c", "exec", "-S", "ses_x", "--json", "hi"])
            .expect_err("expected -c + -S json conflict");
        assert!(
            matches!(json_err, CliParseError::Conflict { json: true, .. }),
            "expected JSON Conflict error, got {json_err:?}"
        );

        // Single-side -c or -S remains valid.
        for valid in [
            vec!["freedas", "-c"],
            vec!["freedas", "-S", "ses_x"],
            vec!["freedas", "-c", "exec", "hi"],
            vec!["freedas", "-S", "ses_x", "exec", "hi"],
            vec!["freedas", "-c", "e", "hi"],
            vec!["freedas", "-c", "attach", "http://127.0.0.1:4096"],
        ] {
            parse_cli_from(&valid)
                .unwrap_or_else(|e| panic!("expected valid parse for {valid:?}: {e:?}"));
        }
    }

    #[test]
    fn full_auto_and_manual_conflicts_across_root_and_subcommands() {
        for clap_conflict in [
            vec!["freedas", "--full-auto", "--manual"],
            vec!["freedas", "--manual", "--full-auto"],
            vec!["freedas", "resume", "--last", "--full-auto", "--manual"],
            vec!["freedas", "fork", "--last", "--full-auto", "--manual"],
            vec!["freedas", "exec", "--full-auto", "--manual", "hi"],
            vec![
                "freedas",
                "review",
                "--uncommitted",
                "--full-auto",
                "--manual",
            ],
        ] {
            let err = Cli::try_parse_from(&clap_conflict).expect_err("expected clap conflict");
            assert_eq!(
                err.kind(),
                clap::error::ErrorKind::ArgumentConflict,
                "argv={clap_conflict:?}, err={err}"
            );
        }

        for parse_conflict in [
            vec!["freedas", "--full-auto", "resume", "--last", "--manual"],
            vec!["freedas", "--manual", "resume", "--last", "--full-auto"],
            vec!["freedas", "--full-auto", "fork", "--last", "--manual"],
            vec!["freedas", "--full-auto", "exec", "--manual", "hi"],
            vec!["freedas", "--manual", "exec", "--full-auto", "hi"],
            vec![
                "freedas",
                "--full-auto",
                "review",
                "--uncommitted",
                "--manual",
            ],
            vec![
                "freedas",
                "--manual",
                "review",
                "--uncommitted",
                "--full-auto",
            ],
        ] {
            let err =
                parse_cli_from(&parse_conflict).expect_err("expected parse_cli_from conflict");
            assert!(
                matches!(err, CliParseError::Conflict { .. } | CliParseError::Clap(_)),
                "argv={parse_conflict:?}, err={err:?}"
            );
        }
    }
}
